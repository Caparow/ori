import assert from "node:assert/strict";
import { randomUUID } from "node:crypto";
import { mkdir, rename } from "node:fs/promises";
import { join } from "node:path";
import { backup, DatabaseSync } from "node:sqlite";
import test from "node:test";
import { Author, Refusal, TaskService, encodeEvidence, input } from "ori-api";
import { fixture } from "../../tests/fixture.mjs";
import { Delivery, readTask } from "../dist/delivery.js";
import { Reviewers, reviewCheck, reviewerLines } from "../dist/reviewers.js";
import { recordGateReview } from "../dist/reviewer-observations.js";

const author = new Author("owner", undefined, undefined);
const session = "coordinator";
const revision = "candidate-a";
const current = "after-fix";
const reader = "4";
const run = "5";
const authors = "2,3";
const check = reviewCheck(`--revision ${current} --authors ${authors}`);
const model = { model: "test/model", requestedThinkingLevel: "off", thinkingLevel: "off" };

function status(fields) {
  return { ...model, id: reader, currentTaskRunId: run, path: "/root/inspect", profile: "reader", isolation: "none",
    generation: 1, observed: "settled", desiredLifecycle: "open", pendingIntent: "settled", taskOutcome: "succeeded",
    managedGateFor: null, gateTaskRunId: null, openQuestion: null, ...fields };
}

function journal() {
  const events = [];
  return {
    events, limit: 64, active: false,
    append(kind, agentId, taskRunId, fields) {
      events.push({ kind, agentId, taskRunId, seq: events.length + 1, rootSessionId: session, at: new Date().toISOString(), ...fields });
    },
    watermark: () => events.length,
    writing() { return this.active; },
    read(after, limit) {
      const nextSeq = Math.min(events.length, after + Math.min(limit, this.limit));
      return { events: events.slice(after, nextSeq).filter(Boolean), nextSeq, eof: nextSeq === events.length };
    },
  };
}

async function campaign(t) {
  const { client, project, dir, port, daemon } = await fixture(t);
  const add = async fields => (await client.tasks.taskAddJson(input(TaskService.methods.taskadd.In,
    { author, project, title: "Campaign", type: "task", ...fields }))).task.id;
  const task = await add({ workingRevision: current });
  const binding = { ...await readTask(client, project, task), association: "active" };
  const feed = journal();
  const nativeAgent = randomUUID();
  const nativeRun = randomUUID();
  const assignment = { rootSessionId: session, agentId: reader, taskRunId: run, lens: "safety", revisionReviewed: revision, findings: [] };
  const f = {
    add, task, client, project, feed, binding, nativeAgent, nativeRun, assignment, source: feed,
    async update(task, fields) {
      await client.tasks.taskUpdateJson(input(TaskService.methods.taskupdate.In, { author, project, task, ...fields }));
    },
    async log(evidence, text = "Review") {
      return client.tasks.taskLogJson(input(TaskService.methods.tasklog.In, { project, task, author, evidence, text }));
    },
    async record(fields, subject = task, text) {
      const a = { ...assignment, ...fields };
      return f.log(encodeEvidence({ version: 1, project, root: task, subject, revision: a.revisionReviewed, inputs: [], claims: [
        { id: "review", kind: "verdict", definitionDigest: "def", scopeDigest: "scope", coverageComplete: true,
          inputIds: [], prerequisiteIds: [], outcome: "failed", assignment: a },
      ] }), text);
    },
    open(id = session) {
      const delivery = new Delivery(dir, id, port, daemon);
      t.after(() => delivery.close());
      const reviewers = new Reviewers(delivery, () => f.source);
      function call(toolName, input, toolCallId = randomUUID()) {
        const event = { type: "tool_call", toolCallId, toolName, input };
        reviewers.call(binding, event);
        return event;
      }
      function result(event, data, extra) {
        reviewers.result(binding, { ...event, type: "tool_result", details: {}, isError: false,
          content: [{ type: "text", text: JSON.stringify(data) }], ...extra });
      }
      return {
        call, result, reviewers, delivery,
        spawn(fields, reply) {
          const event = call("spawn_agent", { profile: "reader", task_name: "inspect", isolation: "none", message: "review" });
          const origin = { from: "governor", fromTaskRunId: null, requestId: "tool:" + event.toolCallId };
          feed.append("agent.spawned", nativeAgent, nativeRun, { profile: "reader", isolation: "none", shared: false, origin, ...fields });
          result(event, { ...model, agentId: reader, taskRunId: run, generation: 1, path: "/root/inspect", status: "starting",
            profile: "reader", isolation: "none", workdir: project }, reply);
          return origin;
        },
        observe(fields, extra) {
          const event = call("read_agent", { target: reader, view: "status" });
          result(event, { status: status(fields), cursor: 0, events: [], result: null }, extra);
          return event;
        },
        report: (options, ledger = client) => reviewers.status(ledger, binding, options),
        async latest(options) { return (await this.report(options)).reviews[0]; },
      };
    },
    settle(id = nativeRun) { feed.append("task.terminal", nativeAgent, id, { outcome: "succeeded" }); },
  };
  return { ...f, manager: f.open(), setSource(source) { f.source = source; } };
}

test("an independent reader is only suggested with a verified current revision and this invocation's complete authors", async t => {
  const f = await campaign(t);
  const m = f.manager;
  m.spawn();
  f.settle();
  const original = await f.record();
  m.observe();
  const report = await m.report(check);
  const [review] = report.reviews;
  assert.equal(review.availability, "available");
  assert.equal(review.recommend, reader);
  assert.equal(review.history[0].eventId, original.eventId);
  assert.deepEqual(review.history[0].assignment, f.assignment);
  assert(reviewerLines(report).some(line => line.includes(original.eventId)));
  assert.equal((await m.latest()).recommend, undefined);
  assert.equal((await m.latest(reviewCheck(`--revision ${current} --authors 2,${reader}`))).availability, "author");
  await f.update(f.task, { workingRevision: "later" });
  assert.equal((await m.latest(check)).recommend, undefined);
  assert.equal((await m.latest(reviewCheck("--revision later --authors 2"))).recommend, reader);
  for (const command of ["--revision x", "--authors 2", "--revision x --authors 2,", "--revision x --authors 02",
    "--revision x --authors 0", "--revision x --authors 2,2", "--revision x --authors 2 extra"]) {
    assert.throws(() => reviewCheck(command));
  }
});

test("the host refresh precedes both the live reader check and final ledger validation", async t => {
  const f = await campaign(t);
  const m = f.manager;
  m.spawn();
  f.settle();
  await f.record();
  m.observe();
  assert.equal((await m.latest(check)).recommend, reader);
  const busy = await m.reviewers.status(f.client, f.binding, check, async () => {
    m.call("send_message", { target: reader, mode: "task", message: "another assignment" });
  });
  assert.equal(busy.reviews[0].recommend, undefined);
  m.observe();
  assert.equal((await m.latest(check)).recommend, reader);
  const changed = await m.reviewers.status(f.client, f.binding, check, () => f.update(f.task, { workingRevision: "later" }));
  assert.equal(changed.history, "unavailable");
  assert.deepEqual(changed.reviews, []);
});

test("fresh successful native status and full list observations distinguish open, busy, closed and managed agents", async t => {
  const f = await campaign(t);
  const m = f.manager;
  m.spawn();
  f.settle();
  await f.record();
  for (const [fields, expected] of [
    [{ observed: "running", pendingIntent: "running", taskOutcome: null }, "busy"],
    [{ desiredLifecycle: "closed", pendingIntent: "closed" }, "closed"],
    [{ pendingIntent: "task queued" }, "busy"], [{ managedGateFor: "7" }, "unknown"],
    [{ gateTaskRunId: run }, "unknown"], [{ storageFailure: { code: "failed" } }, "unknown"],
    [{ observed: "lost" }, "unknown"], [{ currentTaskRunId: "9" }, "resumed"],
    [{ generation: 2 }, "unknown"], [{ currentTaskRunId: null }, "unknown"],
  ]) {
    m.observe(fields);
    const review = await m.latest(check);
    assert.equal(review.availability, expected);
    assert.equal(review.recommend, undefined);
  }
  const list = agents => m.result(m.call("list_agents", {}), { agents, storageFailure: null, capacity: {
    created: agents.length, open: agents.length, resident: 0, runnable: 0, reserved: 0, queued: 0,
    limits: { maxOpenAgents: 48, maxResidentWorkers: 24, maxRunnable: 16 },
  } });
  list([status()]);
  assert.equal((await m.latest(check)).recommend, reader);
  list([status(), status({ id: "7", generation: 0, path: "/root/review/__gate", managedGateFor: "6",
    currentTaskRunId: null, taskOutcome: null })]);
  assert.equal((await m.latest(check)).recommend, reader);
  list([status({ generation: 0 })]);
  assert.equal((await m.latest(check)).recommend, undefined);
  list([status(), status({ desiredLifecycle: "closed" })]);
  assert.equal((await m.latest(check)).recommend, undefined);
  list([]);
  assert.equal((await m.latest(check)).recommend, undefined);
});

test("sliced, mismatched, duplicate, failed and replayed tool results cannot resurrect a stale observation", async t => {
  const f = await campaign(t);
  const m = f.manager;
  m.spawn();
  f.settle();
  await f.record();
  const old = m.observe();
  assert.equal((await m.latest(check)).recommend, reader);
  for (const extra of [
    { isError: true }, { details: { truncated: true } }, { input: { target: "8", view: "status" } },
    { content: [{ type: "text", text: JSON.stringify({ status: status() }).slice(0, -1) }] },
    { content: [{ type: "text", text: JSON.stringify(status()) }, { type: "text", text: "unrelated" }] },
    { content: [{ type: "text", text: `{"status":null,"status":${JSON.stringify(status())},"result":null,"events":[],"cursor":0}` }] },
  ]) {
    m.observe({}, extra);
    assert.equal((await m.latest(check)).recommend, undefined);
  }
  const peer = f.open();
  peer.result(peer.call(old.toolName, old.input, old.toolCallId), { status: status(), cursor: 0, events: [], result: null });
  assert.equal((await peer.latest(check)).recommend, undefined);
  peer.observe();
  assert.equal((await peer.latest(check)).recommend, reader);
  m.call("close_agent", { target: reader });
  assert.equal((await peer.latest(check)).recommend, undefined);
  peer.observe();
  f.feed.events.push(null);
  assert.equal((await peer.latest(check)).recommend, undefined);
});

test("durable mapping is bound to the original feed and task, not a short-id collision or copied claim", async t => {
  const f = await campaign(t);
  f.manager.spawn();
  f.settle();
  await f.record();
  const peer = f.open();
  assert.equal((await peer.latest(check)).availability, "resumed");
  peer.observe();
  assert.equal((await peer.latest(check)).recommend, reader);
  peer.reviewers.reset();
  assert.equal((await peer.latest(check)).recommend, undefined);
  const fork = f.open("fork");
  fork.observe();
  assert.equal((await fork.latest(check)).recommend, undefined);
  await f.record({ rootSessionId: "fork", revisionReviewed: "other" });
  peer.observe();
  assert.equal((await peer.latest(check)).recommend, undefined);
  const wrong = { ...f.binding, creation: "recreated" };
  const stale = await peer.reviewers.status(f.client, wrong, check);
  assert.equal(stale.history, "unavailable");
  assert.deepEqual(stale.reviews, []);
});

test("only an original matched governor dispatch can connect a short assignment to a native run", async t => {
  const f = await campaign(t);
  const m = f.manager;
  await f.log(`Pi run ${JSON.stringify(f.assignment)}`);
  assert.deepEqual((await m.report(check)).reviews, []);
  await f.record();
  for (const [fields, reply] of [
    [{ origin: { from: "another agent", fromTaskRunId: "parent", requestId: "tool:start" } }],
    [{ rootSessionId: "another coordinator" }], [{ profile: "writer" }], [{ kind: "mailbox.accepted" }],
    [{}, { isError: true }], [{}, { content: [{ type: "text", text: '{"agentId":"4","taskRunId":"5"' }] }],
  ]) {
    m.spawn(fields, reply);
    m.observe();
    assert.equal((await m.latest(check)).recommend, undefined);
  }
  m.spawn();
  m.observe();
  assert.equal((await m.latest(check)).recommend, undefined);
  f.settle();
  m.observe();
  assert.equal((await m.latest(check)).recommend, reader);
  const other = await f.add({ workingRevision: current });
  await f.client.tasks.taskLogJson(input(TaskService.methods.tasklog.In, {
    project: f.project, task: other, author, text: "Review", evidence: encodeEvidence({
      version: 1, project: f.project, root: other, subject: other, revision, inputs: [], claims: [{
        id: "copy", kind: "verdict", definitionDigest: "def", scopeDigest: "scope", coverageComplete: true,
        inputIds: [], prerequisiteIds: [], outcome: "passed", assignment: f.assignment,
      }],
    }),
  }));
  const otherBinding = { ...await readTask(f.client, f.project, other), association: "other" };
  const report = await m.reviewers.status(f.client, otherBinding, check);
  assert.equal(report.reviews[0].recommend, undefined);
  m.spawn({ agentId: randomUUID(), taskRunId: randomUUID() });
  m.observe();
  assert.equal((await m.latest(check)).recommend, undefined);
});

test("partial feed coverage, intervening writers and conflicting authorship never authorize reuse", async t => {
  const f = await campaign(t);
  const m = f.manager;
  m.spawn();
  f.feed.limit = 1;
  f.feed.events.push(...Array(10).fill(null));
  f.settle();
  await f.record();
  m.observe();
  const partial = await m.report(check);
  assert(partial.pendingRuns);
  assert.equal(partial.reviews[0].recommend, undefined);
  assert.equal((await m.latest(check)).recommend, reader);
  f.feed.active = true;
  assert.equal((await m.latest(check)).recommend, undefined);
  f.feed.active = false;
  assert.equal((await m.latest(check)).recommend, undefined);
  m.observe({ profile: "writer" });
  m.observe();
  const review = await m.latest(check);
  assert.equal(review.availability, "author");
  assert.equal(review.recommend, undefined);
});

test("send_message task joins its own short result to the current target even with filtered run pages", async t => {
  const f = await campaign(t);
  const m = f.manager;
  m.spawn();
  f.settle();
  await f.record();
  const next = randomUUID();
  const event = m.call("send_message", { target: reader, mode: "task", message: "recheck" });
  f.feed.limit = 1;
  f.feed.events.push(null);
  f.feed.append("mailbox.accepted", f.nativeAgent, next, { profile: "reader", isolation: "none", shared: false,
    origin: { requestId: "tool:" + event.toolCallId, from: "governor", fromTaskRunId: null } });
  m.result(event, { messageId: "8", taskRunId: "9" });
  f.settle(next);
  m.observe({ generation: 2, currentTaskRunId: "9" });
  assert.equal((await m.latest(check)).recommend, undefined);
  await f.record({ taskRunId: "9", revisionReviewed: "another" });
  const latest = await m.latest(check);
  assert.equal(latest.recommend, reader);
  assert.deepEqual(latest.history.map(entry => entry.assignment.taskRunId), ["9", run]);
  f.setSource(undefined);
  assert.equal((await m.latest(check)).recommend, undefined);
});

test("history preserves older pinned claims and resolves current findings, not historical dispositions", async t => {
  const f = await campaign(t);
  const m = f.manager;
  const subject = await f.add({ parent: f.task, type: "sub_task", workingRevision: current });
  const external = await f.add({ type: "defect", affected: subject, findingStatus: "Open" });
  const inside = await f.add({ type: "backlog_item", parent: subject });
  const disposition = "closed".repeat(4000);
  const first = await f.record({ findings: [{ id: external, disposition }, { id: inside, disposition: "reported" }] }, subject);
  m.spawn();
  f.settle();
  await f.record({ revisionReviewed: "candidate-b" }, subject);
  await f.record({ lens: "safety" });
  m.observe();
  const group = async () => (await m.report(check)).reviews.find(row => row.subject === subject);
  const revisionB = await group();
  assert.equal(revisionB.history[1].eventId, first.eventId);
  assert.equal(revisionB.history[1].assignment.findings[0].disposition, disposition);
  assert.deepEqual(revisionB.findings.map(item => [item.id, item.status]), [[external, "open"], [inside, "open"]]);
  await f.update(external, { findingStatus: "Closed" });
  await f.update(inside, { status: "closed" });
  assert.deepEqual((await group()).findings.map(item => item.status), ["closed", "closed"]);
  await f.update(external, { findingStatus: "Open", status: "closed" });
  const contradictory = await group();
  assert.equal(contradictory.findings[0].status, "unknown");
  assert.equal(contradictory.recommend, undefined);
  await f.record({ findings: [{ id: f.task, disposition: "closed" }, { id: "ORI-D-999", disposition: "ignored" }] }, subject);
  const unknown = await group();
  assert.equal(unknown.findings.filter(item => item.status === "unknown").length, 3);
});

test("history resumes beyond the status budget, restarts stale walks and never mistakes partial history for no reviews", async t => {
  const f = await campaign(t);
  const m = f.manager;
  m.spawn();
  f.settle();
  const original = await f.record();
  for (let i = 0; i < 10; i++) await f.log(`Pi run ${i}`);
  m.observe();
  let reads = 0;
  let stale = true;
  const limited = { ...f.client, activity: { timelineJson(request) {
    reads++;
    if (request.cursor && stale) {
      stale = false;
      throw new Refusal({ code: "cursor_stale", message: "snapshot expired" }, 409);
    }
    return f.client.activity.timelineJson(request.with({ limit: 1n }));
  } } };
  const partial = await m.report(check, limited);
  assert.equal(partial.history, "incomplete");
  assert(reads <= 8);
  const done = await m.report(check, limited);
  assert.equal(done.history, "complete");
  assert.equal(done.reviews[0].history[0].eventId, original.eventId);
  assert.equal(done.reviews[0].recommend, reader);
  const subsequent = await m.report(reviewCheck(`--revision ${current} --authors ${reader}`), limited);
  assert.equal(subsequent.reviews[0].availability, "author");
  stale = true;
  const replaced = await m.report(check, limited);
  assert.equal(replaced.history, "incomplete");
  assert(!replaced.reviews.some(review => review.recommend));
  await f.log("ori-evidence:{");
  const malformed = await m.report(check);
  assert.equal(malformed.history, "unavailable");
  assert.equal(malformed.reviews[0].recommend, undefined);
});

async function snapshot(f) {
  const saved = join(f.project, "saved");
  const storage = join(f.project, ".ori");
  await mkdir(saved);
  const db = new DatabaseSync(join(storage, "ledger.db"), { readOnly: true });
  try {
    await backup(db, join(saved, "ledger.db"));
  } finally {
    db.close();
  }
  const context = () => f.client.tasks.taskContextJson(input(TaskService.methods.taskcontext.In,
    { project: f.project, task: f.task, limit: 1n }));
  return async replace => {
    const before = await context();
    await rename(storage, join(f.project, "prior"));
    await rename(saved, storage);
    await replace();
    const after = await context();
    assert.equal(before.generation, after.generation);
    assert.notEqual(before.historyCursor, after.historyCursor);
  };
}

test("a same-generation restore during a single-page read discards the former reviewer", async t => {
  const f = await campaign(t);
  const m = f.manager;
  m.spawn();
  f.settle();
  m.observe();
  const restore = await snapshot(f);
  await f.record();
  const racing = { ...f.client, activity: { async timelineJson(request) {
    const page = await f.client.activity.timelineJson(request);
    await restore(() => f.record({ agentId: "23", taskRunId: "24" }));
    return page;
  } } };
  const mixed = await m.report(check, racing);
  assert.equal(mixed.history, "unavailable");
  assert.deepEqual(mixed.reviews, []);
  const next = await m.latest(check);
  assert.equal(next.history[0].assignment.agentId, "23");
  assert.equal(next.recommend, undefined);
});

test("a restored lineage cannot inherit cached finding details from a partial status", async t => {
  const f = await campaign(t);
  const findings = [];
  for (let i = 0; i < 9; i++) findings.push({ id: await f.add({ parent: f.task, type: "defect" }), disposition: "open" });
  await f.record({ findings });
  const restore = await snapshot(f);
  await f.update(findings[0].id, { findingStatus: "Closed" });
  const partial = await f.manager.report(check);
  assert.equal(partial.history, "incomplete");
  assert.equal(partial.reviews[0].findings[0].status, "closed");
  await restore(() => f.update(findings[1].id, { findingStatus: "Closed" }));
  assert.equal((await f.manager.report(check)).history, "incomplete");
  const next = await f.manager.report(check);
  assert.equal(next.history, "complete");
  assert.deepEqual(next.reviews[0].findings.slice(0, 2).map(item => item.status), ["open", "closed"]);
});

test("large log pins share the status budget and oversized records never allow a recommendation", async t => {
  const f = await campaign(t);
  const m = f.manager;
  m.spawn();
  f.settle();
  m.observe();
  const ordinary = await f.record();
  await f.record({}, f.task, "x".repeat(1_000_000));
  let reads = 0;
  let bytes = 0;
  const tasks = { ...f.client.tasks,
    taskContextJson: request => f.client.tasks.taskContextJson(request),
    taskShowJson: request => { reads++; return f.client.tasks.taskShowJson(request); },
    async taskReadJson(request) {
      reads++;
      const part = await f.client.tasks.taskReadJson(request);
      bytes += Buffer.byteLength(part.text);
      return part;
    },
  };
  const report = await m.report(check, { ...f.client, tasks });
  assert(reads <= 8);
  assert(bytes <= 512 * 1024);
  assert.equal(report.history, "incomplete");
  assert(report.oversized);
  assert.equal(report.reviews[0].history[0].eventId, ordinary.eventId);
  assert.equal(report.reviews[0].recommend, undefined);
});

test("an overlapping status cannot consume another scan's pinned assignment or inherit its author check", async t => {
  const f = await campaign(t);
  const m = f.manager;
  m.spawn();
  f.settle();
  m.observe();
  const older = await f.record({ agentId: "21", taskRunId: "22" }, f.task, "x".repeat(15_000));
  const newest = await f.record();
  const exclude = reviewCheck(`--revision ${current} --authors ${reader}`);
  let overlap;
  const delayed = { ...f.client, tasks: {
    taskContextJson: request => f.client.tasks.taskContextJson(request),
    taskShowJson: request => f.client.tasks.taskShowJson(request),
    async taskReadJson(request) {
      overlap ??= await m.report(exclude);
      return f.client.tasks.taskReadJson(request);
    },
  } };
  const first = await m.report(check, delayed);
  assert.equal(first.history, "complete");
  assert.deepEqual(first.reviews[0].history.map(item => item.eventId), [newest.eventId, older.eventId]);
  assert.equal(first.reviews[0].recommend, reader);
  assert.equal(overlap.history, "unavailable");
  assert.deepEqual(overlap.reviews, []);
  assert.equal((await m.latest(exclude)).availability, "author");
});

test("a budget cut inside a pin resumes with a complete claim and a hydrated current revision", async t => {
  const f = await campaign(t);
  const m = f.manager;
  m.spawn();
  f.settle();
  m.observe();
  const workingRevision = "版本".repeat(1000);
  const options = reviewCheck(`--revision ${workingRevision} --authors ${authors}`);
  await f.update(f.task, { workingRevision });
  const ids = [];
  for (let i = 0; i < 5; ++i) ids.unshift((await f.record({}, f.task, "x".repeat(70_000))).eventId);
  const partial = await m.report(options);
  assert.equal(partial.history, "incomplete");
  assert.equal(partial.reviews[0].recommend, undefined);
  const done = await m.report(options);
  assert.equal(done.history, "complete");
  assert.equal(done.reviews[0].recommend, reader);
  assert.deepEqual(done.reviews[0].history.map(item => item.eventId), ids);
});

test("only proved campaign gate facts supply historical reviewer, candidate and finding references", async t => {
  const f = await campaign(t);
  const m = f.manager;
  const second = randomUUID();
  const gate = { reviewerId: randomUUID(), candidateId: randomUUID(), decision: "revise", blockers: ["F1"], advisories: ["F3"], omitted: 0 };
  f.feed.append("gate.registered", f.nativeAgent, f.nativeRun, { reviewerIds: [gate.reviewerId, second] });
  f.feed.append("gate.candidate", f.nativeAgent, f.nativeRun, { candidateId: gate.candidateId });
  f.feed.append("gate.decision", f.nativeAgent, f.nativeRun, gate);
  const event = f.feed.events.at(-1);
  await f.log(`Pi run ${JSON.stringify(event)}`);
  const unverified = await m.report(check);
  assert.equal(unverified.gate, undefined);
  recordGateReview(m.delivery, { ...f.binding, creation: "different" }, event);
  assert.equal((await m.report(check)).gate, undefined);
  const [registration, candidate] = f.feed.events;
  recordGateReview(m.delivery, f.binding, registration);
  recordGateReview(m.delivery, f.binding, candidate);
  const beforeDecision = await m.report(check);
  assert.deepEqual(beforeDecision.gate.reviewers, [gate.reviewerId, second]);
  assert.equal(beforeDecision.gate.kind, candidate.kind);
  assert.equal(beforeDecision.gate.candidate, gate.candidateId);
  recordGateReview(m.delivery, f.binding, event);
  recordGateReview(m.delivery, f.binding, registration);
  const restored = await f.open().report(check);
  assert.deepEqual(restored.reviews, []);
  assert.deepEqual(restored.gate.reviewers, [gate.reviewerId]);
  assert.equal(restored.gate.candidate, gate.candidateId);
  assert.deepEqual(restored.gate.findings, ["F1", "F3"]);
  const display = reviewerLines(restored).join("\n");
  for (const ref of [gate.reviewerId, gate.candidateId, ...gate.blockers, ...gate.advisories]) assert(display.includes(ref));
  f.feed.append("gate.decision", f.nativeAgent, f.nativeRun, { ...gate, decision: "approve", reviewerId: second, blockers: [], advisories: [] });
  const last = f.feed.events.at(-1);
  recordGateReview(m.delivery, f.binding, last);
  const latest = await m.report(check);
  assert.equal(latest.gate.kind, last.kind);
  assert.deepEqual(latest.gate.reviewers, [second]);
  assert.deepEqual(latest.gate.findings, []);
  assert(reviewerLines(latest).some(line => line.includes(second)));
  assert.equal((await f.open("fork").report(check)).gate, undefined);
});

test("a generation change during status drops a mixed read and the next invocation sees the new assignment", async t => {
  const f = await campaign(t);
  const m = f.manager;
  m.spawn();
  f.settle();
  await f.record();
  m.observe();
  let replacement;
  const racing = { ...f.client, activity: { async timelineJson(request) {
    const page = await f.client.activity.timelineJson(request);
    replacement = await f.record({ agentId: "21", taskRunId: "22" });
    return page;
  } } };
  const changed = await m.report(check, racing);
  assert.equal(changed.history, "unavailable");
  assert.deepEqual(changed.reviews, []);
  const review = await m.latest(check);
  assert.equal(review.history[0].eventId, replacement.eventId);
  assert.equal(review.recommend, undefined);
});
