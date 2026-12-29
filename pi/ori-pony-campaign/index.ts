import { randomUUID } from "node:crypto";
import { existsSync } from "node:fs";
import { getAgentDir, type BeforeAgentStartEvent, type ExtensionAPI, type ExtensionContext } from "@earendil-works/pi-coding-agent";
import { Daemon, transient, type Clients } from "ori-api";
import { Delivery, InvalidTask, readTask, resolveProject, sameTarget, type Binding, type Destination } from "./delivery.js";
import { Review, TOOL } from "./review.js";
import { clean, guidance, label, selection, statusFor } from "./selection.js";
import { GoalConflict, Sources } from "./sources.js";

type Severity = "warning" | "error" | "info";

export function host(pi: ExtensionAPI, ctx: ExtensionContext, daemon: Daemon, delivery: Delivery) {
  const { cwd, sessionManager } = ctx;
  const journal = selection(delivery, pi, ctx);
  let binding: Binding | undefined;
  let retiring: Binding | undefined;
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
    if (binding && current(lifetime.signal) && binding.project === project &&
        journal.read()?.association === binding.association) return binding;
  }

  function linkedElsewhere(target: Pick<Binding, "project" | "task">) {
    notice("Conflict", "Linked elsewhere. Use /ori-campaign off in the linked branch or session", "warning", target);
  }

  // A second manager can replace or retire the association during a ledger read.
  function unchanged(expected: Binding | undefined) {
    const saved = journal.read();
    if (binding && binding.association !== saved?.association) {
      binding = undefined;
      sources.pause();
      review.reset();
    }
    return expected?.association === saved?.association;
  }

  const review: Review = new Review(delivery, cwd, message => notice("Stale", message, "warning", binding ?? journal.read()),
    () => sources.writing());
  const sources = new Sources(pi, delivery, wake, message => {
    if (current(lifetime.signal)) notice("Coverage", message, "warning", binding ?? retiring ?? journal.read());
  },
    () => review.invalidate("writer activity"), selected);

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
      if (!current(signal)) return;
      if (error instanceof GoalConflict) {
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
          ...queue.lines, ...queue.details, queue.details.includes(path) ? "" : path,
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

  async function send(target: Binding, retry: boolean, signal: AbortSignal) {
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
        notice("Retried", [...queue.lines, ...queue.details], "info", target);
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
        if (!delivery.pending().some(row => sameTarget(row, target))) return;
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
    review.restore(target);
    wake();
    return true;
  }

  function retire(target: Binding | undefined, message: string) {
    retiring = target;
    try {
      const peer = delivery.transaction(() => {
        const saved = journal.state();
        if (saved?.target && saved.association !== target?.association) {
          sources.pause();
          return saved.target;
        }
        sources.off();
        journal.record(undefined);
      });
      if (peer) return linkedElsewhere(peer);
    } finally {
      retiring = undefined;
    }
    const queue = pending(undefined);
    notice("Off", [message, ...queue.lines, ...queue.details], message || queue.held ? "warning" : "info", target);
  }

  async function resolve(client: Clients, signal: AbortSignal) {
    const target = binding ?? journal.read();
    const root = await resolveProject(client, cwd);
    if (!current(signal)) return;
    project = root;
    if (unchanged(target) && target && target.project !== root) {
      detach("project changed");
      retire(target, "Project changed. Check ori task list, then /ori-campaign TASK");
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
        if (!sameTarget(saved, await readTask(client, root, saved.task))) throw new InvalidTask();
      } catch (error) {
        if (!(error instanceof InvalidTask)) throw error;
        if (current(signal) && unchanged(saved)) {
          detach("task changed");
          retire(saved, "Task changed. Check ori task list, then /ori-campaign TASK");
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
    const choosing = !!action && action !== "retry";
    const expected = choosing ? journal.state()?.association : undefined;
    return serialize(async signal => {
      const client = daemon.client(signal);
      if (choosing) {
        const saved = journal.read();
        const attempted = /^[\w-]+-\d+$/.test(action) ? action : "ID";
        function changed() {
          const path = project ?? saved?.project;
          notice("Changed", "Selection changed. Check /ori-campaign before selecting again", "warning",
            path ? { project: path, task: attempted } : undefined);
        }
        function interrupted() {
          if (!current(signal)) return true;
          if (unchanged(saved) && journal.state()?.association === expected) return false;
          changed();
          return true;
        }
        let task: Destination;
        try {
          const root = await resolve(client, signal);
          if (interrupted()) return;
          if (!root || /\s/.test(action)) return notice("Select", "Check ori task list, then /ori-campaign TASK", "warning", binding);
          task = await readTask(client, root, action);
        } catch (error) {
          if (interrupted()) return;
          if (!(error instanceof InvalidTask) || !project) throw error;
          return notice("Rejected", "Use an active top-level task from ori task list. " +
            (binding ? "Still linked to " + binding.task : "No task linked"), "warning",
            { project, task: attempted });
        }
        if (interrupted()) return;
        if (!activate({ ...task, association: randomUUID() }, true, expected)) return changed();
        unavailable = false;
        return notice("Linked", [persistence(), "/ori-campaign for status"].filter(Boolean).join(" · "), "info", binding);
      }
      const root = await check(client, signal);
      if (!current(signal)) return;
      unchanged(binding);
      if (action === "retry") {
        if (binding) return send(binding, true, signal);
        const queue = pending(undefined);
        return notice("Off", [...queue.lines, queue.held ? "" : "Select with /ori-campaign TASK", ...queue.details], "warning", undefined);
      }
      const status = binding ? await statusFor(client, binding, review) : undefined;
      if (!current(signal)) return;
      unchanged(binding);
      const state = binding ? "Linked" : "Off";
      const queue = pending(binding, binding && status?.pending);
      const parts = queue.lines;
      if (binding && status) {
        const { flow, receipt } = status;
        const availability = pi.getActiveTools().includes(TOOL) ? "" : "verify_review absent";
        parts.push(["Flow " + flow.state, availability, receipt || (!availability && "verify_review active (no receipt)")].filter(Boolean).join(" · "));
      } else if (!queue.held) parts.push("Select with /ori-campaign TASK");
      parts.push(sources.status(!!binding), binding ? persistence() : "");
      if (!root) parts.push("Register this directory with ori project add");
      parts.push(...queue.details);
      if (root && !queue.details.includes(root)) parts.push(root);
      notice(state, parts, !binding && queue.held ? "warning" : "info", binding);
      wake();
    }, true);
  }

  return {
    command,
    restore() {
      if (!journal.read()) sources.unbound();
      return serialize(async signal => {
        await check(daemon.client(signal), signal);
      }, false);
    },
    before({ systemPromptOptions: prompt }: BeforeAgentStartEvent) {
      review.reset();
      return serialize(async signal => {
        const client = daemon.client(signal);
        const root = await check(client, signal);
        if (!root || !current(signal)) return;
        const target = selected();
        if (target) sources.refresh(target);
        const text = await guidance(client, pi.getActiveTools(), root, target, review);
        if (!current(signal) || !unchanged(target)) return;
        if (prompt.forceSystemPrompt !== undefined) prompt.forceSystemPrompt += "\n" + text;
        else prompt.sections["ori-pony-campaign"] = text;
        wake();
      }, false);
    },
    capture(action: (target: Binding, sources: Sources, review: Review) => void) {
      const target = binding;
      if (target) capture(() => action(target, sources, review));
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
  pi.on("tool_call", event => active?.capture((target, sources, review) => {
    sources.call(target, event);
    review.call(target, event);
  }));
  pi.on("tool_result", (event, ctx) => active?.capture((target, _sources, review) =>
    review.result(target, event, event.toolName === TOOL && event.isError && ctx.hasPendingMessages())));
  pi.on("tool_execution_end", event => active?.capture((target, _sources, review) => review.end(target, event)));
  pi.registerCommand("ori-campaign", {
    description: "Inspect the campaign, select a task by ID, turn off or retry unconfirmed writes.",
    async handler(args, ctx) {
      if (active) return active.command(args);
      if (ctx.hasUI) ctx.ui.notify("Unavailable — — · Use /ori-campaign in an interactive coordinator session.", "warning");
    },
  });
}
