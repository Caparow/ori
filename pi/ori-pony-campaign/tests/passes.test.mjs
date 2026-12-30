import assert from "node:assert/strict";
import { writeFileSync } from "node:fs";
import { join } from "node:path";
import { backup, DatabaseSync } from "node:sqlite";
import { setImmediate as tick } from "node:timers/promises";
import test from "node:test";
import { createEventBus } from "@earendil-works/pi-coding-agent";
import { ActivityService, Author, BaboonCodecContext, FlowService, input, TaskService } from "ori-api";
import { fixture, until } from "../../tests/fixture.mjs";
import { Delivery } from "../dist/delivery.js";
import { host } from "../dist/index.js";

const session = "test-coordinator";
const channel = "ponygirls-subagents:runs-v1";
const author = new Author("owner", undefined, undefined);
const call = (id, name, args, parent) => ({ type: "tool_call", toolName: name, toolCallId: id, input: args, parentToolCallId: parent });
const spawn = (id, parent) => call(id, "spawn_agent", {}, parent);
const origin = id => ({ from: "governor", fromTaskRunId: null, requestId: "tool:" + id });

function message(...calls) {
  return { role: "assistant", content: calls.map(({ toolName, toolCallId, input }) =>
    ({ type: "toolCall", name: toolName, id: toolCallId, arguments: input })) };
}

async function setup(t, cap) {
  const { client, daemon, dir, project, port } = await fixture(t);
  const add = async (title, beforeStart) => {
    const { task } = await client.tasks.taskAddJson(input(TaskService.methods.taskadd.In,
      { project, author, title, type: "task", status: "in-progress" }));
    const fields = { project, task: task.id, author };
    await beforeStart?.(fields);
    await client.flows.flowStartJson(input(FlowService.methods.flowstart.In, fields));
    await client.flows.flowBudgetAdoptJson(input(FlowService.methods.flowbudgetadopt.In, { ...fields, used: 0n, cap }));
    return task.id;
  };
  const task = await add("Accounting");
  const file = join(dir, "session");
  writeFileSync(file, "saved");
  const events = createEventBus();
  const journal = [];
  const branch = [];
  const adapters = new Set();
  t.after(async () => { for (const manager of adapters) await manager.stop("shutdown"); });
  const f = {
    add, task, client, dir, project, branch, journal, file, feeds: 1, broken: false, reserves: [], finishes: [],
    link: task + " --passes",
    async flow(id) { return (await client.flows.flowStatusJson(input(FlowService.methods.flowstatus.In, { project, task: id }))).flow; },
    async logs(id) { return (await client.activity.timelineJson(input(ActivityService.methods.timeline.In,
      { project, task: id, event: ["log"] }))).items.map(item => JSON.parse(item.payload.text.slice("Pi run ".length))); },
    append(kind, taskRunId, fields) {
      journal.push({ kind, taskRunId, agentId: "a", at: "now", seq: journal.length + 1, rootSessionId: session, ...fields });
      events.emit("commit");
    },
    async stop(manager) {
      adapters.delete(manager);
      await manager.stop("shutdown");
    },
    open(entries, sessionId) {
      const id = sessionId ?? session;
      const transport = { client(signal) {
        const c = daemon.client(signal);
        for (const [name, writes] of [["flowPassReserve", f.reserves], ["flowPassFinish", f.finishes]]) {
          const real = c.flows[name].bind(c.flows);
          c.flows[name] = async (payload, codec) => {
            writes.push(payload);
            assert.equal(codec, BaboonCodecContext.Compact);
            await f.beforeWrite?.(payload);
            const result = await real(payload, codec).catch(async error => {
              await f.onRefusal?.(error);
              throw error;
            });
            await f.afterWrite?.(payload);
            return result;
          };
        }
        const show = c.tasks.taskShowJson.bind(c.tasks);
        c.tasks.taskShowJson = async args => {
          const result = await show(args);
          return f.afterShow ? f.afterShow(result) : result;
        };
        const context = c.tasks.taskContextJson.bind(c.tasks);
        c.tasks.taskContextJson = async args => {
          await f.beforeContext?.();
          return context(args);
        };
        const status = c.flows.flowStatusJson.bind(c.flows);
        c.flows.flowStatusJson = async args => {
          const result = await status(args);
          return f.afterFlow ? f.afterFlow(result) : result;
        };
        return c;
      } };
      const notices = [];
      const pi = { events, getActiveTools: () => [], appendEntry: (customType, data) => entries.push({ type: "custom", customType, data }) };
      const ctx = { cwd: project, ui: { notify: text => notices.push(text) }, sessionManager: {
        getSessionId: () => id, getBranch: () => entries, getSessionFile: () => f.file,
      } };
      const delivery = new Delivery(dir, id, port, transport);
      const manager = host(pi, ctx, transport, delivery);
      adapters.add(manager);
      return Object.assign(manager, { notices, delivery });
    },
  };
  const feed = {
    watermark: () => journal.length, subscribe: wake => events.on("commit", wake), writing: () => false,
    read(after) {
      if (f.broken) throw new Error("unavailable");
      const nextSeq = Math.min(after + 1, journal.length);
      return { events: journal.slice(after, nextSeq).filter(Boolean), nextSeq, eof: nextSeq === journal.length };
    },
  };
  events.on(channel, request => { for (let n = 0; n < f.feeds; n++) request.respond(feed); });
  f.host = f.open(branch);
  return f;
}

async function refresh(host) {
  await tick();
  await host.command("");
  return host.notices.at(-1);
}

for (const missing of ["task", "flow", "different start"]) {
  test("opt-in does not infer flow ownership from " + missing, async t => {
    const f = await setup(t, 1n);
    if (missing === "task") f.afterShow = ({ task }) => ({ task: task.with({ flowStartEvent: undefined }) });
    else {
      const other = await f.add("Other");
      const flowStartEvent = missing === "flow" ? undefined : (await f.flow(other)).flowStartEvent;
      f.afterFlow = ({ flow }) => ({ flow: flow.with({ flowStartEvent }) });
    }
    await f.host.command(f.link);
    assert.equal(f.branch.length, 0);
    await f.host.command(f.task);
    await admit(f.host, "manual");
    assert.equal(f.branch.length, 1);
    assert.deepEqual(f.reserves, []);
  });
}

test("pre-guard associations and requests cannot be upgraded by restore, retry or a fresh opt-in", async t => {
  const f = await setup(t, 2n);
  await f.host.command(f.link);
  f.afterWrite = () => { throw new TypeError("lost reply"); };
  f.host.message(message(spawn("old")));
  assert((await f.host.toolCall(spawn("old"))).block);
  const [prior] = f.reserves;
  f.afterWrite = undefined;
  await f.stop(f.host);
  delete f.branch.at(-1).data.flowStartEvent;
  const db = new DatabaseSync(join(f.dir, "ori-pony-campaign", "delivery.sqlite"));
  try {
    db.exec("DROP TABLE campaign_flow_links; DROP TABLE campaign_pass_pins");
    const legacy = FlowService.methods.flowpassreserve.In.jsonCodec().encode(BaboonCodecContext.Default, prior);
    delete legacy.ifFlowStartEvent;
    db.prepare("UPDATE campaign_passes SET request=? WHERE key=?").run(JSON.stringify(legacy), prior.key);
  } finally { db.close(); }
  const reopened = f.open(f.branch);
  await reopened.restore();
  reopened.message(message(spawn("unverified")));
  assert((await reopened.toolCall(spawn("unverified"))).block);
  await reopened.command("retry");
  await reopened.command(f.link);
  await reopened.command("retry");
  assert.deepEqual(f.reserves, [prior]);
  assert(reopened.notices.at(-1).includes(prior.key));
  await admit(reopened, "fresh");
  assert.equal(f.reserves.length, 2);
  assert.notEqual(f.reserves[1].key, prior.key);
});

async function copyLedger(from, to) {
  const db = new DatabaseSync(from, { readOnly: true });
  try { await backup(db, to); } finally { db.close(); }
}

function committed(db, key) {
  const ledger = new DatabaseSync(db, { readOnly: true });
  try {
    return ledger.prepare(`SELECT (SELECT count(*) FROM work_events) AS events,
      (SELECT count(*) FROM native_receipts WHERE key=?) AS receipts`).get(key);
  } finally { ledger.close(); }
}

for (const operation of ["reserve", "finish"]) {
  test("a refused " + operation + " replay on a fork retains the original unknown write without starving other retries", async t => {
    const f = await setup(t, 2n);
    const { host, project, client } = f;
    const db = join(project, ".ori", "ledger.db"), fork = join(f.dir, "fork.db"), original = join(f.dir, "original.db");
    const task = await f.add("Original", () => copyLedger(db, fork));
    const fields = { project, task, author };
    await host.command(task + " --passes");
    f.afterWrite = payload => {
      if (payload.outcome || operation === "reserve") throw new TypeError("lost reply");
    };
    async function loseFinish(id) {
      await admit(host, id);
      const key = f.reserves.at(-1).key;
      f.append("agent.spawned", id, { origin: origin(id) });
      f.append("task.terminal", id, { outcome: "succeeded" });
      await until(async () => !(await f.flow(task)).openPasses.some(pass => pass.key === key), "finish committed");
      await refresh(host);
    }
    if (operation === "reserve") {
      const turn = message(spawn("first"));
      host.message(turn);
      assert((await host.toolCall(spawn("first"))).block);
      host.turnEnd(turn);
    } else await loseFinish("first");
    const first = operation === "reserve" ? f.reserves[0] : f.finishes[0];
    f.afterWrite = payload => { if (payload.outcome) throw new TypeError("lost finish reply"); };
    await loseFinish("second");
    const second = f.finishes.at(-1);
    f.afterWrite = undefined;
    f.append("task.facts", "second", { changed: 1 });
    host.capture((binding, sources) => sources.refresh(binding));
    const stored = manager => manager.delivery.db.prepare("SELECT request FROM campaign_passes WHERE key=?").get(first.key)?.request;
    const request = stored(host);
    assert(request);
    await f.stop(host);
    await copyLedger(db, original);
    const reopened = f.open(f.branch);
    await reopened.restore();
    let replacement, refusal;
    f.beforeWrite = async payload => {
      if (payload.key !== first.key) return;
      f.beforeWrite = undefined;
      await copyLedger(fork, db);
      await client.flows.flowStartJson(input(FlowService.methods.flowstart.In, fields));
      await client.flows.flowBudgetAdoptJson(input(FlowService.methods.flowbudgetadopt.In, { ...fields, used: 0n, cap: 2n }));
      if (operation === "finish") {
        const { key, assignment } = f.reserves[0];
        await client.flows.flowPassReserveJson(input(FlowService.methods.flowpassreserve.In, { ...fields, key, assignment }));
      }
      replacement = await f.flow(task);
    };
    f.onRefusal = async error => {
      f.onRefusal = undefined;
      refusal = error.failure?.code;
      await copyLedger(original, db);
    };
    await reopened.command("retry");
    assert.equal(refusal, "conflict");
    assert.equal(replacement.budgetRevision, first.ifRevision);
    assert.notEqual(replacement.flowStartEvent, first.ifFlowStartEvent);
    assert.equal((await f.flow(task)).flowStartEvent, first.ifFlowStartEvent);
    assert.equal(stored(reopened), request);
    assert.deepEqual(f.finishes.filter(r => r.key === second.key), [second, second]);
    assert.equal((await f.logs(task)).length, f.journal.length);
    await f.stop(reopened);
    const restored = f.open(f.branch);
    await restored.restore();
    await restored.command("retry");
    const report = await refresh(restored);
    assert(report.includes(first.key) && !report.includes(second.key) && !report.includes("/ori-campaign retry"), report);
    const writes = operation === "reserve" ? f.reserves : f.finishes;
    assert.deepEqual(writes.filter(r => r.key === first.key), [first, first]);
  });

  test("a fork after final preflight cannot " + operation + " on a replacement flow with equal revisions", async t => {
    const f = await setup(t, 2n);
    const { host, project, client } = f;
    const db = join(project, ".ori", "ledger.db"), fork = join(f.dir, "before-flow.db");
    const task = await f.add("Restored task", () => copyLedger(db, fork));
    const fields = { project, task, author };
    const show = async () => (await client.tasks.taskShowJson(input(TaskService.methods.taskshow.In, { project, task }))).task;
    const original = await show();
    await host.command(task + " --passes");
    let replacement, replacementTask, before;
    f.beforeWrite = async payload => {
      if (!!payload.outcome !== (operation === "finish")) return;
      f.beforeWrite = undefined;
      const published = await f.logs(task);
      await copyLedger(fork, db);
      await client.flows.flowStartJson(input(FlowService.methods.flowstart.In, fields));
      await client.flows.flowBudgetAdoptJson(input(FlowService.methods.flowbudgetadopt.In, { ...fields, used: 0n, cap: 2n }));
      if (operation === "finish") {
        const { key, assignment } = f.reserves[0];
        await client.flows.flowPassReserveJson(input(FlowService.methods.flowpassreserve.In, { ...fields, key, assignment }));
      }
      for (const event of published.toReversed()) await client.tasks.taskLogJson(input(TaskService.methods.tasklog.In,
        { ...fields, text: "Pi run " + JSON.stringify(event) }));
      replacement = await f.flow(task);
      replacementTask = await show();
      before = committed(db, payload.requestKey);
    };
    const turn = message(spawn("fork"));
    host.message(turn);
    const veto = await host.toolCall(spawn("fork"));
    host.turnEnd(turn);
    if (operation === "reserve") assert(veto?.block);
    else {
      assert.equal(veto, undefined);
      f.append("agent.spawned", "run", { origin: origin("fork") });
      f.append("task.terminal", "run", { outcome: "succeeded" });
      host.capture((binding, sources) => sources.refresh(binding));
      await refresh(host);
    }
    const [attempt] = operation === "reserve" ? f.reserves : f.finishes;
    assert(replacement);
    assert.equal(original.createdAt, replacementTask.createdAt);
    assert.equal(attempt.ifRevision, replacement.budgetRevision);
    if (operation === "finish") assert.equal(attempt.ifTaskRevision, replacementTask.revision);
    assert.deepEqual(await show(), replacementTask);
    assert.deepEqual(committed(db, attempt.requestKey), before);
    assert.equal(attempt.ifFlowStartEvent, original.flowStartEvent);
    assert.notEqual(replacement.flowStartEvent, original.flowStartEvent);
    assert.deepEqual(await f.flow(task), replacement);
    await f.stop(host);
    const reopened = f.open(f.branch);
    await reopened.restore();
    reopened.message(message(spawn("stale")));
    assert((await reopened.toolCall(spawn("stale"))).block);
    await reopened.command("retry");
    assert.equal(f.reserves.length, 1);
    await reopened.command(task + " --passes");
    await admit(reopened, "selected");
    assert.equal(f.reserves[1].ifFlowStartEvent, replacement.flowStartEvent);
  });
}

test("a new explicit link cannot repin an unknown reservation on an equally revised flow", async t => {
  const f = await setup(t, 1n);
  const { client, project, host } = f;
  const db = join(project, ".ori", "ledger.db"), fork = join(f.dir, "before-flow.db");
  const task = await f.add("Same creation", () => copyLedger(db, fork));
  const link = task + " --passes";
  await host.command(link);
  f.beforeWrite = () => { throw new TypeError("connection lost"); };
  host.message(message(spawn("prior")));
  assert((await host.toolCall(spawn("prior"))).block);
  await f.stop(host);
  f.beforeWrite = undefined;
  await copyLedger(fork, db);
  await client.flows.flowStartJson(input(FlowService.methods.flowstart.In, { project, task, author }));
  await client.flows.flowBudgetAdoptJson(input(FlowService.methods.flowbudgetadopt.In, { project, task, author, used: 0n, cap: 1n }));
  const current = await f.flow(task);
  assert.equal(current.budgetRevision, f.reserves[0].ifRevision);
  assert.notEqual(current.flowStartEvent, f.reserves[0].ifFlowStartEvent);
  const reopened = f.open(f.branch);
  await reopened.restore();
  await reopened.command(link);
  await reopened.command("retry");
  assert.equal(f.reserves.length, 1);
  assert(reopened.notices.at(-1).includes(f.reserves[0].key));
  assert.deepEqual(await f.flow(task), current);
  await admit(reopened, "fresh");
  assert.equal(f.reserves[1].ifFlowStartEvent, current.flowStartEvent);
});

test("one capped round through a filtered feed · early terminal, nested calls, gated mailbox and late child", async t => {
  const f = await setup(t, 1n);
  const { host, task } = f;
  await host.command(f.link);
  const first = spawn("one");
  const parent = call("root", "delegate", {});
  const nested = call("inner", "wrapper", {}, "root");
  const last = call("last", "send_message", { mode: "task" }, "inner");
  const turn = message(first, parent);
  host.message(turn);
  const committing = Promise.withResolvers(), release = Promise.withResolvers();
  f.afterWrite = async () => { committing.resolve(); await release.promise; };
  let allowed = false;
  const opening = host.toolCall(first).then(v => { allowed = true; return v; });
  await committing.promise;
  assert.equal(allowed, false);
  assert.equal((await f.flow(task)).openPasses.length, 1);
  release.resolve();
  assert.equal(await opening, undefined);
  f.append("agent.spawned", "early", { origin: origin("one") });
  f.append("task.terminal", "early", { outcome: "failed" });
  await refresh(host);
  assert.deepEqual(f.finishes, [], "unsealed despite a terminal");
  assert.equal(await host.toolCall(parent), undefined);
  assert.equal(await host.toolCall(nested), undefined);
  assert.equal(await host.toolCall(last), undefined);
  host.turnEnd(turn);
  await refresh(host);
  assert.deepEqual(f.finishes, [], "unmatched dispatch must not disappear");
  f.append("gate.registered", "gated", { origin: origin("last"), linkedFrom: null });
  f.append("gate.decision", "gated", { decision: "approve" });
  f.append("task.facts", "gated", { changed: 0 });
  await refresh(host);
  assert.deepEqual(f.finishes, [], "review and facts alone are not a terminal");
  f.append("mailbox.accepted", "gated", { origin: origin("last") });
  f.append("task.terminal", "gated", { outcome: "passed" });
  f.journal.push(null);
  f.append("agent.spawned", "nested", { agentId: "b", origin: { from: "a", fromTaskRunId: "gated", requestId: "child" } });
  const status = await refresh(host);
  assert(status.includes("3 assignments") && status.includes("2 terminal"), status);
  assert.deepEqual(f.finishes, []);
  f.append("task.terminal", "nested", { agentId: "b", outcome: "succeeded" });
  await until(async () => !(await f.flow(task)).openPasses.length, "completed the observed tree");
  assert.equal(f.reserves.length, 1);
  assert.equal(f.finishes.length, 1);
  assert.equal(f.finishes[0].key, f.reserves[0].key);
  const event = (await f.flow(task)).flowStartEvent;
  assert(event);
  for (const payload of [f.reserves[0], f.finishes[0]]) assert.equal(payload.ifFlowStartEvent, event);
  for (const outcome of ["passed", "failed", "succeeded"]) assert(f.finishes[0].outcome.includes(outcome));
});

test("reserve refused once, still blocked after a peer relink; note, steer and same-run controls stay free", async t => {
  const f = await setup(t, 0n);
  const { host } = f;
  await host.command(f.link);
  const note = call("note", "send_message", { mode: "note" });
  const steer = call("steer", "send_message", { mode: "steer" });
  const resume = call("same", "manage_gate", { action: "resume_review" });
  const retry = call("new", "manage_gate", { action: "retry_review" });
  host.message(message(note, steer, resume, retry));
  for (const event of [note, steer, resume]) assert.equal(await host.toolCall(event), undefined);
  assert((await host.toolCall(retry)).block);
  assert.deepEqual(f.reserves, []);
  const first = spawn("x"), second = spawn("y");
  host.message(message(first, second));
  assert((await host.toolCall(first)).block);
  assert((await host.toolCall(second)).block);
  assert.equal(f.reserves.length, 1);
  await host.command("retry");
  assert.equal(f.reserves.length, 1);
  host.message(message(first));
  const peer = f.open(f.branch.slice());
  await peer.restore();
  await peer.command(f.task);
  assert((await host.toolCall(first)).block);
  assert.equal(f.reserves.length, 1);
});

test("no opt-in without an existing session or exactly one live feed; lost feed, unknown ancestry and duplicate IDs fail closed", async t => {
  const f = await setup(t, 3n);
  const { host, file } = f;
  f.file = undefined;
  await host.command(f.link);
  f.file = file;
  for (const count of [0, 2]) {
    f.feeds = count;
    await host.command(f.link);
  }
  assert.equal(f.branch.length, 0);
  f.feeds = 1;
  await host.command(f.link);
  for (const [calls, event, count] of [[[spawn("x")], spawn("x", "unknown"), 1],
    [[spawn("x"), spawn("x")], spawn("x"), 1], [[spawn("x")], spawn("x"), 0], [[spawn("x")], spawn("x"), 2]]) {
    f.feeds = count;
    host.message(message(...calls));
    assert((await host.toolCall(event)).block);
  }
  assert.deepEqual(f.reserves, []);
  f.feeds = 1;
  host.delivery.db.exec(`CREATE TEMP TRIGGER fail_intent BEFORE INSERT ON campaign_pass_calls
    BEGIN SELECT RAISE(ABORT,'storage unavailable'); END`);
  host.message(message(spawn("store")));
  assert((await host.toolCall(spawn("store"))).block);
  assert.deepEqual(f.reserves, []);
  await host.command("off");
  host.message(message(spawn("unlinked")));
  assert.equal(await host.toolCall(spawn("unlinked")), undefined);
});

for (const change of ["off", "peer switch", "recreated", "deadline", "paused", "lost feed", "closed pass"]) {
  test("never release after a confirmed reservation and intervening " + change, async t => {
    const f = await setup(t, 1n);
    const { host, task, project, client } = f;
    await host.command(f.link);
    const peer = f.open(f.branch.slice());
    await peer.restore();
    const turn = message(spawn("first"), spawn("second"));
    host.message(turn);
    f.afterWrite = async payload => {
      if (change === "off") await host.command("off");
      if (change === "peer switch") await peer.command(task);
      if (change === "recreated") f.afterShow = ({ task }) => ({ task: task.with({ createdAt: "2030-01-01T00:00:00Z" }) });
      if (change === "deadline") f.afterFlow = ({ flow }) => ({ flow: flow.with({ budget: flow.budget.with({ deadline: "2000-01-01T00:00:00Z" }) }) });
      if (change === "paused") await client.flows.flowPauseJson(input(FlowService.methods.flowpause.In, { project, task, author }));
      if (change === "lost feed") f.feeds = 0;
      if (change === "closed pass") await client.flows.flowPassFinishJson(input(FlowService.methods.flowpassfinish.In,
        { project, task, author, key: payload.key, outcome: "manual reconciliation" }));
    };
    assert((await host.toolCall(spawn("first"))).block);
    assert.equal(f.reserves.length, 1);
    assert((await host.toolCall(spawn("second"))).block);
    host.turnEnd(turn);
    await refresh(host);
    assert.deepEqual(f.finishes, []);
  });
}

test("two managers race one message; replay, duplicate tool ownership and missing seal cannot dispatch or finish", async t => {
  const f = await setup(t, 3n);
  const first = f.host;
  await first.command(f.link);
  const peer = f.open(f.branch.slice());
  await peer.restore();
  const turn = message(spawn("one"), spawn("two"));
  first.message(turn);
  peer.message(turn);
  const replies = await Promise.all([first.toolCall(spawn("one")), peer.toolCall(spawn("one"))]);
  assert.equal(replies.filter(reply => !reply).length, 1);
  const loser = replies[0] ? first : peer;
  loser.turnEnd(turn);
  f.append("agent.spawned", "run", { origin: origin("one") });
  f.append("task.terminal", "run", { outcome: "succeeded" });
  await refresh(first);
  await f.stop(peer);
  await f.stop(first);
  const reopened = f.open(f.branch);
  await reopened.restore();
  reopened.message(turn);
  assert((await reopened.toolCall(spawn("one"))).block);
  reopened.message(message(spawn("two")));
  assert((await reopened.toolCall(spawn("two"))).block);
  await reopened.command("retry");
  assert.equal(f.reserves.length, 1);
  assert.equal(f.finishes.length, 0);
  assert.equal((await f.flow(f.task)).openPasses.length, 1);
});

for (const lost of ["reserve", "finish"]) {
  test("lost " + lost + " response · held across restart, off and bare link; only exact explicit retry on original identity", async t => {
    const f = await setup(t, 2n);
    const { host, task } = f;
    const other = await f.add("Independent");
    await host.command(f.link);
    f.afterWrite = async payload => {
      if (payload.outcome ? lost === "finish" : lost === "reserve") throw new TypeError("reply lost");
    };
    const turn = message(spawn("one"));
    host.message(turn);
    const result = await host.toolCall(spawn("one"));
    assert.equal(!!result?.block, lost === "reserve");
    host.turnEnd(turn);
    if (lost === "finish") {
      f.append("agent.spawned", "run", { origin: origin("one") });
      f.append("task.terminal", "run", { outcome: "succeeded" });
      await until(async () => !(await f.flow(task)).openPasses.length, "missing finish response");
    }
    const writes = lost === "finish" ? f.finishes : f.reserves;
    await refresh(host);
    await f.stop(host);
    f.afterWrite = undefined;
    const reopened = f.open(f.branch);
    await reopened.restore();
    await refresh(reopened);
    await reopened.command("off");
    await reopened.command(other + " --passes");
    await reopened.command("retry");
    await reopened.command(task);
    await reopened.command("retry");
    f.afterShow = ({ task }) => ({ task: task.with({ createdAt: "2030-01-01T00:00:00Z" }) });
    await reopened.command(f.link);
    await reopened.command("retry");
    assert.equal(writes.length, 1);
    f.afterShow = undefined;
    await reopened.command(f.link);
    await reopened.command("retry");
    await reopened.command("retry");
    assert.equal(writes.length, 2);
    assert.deepEqual(writes[0], writes[1]);
    reopened.message(turn);
    assert((await reopened.toolCall(spawn("one"))).block);
    assert.equal((await f.flow(task)).budget.used, 1n);
    assert.equal((await f.flow(other)).budget.used, 0n);
    assert.equal((await f.flow(task)).openPasses.length, lost === "finish" ? 0 : 1);
  });
}

test("a stale unconfirmed finish stays held without starving an eligible retry or queued evidence", async t => {
  const f = await setup(t, 2n);
  const { host, project, task, client } = f;
  await host.command(f.link);
  f.afterWrite = payload => { if (payload.outcome) throw new TypeError("finish reply lost"); };
  async function loseFinish(id) {
    await admit(host, id);
    f.append("agent.spawned", id, { origin: origin(id) });
    f.append("task.terminal", id, { outcome: "succeeded" });
    await until(async () => !(await f.flow(task)).openPasses.length, "committed finish " + id);
    await refresh(host);
  }
  await loseFinish("prior");
  await client.flows.flowPauseJson(input(FlowService.methods.flowpause.In, { project, task, author }));
  await client.flows.flowResumeJson(input(FlowService.methods.flowresume.In, { project, task, author }));
  await loseFinish("current");
  f.afterWrite = undefined;
  const [prior, current] = f.finishes;
  f.append("task.facts", "current", { changed: 2 });
  host.capture((binding, sources) => sources.refresh(binding));
  await f.stop(host);
  const reopened = f.open(f.branch);
  await reopened.restore();
  f.afterFlow = () => { throw new TypeError("connection lost"); };
  await reopened.command("retry");
  assert.deepEqual(f.finishes, [prior, current]);
  assert(reopened.delivery.pending().length);
  f.afterFlow = undefined;
  await reopened.command("retry");
  await reopened.command("retry");
  assert.deepEqual(f.finishes, [prior, current, current]);
  assert.equal((await f.logs(task)).length, f.journal.length);
  const report = reopened.notices.at(-1);
  assert(report.includes(prior.key) && !report.includes(current.key), report);
  assert(!report.includes("/ori-campaign retry"), report);
});

test("late facts and retry after off stay on a completed pass; skip the disabled interval", async t => {
  const f = await setup(t, 2n);
  const { host, task } = f;
  const other = await f.add("Other");
  await host.command(f.link);
  const turn = message(spawn("one"));
  host.message(turn);
  assert.equal(await host.toolCall(spawn("one")), undefined);
  host.turnEnd(turn);
  f.append("agent.spawned", "prior", { origin: origin("one") });
  f.append("task.terminal", "prior", { outcome: "failed" });
  await until(async () => (await f.logs(task)).length === 2, "original logs delivered");
  await host.command("off");
  f.append("task.facts", "prior", { changed: 10 });
  await host.command(other + " --passes");
  f.append("task.facts", "prior", { changed: 4 });
  f.append("gate.registered", "retry", { linkedFrom: "prior", origin: null });
  f.append("task.terminal", "retry", { outcome: "passed" });
  const status = await refresh(host);
  assert(status.includes(task) && status.includes(f.reserves[0].key), status);
  assert.deepEqual(await f.logs(other), []);
  assert.equal((await f.logs(task)).length, 2);
  await host.command(f.link);
  await host.command("retry");
  const records = await f.logs(task);
  assert.deepEqual(records.map(e => e.seq).sort(), [1, 2, 4, 5, 6]);
  assert.equal(f.finishes.length, 1);
  assert.equal(f.reserves.length, 1);
});

for (const recovery of ["off", "reselect"]) {
  test("a recreated root holds dispatch across restore until explicit " + recovery, async t => {
    const f = await setup(t, 1n);
    await f.host.command(f.link);
    await f.stop(f.host);
    f.afterShow = ({ task }) => ({ task: task.with({ createdAt: "2030-01-01T00:00:00Z" }) });
    const event = spawn("first");
    const stale = f.open(f.branch);
    await stale.restore();
    stale.message(message(event));
    assert((await stale.toolCall(event)).block);
    await f.stop(stale);
    const unrelated = f.open([], "another-session");
    await unrelated.restore();
    unrelated.message(message(event));
    assert.equal(await unrelated.toolCall(event), undefined);
    const restored = f.open(f.branch);
    await restored.restore();
    restored.message(message(event));
    assert((await restored.toolCall(event)).block);
    restored.turnEnd(message(event));
    await restored.command(recovery === "off" ? "off" : f.task);
    restored.message(message(event));
    assert.equal(await restored.toolCall(event), undefined);
    assert.deepEqual(f.reserves, []);
  });
}

test("a descendant arriving during finish preflight and a broken page both stop settlement", async t => {
  const f = await setup(t, 1n);
  const { host, task } = f;
  await host.command(f.link);
  const turn = message(spawn("dispatch"));
  host.message(turn);
  assert.equal(await host.toolCall(spawn("dispatch")), undefined);
  host.turnEnd(turn);
  const began = Promise.withResolvers(), resume = Promise.withResolvers();
  f.afterFlow = async result => { began.resolve(); await resume.promise; return result; };
  f.append("agent.spawned", "run", { origin: origin("dispatch") });
  f.append("task.terminal", "run", { outcome: "succeeded" });
  await began.promise;
  f.append("gate.registered", "retry", { linkedFrom: "run", origin: null });
  resume.resolve();
  await refresh(host);
  assert.deepEqual(f.finishes, []);
  f.broken = true;
  f.append("task.terminal", "retry", { outcome: "failed" });
  await refresh(host);
  assert.deepEqual(f.finishes, []);
  f.broken = false;
  await refresh(host);
  await until(async () => !(await f.flow(task)).openPasses.length, "recovered the interrupted page");
  assert.equal(f.finishes.length, 1);
  assert(f.finishes[0].outcome.includes("failed"));
});

test("a confirmed finish conflict holds the pass instead of silently rebasing the request", async t => {
  const f = await setup(t, 1n);
  const { host, task, project, client } = f;
  await host.command(f.link);
  const turn = message(spawn("dispatch"));
  host.message(turn);
  assert.equal(await host.toolCall(spawn("dispatch")), undefined);
  host.turnEnd(turn);
  f.beforeWrite = async () => {
    f.beforeWrite = undefined;
    await client.tasks.taskNoteJson(input(TaskService.methods.tasknote.In, { project, task, author, text: "Concurrent edit" }));
  };
  f.append("agent.spawned", "run", { origin: origin("dispatch") });
  f.append("task.terminal", "run", { outcome: "succeeded" });
  await until(() => f.finishes.length === 1, "attempted guarded finish");
  await host.command("retry");
  await refresh(host);
  assert.equal(f.finishes.length, 1);
  assert.equal((await f.flow(task)).openPasses.length, 1);
});

async function reserveManual(f, assignment) {
  await f.client.flows.flowPassReserveJson(input(FlowService.methods.flowpassreserve.In,
    { project: f.project, task: f.task, author, key: "manual", assignment }));
}

async function closeManual(f, key) {
  await f.client.flows.flowPassFinishJson(input(FlowService.methods.flowpassfinish.In,
    { project: f.project, task: f.task, author, key, outcome: "owner intervention" }));
}

async function admit(host, id) {
  const turn = message(spawn(id));
  host.message(turn);
  assert.equal(await host.toolCall(spawn(id)), undefined);
  host.turnEnd(turn);
}

for (const change of ["pause", "finish"]) {
  test("recheck the reservation after a concurrent " + change + " during task validation", async t => {
    const f = await setup(t, 1n);
    await f.host.command(f.link);
    f.afterWrite = ({ key }) => {
      f.afterShow = async result => {
        f.afterShow = undefined;
        if (change === "finish") await closeManual(f, key);
        else await f.client.flows.flowPauseJson(input(FlowService.methods.flowpause.In,
          { project: f.project, task: f.task, author }));
        return result;
      };
    };
    f.host.message(message(spawn("dispatch")));
    assert.equal((await f.host.toolCall(spawn("dispatch")))?.block, true);
    assert.equal(f.reserves.length, 1);
    const flow = await f.flow(f.task);
    if (change === "finish") assert.equal(flow.budget.open, 0n);
    else assert.equal(flow.state, "paused");
  });
}

test("a manually finished pass does not starve later settlement or original evidence across retry", async t => {
  const f = await setup(t, 2n);
  await f.host.command(f.link);
  await admit(f.host, "one");
  await admit(f.host, "two");
  await closeManual(f, f.reserves[0].key);
  for (const id of ["one", "two"]) {
    f.append("agent.spawned", id, { origin: origin(id) });
    f.append("task.terminal", id, { outcome: "succeeded" });
  }
  for (const _ of f.journal) await refresh(f.host);
  assert.deepEqual(f.finishes.map(r => r.key), [f.reserves[1].key]);
  assert.equal((await f.logs(f.task)).length, f.journal.length);
  assert((await refresh(f.host)).includes(f.reserves[0].key));
  f.append("task.facts", "two", { changed: 1 });
  f.host.capture((binding, sources) => sources.refresh(binding));
  await f.stop(f.host);
  const reopened = f.open(f.branch);
  await reopened.restore();
  assert.equal(reopened.delivery.pending()[0].count, 1);
  await reopened.command("retry");
  assert.equal((await f.logs(f.task)).length, f.journal.length);
  assert.equal(f.finishes.length, 1);
});

for (const change of ["enable", "switch", "off", "evidence only"]) {
  test("dispatch follows the generated prompt's accounting through " + change, async t => {
    const f = await setup(t, 2n);
    const { host } = f;
    const other = await f.add("Unrelated");
    const manual = change === "enable" || change === "evidence only";
    await host.command(manual ? f.task : f.link);
    const prompt = () => host.before({ systemPromptOptions: { sections: {} } });
    await prompt();
    if (change === "enable") await reserveManual(f, "manual round");
    await host.command(change === "enable" ? f.link : change === "switch" ? other + " --passes" : change === "off" ? "off" : other);
    const turn = message(spawn("draft"));
    host.message(turn);
    assert.equal(!!(await host.toolCall(spawn("draft")))?.block, change !== "evidence only");
    host.turnEnd(turn);
    assert.deepEqual(f.reserves, []);
    await prompt();
    await admit(host, "fresh");
    const expected = change === "enable" ? [f.task] : change === "switch" ? [other] : [];
    assert.deepEqual(f.reserves.map(r => r.task), expected);
  });
}

test("hydrate large open-pass arrays for admission, prompt, status and settlement", async t => {
  const f = await setup(t, 2n);
  await reserveManual(f, "x".repeat(5 * 1024));
  assert((await f.flow(f.task)).continuations?.some(part => part.field === "/open_passes"));
  await f.host.command(f.link);
  await admit(f.host, "second");
  const prompt = { sections: {} };
  await f.host.before({ systemPromptOptions: prompt });
  const data = JSON.parse(prompt.sections["ori-pony-campaign"].split("\n").at(-1));
  assert.deepEqual(data.openPasses, ["manual", f.reserves[0].key]);
  assert((await refresh(f.host)).includes("2 open"));
  f.append("agent.spawned", "run", { origin: origin("second") });
  f.append("task.terminal", "run", { outcome: "failed" });
  await f.host.command("retry");
  await refresh(f.host);
  assert.deepEqual(f.finishes.map(r => r.key), [f.reserves[0].key]);
  assert.equal((await f.flow(f.task)).budget.open, 1n);
});

test("a gate retry on an untracked predecessor cannot interrupt an unrelated linked pass", async t => {
  const f = await setup(t, 1n);
  f.append("agent.spawned", "old", { origin: origin("old") });
  await f.host.command(f.link);
  await admit(f.host, "current");
  f.append("agent.spawned", "tracked", { origin: origin("current") });
  f.append("gate.registered", "other", { linkedFrom: "old", origin: null });
  f.append("task.terminal", "tracked", { outcome: "succeeded" });
  for (const _ of f.journal) await refresh(f.host);
  assert.deepEqual(f.finishes.map(r => r.key), [f.reserves[0].key]);
  assert((await f.logs(f.task)).every(entry => entry.taskRunId === "tracked"));
});

test("status refreshes the live pinned flow after reviewer reads and retires a changed pin", async t => {
  const f = await setup(t, 2n);
  await f.host.command(f.link);
  f.beforeContext = async () => {
    f.beforeContext = undefined;
    await reserveManual(f, "newly open");
  };
  await f.host.command("");
  const status = f.host.notices.at(-1);
  assert(status.includes("1/2r") && status.includes("1 open"), status);
  f.beforeContext = () => {
    f.beforeContext = undefined;
    f.afterFlow = ({ flow }) => ({ flow: flow.with({ flowStartEvent: undefined }) });
  };
  await f.host.command("--revision current --authors 3");
  f.afterFlow = undefined;
  f.host.message(message(spawn("after-change")));
  assert((await f.host.toolCall(spawn("after-change")))?.block);
  assert.deepEqual(f.reserves, []);
});

test("a status read delayed across a peer switch does not publish the retired binding", async t => {
  const f = await setup(t, 1n);
  const { host } = f;
  const other = await f.add("Other");
  await host.command(f.link);
  const peer = f.open(f.branch.slice());
  await peer.restore();
  const began = Promise.withResolvers(), resume = Promise.withResolvers();
  f.afterFlow = async result => { began.resolve(); await resume.promise; return result; };
  const notices = host.notices.length;
  const reading = host.command("");
  await began.promise;
  await peer.command(other);
  resume.resolve();
  await reading;
  assert.deepEqual(host.notices.slice(notices), []);
});
