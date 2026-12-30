import { EventData_Movement, EventData_Pass, FlowService, TaskService, input,
  type Clients, type ContextPass, type Event, type FlowSummary } from "ori-api";
import { flowLines, STATES, type Observation } from "./activity.js";

const FLOW_LIMIT = 8;
const PAGE_LIMIT = 8;
const LIST_LIMIT = 50n;

interface Scope {
  client: Clients;
  project: string;
  generation: bigint | undefined;
  signal: AbortSignal;
  populated: boolean;
}

async function* bounded<T extends { nextCursor?: string }>(signal: AbortSignal, cursor: string | undefined,
  request: (cursor: string | undefined) => Promise<T>) {
  const seen = new Set<string>();
  for (let page = 0; page < PAGE_LIMIT; page++) {
    signal.throwIfAborted();
    if (cursor !== undefined) {
      if (!cursor || seen.has(cursor)) throw new Error("Invalid Ori cursor");
      seen.add(cursor);
    }
    const result = await request(cursor);
    signal.throwIfAborted();
    yield result;
    cursor = result.nextCursor;
    if (cursor === undefined) return;
  }
}

async function discover({ client, project, generation, signal }: Scope) {
  const found = new Map<string, FlowSummary>();
  let more = false;
  for await (const page of bounded(signal, undefined, cursor => client.flows.flowListJson(
    input(FlowService.methods.flowlist.In, { project, cursor, state: "active", limit: BigInt(FLOW_LIMIT - found.size) })))) {
    if (page.project !== project || generation === undefined || page.generation !== generation || page.unavailable.length)
      throw new Error("Flow list unavailable");
    for (const item of page.items) {
      if (found.size === FLOW_LIMIT) return { items: [...found.values()], more: true };
      if (item.project !== undefined && item.project !== project || !item.taskId || !Object.hasOwn(STATES, item.state) || found.has(item.taskId))
        throw new Error("Invalid Ori flow identity");
      found.set(item.taskId, item);
    }
    more = page.nextCursor !== undefined;
    if (found.size >= FLOW_LIMIT) break;
  }
  return { items: [...found.values()], more };
}

async function history({ client, project, signal }: Scope, task: string, start: string) {
  const events: Event[] = [];
  let before: bigint | undefined;
  let parts = 0;
  for await (const page of bounded(signal, start, cursor => client.tasks.taskHistoryJson(
    input(TaskService.methods.taskhistory.In, { project, task, cursor, limit: LIST_LIMIT })))) {
    if (page.project !== project || page.taskId !== task) throw new Error("History scope changed");
    for (let event of page.events) {
      if (event.truncated || event.continuations?.some(part => part.field === "")) return;
      // Transfers retain historical addresses and can remap flow instances.
      if (event.taskId !== task || event.project !== undefined && event.project !== project ||
          event.payload instanceof EventData_Movement && event.payload.sourceProject !== undefined && event.payload.sourceProject !== project) return;
      if (!event.id || before !== undefined && before <= event.id) throw new Error("History order changed");
      before = event.id;
      const keyPart = event.continuations?.find(part => part.field === "/key");
      if (keyPart && event.payload instanceof EventData_Pass) {
        let key = event.payload.key;
        let cursor: string | undefined = keyPart.cursor;
        while (cursor !== undefined) {
          signal.throwIfAborted();
          if (++parts > PAGE_LIMIT) return;
          const page = await client.tasks.taskReadJson(input(TaskService.methods.taskread.In, { project, task, cursor }));
          if (page.project !== project || page.taskId !== task || page.eof !== (page.nextCursor === undefined)) return;
          key += page.text;
          cursor = page.nextCursor;
        }
        event = event.with({ payload: event.payload.with({ key }) });
      }
      events.push(event);
      if (event.type_ === "flow_start") return events.reverse();
      if (event.type_ === "flow_retired" || event.type_ === "flow_close") return;
    }
  }
}

async function observe(scope: Scope, summary: FlowSummary): Promise<Observation | undefined> {
  const { client, project, generation, signal } = scope;
  const task = summary.taskId;
  let first: TaskService.methods.taskcontext.Out | undefined;
  const passes: ContextPass[] = [];
  const findings = new Set<string>();
  let complete = false;
  for await (const page of bounded(signal, undefined, cursor => client.tasks.taskContextJson(
    input(TaskService.methods.taskcontext.In, { project, task, cursor, limit: LIST_LIMIT })))) {
    first ??= page;
    const { flow } = page;
    if (page.project !== project || page.generation !== generation || page.task.id !== task || page.task.historical || page.task.archived ||
        page.task.rootId !== flow.budgetRoot || summary.budgetRoot !== undefined && summary.budgetRoot !== flow.budgetRoot ||
        flow.state !== summary.state || flow.revision !== summary.revision ||
        flow.since !== summary.since || page.task.revision !== first.task.revision || flow.budgetRevision !== first.flow.budgetRevision ||
        !page.historyCursor || page.historyCursor !== first.historyCursor) return;
    for (const { id } of page.findings) {
      if (findings.has(id)) return;
      findings.add(id);
    }
    for (const pass of page.openPasses) {
      if (pass.round <= (passes.at(-1)?.round ?? 0n)) return;
      passes.push(pass);
    }
    // Each cursor advances all sections by the same number of groups, even on a byte-limited page.
    const other = Math.max(page.decisions.length, page.blockers.length, page.evidence.length);
    complete = page.nextCursor === undefined || other > Math.max(page.openPasses.length, page.findings.length);
    if (complete) break;
  }
  if (!first) return;
  // Only this cursor pins history to the context commit, even after a same-generation restore.
  const events = await history(scope, task, first.historyCursor);
  const lens = first.task.continuations?.some(part => part.field === "/lens") ? undefined : first.task.lens;
  return { task, lens, flow: first.flow, events, passes: complete ? passes : undefined, findings: complete ? findings.size : undefined };
}

export async function flowSection(scope: Scope) {
  // A pass can finish while its pinned history is in flight.
  const observed = new Date();
  const discovery = await discover(scope).catch(() => undefined);
  scope.signal.throwIfAborted();
  if (!discovery?.items.length) {
    if (!scope.populated) return;
    return { heading: "Flows · partial", lines: [discovery ? "No flows observed" : "Flow list unavailable"] };
  }
  const observations = await Promise.all(discovery.items.map(item => observe(scope, item).catch(() => undefined)));
  scope.signal.throwIfAborted();
  const lines = observations.flatMap((row, index) => row ? flowLines(row, observed.getTime()) : [`${discovery.items[index].taskId} · unavailable`]);
  if (discovery.more) lines.push("More flows not shown");
  // Discovery itself has no commit token shared with the other lists.
  const clock = observed.toLocaleTimeString("en-GB", { hour: "2-digit", minute: "2-digit" });
  return { heading: `Flows · observed ${clock} · partial`, lines };
}
