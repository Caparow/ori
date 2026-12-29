import type { ToolCallEvent } from "@earendil-works/pi-coding-agent";
import type { Binding, Delivery } from "./delivery.js";

const PAGE = 64;
interface Origin {
  from: string;
  fromTaskRunId: string | null;
  requestId: string;
}

interface Assignment {
  profile: "reader" | "writer";
  isolation: "none" | "sandbox" | "worktree";
  shared: boolean;
}

type RunEvent = { rootSessionId: string; seq: number; at: string; agentId: string; taskRunId: string } & (
  | ({ kind: "agent.spawned" | "mailbox.accepted"; origin: Origin } & Assignment)
  | ({ kind: "gate.registered"; origin: Origin | null; linkedFrom: string | null; mode: "gate" | "review";
       reviewerIds: string[]; omitted: number } & Assignment)
  | { kind: "gate.candidate"; candidateId: string; generation: number; baseCommit: string | null; fingerprint: string }
  | { kind: "gate.round_admitted"; round: number; candidateId: string }
  | { kind: "gate.evidence"; round: number; checks: { id: string; exitCode: number | null }[]; omitted: number }
  | { kind: "gate.decision" | "gate.review_failed"; reviewId: string; reviewerId: string; round: number; candidateId: string;
      decision: "approve" | "revise" | "blocked" | null; blockers: string[]; advisories: string[]; omitted: number }
  | { kind: "gate.repair_command"; reviewId: string; commandId: string; blockers: number }
  | { kind: "task.terminal"; outcome: string }
  | { kind: "task.facts"; tasks: number; tasksFailed: number | null; omitted: number;
      head: string | null; changed: number | null; dirty: number | null; shared: boolean | null }
);

const fields = [
  "rootSessionId", "seq", "at", "agentId", "taskRunId", "kind", "origin", "from", "fromTaskRunId", "requestId",
  "profile", "isolation", "shared", "linkedFrom", "mode", "reviewerIds", "omitted", "candidateId", "generation",
  "baseCommit", "fingerprint", "round", "checks", "id", "exitCode", "reviewId", "reviewerId", "decision",
  "blockers", "advisories", "commandId", "outcome", "tasks", "tasksFailed", "head", "changed", "dirty",
];

export interface RunFeed {
  watermark(): number;
  writing(): boolean;
  read(afterSeq: number, limit: number): { events: RunEvent[]; nextSeq: number; eof: boolean };
  subscribe(wake: () => void): () => void;
}

export interface RunActivity {
  writing: boolean;
}

export class Runs {
  private readonly delivery: Delivery;

  constructor(delivery: Delivery) {
    this.delivery = delivery;
    delivery.db.exec(`
      CREATE TABLE IF NOT EXISTS campaign_cursors (
        scope TEXT PRIMARY KEY, seq INTEGER, interrupted INTEGER NOT NULL
      ) STRICT;
      CREATE TABLE IF NOT EXISTS campaign_intents (
        scope TEXT NOT NULL, request TEXT NOT NULL, operation TEXT NOT NULL, afterSeq INTEGER NOT NULL,
        binding TEXT, PRIMARY KEY (scope, request)
      ) STRICT;
      CREATE TABLE IF NOT EXISTS campaign_runs (
        scope TEXT NOT NULL, run TEXT NOT NULL, agent TEXT NOT NULL, origin TEXT NOT NULL,
        binding TEXT NOT NULL, terminal INTEGER NOT NULL DEFAULT 0, PRIMARY KEY (scope, run), UNIQUE (scope, origin)
      ) STRICT;
    `);
  }

  call(binding: Binding, event: ToolCallEvent, afterSeq: number) {
    const { db, scope } = this.delivery;
    // A newly announced source can accept a dispatch before the first scheduled refresh.
    db.prepare(`INSERT INTO campaign_cursors VALUES (?, ?, 0)
      ON CONFLICT(scope) DO UPDATE SET seq=excluded.seq WHERE seq IS NULL`).run(scope, afterSeq);
    db.prepare(`INSERT INTO campaign_intents VALUES (?, ?, ?, ?, ?)
      ON CONFLICT(scope, request) DO UPDATE SET binding=NULL
      WHERE binding<>excluded.binding OR operation<>excluded.operation`)
      .run(scope, "tool:" + event.toolCallId, event.toolName, afterSeq, JSON.stringify(binding));
  }

  private binding(run: string, agent: string) {
    const { db, scope } = this.delivery;
    return db.prepare("SELECT binding FROM campaign_runs WHERE scope=? AND run=? AND agent=?")
      .get(scope, run, agent)?.binding;
  }

  private accept(event: Extract<RunEvent, { origin: Origin | null }>) {
    const { db, scope } = this.delivery;
    const { taskRunId, agentId } = event;
    const linked = event.kind === "gate.registered" && event.linkedFrom;
    const operation = event.kind === "agent.spawned" ? "spawn_agent" : "send_message";
    let binding;
    let key;
    if (linked && !event.origin) {
      binding = this.binding(linked, agentId);
      key = JSON.stringify(["retry", linked, taskRunId]);
    } else if (!linked && event.origin) {
      const { from, fromTaskRunId, requestId } = event.origin;
      if (!from || !requestId) return;
      key = JSON.stringify([from, fromTaskRunId, requestId, operation]);
      if (from === "governor" && fromTaskRunId === null) {
        binding = db.prepare(`SELECT binding FROM campaign_intents
          WHERE scope=? AND request=? AND operation=? AND afterSeq<?`)
          .get(scope, requestId, operation, event.seq)?.binding;
      } else if (from !== "governor" && fromTaskRunId) {
        binding = this.binding(fromTaskRunId, from);
      }
    } else if (!linked && event.kind === "gate.registered") {
      return this.binding(taskRunId, agentId);
    }
    if (typeof binding !== "string" || !key) return;
    // Gated follow-ups register before mailbox acceptance, possibly in a different page.
    db.prepare(`INSERT INTO campaign_runs (scope,run,agent,origin,binding) VALUES (?,?,?,?,?)
      ON CONFLICT DO NOTHING`).run(scope, taskRunId, agentId, key, binding);
    return db.prepare("SELECT binding FROM campaign_runs WHERE scope=? AND run=? AND agent=? AND origin=?")
      .get(scope, taskRunId, agentId, key)?.binding;
  }

  page(feed: RunFeed, activity: RunActivity | undefined) {
    const { db, scope, session } = this.delivery;
    const cursor = db.prepare("SELECT seq FROM campaign_cursors WHERE scope=?").get(scope);
    const end = feed.watermark();
    const after = Number(cursor?.seq ?? end);
    const { events, nextSeq, eof } = feed.read(after, PAGE);
    if (!Number.isSafeInteger(nextSeq) || nextSeq < after || nextSeq > after + PAGE || nextSeq > end ||
        eof !== (nextSeq === end) || (!eof && nextSeq === after)) throw new Error("Invalid run cursor");
    if (activity) activity.writing = feed.writing();
    let last = after;
    for (const event of events) {
      const { seq, rootSessionId, taskRunId, agentId } = event;
      if (!Number.isSafeInteger(seq) || seq <= last || seq > nextSeq || rootSessionId !== session || !taskRunId || !agentId) {
        throw new Error("Invalid run identity");
      }
      last = seq;
      if (activity && "origin" in event && event.shared) activity.writing = true;
      const binding = "origin" in event ? this.accept(event) : this.binding(taskRunId, agentId);
      if (typeof binding !== "string") continue;
      if (event.kind === "task.terminal") {
        db.prepare("UPDATE campaign_runs SET terminal=1 WHERE scope=? AND run=?").run(scope, taskRunId);
      }
      this.delivery.enqueue(JSON.parse(binding), { key: "run:" + seq, text: "Pi run " + JSON.stringify(event, fields) });
    }
    db.prepare(`INSERT INTO campaign_cursors VALUES (?, ?, 0)
      ON CONFLICT(scope) DO UPDATE SET seq=excluded.seq`).run(scope, nextSeq);
    return { eof };
  }

  interrupted() {
    const { db, scope } = this.delivery;
    return db.prepare("SELECT interrupted FROM campaign_cursors WHERE scope=?").get(scope)?.interrupted === 1;
  }

  off(caughtUp: boolean) {
    const { db, scope } = this.delivery;
    const active = db.prepare("SELECT 1 FROM campaign_runs WHERE scope=? AND terminal=0 LIMIT 1").get(scope);
    db.prepare("UPDATE campaign_cursors SET seq=NULL, interrupted=max(interrupted,?) WHERE scope=?")
      .run(Number(!caughtUp || !!active), scope);
    db.prepare("DELETE FROM campaign_intents WHERE scope=?").run(scope);
    db.prepare("DELETE FROM campaign_runs WHERE scope=?").run(scope);
  }
}
