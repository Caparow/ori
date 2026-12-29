import assert from "node:assert/strict";
import { EventEmitter } from "node:events";
import test from "node:test";
import { setImmediate as settle } from "node:timers/promises";
import { until } from "../../tests/fixture.mjs";
import provider from "../dist/index.js";

const root = "/example/work";
const cwd = root + "/src";
const sessionId = "one";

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
    const output = method === "taskList" ? await state.tasks(input) : await state.decisions(input);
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
  assert.deepEqual(source.read().sections, [{ heading: "Tasks", lines: ["T-1 PLANNED Title T-1"] }]);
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
  await until(() => source.read(), "complete snapshot");
  assert.equal(changed.mock.callCount(), 1);
  assert.deepEqual(source.read(), {
    label: "ori", title: "Ori · work", summary: "work", counts: "6 tasks · 2 decisions", stale: false,
    sections: [
      { heading: "Decisions", lines: ["Q-2 DECISION Title Q-2", "Q-12 DECISION Title Q-12"] },
      { heading: "Tasks", lines: ["T-3 BLOCKED Title T-3", "T-10 BLOCKED Title T-10", "T-5 IN-PROGRESS Title T-5",
        "T-7 PLANNED Title T-7", "T-6 PAUSED Title T-6", "T-1 CLOSED Title T-1"] },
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
  assert.equal(changed.mock.callCount(), 1);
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
  assert.deepEqual(source.read().sections, [{ heading: "Tasks", lines: ["B-T-1 PLANNED Title B-T-1"] }]);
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
