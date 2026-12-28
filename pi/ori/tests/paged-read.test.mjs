import assert from "node:assert/strict";
import test from "node:test";
import { setImmediate as settle } from "node:timers/promises";
import { READ_RETRY_MS } from "ori-api";
import { PagedRead, selectionAfter } from "../dist/ui/paging.js";

const TRANSIENT = new DOMException("Timeout", "TimeoutError");
const pages = { tasks: { items: [], loaded: 1 } };

// A read whose requests stay open until the test settles them.
function harness() {
  const state = { online: true, selected: "A", resolution: undefined, requests: [], applied: [], failures: [] };
  const read = new PagedRead({
    available: () => state.online, beforeRead: () => state.resolution, redraw() {}, selected: () => state.selected,
    read(signal, paging) {
      const request = Promise.withResolvers();
      state.requests.push({ signal, paging, ...request });
      return request.promise;
    },
    apply(result, pending, kind) { state.applied.push([kind, pending?.key, pending?.selectAdded]); },
    failed(error, kind) { state.failures.push([kind, error]); },
  });
  async function answer(index, result) {
    state.requests[index].resolve(result);
    await settle();
  }
  async function refuse(index, error) {
    state.requests[index].reject(error);
    await settle();
  }
  return { state, read, answer, refuse };
}

test("a refresh that interrupts a page read reads the page too, once", async () => {
  const { state, read, answer } = harness();
  read.request("tasks", true);
  assert.equal(read.loading, "tasks");
  read.refresh();
  assert(state.requests[0].signal.aborted);
  await answer(0, { pages: {} });
  assert.deepEqual(state.applied, []);
  await answer(1, { pages });
  assert.equal(read.pages, pages);
  assert.equal(read.pending, undefined);
  read.refresh();
  await answer(2, { pages });
  assert.deepEqual(state.requests.map(({ paging }) => [paging.more, paging.reuse]), [["tasks", true], ["tasks", false], [undefined, false]]);
  assert.deepEqual(state.applied, [["read", "tasks", true], ["read", undefined, undefined]]);
});

test("a second page is not requested while one is read", () => {
  const { state, read } = harness();
  read.request("tasks", true);
  read.request("flows", true);
  assert.equal(read.pending.key, "tasks");
  assert.equal(state.requests.length, 1);
});

for (const [name, arrange] of [["a running", async () => {}], ["a failed", refuse => refuse(0, new Error("No list"))]]) {
  test("a page asked for after " + name + " refresh is read by a refresh", async () => {
    const { state, read, answer, refuse } = harness();
    read.refresh();
    await arrange(refuse);
    read.request("tasks", true);
    await answer(1, { pages });
    assert.deepEqual(state.requests.map(({ paging }) => [paging.more, paging.reuse]), [[undefined, false], ["tasks", false]]);
    assert.deepEqual(state.applied, [["read", "tasks", true]]);
  });
}

test("a selection that moved during a page read stays", async () => {
  const { state, read, answer } = harness();
  read.request("tasks", true);
  state.selected = "B";
  await answer(0, { pages });
  assert.deepEqual(state.applied, [["page", "tasks", false]]);
});

test("a failed page keeps its key and loaded pages without retrying automatically", async t => {
  t.mock.timers.enable({ apis: ["setTimeout"] });
  const { state, read, refuse } = harness();
  read.open(pages);
  read.request("tasks", false);
  await refuse(0, TRANSIENT);
  assert.deepEqual(read.pageFailure, { kind: "page", key: "tasks", error: TRANSIENT });
  assert.equal(read.pending, undefined);
  assert.equal(read.pages, pages);
  assert.deepEqual(state.failures, [["page", TRANSIENT]]);
  for (const delay of READ_RETRY_MS) t.mock.timers.tick(delay);
  assert.equal(state.requests.length, 1);
  read.selectionMoved();
  assert.equal(read.pageFailure, undefined);
});

test("a refresh drops the failed key once its continuation disappears", async () => {
  const { read, refuse, answer } = harness();
  read.request("tasks", false);
  await refuse(0, TRANSIENT);
  read.refresh();
  await answer(1, { pages: { tasks: { items: [], loaded: 1, nextCursor: "next" } } });
  assert.equal(read.pageFailure?.key, "tasks");
  read.refresh();
  await answer(2, { pages });
  assert.equal(read.pageFailure, undefined);
});

test("a terminal refresh failure releases its requested page for manual retry", async () => {
  const { read, refuse } = harness();
  read.refresh();
  read.request("blocked", false);
  const error = new Error("Continuation refused");
  await refuse(1, error);
  assert.equal(read.pending, undefined);
  assert.deepEqual(read.readFailure, { kind: "read", error });
  assert.deepEqual(read.pageFailure, { kind: "page", key: "blocked", error });
});

test("a refresh runs again after a failure that can pass, with the page asked for", async t => {
  t.mock.timers.enable({ apis: ["setTimeout"] });
  const { state, read, answer, refuse } = harness();
  read.request("tasks", false);
  read.refresh();
  await refuse(1, TRANSIENT);
  assert.deepEqual(read.readFailure, { kind: "read", error: TRANSIENT });
  assert.equal(read.pageFailure, undefined);
  assert.equal(read.running, false);
  t.mock.timers.tick(READ_RETRY_MS[0]);
  assert.equal(state.requests[2].paging.more, "tasks");
  await answer(2, { pages });
  assert.equal(read.readFailure, undefined);
  read.refresh();
  const terminal = new Error("No list");
  await refuse(3, terminal);
  assert.deepEqual(state.failures, [["read", TRANSIENT], ["read", terminal]]);
  for (const delay of READ_RETRY_MS) t.mock.timers.tick(delay);
  assert.equal(state.requests.length, 4);
});

for (const [name, stop, failure] of [
  ["cancel", read => read.cancel(), undefined], ["offline", read => read.goOffline(), { kind: "page", key: "tasks" }],
]) test(name + " drops the pending page and a late reply", async () => {
  const { state, read, answer } = harness();
  read.open(pages);
  read.request("tasks", false);
  stop(read);
  assert(state.requests[0].signal.aborted);
  await answer(0, { pages: {} });
  assert.deepEqual(state.applied, []);
  assert.deepEqual([read.running, read.pending, read.pages, read.pageFailure], [false, undefined, pages, failure]);
});

test("going offline or opening another place stops a waiting retry", async t => {
  t.mock.timers.enable({ apis: ["setTimeout"] });
  const { state, read, refuse } = harness();
  for (const stop of [() => read.goOffline(), () => read.open()]) {
    read.refresh();
    await refuse(state.requests.length - 1, TRANSIENT);
    const count = state.requests.length;
    stop();
    for (const delay of READ_RETRY_MS) t.mock.timers.tick(delay);
    assert.equal(state.requests.length, count);
  }
});

test("a page asked for offline is not read", () => {
  const { state, read } = harness();
  state.online = false;
  read.request("tasks", true);
  assert.deepEqual([read.pageFailure, read.pending, state.requests.length], [{ kind: "page", key: "tasks" }, undefined, 0]);
});

test("a page asked for before the resolution ends is read once, after it", async () => {
  const { state, read, answer } = harness();
  const resolution = Promise.withResolvers();
  state.resolution = resolution.promise;
  read.request("tasks", true);
  read.refresh();
  assert.deepEqual([read.running, read.loading, state.requests.length], [true, "tasks", 0]);
  resolution.resolve();
  await settle();
  assert.deepEqual(state.requests.map(({ paging }) => paging.more), ["tasks"]);
  await answer(0, { pages });
  assert.equal(read.running, false);
});

test("offline ends a read waiting for the resolution", async () => {
  const { state, read } = harness();
  const resolution = Promise.withResolvers();
  state.resolution = resolution.promise;
  read.request("tasks", true);
  read.goOffline();
  resolution.resolve();
  await settle();
  assert.deepEqual([read.running, read.pending, state.requests.length], [false, undefined, 0]);
  assert.equal(read.pageFailure.kind, "page");
});

test("the selection goes to the first added row, else stays", () => {
  const rows = [{ key: "new" }, { key: "old" }, { key: "last" }, { key: "more", more: true }];
  assert.equal(selectionAfter("old", true, () => ({ previousKeys: new Set(["old"]), nextRows: rows })), "new");
  assert.equal(selectionAfter("old", false, () => ({ previousKeys: new Set(["old"]), nextRows: rows })), "old");
  assert.equal(selectionAfter("old", true, () => ({ previousKeys: new Set(["new", "old", "last"]), nextRows: rows })), "old");
});
