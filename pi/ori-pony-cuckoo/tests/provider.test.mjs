import assert from "node:assert/strict";
import { EventEmitter } from "node:events";
import test from "node:test";
import { setImmediate as settle } from "node:timers/promises";
import { until } from "../../tests/fixture.mjs";
import provider from "../dist/index.js";

const root = "/example/work";
const cwd = root + "/src";
const sessionId = "one";
const noFlows = { heading: "Flows · partial", lines: ["No flows observed"] };

function task(id, status) {
  return { project: root, id, status, title: "Title " + id, type: "task", revision: 1, tags: [], archived: false,
    hasChildren: false, childDone: 0, childTotal: 0, needsInput: false, context: false };
}

function decision(id, parent) {
  return { ...task(id, "planned"), type: "decision", parent, root: { id: parent ?? id, title: "Root" },
    descTruncated: false, optionPreviews: [], optionsTotal: 0, freeResponse: true, ancestorHistorical: false,
    answerTruncated: false };
}

function host(t) {
  const oldPort = process.env.ORI_PORT;
  process.env.ORI_PORT = "65531";
  const lifecycle = new EventEmitter();
  const events = new EventEmitter();
  const streams = [];
  const requests = [];
  const state = {
    root, registered: true, generation: 1,
    tasks: () => ({ items: [] }),
    decisions: () => ({ items: [] }),
    flowList: () => ({ items: [] }),
  };
  t.mock.method(globalThis, "fetch", async (url, { signal, body }) => {
    const method = new URL(url).pathname.split("/").at(-1);
    const input = body && JSON.parse(body);
    requests.push({ method, input, signal });
    if (method === "streams") return Response.json({ events: "/events" });
    if (method === "events") {
      return new Response(new ReadableStream({
        start(controller) {
          streams.push(controller);
          signal.addEventListener("abort", () => controller.error(signal.reason), { once: true });
        },
      }), { headers: { "Content-Type": "text/event-stream" } });
    }
    if (method === "projectResolve") return Response.json({ root: state.root, registered: state.registered });
    const read = method === "taskList" ? state.tasks : method === "taskDecisions" ? state.decisions : state[method];
    const output = await read(input);
    if (output instanceof Response) return output;
    return Response.json({ project: input.project, generation: state.generation, unavailable: [], ...output });
  });
  provider({
    on: lifecycle.on.bind(lifecycle),
    events: { on(channel, listen) {
      events.on(channel, listen);
      return () => events.off(channel, listen);
    } },
  });
  function stop() {
    lifecycle.emit("session_shutdown");
  }
  t.after(() => {
    stop();
    if (oldPort === undefined) delete process.env.ORI_PORT;
    else process.env.ORI_PORT = oldPort;
  });
  function emit(event, value) {
    streams.at(-1).enqueue(Buffer.from("event: " + event + "\ndata: " + JSON.stringify(value) + "\n\n"));
  }
  return {
    state, streams, requests, stop,
    start(mode, id) {
      let disposed = false;
      lifecycle.emit("session_start", {}, {
        mode,
        get cwd() {
          if (disposed) throw new Error("This extension ctx is stale after session replacement or reload.");
          return cwd;
        },
        sessionManager: { getSessionId: () => id },
      });
      return () => { disposed = true; };
    },
    open(directory, id) {
      let source;
      events.emit("ponygirls-cuckoo:project:v1", { cwd: directory, sessionId: id, accept(value) { source = value; } });
      return source;
    },
    async connect(count) {
      await until(() => streams.length === count, "Ori subscription");
      emit("snapshot", { projects: [{ project: state.root, generation: state.generation }] });
    },
    change() {
      emit("change", { project: state.root, generation: ++state.generation });
    },
  };
}

test("SDK disposal revokes the source before a queued stream change can refresh it", async t => {
  const h = host(t);
  const dispose = h.start("tui", sessionId);
  const source = h.open(cwd, sessionId);
  await h.connect(1);
  await until(() => source.read(), "first snapshot");
  const changed = t.mock.fn();
  source.subscribe(changed);
  const stream = h.requests.find(r => r.method === "events");
  const before = h.requests.length;
  h.change();
  dispose();
  await until(() => stream.signal.aborted || h.requests.length !== before, "queued change processed");
  assert.deepEqual(h.requests.slice(before).map(r => r.method), []);
  assert(stream.signal.aborted);
  assert.equal(h.open(cwd, sessionId), undefined);
  assert.equal(source.read(), undefined);
  h.stop();
  assert.equal(changed.mock.callCount(), 0);
});

test("SDK disposal immediately hides the cached snapshot and rejects new requests", async t => {
  const h = host(t);
  const dispose = h.start("tui", sessionId);
  const source = h.open(cwd, sessionId);
  await h.connect(1);
  await until(() => source.read(), "first snapshot");
  const before = h.requests.length;
  dispose();
  assert.equal(source.read(), undefined);
  assert.equal(h.open(cwd, sessionId), undefined);
  assert.equal(h.requests.length, before);
});

test("SDK disposal during a page prevents further requests and publication", async t => {
  const h = host(t);
  const dispose = h.start("tui", sessionId);
  const source = h.open(cwd, sessionId);
  const changed = t.mock.fn();
  source.subscribe(changed);
  const pending = Promise.withResolvers();
  h.state.tasks = ({ cursor }) => cursor ? { items: [] } : pending.promise;
  await h.connect(1);
  await until(() => h.requests.some(r => r.method === "taskList"), "pending page");
  const before = h.requests.length;
  dispose();
  pending.resolve({ items: [], nextCursor: "more" });
  await settle();
  assert.deepEqual(h.requests.slice(before).map(r => r.method), []);
  assert.equal(changed.mock.callCount(), 0);
  assert.equal(source.read(), undefined);
  assert(h.requests.find(r => r.method === "events").signal.aborted);
});

test("a response delivered after SDK disposal cannot notify the old pane", async t => {
  const h = host(t);
  const dispose = h.start("tui", sessionId);
  const source = h.open(cwd, sessionId);
  const changed = t.mock.fn();
  source.subscribe(changed);
  const pending = Promise.withResolvers();
  h.state.tasks = () => pending.promise;
  await h.connect(1);
  await until(() => h.requests.some(r => r.method === "taskList"), "pending page");
  dispose();
  pending.resolve({ items: [] });
  await settle();
  assert.equal(changed.mock.callCount(), 0);
  assert.equal(source.read(), undefined);
});

test("SDK disposal closes even a quiet stream without a UI read or shutdown", async t => {
  const h = host(t);
  const dispose = h.start("tui", sessionId);
  const source = h.open(cwd, sessionId);
  await h.connect(1);
  await until(() => source.read(), "first snapshot");
  const stream = h.requests.find(r => r.method === "events");
  dispose();
  await until(() => stream.signal.aborted, "quiet subscription must end");
  assert.equal(source.read(), undefined);
});

test("read failure marks the previous complete snapshot stale and retries on a quiet stream", async t => {
  const h = host(t);
  h.start("tui", sessionId);
  const source = h.open(cwd, sessionId);
  await h.connect(1);
  await until(() => source.read(), "initial empty snapshot");
  let attempts = 0;
  h.state.tasks = () => ++attempts === 1 ? new Response("offline", { status: 503 }) : { items: [task("T-1", "planned")] };
  h.change();
  await until(() => source.read().stale, "stale snapshot");
  assert.deepEqual(source.read().sections, []);
  await until(() => attempts === 2, "expected a retry without a second change event");
  await until(() => !source.read().stale, "successful retry");
  assert.deepEqual(source.read().sections, [{ heading: "Tasks", lines: ["T-1 PLANNED Title T-1"] }, noFlows]);
  assert.equal(source.read().counts, "1 task · 0 decisions");
});

test("only the matching TUI session gets the current root tasks and all open decisions across pages", async t => {
  const h = host(t);
  h.start("rpc", sessionId);
  assert.equal(h.open(cwd, sessionId), undefined);
  assert.equal(h.requests.length, 0);
  h.start("tui", sessionId);
  assert.equal(h.open(cwd, "two"), undefined);
  assert.equal(h.open(root, sessionId), undefined);
  const source = h.open(cwd, sessionId);
  assert.equal(source.read(), undefined);
  const changed = t.mock.fn();
  const off = source.subscribe(changed);
  const q = decision("Q-2", undefined);
  h.state.tasks = ({ cursor }) => cursor
    ? { items: [task("T-6", "paused"), task("T-3", "blocked"), { ...task("T-4", "planned"), parent: "Q-2" }] }
    : { items: [q, task("T-5", "in-progress"), task("T-10", "blocked"), task("T-1", "closed"),
      task("T-7", "planned")], nextCursor: "more roots" };
  h.state.decisions = ({ cursor }) => cursor
    ? { items: [q] }
    : { items: [decision("Q-12", "T-4")], nextCursor: "more questions" };
  await h.connect(1);
  await until(() => source.read()?.sections.length === 3, "complete snapshot");
  assert.equal(changed.mock.callCount(), 2);
  assert.deepEqual(source.read(), {
    label: "ori", title: "Ori · work", summary: "work", counts: "6 tasks · 2 decisions", stale: false,
    sections: [
      { heading: "Decisions", lines: ["Q-2 DECISION Title Q-2", "Q-12 DECISION Title Q-12"] },
      { heading: "Tasks", lines: ["T-3 BLOCKED Title T-3", "T-10 BLOCKED Title T-10", "T-5 IN-PROGRESS Title T-5",
        "T-7 PLANNED Title T-7", "T-6 PAUSED Title T-6", "T-1 CLOSED Title T-1"] },
      noFlows,
    ],
  });
  const inputs = method => h.requests.filter(request => request.method === method).map(request => request.input);
  assert.deepEqual(inputs("projectResolve"), [{ directory: cwd }]);
  assert.deepEqual(inputs("taskList").map(r => [r.project, r.root, r.view, r.excludeDecisions, r.cursor]), [
    [root, true, "current", null, null], [root, true, "current", null, "more roots"],
  ]);
  assert.deepEqual(inputs("taskDecisions").map(r => [r.project, r.state, r.task, r.cursor]), [
    [root, "open", null, null], [root, "open", null, "more questions"],
  ]);
  off();
  h.state.registered = false;
  h.change();
  await until(() => !source.read(), "unbound source");
  assert.equal(changed.mock.callCount(), 2);
  assert.equal(inputs("taskList").length, 2);
  assert.equal(inputs("taskDecisions").length, 2);
});

test("coalesced changes cancel obsolete reads, even when the old response arrives after a rebind", async t => {
  const h = host(t);
  h.start("tui", sessionId);
  const source = h.open(cwd, sessionId);
  await h.connect(1);
  await until(() => source.read(), "first scope");
  const delayed = Promise.withResolvers();
  h.state.tasks = () => delayed.promise;
  h.change();
  const reads = () => h.requests.filter(r => r.method === "taskList");
  await until(() => reads().length === 2, "pending read");
  h.state.root = cwd;
  const next = Promise.withResolvers();
  h.state.tasks = () => next.promise;
  h.change();
  h.change();
  await until(() => reads().length === 3, "rebound read");
  assert.equal(source.read(), undefined);
  assert.equal(reads()[1].signal.aborted, true);
  next.resolve({ items: [{ ...task("B-T-1", "planned"), project: cwd }] });
  await until(() => source.read()?.summary === "src", "second scope");
  delayed.resolve({ items: [task("A-T-1", "planned")] });
  await settle();
  assert.deepEqual(source.read().sections, [{ heading: "Tasks", lines: ["B-T-1 PLANNED Title B-T-1"] }, noFlows]);
  assert.equal(reads().length, 3);
  h.start("tui", "two");
  assert.equal(source.read(), undefined);
  assert.equal(h.open(cwd, sessionId), undefined);
  const replacement = h.open(cwd, "two");
  assert.notEqual(replacement, source);
  assert.equal(replacement.read(), undefined);
  await h.connect(2);
  await until(() => replacement.read(), "replacement");
  const closed = t.mock.fn();
  replacement.subscribe(closed);
  h.stop();
  h.stop();
  assert.equal(closed.mock.callCount(), 1);
  assert.equal(h.open(cwd, "two"), undefined);
  assert.equal(replacement.read(), undefined);
  assert(h.requests.filter(r => r.method === "events").every(r => r.signal.aborted));
});

function running(h) {
  const taskId = "T-1";
  const since = new Date(Date.now() - 60_000).toISOString();
  const flow = { state: "running", revision: 2, since };
  h.state.tasks = () => ({ items: [task(taskId, "planned")] });
  h.state.flowList = () => ({ items: [{ ...flow, taskId, title: "T", ancestors: [], ancestorsOmitted: 0 }] });
  h.state.taskContext = () => ({
    task: { ...task(taskId, "planned"), historical: false, rootId: taskId, reasonTruncated: false },
    flow: { ...flow, budgetRoot: taskId, budgetRevision: 3, budget: { adopted: 0, used: 1, open: 1 } },
    decisions: [], blockers: [], findings: [], evidence: [], historyCursor: "current",
    openPasses: [{ key: "p", round: 1, assignment: "Look", assignmentTruncated: false, keyTruncated: false }],
  });
  h.state.taskHistory = () => ({ taskId, events: [
    { id: 2, taskId, recordedAt: since, type: "flow_pass_reserve", payload: { Pass: { key: "p", round: 1, assignment: "Look" } } },
    { id: 1, taskId, recordedAt: since, type: "flow_start", payload: { FlowChange: { instance: 1, previousState: "absent", state: "running" } } },
  ] });
}

test("decisions and tasks publish before slow history; refresh keeps observations until replacement", async t => {
  const h = host(t);
  running(h);
  h.state.decisions = () => ({ items: [decision("Q-2", "T-1")] });
  const history = h.state.taskHistory();
  const slow = Promise.withResolvers();
  h.state.taskHistory = () => slow.promise;
  h.start("tui", sessionId);
  const source = h.open(cwd, sessionId);
  const snapshots = [];
  source.subscribe(() => snapshots.push(source.read()));
  const reads = () => h.requests.filter(r => r.method === "taskHistory");
  await h.connect(1);
  await until(() => reads().length === 1, "history in flight");
  assert.deepEqual(source.read()?.sections, [
    { heading: "Decisions", lines: ["Q-2 DECISION Title Q-2"] },
    { heading: "Tasks", lines: ["T-1 PLANNED Title T-1"] },
  ]);
  slow.resolve(history);
  await until(() => source.read()?.sections.length === 3, "enriched snapshot");
  const shown = source.read();
  const next = Promise.withResolvers();
  h.state.taskHistory = () => next.promise;
  h.open(cwd, sessionId);
  await until(() => reads().length === 2, "same-project redraw");
  assert.equal(source.read(), shown);
  assert.equal(snapshots.length, 2);
  h.state.registered = false;
  h.change();
  await until(() => !source.read(), "released project");
  next.resolve(history);
  await settle();
  assert.equal(source.read(), undefined);
});

test("a delayed pinned history does not extend open activity past a finish awaiting notification", async t => {
  const minute = 60_000;
  const cutoff = new Date(2026, 2, 9, 14, 30).getTime();
  t.mock.timers.enable({ apis: ["Date"], now: cutoff });
  const h = host(t);
  running(h);
  const pinned = h.state.taskHistory();
  const held = Promise.withResolvers();
  h.state.taskHistory = () => held.promise;
  h.start("tui", sessionId);
  const source = h.open(cwd, sessionId);
  await h.connect(1);
  await until(() => h.requests.some(r => r.method === "taskHistory" && r.input.cursor === "current"), "pinned history");

  t.mock.timers.setTime(cutoff + minute);
  const context = h.state.taskContext();
  context.openPasses = [];
  context.flow.budget.open = 0;
  context.flow.budgetRevision++;
  context.historyCursor = "finished";
  h.state.taskContext = () => context;
  const finish = { id: 3, taskId: pinned.taskId, recordedAt: new Date().toISOString(), type: "flow_pass_finish",
    payload: { Pass: { ...pinned.events[0].payload.Pass, outcome: "Done" } } };
  h.state.taskHistory = () => ({ taskId: pinned.taskId, events: [finish, ...pinned.events] });
  t.mock.timers.setTime(cutoff + 10 * minute);
  held.resolve(pinned);
  await until(() => source.read()?.sections.length === 2, "delivered old observation");
  const prior = source.read().sections.at(-1);
  assert.match(prior.lines.join("\n"), /1 open.*Elapsed 1m .*Pass activity 1m /s);
  assert.match(prior.heading, /observed 14:30/);

  h.change();
  await until(() => source.read()?.sections.at(-1).lines[0].endsWith("0 open"), "finish notification");
  const refreshed = source.read().sections.at(-1);
  assert.match(refreshed.heading, /observed 14:40/);
  assert.match(refreshed.lines.join("\n"), /Elapsed 11m .*Pass activity 2m /s);
});

test("disconnect aborts flow pagination and freezes elapsed and open-pass activity", async t => {
  const h = host(t);
  running(h);
  h.start("tui", sessionId);
  const source = h.open(cwd, sessionId);
  await h.connect(1);
  await until(() => source.read()?.sections.length === 2, "active flow");
  const before = source.read();
  assert.match(before.sections.at(-1).lines.join("\n"), /Elapsed 1m.*\nPass activity 1m/);
  const pending = Promise.withResolvers();
  h.state.taskHistory = () => pending.promise;
  h.change();
  const reads = () => h.requests.filter(r => r.method === "taskHistory");
  await until(() => reads().length === 2, "pending history");
  h.streams[0].close();
  await until(() => reads().at(-1).signal.aborted, "cancelled history");
  pending.resolve({ taskId: "T-1", events: [], nextCursor: "obsolete" });
  await settle();
  assert.equal(reads().length, 2);
  assert.deepEqual(source.read(), { ...before, stale: true });
});

test("disconnect keeps a stale snapshot until the stream reconnects", async t => {
  const h = host(t);
  h.start("tui", sessionId);
  const source = h.open(cwd, sessionId);
  h.state.tasks = () => ({ items: [task("T-1", "planned")] });
  await h.connect(1);
  await until(() => source.read(), "first snapshot");
  const before = source.read();
  h.streams[0].close();
  await until(() => source.read().stale, "offline");
  assert.deepEqual(source.read(), { ...before, stale: true });
  h.state.tasks = () => ({ items: [] });
  await h.connect(2);
  await until(() => !source.read().stale, "reconnected");
  assert.deepEqual(source.read().sections, []);
});

test("a generation change between lists cannot publish half a snapshot", async t => {
  const h = host(t);
  h.start("tui", sessionId);
  const source = h.open(cwd, sessionId);
  let attempts = 0;
  h.state.tasks = () => ++attempts === 1
    ? { generation: 0, items: [task("T-1", "planned")] }
    : { items: [] };
  const snapshots = [];
  source.subscribe(() => snapshots.push(source.read()));
  await h.connect(1);
  await until(() => source.read(), "matching generations");
  assert.deepEqual(snapshots, [{ label: "ori", title: "Ori · work", summary: "work",
    counts: "0 tasks · 0 decisions", stale: false, sections: [] }]);
});
