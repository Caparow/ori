import assert from "node:assert/strict";
import { EventEmitter } from "node:events";
import { mkdtempSync, rmSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import test from "node:test";
import { setImmediate as tick } from "node:timers/promises";
import { Delivery } from "../dist/delivery.js";
import { GoalConflict, Sources } from "../dist/sources.js";

const A = { project: "/project", task: "P-T-1", association: "first", creation: "a" };
const B = { project: "/project", task: "P-T-2", association: "second", creation: "b" };
const session = "coordinator";
const runs = "ponygirls-subagents:runs-v1";
const goals = "ponygirls-codex-goals:state-v1";

function setup(t) {
  const home = mkdtempSync(join(tmpdir(), "campaign-"));
  const bus = new EventEmitter();
  const pi = { events: {
    emit: (name, data) => bus.emit(name, data),
    on(name, handler) {
      bus.on(name, handler);
      return () => bus.off(name, handler);
    },
  } };
  const journal = [];
  const warnings = [];
  const f = {
    journal, warnings, wakes: 0, writers: 0, writing: false, limit: 64,
    goal: { kind: "cleared", sessionId: session, revision: 0 },
    append(kind, taskRunId, fields) {
      journal.push({ seq: journal.length + 1, at: "time", rootSessionId: session, agentId: "worker", taskRunId, kind, ...fields });
    },
    call(binding, toolCallId, toolName, mode) {
      f.source.call(binding, { type: "tool_call", toolCallId, toolName, input: { mode } });
    },
    restart(id) {
      f.current = undefined;
      f.source?.close();
      f.delivery?.close();
      f.delivery = new Delivery(home, id, "4567", { client() { throw new Error("Unexpected daemon access"); } });
      f.source = new Sources(pi, f.delivery, () => f.wakes++, m => warnings.push(m), () => {
        assert.equal(f.delivery.db.isTransaction, false);
        f.writers++;
      }, () => f.current);
    },
    select(binding) { f.delivery.transaction(() => f.source.select(binding)); f.current = binding; },
    restore(binding) { f.delivery.transaction(() => f.source.restore(binding)); f.current = binding; },
    off() { f.delivery.transaction(() => f.source.off()); f.current = undefined; },
    rows() {
      return f.delivery.db.prepare("SELECT association, event FROM deliveries WHERE scope=? ORDER BY id")
        .all(f.delivery.scope).map(({ association, event }) => ({ association, ...JSON.parse(event) }));
    },
    ready(channel) { bus.emit(channel + ":ready", { rootSessionId: session }); },
    notify(channel) { bus.emit(channel + ":commit"); },
    count(channel) { return bus.listenerCount(channel + ":commit"); },
    available: true,
  };
  for (const name of [runs, goals]) {
    const feed = {
      subscribe: wake => pi.events.on(name + ":commit", wake),
      watermark: () => journal.length,
      writing: () => f.writing,
      read(after, limit) {
        if (name === goals) return f.goal;
        const nextSeq = Math.min(after + Math.min(limit, f.limit), journal.length);
        return { events: journal.slice(after, nextSeq).filter(Boolean), nextSeq, eof: nextSeq === journal.length };
      },
    };
    bus.on(name, request => {
      if (f.available && request.rootSessionId === session) request.respond(feed);
    });
  }
  f.restart(session);
  t.after(() => {
    f.source.close();
    f.delivery.close();
    rmSync(home, { recursive: true });
  });
  return f;
}

function origin(id) {
  return { requestId: "tool:" + id, from: "governor", fromTaskRunId: null };
}

test("gate registration binds once before a follow-up acceptance across filtered pages, restart and reselection", t => {
  const f = setup(t);
  f.limit = 1;
  f.append("agent.spawned", "old", { origin: origin("old") });
  f.select(A);
  f.call(A, "edit", "send_message", "task");
  f.journal.push(null);
  f.append("gate.registered", "one", { origin: origin("edit"), linkedFrom: null, mode: "gate", reviewerIds: ["panel"] });
  f.source.refresh(A);
  assert.equal(f.wakes, 1);
  f.select(B);
  assert.deepEqual(f.rows().map(r => r.association), ["first"]);
  f.restart(session);
  f.append("mailbox.accepted", "one", { origin: origin("edit") });
  f.restore(B);
  f.limit = 64;
  f.append("gate.candidate", "one", { candidateId: "candidate", generation: 1, baseCommit: "base", fingerprint: "digest" });
  f.append("gate.evidence", "one", { round: 1, checks: [{ id: "test", exitCode: 0, output: "secret" }], omitted: 2 });
  f.append("gate.decision", "one", { decision: "approve", reviewerId: "panel", raw: "secret" });
  f.append("task.terminal", "one", { outcome: "failed" });
  f.append("task.facts", "one", { dirty: 1, changed: 2 });
  f.append("gate.registered", "retry", { linkedFrom: "one", origin: null });
  f.append("task.terminal", "retry", { outcome: "done" });
  f.source.refresh(B);
  const records = f.rows();
  assert.equal(records.length, 9);
  assert.ok(records.every(row => row.association === "first" && !row.verdict));
  assert.match(records[3].text, /"exitCode":0.*"omitted":2|"omitted":2.*"exitCode":0/);
  assert.doesNotMatch(JSON.stringify(records), /secret/);
  assert.match(records[5].text, /"outcome":"failed"/);
  assert.match(records[6].text, /"dirty":1/);
  assert.match(records[7].text, /"linkedFrom":"one"/);
});

test("only proven parent runs and task calls bind, even with reused agents", t => {
  const f = setup(t);
  f.select(A);
  f.call(A, "spawn", "spawn_agent", undefined);
  f.call(A, "note", "send_message", "note");
  f.append("agent.spawned", "parent", { origin: origin("spawn") });
  f.append("mailbox.accepted", "note", { origin: origin("note") });
  f.append("agent.spawned", "wrong", { origin: origin("spawn") });
  f.append("task.terminal", "wrong", { outcome: "unknown" });
  f.select(B);
  f.call(B, "next", "send_message", "task");
  f.append("mailbox.accepted", "next", { origin: origin("next") });
  const nested = { from: "worker", fromTaskRunId: "parent", requestId: "nested" };
  f.append("agent.spawned", "child", { agentId: "child", origin: nested });
  f.append("agent.spawned", "missing", { origin: { ...nested, fromTaskRunId: null } });
  f.append("agent.spawned", "conflict", { origin: { ...nested, from: "other" } });
  f.append("task.terminal", "parent", { agentId: "other" });
  f.append("task.terminal", "parent", { outcome: "failed" });
  f.source.refresh(B);
  assert.deepEqual(f.rows().map(r => r.association), ["first", "second", "first", "first"]);
});

test("failed page and invalid cursor keep prior position for replay", t => {
  const f = setup(t);
  f.select(A);
  f.call(A, "work", "spawn_agent", undefined);
  f.append("agent.spawned", "one", { origin: origin("work") });
  f.append("task.terminal", "one", { outcome: "failed" });
  const enqueue = f.delivery.enqueue.bind(f.delivery);
  f.delivery.enqueue = (binding, event) => {
    if (event.key === "run:2") throw new Error("out of space");
    enqueue(binding, event);
  };
  f.source.refresh(A);
  f.source.refresh(A);
  assert.equal(f.rows().length, 0);
  assert.equal(f.warnings.length, 1);
  assert.equal(f.writers, 0);
  f.notify(runs);
  assert.equal(f.wakes, 1);
  f.restart(session);
  f.restore(A);
  assert.equal(f.rows().length, 2);
  const removed = f.journal.pop();
  f.source.refresh(A);
  assert.match(f.source.status(true), /interrupted/);
  f.journal.push(removed);
  f.append("task.facts", "one", { changed: 3 });
  f.source.refresh(A);
  assert.deepEqual(f.rows().map(row => row.key), ["run:1", "run:2", "run:3"]);
});

test("off captures a final bounded page, retires live assignments and skips disabled history", t => {
  const f = setup(t);
  f.select(A);
  f.call(A, "work", "spawn_agent", undefined);
  f.append("agent.spawned", "one", { origin: origin("work") });
  f.off();
  assert.equal(f.count(runs), 0);
  assert.match(f.source.status(false), /interrupted/);
  assert.equal(f.source.status(false), "Run coverage interrupted");
  f.append("task.terminal", "one", { outcome: "interrupted" });
  f.restart(session);
  f.select(B);
  f.append("task.facts", "one", { dirty: 3 });
  f.append("gate.registered", "retry", { linkedFrom: "one", origin: null });
  f.source.refresh(B);
  assert.deepEqual(f.rows().map(r => r.key), ["run:1"]);
});

test("a shared writer invalidates after failed page rollback and the page remains replayable", t => {
  const f = setup(t);
  f.select(A);
  f.call(A, "work", "spawn_agent", undefined);
  f.append("agent.spawned", "one", { origin: origin("work"), shared: true });
  f.writing = true;
  const { db } = f.delivery;
  db.exec(`CREATE TEMP TRIGGER fail_page BEFORE INSERT ON deliveries
    BEGIN SELECT RAISE(ABORT, 'page unavailable'); END`);
  f.source.refresh(A);
  assert.equal(f.writers, 1);
  assert.match(f.source.status(true), /Runs interrupted/);
  assert.deepEqual(f.rows(), []);
  db.exec("DROP TRIGGER fail_page");
  f.writing = false;
  f.source.refresh(A);
  assert.deepEqual(f.rows().map(r => r.key), ["run:1"]);
});

const goal = { kind: "committed", goalId: "g1", sessionId: session, revision: 1, objective: "private text", status: "active" };

test("committed goal changes survive reload without counting accounting revisions or transferring ownership", t => {
  const f = setup(t);
  f.goal = goal;
  f.select(A);
  f.goal = { ...goal, revision: 2 };
  f.source.refresh(A);
  assert.doesNotMatch(f.source.status(true), /private/);
  f.restart(session);
  f.restore(A);
  assert.throws(() => f.select(B), GoalConflict);
  assert.equal(f.rows().length, 1);
  f.goal = { ...goal, revision: 3, objective: "revised" };
  f.source.refresh(A);
  f.goal = { ...f.goal, revision: 4, status: "paused" };
  f.source.refresh(A);
  f.goal = { kind: "unavailable", sessionId: session };
  f.source.refresh(A);
  assert.throws(() => f.select(B), GoalConflict);
  f.goal = { ...goal, revision: 5, goalId: "g2" };
  f.source.refresh(A);
  f.goal = { kind: "cleared", sessionId: session, revision: 6 };
  f.source.refresh(A);
  f.select(B);
  const rows = f.rows();
  assert.ok(rows.every(r => r.goal && r.association === "first"));
  assert.deepEqual(rows.map(r => r.key), ["goal:1", "goal:3", "goal:4", "goal:end:5", "goal:5", "goal:end:6"]);
  assert.match(rows[1].text, /revised/);
  assert.equal(rows[1].evidence, "Pi goal g1 active r3");
  assert.match(rows[3].text, /g1 replaced/);
  assert.match(rows[5].text, /g2 cleared/);
});

test("adapter-first availability, revocation, writer activity and explicit goal reassociation", t => {
  const f = setup(t);
  f.available = false;
  f.select(A);
  assert.match(f.source.status(true), /Runs unavailable.*Goal unavailable/);
  f.append("agent.spawned", "old", { origin: origin("old") });
  f.available = true;
  f.goal = goal;
  f.writing = true;
  f.ready(runs);
  f.ready(goals);
  assert.equal(f.wakes, 2);
  f.source.refresh(A);
  f.writing = false;
  f.append("agent.spawned", "unbound", { shared: true, origin: origin("unbound") });
  f.source.refresh(A);
  assert.equal(f.writers, 2);
  assert.equal(f.count(goals), 1);
  f.notify(goals);
  assert.equal(f.wakes, 3);
  f.off();
  f.select(B);
  assert.deepEqual(f.rows().map(r => r.association), ["first", "second"]);
  f.restart("fork");
  f.restore(B);
  assert.equal(f.rows().length, 0);
  f.source.close();
  assert.equal(f.count(goals), 0);
  assert.equal(f.count(runs), 0);
});

test("indeterminate goal state retains commit notifications and same-task ownership", t => {
  const f = setup(t);
  f.goal = goal;
  f.select(A);
  f.goal = { kind: "unavailable", sessionId: session };
  f.source.refresh(A);
  f.notify(goals);
  assert.equal(f.wakes, 1);
});

test("explicit same-task reselection while unavailable can observe the next committed edit", t => {
  const f = setup(t);
  const next = { ...A, association: "again" };
  f.goal = goal;
  f.select(A);
  f.goal = { kind: "unavailable", sessionId: session };
  f.select(next);
  f.goal = { ...goal, revision: 2, status: "paused" };
  f.source.refresh(next);
  assert.deepEqual(f.rows().map(r => r.association), ["first", "again"]);
});

test("a retry cannot be attributed to conflicting predecessors on the same agent", t => {
  const f = setup(t);
  f.select(A);
  f.call(A, "spawn", "spawn_agent", undefined);
  f.append("agent.spawned", "parent", { origin: origin("spawn") });
  f.select(B);
  f.call(B, "follow", "send_message", "task");
  f.append("mailbox.accepted", "other", { origin: origin("follow") });
  f.append("gate.registered", "retry", { origin: null, linkedFrom: "parent" });
  f.append("gate.registered", "retry", { origin: null, linkedFrom: "other" });
  f.source.refresh(B);
  assert.deepEqual(f.rows().map(r => r.key), ["run:1", "run:2", "run:3"]);
});

test("the first dispatch after late feed discovery captures its watermark before acceptance", t => {
  const f = setup(t);
  f.available = false;
  f.select(A);
  f.append("agent.spawned", "before", { origin: origin("spawn") });
  f.available = true;
  f.ready(runs);
  f.call(A, "spawn", "spawn_agent", undefined);
  f.append("agent.spawned", "after", { origin: origin("spawn") });
  f.source.refresh(A);
  assert.deepEqual(f.rows().map(r => r.key), ["run:2"]);
});

test("a goal created during a pending switch stays on the original association", t => {
  const f = setup(t);
  f.select(A);
  f.goal = goal;
  f.notify(goals);
  assert.throws(() => f.select(B), GoalConflict);
  assert.deepEqual(f.rows().map(r => r.association), ["first"]);
});

test("goal notifications persist pause and resume before the next network refresh", async t => {
  const f = setup(t);
  f.goal = goal;
  f.select(A);
  f.goal = { ...goal, revision: 2, status: "paused" };
  f.notify(goals);
  await tick();
  f.goal = { ...goal, revision: 3 };
  f.notify(goals);
  await tick();
  f.source.refresh(A);
  assert.deepEqual(f.rows().map(r => r.key), ["goal:1", "goal:2", "goal:3"]);
  f.current = undefined;
  f.goal = { ...goal, revision: 4, status: "paused" };
  f.notify(goals);
  await tick();
  assert.equal(f.rows().length, 3);
});

test("an unseen goal from an unlinked branch requires explicit association after restoration", t => {
  const f = setup(t);
  f.select(A);
  f.restart(session);
  f.source.unbound();
  f.goal = goal;
  f.restart(session);
  f.restore(A);
  f.source.refresh(A);
  assert.match(f.source.status(true), /Goal unlinked/);
  assert.deepEqual(f.rows(), []);
  f.restart(session);
  f.restore(A);
  assert.deepEqual(f.rows(), []);
  f.select({ ...A, association: "explicit" });
  assert.deepEqual(f.rows().map(r => r.association), ["explicit"]);
});

test("an ordinary restart can recover committed goals created between observations", t => {
  const f = setup(t);
  f.select(A);
  f.restart(session);
  f.goal = goal;
  f.restore(A);
  assert.deepEqual(f.rows().map(r => r.association), ["first"]);
});

test("verification can observe a shared writer that finishes before the next refresh", t => {
  const f = setup(t);
  f.select(A);
  f.source.refresh(A);
  f.writing = true;
  assert.equal(f.source.writing(), true);
  f.writing = false;
  assert.equal(f.source.writing(), false);
  assert.equal(f.rows().length, 0);
  assert.equal(f.writers, 0);
  f.source.pause();
  assert.equal(f.count(runs), 0);
  f.available = false;
  assert.equal(f.source.writing(), false);
  f.available = true;
  Object.defineProperty(f, "writing", { get() { throw new Error("Feed revoked"); } });
  assert.equal(f.source.writing(), true);
  assert.match(f.warnings.at(-1), /Writer activity unknown/);
});

test("unlinked status leaves native run and goal state unspecified", t => {
  const f = setup(t);
  f.goal = { ...goal, status: "paused" };
  assert.equal(f.source.status(false), "");
  f.select(A);
  assert.match(f.source.status(true), /Runs available.*Goal paused g1/);
  f.off();
  assert.equal(f.source.status(false), "");
});

test("relinking a pending goal preserves its original delivery across other destinations and restart", t => {
  const f = setup(t);
  f.goal = goal;
  f.select(A);
  f.goal = { ...goal, revision: 2, objective: "edited" };
  f.notify(goals);
  f.off();
  f.select(B);
  f.off();
  f.select({ ...A, creation: "recreated", association: "third" });
  f.off();
  f.restart(session);
  f.select({ ...A, association: "return" });
  assert.deepEqual(f.rows().map(r => [r.association, r.key]), [
    ["first", "goal:1"], ["first", "goal:2"], ["second", "goal:2"], ["third", "goal:2"],
  ]);
});

test("relinking ignores accounting changes but records status cycles and replacement goals", t => {
  const f = setup(t);
  f.goal = goal;
  f.select(A);
  f.off();
  f.goal = { ...goal, revision: 2 };
  f.select({ ...A, association: "again" });
  f.goal = { ...goal, revision: 3, status: "paused" };
  f.notify(goals);
  f.goal = { ...goal, revision: 4 };
  f.notify(goals);
  f.off();
  f.goal = { ...goal, revision: 5, goalId: "g2" };
  f.select({ ...A, association: "new-goal" });
  assert.deepEqual(f.rows().map(r => r.key), ["goal:1", "goal:3", "goal:4", "goal:5"]);
});
