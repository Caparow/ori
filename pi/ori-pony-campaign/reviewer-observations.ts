import { isDeepStrictEqual } from "node:util";
import type { ToolCallEvent, ToolResultEvent } from "@earendil-works/pi-coding-agent";
import type { ReviewAssignment } from "ori-api";
import { sameTarget, type Binding, type Delivery } from "./delivery.js";
import type { RunEvent, RunFeed } from "./runs.js";

const RUN_LIMIT = 64;
const RUN_PAGES = 8;
const ACTIVITY = new Set(["spawn_agent", "send_message", "close_agent", "interrupt_agent", "manage_gate"]);

type Feed = Pick<RunFeed, "read" | "watermark" | "writing">;
type Fields = Record<string, unknown>;
export type Availability = "unknown" | "busy" | "closed" | "resumed" | "author" | "available";

interface Call {
  id: number;
  binding: Binding;
  tool: string;
  input: ToolCallEvent["input"];
  feed: Feed;
  after: number;
}

interface Status {
  id: string;
  currentTaskRunId: string | null;
  path: string;
  profile: "reader" | "writer";
  generation: number;
  isolation: string;
  observed: string;
  pendingIntent: string;
  desiredLifecycle: string;
  taskOutcome: string | null;
  managedGateFor: string | null;
  gateTaskRunId: string | null;
  openQuestion: unknown;
}

interface Mapping {
  id: number;
  request: string;
  seq: number;
  nativeAgent: string;
  nativeRun: string;
  profile: string;
  generation: number | null;
  isolation: string;
  path: string | null;
}

interface Coverage {
  feed: Feed;
  after: number;
  outcome?: string;
  conflict?: boolean;
  resumed?: boolean;
}

export function shortId(value: unknown): value is string {
  return typeof value === "string" && /^[1-9][0-9]*$/.test(value);
}

function object(value: unknown): value is Fields {
  return typeof value === "object" && value !== null && !Array.isArray(value);
}

function text(value: unknown): value is string {
  return typeof value === "string" && !!value.trim();
}

function payload(event: ToolResultEvent) {
  const [block] = event.content;
  if (event.isError !== false || !object(event.details) || Object.keys(event.details).length ||
      event.content.length !== 1 || block.type !== "text" || !text(block.text)) return;
  try {
    const result: unknown = JSON.parse(block.text);
    if (object(result) && JSON.stringify(result) === block.text) return result;
  } catch (error) {
    if (!(error instanceof SyntaxError)) throw error;
  }
}

export interface GateHistory {
  kind?: "gate.registered" | "gate.candidate" | "gate.decision" | "gate.review_failed";
  run: string;
  reviewers: string[];
  candidate?: string;
  findings: string[];
}

const GATE_REFS = 3;
const GATE_SCHEMA = `CREATE TABLE IF NOT EXISTS campaign_reviewer_gates (
  scope TEXT NOT NULL, project TEXT NOT NULL, task TEXT NOT NULL, creation TEXT NOT NULL,
  seq INTEGER NOT NULL, fact TEXT NOT NULL, PRIMARY KEY(scope,project,task,creation)
) STRICT`;

function gateHistory({ db, scope }: Pick<Delivery, "db" | "scope">, binding: Binding): GateHistory | undefined {
  const row = db.prepare(`SELECT fact FROM campaign_reviewer_gates
    WHERE scope=? AND project=? AND task=? AND creation=?`).get(scope, binding.project, binding.task, binding.creation);
  if (typeof row?.fact === "string") return JSON.parse(row.fact);
}

// Called only for a run already bound by Runs.page. The full gate history stays in the task log.
export function recordGateReview(delivery: Pick<Delivery, "db" | "scope" | "session">, binding: Binding, event: RunEvent) {
  if (event.rootSessionId !== delivery.session || (event.kind !== "gate.registered" && event.kind !== "gate.candidate" &&
      event.kind !== "gate.decision" && event.kind !== "gate.review_failed")) return;
  const { db, scope } = delivery;
  const run = event.taskRunId;
  if (!text(run) || !Number.isSafeInteger(event.seq)) return;
  // Runs can be installed without the reviewer status reader.
  db.exec(GATE_SCHEMA);
  const fact: GateHistory = { kind: event.kind, run, reviewers: [], findings: [] };
  if (event.kind === "gate.registered") {
    if (!Array.isArray(event.reviewerIds)) return;
    fact.reviewers = event.reviewerIds.slice(0, GATE_REFS).filter(text);
  } else {
    if (!text(event.candidateId)) return;
    fact.candidate = event.candidateId;
    if (event.kind === "gate.candidate") {
      const previous = gateHistory(delivery, binding);
      if (previous?.run === run) fact.reviewers = previous.reviewers;
    } else {
      if (!text(event.reviewerId) || !Array.isArray(event.blockers) || !Array.isArray(event.advisories)) return;
      fact.reviewers = [event.reviewerId];
      fact.findings = event.blockers.slice(0, GATE_REFS).concat(event.advisories.slice(0, GATE_REFS)).slice(0, GATE_REFS).filter(text);
    }
  }
  db.prepare(`INSERT INTO campaign_reviewer_gates VALUES(?,?,?,?,?,?)
    ON CONFLICT(scope,project,task,creation) DO UPDATE SET seq=excluded.seq,fact=excluded.fact WHERE seq<excluded.seq`)
    .run(scope, binding.project, binding.task, binding.creation, event.seq, JSON.stringify(fact));
}

function identity(value: Fields) {
  return text(value.path) && text(value.model) && text(value.requestedThinkingLevel) && text(value.thinkingLevel) &&
    (value.profile === "reader" || value.profile === "writer") &&
    (value.isolation === "none" || value.isolation === "worktree" || value.isolation === "sandbox") &&
    Number.isSafeInteger(value.generation) && Number(value.generation) >= 0;
}

function status(value: unknown): value is Status {
  return object(value) && identity(value) && shortId(value.id) && value.storageFailure === undefined &&
    (value.generation !== 0 || shortId(value.managedGateFor)) &&
    [value.currentTaskRunId, value.managedGateFor, value.gateTaskRunId].every(id => id === null || shortId(id)) &&
    (value.desiredLifecycle === "open" || value.desiredLifecycle === "closed") && text(value.pendingIntent) &&
    text(value.observed) && ["queued", "starting", "running", "awaiting_parent", "settled", "lost"].includes(value.observed) &&
    (value.taskOutcome === null || text(value.taskOutcome)) &&
    (value.openQuestion === null || object(value.openQuestion));
}

function statuses(event: ToolResultEvent, result: Fields): Status[] | undefined {
  if (event.toolName === "read_agent") {
    if (status(result.status) && result.status.id === event.input.target && result.result === null &&
        (event.input.task_run_id === undefined || result.status.currentTaskRunId === event.input.task_run_id) &&
        Array.isArray(result.events) && !result.events.length && result.cursor === (event.input.cursor ?? 0)) return [result.status];
  } else if (result.storageFailure === null && object(result.capacity) && Array.isArray(result.agents) &&
      result.capacity.created === result.agents.length && result.agents.every(status) &&
      new Set(result.agents.map(agent => agent.id)).size === result.agents.length) {
    return result.agents;
  }
}

function page(feed: Feed, session: string, after: number, end: number) {
  const { nextSeq, eof, events } = feed.read(after, RUN_LIMIT);
  if (!Number.isSafeInteger(end) || !Number.isSafeInteger(nextSeq) || nextSeq <= after || nextSeq > after + RUN_LIMIT ||
      nextSeq > end || eof !== (nextSeq === end)) throw new Error("Invalid reviewer cursor");
  let last = after;
  for (const event of events) {
    if (event.rootSessionId !== session || !Number.isSafeInteger(event.seq) || event.seq <= last || event.seq > nextSeq ||
        !text(event.agentId) || !text(event.taskRunId)) throw new Error("Invalid reviewer run");
    last = event.seq;
  }
  return { events, nextSeq };
}

function dispatch(call: Call, event: ToolResultEvent, result: Fields, session: string) {
  const { feed, tool } = call;
  const { input } = event;
  const spawn = tool === "spawn_agent";
  const agent = spawn ? result.agentId : input.target;
  const run = result.taskRunId;
  if (!shortId(agent) || !shortId(run) || agent === run || input.gate || input.review) return;
  if (spawn ? !identity(result) || result.generation === 0 || result.profile !== input.profile || !text(result.status) || !text(result.workdir) ||
      (input.isolation !== undefined && input.isolation !== result.isolation) : input.mode !== "task" || !shortId(result.messageId)) return;
  const request = "tool:" + event.toolCallId;
  const end = feed.watermark();
  let after = call.after;
  let match: Extract<RunEvent, { kind: "agent.spawned" | "mailbox.accepted" }> | undefined;
  for (let i = 0; i < RUN_PAGES && after < end; ++i) {
    const { events, nextSeq } = page(feed, session, after, end);
    for (const item of events) {
      if (!("origin" in item) || item.origin?.requestId !== request || item.origin.from !== "governor" || item.origin.fromTaskRunId !== null) continue;
      if (match || item.kind === "gate.registered" || item.kind !== (spawn ? "agent.spawned" : "mailbox.accepted") ||
          (spawn && (result.profile !== item.profile || result.isolation !== item.isolation))) return;
      match = item;
    }
    after = nextSeq;
  }
  if (match && after === end) return { match, agent, run, path: spawn ? String(result.path) : null,
    generation: spawn ? Number(result.generation) : null };
}

export class ReviewerObservations {
  private readonly calls = new Map<string, Call>();
  private readonly live = new Map<string, { call: Call; status: Status }>();
  private readonly coverage = new Map<string, Coverage>();
  private resumed = true;

  constructor(private readonly delivery: Pick<Delivery, "db" | "scope" | "session" | "transaction">,
      private readonly source: () => Feed | undefined) {
    delivery.db.exec(GATE_SCHEMA);
    delivery.db.exec(`
      CREATE TABLE IF NOT EXISTS campaign_reviewer_calls (
        id INTEGER PRIMARY KEY, scope TEXT NOT NULL, request TEXT NOT NULL, watch TEXT,
        project TEXT, task TEXT, creation TEXT, seq INTEGER, nativeAgent TEXT, nativeRun TEXT,
        agent TEXT, run TEXT, profile TEXT, isolation TEXT, path TEXT, generation INTEGER
      ) STRICT;
      CREATE INDEX IF NOT EXISTS campaign_reviewer_request ON campaign_reviewer_calls(scope,request);
      CREATE INDEX IF NOT EXISTS campaign_reviewer_run ON campaign_reviewer_calls(scope,agent,run);
      CREATE TABLE IF NOT EXISTS campaign_reviewer_writers (
        scope TEXT NOT NULL, agent TEXT NOT NULL, PRIMARY KEY(scope,agent)
      ) STRICT;
    `);
  }

  gate(binding: Binding) {
    return gateHistory(this.delivery, binding);
  }

  reset(resumed: boolean) {
    this.resumed = resumed;
    this.calls.clear();
    this.live.clear();
    this.coverage.clear();
  }

  call(binding: Binding, event: ToolCallEvent) {
    const { toolName, toolCallId, input } = event;
    const read = toolName === "read_agent" && input.view === "status";
    const list = toolName === "list_agents" && input.view === undefined;
    if (!ACTIVITY.has(toolName) && !list && !read) return;
    this.resumed = false;
    const watch = read && shortId(input.target) ? input.target : null;
    if (watch) this.live.delete(watch);
    else this.live.clear();
    const { db, scope } = this.delivery;
    const id = db.prepare("INSERT INTO campaign_reviewer_calls(scope,request,watch) VALUES(?,?,?)")
      .run(scope, "tool:" + toolCallId, watch).lastInsertRowid;
    if (!toolCallId || !(list || watch || toolName === "spawn_agent" || (toolName === "send_message" && input.mode === "task"))) return;
    const feed = this.source();
    if (!feed) return;
    const after = feed.watermark();
    if (Number.isSafeInteger(after) && after >= 0) this.calls.set(toolCallId,
      { id: Number(id), tool: toolName, input: structuredClone(input), feed, after, binding });
  }

  result(binding: Binding, event: ToolResultEvent) {
    const call = this.calls.get(event.toolCallId);
    if (!call) return;
    this.calls.delete(event.toolCallId);
    if (call.tool !== event.toolName || !isDeepStrictEqual(call.input, event.input) || call.feed !== this.source() ||
        binding.association !== call.binding.association || !sameTarget(binding, call.binding)) return;
    const result = payload(event);
    if (!result) return;
    const { db, scope, session } = this.delivery;
    if (call.tool === "spawn_agent" || call.tool === "send_message") {
      const joined = dispatch(call, event, result, session);
      if (!joined) return;
      const { match, agent, run, path, generation } = joined;
      db.prepare(`UPDATE campaign_reviewer_calls SET project=?,task=?,creation=?,seq=?,nativeAgent=?,nativeRun=?,
        agent=?,run=?,profile=?,isolation=?,path=?,generation=? WHERE id=? AND scope=?`)
        .run(binding.project, binding.task, binding.creation, match.seq, match.agentId, match.taskRunId,
          agent, run, match.profile, match.isolation, path, generation, call.id, scope);
    } else if (call.feed.watermark() === call.after) {
      const agents = statuses(event, result);
      if (!agents) return;
      for (const agent of agents) {
        if (agent.profile === "writer") db.prepare("INSERT OR IGNORE INTO campaign_reviewer_writers VALUES(?,?)").run(scope, agent.id);
        this.live.set(agent.id, { call, status: agent });
      }
    }
  }

  // The feed is append-only. Revalidate the stored dispatch in this feed, then follow later assignments and terminal events.
  private follow(mapping: Mapping, feed: Feed, end: number, budget: { pages: number }) {
    let seen = this.coverage.get(mapping.request);
    if (!seen || seen.feed !== feed || seen.after > end) {
      seen = { feed, after: mapping.seq - 1 };
      this.coverage.set(mapping.request, seen);
    }
    if (mapping.seq > end) return;
    while (seen.after < end) {
      if (budget.pages-- <= 0) return;
      const { events, nextSeq } = page(feed, this.delivery.session, seen.after, end);
      if (seen.after < mapping.seq && events[0]?.seq !== mapping.seq) seen.conflict = true;
      for (const item of events) {
        const sameRun = item.taskRunId === mapping.nativeRun;
        const sameAgent = item.agentId === mapping.nativeAgent;
        const original = "origin" in item && item.origin?.requestId === mapping.request &&
          item.origin.from === "governor" && item.origin.fromTaskRunId === null;
        if (item.seq === mapping.seq) {
          if (!original || !sameRun || !sameAgent || item.kind !== (mapping.path ? "agent.spawned" : "mailbox.accepted") ||
              item.profile !== mapping.profile || item.isolation !== mapping.isolation || item.shared !== false) seen.conflict = true;
        } else if (original || (sameRun && (!sameAgent || "origin" in item || item.kind === "task.facts"))) seen.conflict = true;
        else if (sameAgent && !sameRun && "origin" in item) seen.resumed = true;
        else if (sameRun && item.kind === "task.terminal") {
          if (seen.outcome) seen.conflict = true;
          seen.outcome = item.outcome;
        }
      }
      seen.after = nextSeq;
    }
    return seen;
  }

  snapshot(binding: Binding, assignments: ReviewAssignment[]) {
    const budget = { pages: RUN_PAGES };
    return this.delivery.transaction(() => ({
      available: assignments.map(assignment => this.availability(binding, assignment, budget)),
      pending: budget.pages < 0,
    }));
  }

  private availability(binding: Binding, assignment: ReviewAssignment, budget: { pages: number }): Availability {
    const { scope, db, session } = this.delivery;
    const { rootSessionId, agentId, taskRunId } = assignment;
    if (session !== rootSessionId) return "unknown";
    const feed = this.source();
    if (!feed || feed.writing() !== false) {
      this.live.clear();
      return "unknown";
    }
    const mappings = db.prepare(`SELECT id,request,seq,nativeAgent,nativeRun,profile,isolation,path,generation FROM campaign_reviewer_calls
      WHERE scope=? AND project=? AND task=? AND creation=? AND agent=? AND run=?`)
      .all(scope, binding.project, binding.task, binding.creation, agentId, taskRunId) as unknown as Mapping[];
    if (mappings.length !== 1) return "unknown";
    const [mapping] = mappings;
    if (mapping.profile === "writer" || db.prepare("SELECT 1 FROM campaign_reviewer_writers WHERE scope=? AND agent=?").get(scope, agentId)) return "author";
    if (db.prepare(`SELECT 1 FROM campaign_reviewer_calls WHERE scope=? AND
      ((id<>? AND (request=? OR run=? OR nativeRun=?)) OR (agent=? AND (nativeAgent<>? OR profile<>'reader')) OR
        (nativeAgent=? AND agent<>?)) LIMIT 1`)
      .get(scope, mapping.id, mapping.request, taskRunId, mapping.nativeRun, agentId, mapping.nativeAgent, mapping.nativeAgent, agentId)) return "unknown";
    const live = this.live.get(agentId);
    if (!live) return this.resumed ? "resumed" : "unknown";
    const { call, status } = live;
    const end = feed.watermark();
    if (call.binding.association !== binding.association || !sameTarget(call.binding, binding) || call.feed !== feed ||
        call.after !== end || call.id <= mapping.id ||
        db.prepare(`SELECT 1 FROM campaign_reviewer_calls WHERE scope=? AND id<>? AND
          (request=(SELECT request FROM campaign_reviewer_calls WHERE id=?) OR (id>? AND (watch IS NULL OR watch=?))) LIMIT 1`)
          .get(scope, call.id, call.id, call.id, agentId)) {
      this.live.delete(agentId);
      return "unknown";
    }
    const seen = this.follow(mapping, feed, end, budget);
    if (!seen || seen.conflict || status.profile !== "reader" || status.isolation !== mapping.isolation ||
        (mapping.path && status.path !== mapping.path) || status.managedGateFor || status.gateTaskRunId) return "unknown";
    if (status.desiredLifecycle === "closed") return "closed";
    if (status.observed === "lost" || status.pendingIntent === "quarantined") return "unknown";
    if (status.observed !== "settled" || status.pendingIntent !== "settled" || status.openQuestion) return "busy";
    if (!status.currentTaskRunId) return "unknown";
    if (seen.resumed || status.currentTaskRunId !== taskRunId) return "resumed";
    if (mapping.generation !== null && mapping.generation !== status.generation) return "unknown";
    return seen.outcome === "succeeded" && status.taskOutcome === seen.outcome ? "available" : "unknown";
  }
}
