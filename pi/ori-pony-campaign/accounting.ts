import { randomUUID } from "node:crypto";
import type { MessageEndEvent, ToolCallEvent } from "@earendil-works/pi-coding-agent";
import { Author, BaboonBinReader, BaboonBinWriter, BaboonCodecContext, FlowService, input, Refusal, transient,
  type Clients, type Flow } from "ori-api";
import { ADAPTER, digest, requireStart, resolveProject, sameTarget, taskRevision, UnverifiedFlow,
  type Binding, type Delivery } from "./delivery.js";
import { PassError, retryable, runningBudget, type Round } from "./passes.js";
import { flowFor } from "./selection.js";
import type { Sources } from "./sources.js";

const ASSIGNMENT = "Pi coordinator dispatches in one assistant message";
const RESERVE = FlowService.methods.flowpassreserve.In;
const FINISH = FlowService.methods.flowpassfinish.In;
const CODEC = BaboonCodecContext.Compact;

function encode(value: InstanceType<typeof RESERVE> | InstanceType<typeof FINISH>) {
  const writer = new BaboonBinWriter();
  if ("assignment" in value) RESERVE.binCodec().encode(CODEC, value, writer);
  else FINISH.binCodec().encode(CODEC, value, writer);
  return Buffer.from(writer.toBytes()).toString("base64");
}

export function dispatch(event: ToolCallEvent) {
  return event.toolName === "spawn_agent" || (event.toolName === "send_message" && event.input.mode === "task") ||
    (event.toolName === "manage_gate" && event.input.action === "retry_review");
}

export function running(flow: Flow) {
  const budget = runningBudget(flow);
  if (!budget) throw new PassError("Select a running flow with an adopted budget");
  return budget;
}

function dispatchable(flow: Flow) {
  const budget = running(flow);
  if (budget.cap !== undefined && budget.used > budget.cap) throw new PassError("Budget exceeded");
  if (budget.deadline !== undefined && !(Date.parse(budget.deadline) > Date.now())) throw new PassError("Owner deadline reached");
}

function matches(flow: Flow, row: Round) {
  return !!row.flowStartEvent && row.flowStartEvent === flow.flowStartEvent &&
    flow.openPasses.some(pass => pass.key === row.key && String(pass.round) === row.round && pass.assignment === ASSIGNMENT);
}

function tools(message: MessageEndEvent["message"]) {
  return message.role === "assistant" ? message.content.filter(item => item.type === "toolCall") : [];
}

export class DispatchTurn {
  readonly owner = randomUUID();
  readonly key: string;
  readonly ids = new Set<string>();
  private readonly roots = new Map<string, string>();
  private readonly seen = new Set<string>();
  blocked?: string;

  constructor(readonly binding: Binding, message: MessageEndEvent["message"], scope: string) {
    for (const { id, name } of tools(message)) {
      if (!id?.trim() || this.ids.has(id)) this.blocked = "Ambiguous tool IDs";
      this.ids.add(id);
      this.roots.set(id, name);
    }
    this.key = "pi-" + digest(scope, binding.association, [...this.ids]);
  }

  observe({ toolCallId: id, parentToolCallId: parent, toolName }: ToolCallEvent) {
    if (!id?.trim() || this.seen.has(id) || (parent === undefined ? this.roots.get(id) !== toolName :
        !this.seen.has(parent) || this.roots.has(id))) this.blocked = "Unknown or duplicate dispatch ancestry";
    this.ids.add(id);
    this.seen.add(id);
  }

  matches(message: MessageEndEvent["message"]) {
    return JSON.stringify([...this.roots]) === JSON.stringify(tools(message).map(({ id, name }) => [id, name]));
  }
}

function requestKey(key: string, phase: "reserving" | "finishing") {
  return ADAPTER + ":" + phase + ":" + key;
}

export class Accounting {
  constructor(private readonly delivery: Delivery, private readonly sources: Sources, private readonly cwd: string,
      private readonly selected: () => Binding | undefined, private readonly saved: () => boolean) {}

  private check(binding: Binding) {
    if (!binding.passes || this.selected() !== binding || !this.saved())
      throw new PassError("Selection or saved session changed. Check /ori-campaign");
  }

  private async read(client: Clients, binding: Binding) {
    this.check(binding);
    if (await resolveProject(client, this.cwd) !== binding.project) throw new PassError("Project changed");
    const revision = await taskRevision(client, binding);
    const flow = await flowFor(client, binding);
    requireStart(binding.flowStartEvent, flow.flowStartEvent);
    this.check(binding);
    return { flow, revision };
  }

  private async write(client: Clients, binding: Binding, row: Round, attempt: "initial" | "replay") {
    const { key, project, task, phase, request } = row;
    if (!request || (phase !== "reserving" && phase !== "finishing") || !sameTarget(row, binding))
      throw new PassError("Pass request changed");
    requireStart(binding.flowStartEvent, row.flowStartEvent);
    const payload = new BaboonBinReader(Buffer.from(request, "base64"));
    const value = phase === "reserving" ? RESERVE.binCodec().decode(CODEC, payload) : FINISH.binCodec().decode(CODEC, payload);
    requireStart(row.flowStartEvent, value.ifFlowStartEvent);
    if (payload.remaining() || encode(value) !== request || value.key !== key || value.project !== project ||
        value.task !== task || value.author.session !== this.delivery.session ||
        value.requestKey !== requestKey(key, phase) || value.ifRevision === undefined) throw new PassError("Invalid pass request");
    this.check(binding);
    try {
      // Older JSON endpoints ignore unknown guards; Compact rejects the appended field.
      const { receipt } = await ("assignment" in value ? client.flows.flowPassReserve(value, CODEC) : client.flows.flowPassFinish(value, CODEC));
      if (receipt.project !== project || receipt.taskId !== task || receipt.key !== key)
        throw new Error("Unexpected pass receipt");
      this.sources.passes.confirm(row, phase === "reserving" ? "open" : "finished", receipt.used);
    } catch (error) {
      if (error instanceof Refusal && !transient(error)) {
        // A refusal on a restored branch says nothing about the original commit.
        if (attempt === "replay") this.sources.passes.hold(row, "retry_refused");
        if (error.failure.code === "invalid_argument") {
          if (attempt === "initial") this.sources.passes.hold(row, "incompatible");
          throw new UnverifiedFlow("Guarded pass rejected · check the Ori version and link again with --passes");
        }
        if (attempt === "replay") return "held";
        this.sources.passes.confirm(row, phase === "reserving" ? "refused" : "conflict", undefined);
        throw new PassError(error.failure.code.replaceAll("_", " ") + " · check /ori-campaign");
      }
      throw new PassError((phase === "reserving" ? "Reservation" : "Finish") + " unconfirmed · check /ori-campaign");
    }
    this.check(binding);
  }

  async admit(client: Clients, turn: DispatchTurn, event: ToolCallEvent, active: () => boolean) {
    const { binding, key, owner } = turn;
    const { project, task } = binding;
    const { passes } = this.sources;
    const request = "tool:" + event.toolCallId;
    const verify = () => {
      this.check(binding);
      if (!active() || turn.blocked) throw new PassError(turn.blocked ?? "Dispatch message changed");
    };
    const open = (flow: Flow) => {
      verify();
      dispatchable(flow);
      const row = passes.get(key);
      if (!row || row.owner !== owner || row.phase !== "open" || row.sealed || row.gap || !matches(flow, row))
        throw new PassError("Check the open reservation in /ori-campaign");
    };
    verify();
    let { flow } = await this.read(client, binding);
    let after = this.sources.synchronize(binding);
    const first = this.delivery.transaction(() => {
      verify();
      dispatchable(flow);
      this.sources.verify(after);
      const row = passes.get(key);
      if (row) open(flow);
      else {
        const payload = input(RESERVE, { project, task, key, assignment: ASSIGNMENT,
          ifRevision: flow.budgetRevision, ifFlowStartEvent: binding.flowStartEvent,
          author: new Author("agent", ADAPTER, this.delivery.session),
          requestKey: requestKey(key, "reserving") });
        passes.reserve(binding, key, owner, flow.revision, encode(payload));
      }
      passes.claim(key, turn.ids, request, event.toolName, after);
      return !row;
    });
    if (first) {
      await this.write(client, binding, passes.get(key)!, "initial");
      ({ flow } = await this.read(client, binding));
      after = this.sources.synchronize(binding);
    }
    this.delivery.transaction(() => {
      this.sources.verify(after);
      open(flow);
      passes.admit(key, request);
      this.sources.admit(binding, event, after);
    });
  }

  async settle(client: Clients, binding: Binding, retry: boolean) {
    if (!binding.passes) return;
    const { passes } = this.sources;
    const held = new Set<string>();
    for (const prior of passes.pending()) {
      if (!sameTarget(prior, binding) || (!retry && (prior.association !== binding.association || prior.request))) continue;
      if (prior.phase === "incompatible" || prior.phase === "retry_refused" || !prior.flowStartEvent ||
          prior.flowStartEvent !== binding.flowStartEvent) {
        if (retry) held.add(prior.key);
        continue;
      }
      if (!prior.request && (prior.phase !== "open" || !passes.progress(prior).complete)) continue;
      const { flow, revision } = await this.read(client, binding);
      const end = this.sources.synchronize(binding);
      const row = this.delivery.transaction(() => {
        this.check(binding);
        this.sources.verify(end);
        const row = passes.get(prior.key);
        if (!row || row.phase !== prior.phase || row.request !== prior.request || row.flowStartEvent !== prior.flowStartEvent) return;
        if (row.request) {
          if (retryable(row, flow)) return row;
          held.add(row.key);
          return;
        }
        if (!passes.progress(row).complete) return;
        if (!matches(flow, row)) {
          passes.unmatched(row.key);
          held.add(row.key);
          return;
        }
        running(flow);
        const { project, task, key } = row;
        const payload = input(FINISH, { project, task, key, outcome: passes.outcome(key), ifRevision: flow.budgetRevision,
          ifTaskRevision: revision, ifFlowStartEvent: row.flowStartEvent, author: new Author("agent", ADAPTER, this.delivery.session),
          requestKey: requestKey(key, "finishing") });
        if (passes.finish(key, flow.revision, encode(payload))) return passes.get(key);
      });
      if (row && await this.write(client, binding, row, prior.request ? "replay" : "initial") === "held") held.add(row.key);
    }
    return held;
  }
}
