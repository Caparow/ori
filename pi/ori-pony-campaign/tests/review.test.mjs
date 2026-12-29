import assert from "node:assert/strict";
import { mkdtempSync, realpathSync, rmSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { DatabaseSync } from "node:sqlite";
import test from "node:test";
import { Delivery, readTask } from "../dist/delivery.js";
import { Review } from "../dist/review.js";

const project = realpathSync(".");
const binding = { project, task: "TEST-T-1", creation: "one", association: "first" };
const other = { project, task: "TEST-T-2", creation: "two", association: "second" };
const plan = {
  files: ["example.ts"], requirements: "REDACT_ME requirements", suite: "REDACT_ME command", second: true,
  cases: [{ id: "ordinary", command: "REDACT_ME case" }, { id: "edge", command: "REDACT_ME case" }],
};

function call(id) {
  return { type: "tool_call", toolName: "verify_review", toolCallId: id, input: { plan: structuredClone(plan), risk: "risk" } };
}

function follow(id) {
  return { ...call(id), input: { followUp: "1", risk: "risk" } };
}

function approved() {
  return {
    outcome: "passed", revision: "a".repeat(64), contract: "c".repeat(64), followUp: "1",
    checks: [{ id: "suite", passed: true, covers: ["ordinary"] }, { id: "edge", passed: true, covers: ["edge"] }],
    reviews: [{ role: "initial", verdict: "approve", note: "primary" }, { role: "second", verdict: "approve", note: "independent" }],
    reviewerUsage: { tokens: 8, cost: 0 },
  };
}

function end(id, details) {
  const isError = details.outcome !== "passed";
  const result = { content: [{ type: "text", text: JSON.stringify(details) }], details, isError };
  return { type: "tool_execution_end", toolName: "verify_review", toolCallId: id, durationMs: 42, result, isError };
}

function finish(review, target, request, event) {
  review.result(target, { ...request, ...event.result, type: "tool_result", isError: event.isError });
  review.end(target, event);
}

function fixture(t) {
  const events = [], warnings = [];
  const db = new DatabaseSync(":memory:");
  t.after(() => db.close());
  const delivery = {
    scope: "session", db, enqueue: (destination, evidence) => events.push({ destination, ...evidence }),
    transaction: action => action(),
  };
  const create = writing => new Review(delivery, project, warning => warnings.push(warning), writing);
  return { events, warnings, create, review: create() };
}

test("only the top-level receipt is recorded, scoped to the reviewed project and call", t => {
  const { review, events } = fixture(t);
  const done = end("A", approved());
  review.end(binding, done);
  review.call(binding, { ...call("A"), parentToolCallId: "other" });
  review.end(binding, done);
  const outside = call("elsewhere");
  outside.input.plan.worktree = "..";
  review.call(binding, outside);
  finish(review, binding, outside, end("elsewhere", approved()));
  review.call(binding, call("switched"));
  finish(review, other, call("switched"), end("switched", approved()));
  assert.deepEqual(events, []);
  const request = call("A");
  request.input.plan.worktree = ".";
  const executed = structuredClone(request);
  review.call(binding, request);
  request.input.plan.cases.length = 0;
  review.end(binding, { ...done, parentToolCallId: "other" });
  review.end(binding, end("B", approved()));
  finish(review, binding, executed, done);
  review.end(binding, done);
  assert.equal(events.length, 1);
  const [record] = events;
  assert.equal(record.destination, binding);
  assert.equal(record.revisionReviewed, done.result.details.revision);
  assert.equal(record.workingRevision, undefined);
  assert.equal(record.verdict, "pass");
  const details = JSON.parse(record.evidence);
  assert.equal(details.contract, done.result.details.contract);
  assert.deepEqual(details.checks, done.result.details.checks);
  assert.deepEqual(details.reviews, done.result.details.reviews);
  assert.doesNotMatch(JSON.stringify(events), /REDACT_ME/);
});

test("follow-up after corrections retains the contract, marks a different revision stale and stops at reset", t => {
  const { review, events } = fixture(t);
  const before = approved();
  before.outcome = "revise";
  before.reason = "primary did not approve";
  before.reviews = [{ role: "initial", verdict: "revise", note: "fix\u202e" + "x".repeat(5000) }];
  review.call(binding, call("A"));
  finish(review, binding, call("A"), end("A", before));
  assert.equal(events[0].verdict, "changes_requested");
  const [finding] = JSON.parse(events[0].evidence).reviews;
  assert.match(finding.note, /^fix/);
  assert.doesNotMatch(finding.note, /\u202e/);
  assert.ok(finding.note.length < before.reviews[0].note.length);
  const after = approved();
  after.revision = "b".repeat(64);
  after.reviews[0].role = "return";
  review.call(binding, follow("B"));
  finish(review, binding, follow("B"), end("B", after));
  assert.equal(events[1].revisionReviewed, before.revision);
  assert.equal(events[1].verdict, undefined);
  assert.equal(events[2].revisionReviewed, after.revision);
  assert.equal(events[2].verdict, "pass");
  review.reset();
  review.call(binding, follow("C"));
  finish(review, binding, follow("C"), end("C", after));
  assert.equal(events.length, 3);
});

test("a blocked check, missing proof and two approvals followed by drift never produce a pass", t => {
  const { review, events } = fixture(t);
  const first = approved();
  first.outcome = "blocked";
  first.reason = "REDACT_ME reason";
  first.checks = [{ id: "suite", passed: false, covers: [], failure: "REDACT_ME tail" }];
  first.reviews = [];
  const missing = { ...first, checks: [] };
  const drift = { ...approved(), outcome: "blocked", reason: "candidate changed" };
  review.call(binding, call("A"));
  finish(review, binding, call("A"), end("A", first));
  review.call(binding, follow("B"));
  finish(review, binding, follow("B"), end("B", missing));
  review.call(binding, follow("C"));
  finish(review, binding, follow("C"), end("C", drift));
  assert.deepEqual(events.map(e => e.verdict), ["blocked", "blocked", "blocked"]);
  assert.equal(JSON.parse(events[2].evidence).reviews.length, 2);
  assert.doesNotMatch(JSON.stringify(events), /REDACT_ME/);
});

test("reject text alone, disputed results and receipts inconsistent with the captured plan", t => {
  const { review, events } = fixture(t);
  let i = 0;
  for (const mutate of [
    e => { delete e.result.details; },
    e => { e.result.content[0].text = "{}"; },
    e => { e.result.content[0].text = "not JSON"; },
    e => { e.isError = true; },
    e => { e.result.isError = true; },
  ]) {
    const id = "bad" + i++;
    const event = end(id, approved());
    mutate(event);
    review.call(binding, call(id));
    finish(review, binding, call(id), event);
  }
  for (const mutate of [
    d => { d.revision = "HEAD"; },
    d => { d.contract = ""; },
    d => { d.checks.pop(); },
    d => { d.checks[0].passed = false; },
    d => { d.checks[0].covers.push("unknown"); },
    d => { d.checks[0].covers.push("edge"); },
    d => { d.checks[1].covers = ["ordinary"]; },
    d => { d.reviews.pop(); },
    d => { d.reviews.reverse(); },
    d => { d.reviews[0].role = "return"; },
    d => { d.reviews[0].verdict = "revise"; },
    d => { d.reviews[1].verdict = "blocked"; },
    d => { d.outcome = "revise"; d.reason = "rejected"; },
    d => { d.outcome = "blocked"; d.reason = "failed"; d.checks = []; },
    d => { d.outcome = "blocked"; d.reason = "failed"; d.reviews[0].verdict = "blocked"; },
  ]) {
    const id = "bad" + i++;
    const details = approved();
    mutate(details);
    review.call(binding, call(id));
    finish(review, binding, call(id), end(id, details));
  }
  assert.deepEqual(events, []);
});

test("an unavailable worktree gives a scoped warning without interrupting native calls", t => {
  const { review, warnings, events } = fixture(t);
  const missing = call("A");
  missing.input.plan.worktree = "REDACT_ME-missing";
  review.call(binding, missing);
  finish(review, binding, missing, end("A", approved()));
  assert.equal(warnings.length, 1);
  assert.deepEqual(events, []);
  assert.doesNotMatch(JSON.stringify(warnings), /REDACT_ME/);
});

test("a later tool hook cannot redirect verification to a different checkout", t => {
  const { review, events } = fixture(t);
  const request = call("changed");
  review.call(binding, request);
  request.input.plan.worktree = "..";
  finish(review, binding, request, end("changed", approved()));
  assert.deepEqual(events, []);
});

test("an absent, nested, duplicated or unrelated result cannot authenticate a receipt", t => {
  for (const variant of ["absent", "nested", "duplicate", "other call", "other task", "changed suite"]) {
    const { review, events } = fixture(t);
    const request = call("A");
    review.call(binding, request);
    const done = end("A", approved());
    const result = { ...request, ...done.result, type: "tool_result" };
    if (variant === "nested") result.parentToolCallId = "parent";
    if (variant === "other call") result.toolCallId = "B";
    if (variant === "changed suite") result.input.plan.suite = "different";
    if (variant === "duplicate") review.result(binding, result);
    if (variant !== "absent") review.result(variant === "other task" ? other : binding, result);
    review.end(binding, done);
    assert.deepEqual(events, [], variant);
  }
});

test("a rejected follow-up ID leaves the native plan available for a correction in the same run", t => {
  const { review, events } = fixture(t);
  const initial = approved();
  initial.reviews[1].verdict = "revise";
  initial.outcome = "revise";
  initial.reason = "second reviewer did not approve";
  review.call(binding, call("first"));
  finish(review, binding, call("first"), end("first", initial));
  const rejected = follow("rejected");
  rejected.input.followUp = "98001";
  review.call(binding, rejected);
  finish(review, binding, rejected, { ...end("rejected", approved()), isError: true, result: { content: [], details: {} } });
  const corrected = approved();
  corrected.reviews[0].role = "return";
  review.call(binding, follow("correct"));
  finish(review, binding, follow("correct"), end("correct", corrected));
  assert.deepEqual(events.map(e => e.verdict), ["changes_requested", "pass"]);
});

function interrupt(review, pendingInput, mutate) {
  const request = follow("interrupted");
  review.call(binding, request);
  const result = { content: [{ type: "text", text: "interrupted" }], details: {} };
  const event = { ...request, ...result, type: "tool_result", isError: true };
  mutate(event, result);
  review.result(binding, event, pendingInput);
  review.end(binding, { ...request, type: "tool_execution_end", result, isError: true });
}

for (const phase of ["at entry", "after primary", "on return"]) {
  test("steering " + phase + " retains only the validated follow-up for a fresh receipt", t => {
    const { review, events, warnings } = fixture(t);
    const first = phase === "on return" ?
      { ...approved(), outcome: "revise", reason: "fix", reviews: [{ role: "initial", verdict: "revise", note: "fix" }] } :
      { ...approved(), outcome: "blocked", reason: "suite", checks: [{ id: "suite", passed: false, covers: [] }], reviews: [] };
    review.call(binding, call("start"));
    finish(review, binding, call("start"), end("start", first));
    interrupt(review, true, () => {});
    const next = approved();
    if (phase !== "at entry") next.reviews[0].role = "return";
    review.call(binding, follow("retry"));
    finish(review, binding, follow("retry"), end("retry", next));
    assert.deepEqual(events.map(e => e.key), ["verify_review:receipt:start", "verify_review:receipt:retry"]);
    assert.equal(events[1].verdict, "pass");
    assert.equal(review.stale(binding, next.revision), false);
    assert.deepEqual(warnings, []);
  });
}

test("steering cannot bypass result, input, identity, contract, role or lifetime checks", t => {
  for (const change of ["no pending input", "details", "end", "input", "reset", "selection", "new plan", "role", "contract", "exhausted"]) {
    const { review, events } = fixture(t);
    const first = approved();
    if (change === "exhausted") delete first.followUp;
    review.call(binding, call("start"));
    finish(review, binding, call("start"), end("start", first));
    interrupt(review, change !== "no pending input", (event, result) => {
      if (change === "input") event.input.followUp = "2";
      if (change === "details") event.details = { contract: "d".repeat(64) };
      if (change === "end") result.details = { contract: "d".repeat(64) };
    });
    if (change === "reset") review.reset();
    if (change === "new plan") review.call(binding, call("new"));
    const target = change === "selection" ? other : binding;
    const next = approved();
    if (change !== "role") next.reviews[0].role = "return";
    if (change === "contract") next.contract = "d".repeat(64);
    review.call(target, follow("retry"));
    finish(review, target, follow("retry"), end("retry", next));
    assert.deepEqual(events.filter(e => e.verdict).map(e => e.key), ["verify_review:receipt:start"], change);
  }
});

test("a new selection or a mismatched follow-up cannot inherit the original review", t => {
  for (const variant of ["selection", "contract", "id", "role"]) {
    const { review, events } = fixture(t);
    review.call(binding, call("A"));
    finish(review, binding, call("A"), end("A", approved()));
    const next = variant === "selection" ? other : binding;
    const details = approved();
    if (variant !== "role") details.reviews[0].role = "return";
    if (variant === "contract") details.contract = "d".repeat(64);
    const request = follow("B");
    if (variant === "id") request.input.followUp = "2";
    review.call(next, request);
    finish(review, next, request, end("B", details));
    assert.equal(events.filter(e => e.verdict).length, 1, variant);
    assert.ok(events.every(e => e.destination === binding));
  }
});

test("independent edits and shell activity invalidate once, authorized nested Bash leaves receipts unchanged", t => {
  for (const toolName of ["edit", "write", "bash", "powershell"]) {
    const { review, events, warnings } = fixture(t);
    review.call(binding, call("A"));
    finish(review, binding, call("A"), end("A", approved()));
    review.call(binding, call("B"));
    review.call(binding, { ...call("B/1"), toolName: "bash", parentToolCallId: "B" });
    finish(review, binding, call("B"), end("B", approved()));
    assert.deepEqual(events.map(e => e.verdict), ["pass", "pass"]);
    review.call(binding, { ...call("external"), toolName, parentToolCallId: "other" });
    review.invalidate("user shell");
    assert.equal(events.length, 3);
    assert.equal(events[2].verdict, undefined);
    assert.equal(events[2].revisionReviewed, approved().revision);
    assert.equal(warnings.length, 1);
    assert.match(review.status(), /stale/);
  }
});

test("writer overlap, interactive shell, loss of observation and restart cannot imply current approval", t => {
  for (const mode of ["concurrent", "user shell", "writer activity", "session navigation", "restart"]) {
    const { review, events, create } = fixture(t);
    if (mode === "concurrent") review.call(binding, { ...call("writer"), toolName: "write" });
    review.call(binding, call("A"));
    if (mode === "user shell") review.invalidate(mode);
    finish(review, binding, call("A"), end("A", approved()));
    if (mode === "writer activity" || mode === "session navigation") review.invalidate(mode);
    const restored = create();
    restored.restore(binding);
    restored.restore(binding);
    assert.match(restored.status(), /stale/);
    assert.equal(restored.stale(binding, approved().revision), true);
    assert.equal(restored.stale(other, approved().revision), false);
    assert.equal(restored.stale(binding, "b".repeat(64)), false);
    assert.deepEqual(events.map(e => e.verdict), ["pass", undefined], mode);
    restored.call(binding, follow("B"));
    finish(restored, binding, follow("B"), end("B", approved()));
    assert.equal(events.length, 2);
    restored.restore(other);
    assert.doesNotMatch(restored.status(), /stale/);
    assert.equal(restored.status(), "");
  }
});

test("new evidence for the same revision replaces the stale marker in this association only", t => {
  const { review } = fixture(t);
  review.call(binding, call("A"));
  finish(review, binding, call("A"), end("A", approved()));
  review.invalidate("user shell");
  assert.equal(review.stale(binding, approved().revision), true);
  review.call(binding, call("B"));
  finish(review, binding, call("B"), end("B", approved()));
  assert.equal(review.stale(binding, approved().revision), false);
  review.invalidate("edit");
  review.restore(other);
  assert.equal(review.stale(other, approved().revision), false);
  assert.equal(review.stale(binding, approved().revision), true);
});

function peers(t) {
  const dir = mkdtempSync(join(tmpdir(), "ori-peer-reviews-"));
  t.after(() => rmSync(dir, { force: true, recursive: true }));
  const warnings = [];
  function open(session) {
    const delivery = new Delivery(dir, session, "7319", {});
    t.after(() => delivery.close());
    const review = new Review(delivery, project, message => warnings.push(message));
    return { review, delivery };
  }
  const { review, delivery } = open("session");
  const peer = open("session").review;
  review.restore(binding);
  peer.restore(binding);
  review.call(binding, call("A"));
  finish(review, binding, call("A"), end("A", approved()));
  return { review, delivery, peer, open, warnings };
}

test("live peers invalidate once and report the same durable stale state", t => {
  const { review, delivery, peer, open, warnings } = peers(t);
  open("another session").review.restore(binding);
  open("session").review.restore(other);
  assert.equal(review.stale(binding, approved().revision), false);
  peer.call(binding, { ...call("writer"), toolName: "edit" });
  assert.equal(review.stale(binding, approved().revision), true);
  assert.match(review.status(), /passed · historical · stale/);
  assert.equal(peer.status(), review.status());
  review.invalidate("user shell");
  peer.invalidate("writer activity");
  assert.equal(warnings.length, 1);
  assert.deepEqual(delivery.pending(), [{ project, task: binding.task, creation: binding.creation, count: 2 }]);
  const marker = delivery.db.prepare("SELECT association, event FROM deliveries ORDER BY id DESC LIMIT 1").get();
  assert.equal(marker.association, binding.association);
  assert.equal(JSON.parse(marker.event).key, "verify_review:stale:A");
});

test("a peer shell during verification interrupts the receipt before its first delivery", t => {
  const { review, create, events, warnings } = fixture(t);
  const peer = create();
  peer.restore(binding);
  review.call(binding, call("A"));
  peer.invalidate("user shell");
  assert.deepEqual(events, []);
  finish(review, binding, call("A"), end("A", approved()));
  assert.equal(events[0].verdict, "pass");
  assert.equal(JSON.parse(events[0].evidence).stale, true);
  assert.equal(peer.stale(binding, approved().revision), true);
  peer.invalidate("selection off");
  assert.deepEqual(events.map(event => event.key), ["verify_review:receipt:A", "verify_review:stale:A"]);
  assert.equal(warnings.length, 1);
});

test("a peer replacing a revision updates both managers of the same association", t => {
  const { review, peer, warnings } = peers(t);
  const next = { ...approved(), revision: "b".repeat(64) };
  peer.call(binding, call("B"));
  finish(peer, binding, call("B"), end("B", next));
  assert.equal(review.stale(binding, approved().revision), true);
  assert.equal(review.stale(binding, next.revision), false);
  review.invalidate("selection changed");
  assert.equal(peer.stale(binding, next.revision), true);
  assert.equal(warnings.length, 2);
});

test("off with a confirmed binding invalidates the receipt before local restore completes", t => {
  const { review, open, warnings } = peers(t);
  open("session").review.invalidate("selection off", binding);
  assert.match(review.status(), /stale/);
  assert.equal(warnings.length, 1);
});

for (const failure of ["storage", "transport"]) {
  test("interrupted verification cannot expose a pass without its stale state after " + failure + " failure", async t => {
    const dir = mkdtempSync(join(tmpdir(), "ori-review-"));
    t.after(() => rmSync(dir, { force: true, recursive: true }));
    const sent = [];
    const client = {
      projects: { projectResolveJson: async () => ({ root: project, registered: true }) },
      tasks: {
        taskShowJson: async () => ({ task: {
          project, id: binding.task, root: { id: binding.task }, type_: "task", createdAt: "initial",
          ancestors: [], ancestorsOmitted: 0n, historical: false, archived: false, status: "in-progress", revision: 1n,
        } }),
        taskLogJson: async request => {
          if (sent.length) throw new Error("interrupted delivery");
          sent.push(request);
          return { project, taskId: binding.task, eventId: "first" };
        },
      },
    };
    const target = { ...await readTask(client, project, binding.task), association: binding.association };
    const queue = new Delivery(dir, "session", "7319", { client: () => client });
    t.after(() => queue.close());
    const review = new Review(queue, project, () => {});
    review.call(target, call("A"));
    review.invalidate("writer activity");
    const complete = () => finish(review, target, call("A"), end("A", approved()));
    if (failure === "storage") {
      queue.db.exec("CREATE TEMP TRIGGER fail_marker BEFORE INSERT ON deliveries " +
        "WHEN json_extract(NEW.event, '$.verdict') IS NULL BEGIN SELECT RAISE(ABORT, 'marker insert failed'); END");
      assert.throws(complete, /marker insert failed/);
      assert.deepEqual(queue.pending(), []);
      assert.equal(review.status(), "");
      const restored = new Review(queue, project, () => {});
      restored.restore(target);
      assert.equal(restored.status(), "");
      return;
    }
    complete();
    await assert.rejects(queue.drain(target, false, new AbortController().signal, () => true), /interrupted delivery/);
    assert.equal(queue.pending()[0].count, 1);
    assert.equal(sent[0].verdict, "pass");
    assert.equal(JSON.parse(sent[0].evidence).stale, true);
    assert.equal(review.stale(target, sent[0].revisionReviewed), true);
  });
}

test("a shared writer active at either boundary interrupts an otherwise successful review", t => {
  for (const activeAtStart of [false, true]) {
    const { events, create } = fixture(t);
    let writing = activeAtStart;
    const review = create(() => writing);
    review.call(binding, call("A"));
    writing = !writing;
    finish(review, binding, call("A"), end("A", approved()));
    assert.deepEqual(events.map(e => e.verdict), ["pass", undefined]);
    assert.equal(JSON.parse(events[0].evidence).stale, true);
  }
});
