import { randomUUID } from "node:crypto";
import { existsSync } from "node:fs";
import { getAgentDir, type BeforeAgentStartEvent, type ExtensionAPI, type ExtensionContext,
  type MessageEndEvent, type ToolCallEvent } from "@earendil-works/pi-coding-agent";
import { Daemon, transient, type Clients } from "ori-api";
import { Accounting, DispatchTurn, dispatch, running } from "./accounting.js";
import { Delivery, InvalidTask, requireStart, resolveProject, sameTarget, taskRevision, taskSnapshot, UnverifiedFlow,
  type Binding, type Destination } from "./delivery.js";
import { mode, PassError } from "./passes.js";
import { Review, TOOL } from "./review.js";
import { Reviewers, reviewCheck, reviewerLines, type ReviewCheck } from "./reviewers.js";
import { clean, flowFor, guidance, label, marker, selection, statusFor } from "./selection.js";
import { GoalConflict, Sources } from "./sources.js";

type Severity = "warning" | "error" | "info";

export function host(pi: ExtensionAPI, ctx: ExtensionContext, daemon: Daemon, delivery: Delivery) {
  const { cwd, sessionManager } = ctx;
  const journal = selection(delivery, pi, ctx);
  let binding: Binding | undefined;
  let retiring: Binding | undefined;
  let turn: DispatchTurn | undefined;
  let prompted: Binding | null | undefined;
  let guarded = false;
  let project: string | undefined;
  let lifetime = new AbortController();
  let work = Promise.resolve();
  let scheduled: NodeJS.Immediate | undefined;
  let stopped = false;
  let deliveryFailed = false;
  let unavailable = false;

  function current(signal: AbortSignal) {
    if (stopped || signal.aborted) return false;
    try {
      return ctx.cwd === cwd && ctx.sessionManager.getSessionId() === delivery.session;
    } catch (error) {
      if (error instanceof Error && error.message.includes("This extension ctx is stale")) return false;
      throw error;
    }
  }

  function notice(state: string, message: string | string[], level: Severity, target: Pick<Binding, "project" | "task"> | undefined) {
    if (!current(lifetime.signal)) return;
    const prefix = clean(state + " " + label(target?.project ?? project, target?.task));
    const body = Array.isArray(message) ? message.filter(Boolean).map(clean).join("\n") : clean(message);
    ctx.ui.notify(prefix + " · " + body, level);
  }

  function selected() {
    if (!binding || !current(lifetime.signal) || binding.project !== project) return;
    const saved = journal.read();
    if (saved?.association === binding.association && saved.flowStartEvent === binding.flowStartEvent) return binding;
  }

  function linkedElsewhere(target: Pick<Binding, "project" | "task">) {
    notice("Conflict", "Linked elsewhere. Use /ori-campaign off in the linked branch or session", "warning", target);
  }

  // A second manager can replace or retire the association during a ledger read.
  function unchanged(expected: Binding | undefined) {
    const saved = journal.read();
    if (binding && (binding.association !== saved?.association || binding.flowStartEvent !== saved.flowStartEvent)) {
      binding = undefined;
      sources.pause();
      reviewers.reset();
      review.reset();
    }
    return expected?.association === saved?.association && expected?.flowStartEvent === saved?.flowStartEvent;
  }

  const review: Review = new Review(delivery, cwd, message => notice("Stale", message, "warning", binding ?? journal.read()),
    () => sources.writing());
  const sources = new Sources(pi, delivery, wake, message => {
    if (current(lifetime.signal)) notice("Coverage", message, "warning", binding ?? retiring ?? journal.read());
  },
    () => review.invalidate("writer activity"), selected);
  const accounting = new Accounting(delivery, sources, cwd, selected, () => !persistence());
  const reviewers = new Reviewers(delivery, () => sources.runFeed());

  function capture(action: () => void) {
    if (!selected()) return;
    try {
      action();
      wake();
    } catch {
      notice("Incomplete", "Check /ori-campaign and the task log.", "error", binding);
    }
  }

  function serialize(action: (signal: AbortSignal) => Promise<void>, command: boolean) {
    const signal = lifetime.signal;
    work = work.then(async () => {
      if (current(signal)) await action(signal);
    }).catch(error => {
      if (!current(signal) || (binding && !unchanged(binding))) return;
      if (error instanceof UnverifiedFlow && binding?.passes) {
        const prior = binding;
        detach("flow changed");
        retire(prior, error.message);
      } else if (error instanceof PassError) {
        notice("Passes", error.message, "warning", binding);
      } else if (error instanceof GoalConflict) {
        const peer = journal.state()?.target;
        if (peer && !journal.read()) return linkedElsewhere(peer);
        notice("Conflict", error.message, "warning", binding);
        wake();
      } else if (command || !unavailable) {
        unavailable = true;
        const target = binding ?? journal.read();
        const offline = transient(error);
        const queue = pending(selected());
        const path = target?.project ?? project ?? "";
        const recovery = queue.details.length ? "Check the Ori daemon" : "Check the Ori daemon, then /ori-campaign";
        notice(offline ? "Offline" : "Unavailable", [
          offline ? recovery : "Check the project and task with ori task list",
          ...queue.lines, ...sources.passes.status(selected()), ...queue.details, queue.details.includes(path) ? "" : path,
        ], "warning", target);
      }
    });
    return work;
  }

  function pending(eligible: Binding | undefined, observed?: ReturnType<Delivery["pending"]>) {
    const rows = observed ?? delivery.pending();
    if (!rows.length) return { held: 0, lines: ["0 pending"], details: [] as string[] };
    let retryable = 0;
    let held = 0;
    const details = rows.flatMap(row => {
      const retry = eligible && sameTarget(row, eligible) ? row.count : 0;
      retryable += retry;
      held += row.count - retry;
      if (rows.length === 1) return retry ? [row.project] : [row.task, row.project];
      return [label(row.project, row.task) + " · " + retry + " retryable, " + (row.count - retry) + " held", row.project];
    });
    const lines = [retryable + " retryable, " + held + " held"];
    if (retryable) lines.push("Run /ori-campaign retry");
    if (held) lines.push("Select the original task in its project",
      "/ori-campaign TASK then /ori-campaign retry", "Check changed identities with ori task list");
    return { held, lines, details };
  }

  async function send(target: Binding, retry: boolean, signal: AbortSignal, held?: ReadonlySet<string>) {
    try {
      let more: boolean;
      do {
        more = await delivery.drain(target, retry, signal, () => current(signal) && selected() === target);
        if (!current(signal) || selected() !== target) return;
      } while (retry && more);
      deliveryFailed = false;
      if (more) wake();
      if (retry) {
        const queue = pending(target);
        notice("Retried", [...queue.lines, ...sources.passes.status(target, undefined, held), ...queue.details],
          held?.size ? "warning" : "info", target);
      }
    } catch (error) {
      if (current(signal) && selected() === target && (retry || !deliveryFailed)) {
        deliveryFailed = true;
        const queue = pending(target);
        notice("Unconfirmed", [transient(error) ? "Check the Ori daemon" : "Check /ori-campaign before retrying",
          ...queue.lines, ...queue.details], "warning", target);
      }
    }
  }

  async function settle(client: Clients, target: Binding, retry: boolean) {
    const held = await accounting.settle(client, target, retry);
    if (held?.size && selected() === target)
      notice("Passes", ["Pass held · reconcile in Ori", ...held], "warning", target);
    return held;
  }

  function wake() {
    if (stopped || scheduled || !binding) return;
    const signal = lifetime.signal;
    scheduled = setImmediate(() => {
      scheduled = undefined;
      if (!current(signal)) return;
      void serialize(async active => {
        const target = selected();
        if (!target) return;
        sources.refresh(target);
        await settle(daemon.client(active), target, false);
        if (!current(active) || selected() !== target || !delivery.pending().some(row => sameTarget(row, target))) return;
        await resolve(daemon.client(active), active);
        if (current(active) && selected() === target) await send(target, false, active);
      }, false);
    });
  }

  function detach(reason: string) {
    clearImmediate(scheduled);
    scheduled = undefined;
    lifetime.abort();
    lifetime = new AbortController();
    reviewers.reset();
    if (binding) {
      if (journal.read()?.association === binding.association) review.invalidate(reason);
      review.reset();
      binding = undefined;
    }
  }

  function activate(target: Binding, explicit: boolean, expected: string | undefined) {
    const prior = selected();
    if (explicit && prior && prior.association === expected) sources.refresh(prior);
    const activated = delivery.transaction(() => {
      // A peer's selection can be absent from this manager's branch.
      if (journal.state()?.association !== expected) return false;
      if (!explicit && !unchanged(target)) return false;
      if (explicit) {
        sources.select(target);
        journal.record(target);
      } else sources.restore(target);
      return true;
    });
    if (!activated) return false;
    if (binding) {
      review.invalidate("selection changed");
      review.reset();
    }
    binding = target;
    reviewers.reset();
    review.restore(target);
    wake();
    return true;
  }

  function retire(target: Binding | undefined, reason: string) {
    retiring = target;
    try {
      const peer = delivery.transaction(() => {
        const saved = journal.state();
        if (saved?.target && saved.association !== target?.association) {
          sources.pause();
          return saved.target;
        }
        sources.off();
        journal.record(undefined, target?.passes && reason ? reason : undefined);
      });
      if (peer) return linkedElsewhere(peer);
    } finally {
      retiring = undefined;
    }
    const message = journal.hold() || (reason && reason + ". Check ori task list, then /ori-campaign TASK");
    const queue = pending(undefined);
    const passes = sources.passes.status(undefined);
    notice("Off", [message, ...queue.lines, ...passes, ...queue.details], message || queue.held || passes.length ? "warning" : "info", target);
  }

  async function resolve(client: Clients, signal: AbortSignal) {
    const target = binding ?? journal.read();
    const root = await resolveProject(client, cwd);
    if (!current(signal)) return;
    project = root;
    if (unchanged(target) && target && target.project !== root) {
      detach("project changed");
      retire(target, "Project changed");
    }
    return root;
  }

  async function check(client: Clients, signal: AbortSignal) {
    const saved = binding ?? journal.read();
    const root = await resolve(client, signal);
    if (!current(signal)) return;
    if (!unchanged(saved)) return root;
    if (saved && root) {
      try {
        await taskRevision(client, saved);
        if (saved.passes && !binding) requireStart(saved.flowStartEvent, (await flowFor(client, saved)).flowStartEvent);
      } catch (error) {
        if (!(error instanceof InvalidTask || error instanceof UnverifiedFlow)) throw error;
        if (current(signal) && unchanged(saved)) {
          detach("task changed");
          retire(saved, error instanceof UnverifiedFlow ? error.message : "Task changed");
        }
        return;
      }
      if (!current(signal) || !unchanged(saved)) return root;
      if (!binding) activate(saved, false, saved.association);
    }
    unavailable = false;
    return root;
  }

  function persistence() {
    const file = sessionManager.getSessionFile();
    if (!file) return "Unsaved session";
    return existsSync(file) ? "" : "Selection is in memory until conversation starts";
  }

  async function command(args: string) {
    const action = args.trim();
    if (action === "off") {
      if (!current(lifetime.signal)) return;
      const prior = binding ?? journal.read();
      if (prior && !binding) review.invalidate("selection off", prior);
      detach("selection off");
      // Persist before yielding. An outstanding delivery may overlap shutdown or navigation.
      return retire(prior, "");
    }
    const inspecting = !action || action.startsWith("--");
    const choosing = !inspecting && action !== "retry";
    const expected = journal.state()?.association;
    const entry = choosing ? undefined : journal.read();
    function changed(target: Pick<Binding, "project" | "task"> | undefined) {
      notice("Changed", "Selection changed. Check /ori-campaign before trying again", "warning", target);
    }
    function linkHelp() {
      notice("Select", "Check ori task list, then /ori-campaign TASK [--passes]", "warning", selected());
    }
    return serialize(async signal => {
      const client = daemon.client(signal);
      if (choosing) {
        const saved = journal.read();
        const [id, option, extra] = action.split(/\s+/);
        const passes = option === "--passes";
        const attempted = /^[\w-]+-\d+$/.test(id) ? id : "ID";
        function changedChoice() {
          const path = project ?? saved?.project;
          changed(path ? { project: path, task: attempted } : undefined);
        }
        function interrupted() {
          if (!current(signal)) return true;
          if (unchanged(saved) && journal.state()?.association === expected) return false;
          changedChoice();
          return true;
        }
        let task: Destination;
        let flow;
        let flowStartEvent: string | undefined;
        try {
          const root = await resolve(client, signal);
          if (interrupted()) return;
          if (!root || extra || (option && !passes)) return linkHelp();
          const snapshot = await taskSnapshot(client, root, id);
          task = snapshot.target;
          if (passes) {
            if (persistence()) throw new PassError("Save a conversation before linking with --passes");
            flow = await flowFor(client, task);
            running(flow);
            flowStartEvent = requireStart(snapshot.flowStartEvent, flow.flowStartEvent);
            await taskRevision(client, { ...task, passes, flowStartEvent });
          }
        } catch (error) {
          if (interrupted()) return;
          if ((error instanceof PassError || error instanceof UnverifiedFlow) && project)
            return notice("Rejected", error.message, "warning", { project, task: attempted });
          if (!(error instanceof InvalidTask) || !project) throw error;
          return notice("Rejected", "Use an active top-level task from ori task list. " +
            (binding ? "Still linked to " + binding.task : "No task linked"), "warning",
            { project, task: attempted });
        }
        if (interrupted()) return;
        const target = { ...task, association: randomUUID(), passes, flowStartEvent };
        if (!activate(target, true, expected)) return changedChoice();
        unavailable = false;
        return notice("Linked", [persistence(), mode(target, flow), passes ? "One dispatch message = one round" : "",
          "/ori-campaign for status"].filter(Boolean).join(" · "), "info", target);
      }
      if (journal.state()?.association !== expected || !unchanged(entry)) return changed(selected());
      let requested: ReviewCheck | undefined;
      if (inspecting) {
        if (/^--passes(?:\s|$)/.test(action)) return linkHelp();
        try { requested = reviewCheck(action); }
        catch (error) {
          if (!(error instanceof Error)) throw error;
          return notice("Review", error.message, "warning", selected());
        }
      }
      const root = await check(client, signal);
      if (!current(signal)) return;
      if (journal.state()?.association !== expected || !unchanged(entry)) return changed(selected());
      const target = selected();
      if (action === "retry") {
        if (target) {
          sources.refresh(target);
          const held = await settle(client, target, true);
          if (current(signal) && selected() === target) return send(target, true, signal, held);
          return;
        }
        const queue = pending(undefined);
        return notice("Off", [...queue.lines, journal.hold(), ...sources.passes.status(undefined),
          queue.held ? "" : "Select with /ori-campaign TASK", ...queue.details], "warning", undefined);
      }
      if (target?.passes) sources.refresh(target);
      let latest: Awaited<ReturnType<typeof statusFor>> | undefined;
      async function refresh() {
        if (!target || !current(signal) || selected() !== target) return;
        if (target.passes && await resolveProject(client, cwd) !== target.project) throw new PassError("Project changed · check /ori-campaign");
        await taskRevision(client, target);
        if (current(signal) && selected() === target) latest = await statusFor(client, target, review);
      }
      let report = target ? await reviewers.status(client, target, requested, refresh) : undefined;
      if (!current(signal) || selected() !== target) return;
      let status = latest && delivery.transaction(latest);
      if (target && (!status || report?.scopeChanged)) {
        // A peer committed during validation. Refresh the receipt, never reuse the earlier recommendation.
        report = { history: "unavailable", reviews: [] };
        await refresh();
        if (!current(signal) || selected() !== target) return;
        status = latest && delivery.transaction(latest);
        if (!status) return changed(target);
      }
      const state = target ? "Linked" : "Off";
      const queue = pending(target, status?.pending);
      const parts = [...queue.lines, journal.hold(), ...sources.passes.status(target, status?.flow)];
      if (target && status) {
        const { flow, receipt } = status;
        const availability = pi.getActiveTools().includes(TOOL) ? "" : "verify_review absent";
        parts.push(["Flow " + flow.state, availability, receipt || (!availability && "verify_review active (no receipt)")].filter(Boolean).join(" · "));
      } else if (!queue.held) parts.push("Select with /ori-campaign TASK");
      parts.push(sources.status(!!target), target ? persistence() : "");
      if (report) parts.push(...reviewerLines(report));
      if (!root) parts.push("Register this directory with ori project add");
      parts.push(...queue.details);
      if (root && !queue.details.includes(root)) parts.push(root);
      if (!current(signal) || selected() !== target) return;
      notice(state, parts, !target && queue.held ? "warning" : "info", target);
      wake();
    }, true);
  }

  function message(message: MessageEndEvent["message"]) {
    if (message.role !== "assistant") return;
    turn = undefined;
    guarded = true;
    const target = selected();
    // A command can change who accounts for dispatches while the model is streaming.
    if (prompted !== undefined && (prompted?.passes || target?.passes) && prompted?.association !== target?.association) return;
    if (target?.passes) turn = new DispatchTurn(target, message, delivery.scope);
    guarded = !!target?.passes || journal.guarded();
  }

  async function toolCall(event: ToolCallEvent) {
    const round = turn;
    round?.observe(event);
    if (!dispatch(event) || (!round && !guarded && !journal.guarded())) {
      const target = selected();
      if (target) capture(() => {
        reviewers.call(target, event);
        sources.call(target, event);
        review.call(target, event);
      });
      return;
    }
    const veto = (reason: string) => {
      if (round) round.blocked = reason;
      notice("Not dispatched", reason, "warning", round?.binding ?? binding);
      return { block: true, reason };
    };
    if (!round || selected() !== round.binding) return veto(journal.hold() || "Campaign selection changed. Check /ori-campaign");
    if (round.blocked) return veto(round.blocked);
    if (event.toolName === "manage_gate") return veto("New review runs require manual accounting outside --passes");
    let admitted = false;
    let failure = "Check /ori-campaign before dispatching";
    await serialize(async signal => {
      try {
        await accounting.admit(daemon.client(signal), round, event, () => turn === round && current(signal));
        admitted = true;
      } catch (error) {
        if (error instanceof PassError || error instanceof UnverifiedFlow) failure = error.message;
        round.blocked = failure;
        if (error instanceof UnverifiedFlow) throw error;
      }
    }, false);
    if (!admitted || turn !== round || round.blocked || selected() !== round.binding) return veto(round.blocked ?? failure);
    reviewers.call(round.binding, event);
    wake();
  }

  function turnEnd(message: MessageEndEvent["message"]) {
    const round = turn;
    turn = undefined;
    guarded = false;
    if (round && round.matches(message) && selected() === round.binding) capture(() => sources.passes.seal(round.key, round.owner));
  }

  return {
    command, message, toolCall, turnEnd,
    restore() {
      reviewers.reset();
      if (!journal.read()) sources.unbound();
      return serialize(async signal => {
        await check(daemon.client(signal), signal);
        const target = selected();
        if (!current(signal)) return;
        if (target) notice("Restored", [mode(target), sources.status(true)], "info", target);
        else if (journal.hold()) notice("Off", journal.hold(), "warning", undefined);
      }, false);
    },
    before({ systemPromptOptions: prompt }: BeforeAgentStartEvent) {
      prompted = null;
      review.reset();
      return serialize(async signal => {
        const client = daemon.client(signal);
        const root = await check(client, signal);
        if (!root || !current(signal)) return;
        const target = selected();
        if (target) sources.refresh(target);
        let text = await guidance(client, pi.getActiveTools(), root, target, review);
        if (!current(signal) || !unchanged(target)) return;
        if (!target && journal.hold()) text += " Dispatch held. The user must reselect a task or turn the campaign off.";
        if (prompt.forceSystemPrompt !== undefined) prompt.forceSystemPrompt += "\n" + text;
        else prompt.sections["ori-pony-campaign"] = text;
        prompted = target ?? null;
        wake();
      }, false);
    },
    capture(action: (target: Binding, sources: Sources, review: Review, reviewers: Reviewers) => void) {
      const target = binding;
      if (target) capture(() => action(target, sources, review, reviewers));
    },
    async stop(reason: string) {
      try {
        detach(reason);
      } finally {
        stopped = true;
        sources.close();
        await work;
        delivery.close();
      }
    },
  };
}

export default function oriPonyCampaign(pi: ExtensionAPI) {
  const { PI_SUBAGENTS_WORKER, PI_SUBAGENTS_AGENT_ID, PI_SESSION_ID, ORI_PORT } = process.env;
  if (PI_SUBAGENTS_WORKER !== undefined || PI_SUBAGENTS_AGENT_ID !== undefined || PI_SESSION_ID !== undefined) return;
  const agentDir = getAgentDir();
  let active: ReturnType<typeof host> | undefined;
  let revision = 0;
  async function start(ctx: ExtensionContext) {
    const version = ++revision;
    const previous = active;
    active = undefined;
    await previous?.stop("session navigation");
    if (version !== revision || ctx.mode !== "tui" || !ctx.hasUI) return;
    try {
      const daemon = new Daemon(ORI_PORT, fetch);
      const delivery = new Delivery(agentDir, ctx.sessionManager.getSessionId(), ORI_PORT, daemon);
      try {
        active = host(pi, ctx, daemon, delivery);
      } catch (error) {
        delivery.close();
        throw error;
      }
      await active.restore();
    } catch {
      ctx.ui.notify("Unavailable — — · Check the Ori campaign store and daemon before /reload.", "error");
    }
  }

  pi.on("session_start", (_, ctx) => start(ctx));
  pi.on("session_tree", (_, ctx) => start(ctx));
  pi.on("session_shutdown", async () => {
    revision++;
    const previous = active;
    active = undefined;
    await previous?.stop("session shutdown");
  });
  pi.on("session_compact", () => active?.restore());
  pi.on("before_agent_start", event => active?.before(event));
  pi.on("model_select", () => active?.capture((_target, _sources, review) => review.reset()));
  pi.on("user_bash", () => active?.capture((_target, _sources, review) => review.invalidate("user shell")));
  pi.on("message_end", event => active?.message(event.message));
  pi.on("turn_end", event => active?.turnEnd(event.message));
  pi.on("tool_call", (event, ctx) => {
    if (active) return active.toolCall(event);
    if (dispatch(event) && marker(ctx, ctx.sessionManager.getSessionId())?.passes)
      return { block: true, reason: "Campaign unavailable · check /ori-campaign" };
  });
  pi.on("tool_result", (event, ctx) => active?.capture((target, _sources, review, reviewers) => {
    reviewers.result(target, event);
    review.result(target, event, event.toolName === TOOL && event.isError && ctx.hasPendingMessages());
  }));
  pi.on("tool_execution_end", event => active?.capture((target, _sources, review) => review.end(target, event)));
  pi.registerCommand("ori-campaign", {
    description: "Inspect [--revision REV --authors ID,...], link TASK [--passes], turn off or retry unconfirmed writes.",
    async handler(args, ctx) {
      if (active) return active.command(args);
      if (ctx.hasUI) ctx.ui.notify("Unavailable — — · Use /ori-campaign in an interactive coordinator session.", "warning");
    },
  });
}
