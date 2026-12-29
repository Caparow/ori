import assert from "node:assert/strict";
import { mkdirSync, mkdtempSync, rmSync, statSync, symlinkSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import test from "node:test";
import { ActivityService, Author, Daemon, FlowService, input, TaskService } from "ori-api";
import { fixture } from "../../tests/fixture.mjs";
import { Delivery, InvalidTask, readTask, resolveProject, sameTarget } from "../dist/delivery.js";
import { selection } from "../dist/selection.js";

const author = new Author("agent", "coordinator", "pi-session");
const signal = () => new AbortController().signal;
const authorized = () => true;

function profile(t) {
  const dir = mkdtempSync(join(tmpdir(), "ori-campaign-"));
  t.after(() => rmSync(dir, { recursive: true }));
  return dir;
}

test("cursors and evidence commit together, scoped to the native session and daemon", t => {
  const dir = profile(t);
  const open = (session, port) => {
    const db = new Delivery(dir, session, port, new Daemon(port, fetch));
    t.after(() => db.close());
    return db;
  };
  const delivery = open("s", undefined);
  const target = { project: dir, task: "T", creation: "a" };
  const binding = { ...target, association: "first" };
  const event = { key: "run", text: "Worker started" };
  delivery.db.exec("CREATE TABLE cursor (seq INTEGER)");
  assert.throws(() => delivery.transaction(() => {
    delivery.enqueue(binding, event);
    delivery.db.exec("INSERT INTO cursor VALUES (3)");
    throw new Error("page failed");
  }), /page failed/);
  assert.deepEqual(delivery.pending(), []);
  assert.equal(delivery.db.prepare("SELECT seq FROM cursor").get(), undefined);
  delivery.enqueue(binding, event);
  delivery.enqueue(binding, event);
  assert.throws(() => delivery.enqueue(binding, { ...event, text: "changed" }), /evidence changed/);
  assert.throws(() => delivery.enqueue({ ...binding, task: "other" }, event), /evidence changed/);
  assert.deepEqual(open("s", "7319").pending(), [{ ...target, count: 1 }]);
  assert.deepEqual(open("s", "7320").pending(), []);
  assert.deepEqual(open("fork", "7319").pending(), []);
  const path = join(dir, "ori-pony-campaign");
  assert.equal(statSync(path).mode & 0o777, 0o700);
  assert.equal(statSync(join(path, "delivery.sqlite")).mode & 0o777, 0o600);
});

test("a symlink cannot redirect campaign evidence", t => {
  const dir = profile(t);
  const path = join(dir, "ori-pony-campaign");
  mkdirSync(path, { mode: 0o700 });
  symlinkSync(join(dir, "outside"), join(path, "delivery.sqlite"));
  assert.throws(() => new Delivery(dir, "s", undefined, new Daemon(undefined, fetch)), { code: "ELOOP" });
});

async function campaign(t) {
  const f = await fixture(t);
  const { project, client } = f;
  const add = async (title, type, parent) => (await client.tasks.taskAddJson(
    input(TaskService.methods.taskadd.In, { project, author, title, type, parent }))).task.id;
  const task = await add("Campaign", "task");
  const target = await readTask(client, project, task);
  const binding = { ...target, association: "first" };
  const logs = async id => (await client.activity.timelineJson(
    input(ActivityService.methods.timeline.In, { project, task: id, event: ["log"] }))).items;
  const open = (session, daemon) => {
    const delivery = new Delivery(f.dir, session, f.port, daemon);
    t.after(() => { if (delivery.db.isOpen) delivery.close(); });
    return delivery;
  };
  return { ...f, task, target, binding, add, open, logs };
}

test("only the exact active registered root is eligible and ordinary edits retain identity", async t => {
  const { project, task, target, client, dir, add } = await campaign(t);
  const nested = join(project, "src");
  mkdirSync(nested);
  assert.equal(await resolveProject(client, nested), project);
  assert.equal(await resolveProject(client, dir), undefined);
  const child = await add("Child", "sub_task", task);
  const question = await add("Question", "decision");
  for (const id of [child, question]) {
    await assert.rejects(readTask(client, project, id), error => {
      assert.match(error.message, /active top-level/);
      assert(error instanceof InvalidTask);
      return true;
    });
  }
  await client.tasks.taskNoteJson(input(TaskService.methods.tasknote.In, { project, task, author, text: "Progress" }));
  assert(sameTarget(target, await readTask(client, project, task)));
  await client.tasks.taskUpdateJson(input(TaskService.methods.taskupdate.In, { project, task, author, status: "closed" }));
  await assert.rejects(readTask(client, project, task), /active top-level/);
});

test("a confirmed missing task differs from an unavailable read", async t => {
  const { client, daemon, project, task } = await campaign(t);
  const controller = new AbortController();
  controller.abort();
  await assert.rejects(readTask(daemon.client(controller.signal), project, task), { name: "AbortError" });
  await assert.rejects(readTask(client, project, "ORI-T-9999"), InvalidTask);
});

function intercept(daemon, write) {
  return {
    client(signal) {
      const client = daemon.client(signal);
      const send = client.tasks.taskLogJson.bind(client.tasks);
      client.tasks.taskLogJson = args => write(send, args);
      return client;
    },
  };
}

test("a lost reply remains held across restart and reselection, then replays the identical goal and flow", async t => {
  const { binding, daemon, target, project, task, client, open, add, logs } = await campaign(t);
  const calls = [];
  const connection = intercept(daemon, async (send, args) => {
    calls.push(args);
    const receipt = await send(args);
    if (calls.length === 1) throw new Error("lost receipt");
    return receipt;
  });
  const first = open("s", connection);
  const goal = { key: "goal", text: "Goal linked", goal: true };
  first.enqueue(binding, goal);
  await assert.rejects(first.drain(binding, false, signal(), authorized), /lost receipt/);
  first.close();
  const resumed = open("s", connection);
  const other = await add("Other", "task");
  const newBinding = { ...target, association: "again" };
  await client.flows.flowStartJson(input(FlowService.methods.flowstart.In, { project, task, author }));
  await resumed.drain(binding, false, signal(), authorized);
  await resumed.drain({ ...await readTask(client, project, other), association: "other" }, true, signal(), authorized);
  await resumed.drain({ ...binding, creation: "different" }, true, signal(), authorized);
  await resumed.drain(newBinding, false, signal(), authorized);
  assert.equal(calls.length, 1);
  assert.deepEqual(resumed.pending(), [{ ...target, count: 1 }]);
  await resumed.drain(newBinding, true, signal(), authorized);
  assert.deepEqual(calls, [calls[0], calls[0]]);
  resumed.enqueue(binding, goal);
  assert.deepEqual(resumed.pending(), []);
  assert.deepEqual(await logs(other), []);
  const events = await logs(task);
  assert.equal(events.length, 1);
  assert.match(events[0].payload.text, /absent/);
  assert.equal(events[0].author.kind, "agent");
  assert.equal(events[0].author.session, "s");
});

test("a failed submission holds its invalidation in order while another destination drains", async t => {
  const { binding, daemon, task, open, logs, add, project, client } = await campaign(t);
  const calls = [];
  const queue = open("s", intercept(daemon, (send, args) => {
    calls.push(args);
    if (calls.length === 1) throw new Error("offline before submission");
    return send(args);
  }));
  const review = { lens: "verify_review", revisionReviewed: "abc" };
  queue.enqueue(binding, { key: "receipt", text: "Passed", verdict: "pass", ...review });
  await assert.rejects(queue.drain(binding, false, signal(), authorized), /offline before submission/);
  queue.enqueue(binding, { key: "edit", text: "Stale", ...review });
  assert.equal(await queue.drain(binding, false, signal(), authorized), false);
  const other = await add("Independent", "task");
  const next = { ...await readTask(client, project, other), association: "other" };
  queue.enqueue(next, { key: "spawn", text: "Started" });
  await queue.drain(next, false, signal(), authorized);
  assert.equal((await logs(other)).length, 1);
  assert.deepEqual(await logs(task), []);
  assert.equal(calls.length, 2);
  await queue.drain(binding, true, signal(), authorized);
  assert.deepEqual(calls[2], calls[0]);
  const events = await logs(task);
  assert.deepEqual(events.map(event => event.payload.text), ["Stale", "Passed"]);
  assert.equal(events[0].verdict, undefined);
  assert.deepEqual(queue.pending(), []);
});

test("restart and reselection cannot skip earlier goal changes or assignments", async t => {
  const { binding, daemon, task, open, logs, target } = await campaign(t);
  const first = open("s", daemon);
  first.enqueue(binding, { key: "goal-1", text: "Linked", goal: true });
  first.close();
  const queue = open("s", daemon);
  queue.enqueue(binding, { key: "spawn", text: "Started" });
  assert.equal(await queue.drain(binding, false, signal(), authorized), false);
  const selected = { ...binding, association: "again" };
  queue.enqueue(selected, { key: "goal-2", text: "Paused", goal: true });
  queue.enqueue(binding, { key: "terminal", text: "Finished" });
  assert.equal(await queue.drain(selected, false, signal(), authorized), false);
  assert.deepEqual(queue.pending(), [{ ...target, count: 4 }]);
  assert.deepEqual(await logs(task), []);
  await queue.drain(selected, true, signal(), authorized);
  assert.deepEqual((await logs(task)).map(event => event.payload.text.split("\n")[0]),
    ["Finished", "Paused", "Started", "Linked"]);
});

test("an automatic drain stops at the first held event without scheduling the backlog", async t => {
  const { binding, daemon, task, open, logs } = await campaign(t);
  const queue = open("s", daemon);
  queue.enqueue(binding, { key: "first", text: "Ready" });
  queue.enqueue({ ...binding, association: "previous" }, { key: "spawn", text: "Late evidence" });
  for (let i = 0; i < 64; i++) queue.enqueue(binding, { key: String(i), text: "Behind" });
  assert.equal(await queue.drain(binding, false, signal(), authorized), false);
  assert.deepEqual((await logs(task)).map(event => event.payload.text), ["Ready"]);
});

test("two sessions converge after a revision conflict without changing task verdict or paused flow", async t => {
  const { binding, daemon, project, task, client, open, logs } = await campaign(t);
  await client.flows.flowStartJson(input(FlowService.methods.flowstart.In, { project, task, author }));
  const { flow } = await client.flows.flowPauseJson(input(FlowService.methods.flowpause.In,
    { project, task, author, checkpoint: "private checkpoint" }));
  const second = open("worker", daemon);
  second.enqueue(binding, { key: "run", text: "Linked goal", goal: true });
  const attempts = [];
  const first = open("s", intercept(daemon, async (send, args) => {
    attempts.push(args);
    if (attempts.length === 1) await second.drain(binding, false, signal(), authorized);
    return send(args);
  }));
  first.enqueue(binding, { key: "run", text: "Review complete", lens: "correctness", revisionReviewed: "abc", verdict: "pass" });
  await first.drain(binding, false, signal(), authorized);
  assert.equal(attempts.length, 2);
  assert.notEqual(attempts[1].requestKey, attempts[0].requestKey);
  assert(attempts[1].ifRevision > attempts[0].ifRevision);
  const events = await logs(task);
  assert.equal(events.length, 2);
  const log = events.find(event => event.author.session === "worker");
  assert.match(log.payload.text, /paused.*checkpoint/);
  assert(!log.payload.text.includes("private checkpoint"));
  const review = events.find(event => event.author.session === "s");
  assert.equal(review.verdict, "pass");
  assert.equal(review.revisionReviewed, "abc");
  const current = await client.tasks.taskShowJson(input(TaskService.methods.taskshow.In, { project, task }));
  assert.equal(current.task.verdict, undefined);
  const status = await client.flows.flowStatusJson(input(FlowService.methods.flowstatus.In, { project, task }));
  assert.equal(status.flow.state, "paused");
  assert.equal(status.flow.revision, flow.revision);
});

function journal(queue) {
  const entries = [];
  return selection(queue, {
    appendEntry(customType, data) { entries.push({ type: "custom", customType, data }); },
  }, { sessionManager: { getBranch: () => entries } });
}

for (const conflict of [false, true]) {
  test("another manager turns off delivery during " + (conflict ? "conflict retry" : "initial preflight"), async t => {
    const { target, binding, daemon, project, task, open, logs, client } = await campaign(t);
    const other = journal(open("s", daemon));
    let submitted = 0;
    const queue = open("s", {
      client(signal) {
        const current = daemon.client(signal);
        const show = current.tasks.taskShowJson.bind(current.tasks);
        const write = current.tasks.taskLogJson.bind(current.tasks);
        current.tasks.taskShowJson = async args => {
          const result = await show(args);
          if (conflict && !submitted)
            await client.tasks.taskNoteJson(input(TaskService.methods.tasknote.In, { project, task, author, text: "Concurrent" }));
          else other.record(undefined);
          return result;
        };
        current.tasks.taskLogJson = args => { submitted++; return write(args); };
        return current;
      },
    });
    const active = journal(queue);
    active.record(binding);
    queue.enqueue(binding, { key: "origin", text: "Started" });
    const selected = () => active.read()?.association === binding.association;
    assert(selected());
    await assert.rejects(queue.drain(binding, false, signal(), selected), { name: "AbortError" });
    assert(!selected());
    assert.deepEqual(await logs(task), []);
    assert.equal(submitted, conflict ? 1 : 0);
    assert.deepEqual(queue.pending(), [{ ...target, count: 1 }]);
  });
}

test("revocation after preflight leaves the original event pending for explicit retry", async t => {
  const { target, binding, daemon, task, open, logs } = await campaign(t);
  const controller = new AbortController();
  const queue = open("s", {
    client(signal) {
      const client = daemon.client(signal);
      const show = client.tasks.taskShowJson.bind(client.tasks);
      client.tasks.taskShowJson = async args => {
        const result = await show(args);
        controller.abort();
        return result;
      };
      return client;
    },
  });
  queue.enqueue(binding, { key: "run", text: "Accepted" });
  await assert.rejects(queue.drain(binding, false, controller.signal, authorized), { name: "AbortError" });
  await queue.drain(binding, false, signal(), authorized);
  assert.deepEqual(await logs(task), []);
  assert.deepEqual(queue.pending(), [{ ...target, count: 1 }]);
  await queue.drain(binding, true, signal(), authorized);
  assert.equal((await logs(task)).length, 1);
});
