import assert from "node:assert/strict";
import test from "node:test";
import { createApi } from "../src/admin/api.js";
import { createRefresh } from "../src/admin/refresh.js";
import { parseMarkdown, parseTagList, routeTags, toggleTag, readContinuation, readLeadingPages, readPages } from "../src/admin/dom.js";
import { startDaemon } from "./support/daemon.mjs";

test("The daemon helper refuses a reserved port before it spawns anything", async () => {
  await assert.rejects(startDaemon({ binary: "unused", home: "unused", port: "7319", extraArguments: [], wait: null, name: "Reserved" }),
    /reserved port 7319/);
});

test("Tag input normalizes before checking the task limit; routes retain unknown labels", () => {
  assert.deepEqual(parseTagList(" #AUTH, Api\napi , v2.0 "), ["api", "auth", "v2.0"]);
  for (const value of ["##auth", "#", "a!", "-api", "K", "a".repeat(49)]) assert.throws(() => parseTagList(value), /Use lowercase/);
  const tags = Array.from({ length: 16 }, (_, i) => "tag-" + i);
  assert.equal(parseTagList([...tags, tags[0]].join(), true).length, 16);
  assert.throws(() => parseTagList([...tags, "more"].join(), true), /16/);
  assert.deepEqual(toggleTag(routeTags("#Unknown,Api,api,?"), "api"), ["unknown"]);
});

test("Markdown blocks, code shielding and inline formatting", () => {
  const blocks = parseMarkdown("**bold** *italic*\n`**raw**`\n- one\n* two\n1. three\n```js\nx < y\n```\n```\nunfinished");
  assert.deepEqual(blocks.map(b => b.tag), ["p", "ul", "ol", "pre", "pre"]);
  assert.deepEqual(blocks[0].children, [
    { tag: "strong", children: ["bold"] }, " ", { tag: "em", children: ["italic"] },
    { tag: "br", children: [] }, { tag: "code", children: ["**raw**"] },
  ]);
  assert.deepEqual(blocks[1].children.map(item => item.children), [["one"], ["two"]]);
  assert.deepEqual(blocks.slice(3).map(b => b.children[0].children), [["x < y"], ["unfinished"]]);
});

test("Markdown accepts only explicit web and mail links and leaves HTML literal", () => {
  const allowed = ["http://example.test", "HTTPS://example.test", "mailto:a@example.test"];
  for (const href of allowed) assert.deepEqual(parseMarkdown("[go](" + href + ")")[0].children,
    [{ tag: "a", href, children: ["go"] }]);
  for (const href of ["javascript:alert", "vbscript:alert", "java&#x73;cript:alert", "https&colon;//example.test",
    "JaVa\tScRiPt:alert", "HtT\x01pS://example.test", "data:text/html,x", "//host", "https://bad\x01", "https://a b", "https://a'"]) {
    const literal = "[go](" + href + ")";
    assert.deepEqual(parseMarkdown(literal)[0].children, [literal]);
  }
  const html = "<script>alert(1)</script><img onerror=alert(1)>";
  assert.deepEqual(parseMarkdown(html)[0].children, [html]);
});

test("Markdown handles large unmatched delimiter runs without repeated suffix scans", () => {
  const count = 100000;
  const start = performance.now();
  const [block] = parseMarkdown("[".repeat(count) + "*".repeat(count) + "`".repeat(count + 1));
  assert.equal(block.tag, "p");
  assert.equal(block.children.at(-1), "`");
  assert(performance.now() - start < 2000);
});

const unexpected = (name) => () => { throw new Error("Unexpected call of shell." + name); };
const quietWindow = { document: { activeElement: null } };
const quiet = Object.freeze({
  viewRoot: { contains: () => false }, render: unexpected("render"), offline: unexpected("offline"),
  focusHeading: unexpected("focusHeading"),
  unreachable: createApi(assert.fail).isUnreachable,
  drafts: { dirty: () => false }, idle: async () => {},
  loadOverview: async () => true, renderNav: () => {}, updateZone: () => {},
  interactionIdle: async () => {}, interacting: () => false,
});
const createQueue = (state, { window, ...overrides }) => createRefresh(window ?? quietWindow, state, { ...quiet, ...overrides });
/** The shell's state with the shape app.js gives it. */
const shellState = (fields) => ({
  layers: [], restore: null,
  press: { pointers: new Set(), timer: 0, released: null, release: null, skipped: false, panels: new Set() },
  ...fields,
});

test("a refresh skipped for a dirty draft cannot defer scroll restoration until the draft closes", async () => {
  const project = "BCN";
  const state = shellState({
    route: { project }, overview: { status: { projects: [{ project }] } },
    mounted: { view: { refresh: async () => {} }, stale: new Set(), loading: false },
    restore: { scroll: 0, focus: null },
  });
  let scroll;
  let measured = false;
  let dirty = true;
  const { enqueue, applyRestore } = createQueue(state, {
    drafts: { dirty: () => dirty },
    window: { document: { activeElement: null }, scrollTo: (_, y) => { assert(measured); scroll = y; } },
    updateZone: () => { measured = true; },
  });
  const pending = enqueue({ fetch: true, projects: null, view: true, layers: new Set() });
  applyRestore();
  assert.equal(scroll, 0);
  scroll = 1150;
  await pending;
  assert(state.mounted.stale.has(project));
  dirty = false;
  await enqueue({ fetch: false, projects: state.mounted.stale, view: true, layers: new Set() });
  assert.equal(scroll, 1150);
});

test("a draft that becomes dirty while a refresh is in flight marks the project stale", async () => {
  const project = "BCN";
  const reading = Promise.withResolvers();
  const started = Promise.withResolvers();
  let reads = 0;
  const state = shellState({
    route: { project }, overview: { status: { projects: [{ project }] } },
    mounted: { view: { refresh: async () => { reads += 1; started.resolve(); await reading.promise; } }, stale: new Set(), loading: false },
  });
  let dirty = false;
  const { enqueue } = createQueue(state, { drafts: { dirty: () => dirty } });
  const pending = enqueue({ fetch: false, projects: null, view: true, layers: new Set() });
  await started.promise;
  assert.equal(state.mounted.stale.size, 0, "The refresh started on a clean view");
  dirty = true;
  reading.resolve();
  await pending;
  assert.equal(reads, 1);
  assert(state.mounted.stale.has(project), "The refresh in flight leaves the project stale for the draft");
});

for (const owner of ["project", "task", "task with failed read", "opening task"]) {
  test(owner + " applies a queued timeline filter once", async () => {
    const project = "BCN";
    const calls = [];
    const held = Promise.withResolvers();
    const started = Promise.withResolvers();
    const api = createApi(async (path, init) => {
      if (path.endsWith("/taskShow")) {
        if (owner === "task with failed read" && calls.length) return new Response("failed", { status: 500 });
        return Response.json({ task: {
          project, id: "BCN-T-1", type: "task", title: "Read", status: "planned", revision: "1",
          archived: false, historical: false, needsInput: false, tags: [], root: { id: "BCN-T-1", title: "Read" },
          counts: { childDone: "0", childTotal: "0", children: "0", decisions: "0", notes: "0", logs: "0", artifacts: "0", links: "0" },
          branchCounts: { decisions: "0", openDecisions: "0", artifacts: "0" }, ancestors: [], ancestorsOmitted: "0",
        } });
      }
      assert(path.endsWith("/timeline"));
      calls.push(Object.fromEntries(Object.entries(JSON.parse(init.body)).filter(([, v]) => v !== null)));
      if (calls.length === 1) {
        started.resolve();
        await held.promise;
      }
      return Response.json({ items: [], unavailable: [] });
    });
    let filter = {};
    const panel = { el: { isConnected: true }, refresh: () => api.call("timeline", filter) };
    const root = { contains: (el) => el === panel.el };
    const task = owner !== "project";
    const view = { refresh: async (change) => {
      if (change.initial) return;
      if (task) await api.call("task_show", { project, task: "BCN-T-1" });
      await panel.refresh(change);
    } };
    const state = shellState({
      route: { project }, overview: { status: { projects: [{ project }] } },
      mounted: task ? null : { view, stale: new Set() },
      layers: task ? [{ kind: "dialog", object: view, ref: { project }, handle: { root: () => root }, stale: new Set() }] : [],
    });
    const { enqueue } = createQueue(state, { unreachable: api.isUnreachable, viewRoot: root });
    const live = () => enqueue({ fetch: true, projects: new Set([project]), view: false, layers: new Set() });
    if (owner === "opening task") {
      held.resolve();
      await enqueue({ fetch: false, projects: new Set([project]), view: false, layers: new Set(state.layers), panels: new Set([panel]) });
      assert.deepEqual(calls, [{}], "The opener skips its initial refresh, so the panel still needs its first read");
      return;
    }
    const done = live();
    await started.promise;
    filter = { event: ["note"] };
    enqueue({ fetch: false, projects: new Set(), view: false, layers: new Set(), panels: new Set([panel]) });
    live();
    held.resolve();
    if (owner === "task with failed read") await assert.rejects(done, (error) => api.isError(error, "internal") && error.status === 500);
    else await done;
    assert.deepEqual(calls, [{}, filter]);
  });
}

test("service client preserves sparse changes and a typed revision conflict", async () => {
  const api = createApi(async (path, init) => {
    assert.equal(path, "/api/TaskService/taskUpdate");
    const input = JSON.parse(init.body);
    assert.equal(input.ifRevision, "17");
    assert.deepEqual(input.next, { value: null });
    assert.equal(input.position, null);
    assert.equal(input.requestKey, "edit");
    return Response.json({
      code: "conflict", message: "The revision changed.", fix: "Reload",
      detail: { currentRevision: "18", changedFields: ["next"] },
    }, { status: 409 });
  });
  await assert.rejects(api.call("task_update", {
    project: "/p", task: "BCN-T-1", author: { kind: "owner" }, if_revision: 17, next: null, request_key: "edit",
  }), error => {
    assert(api.isError(error, "conflict"));
    assert.equal(error.status, 409);
    assert.equal(error.detail.current_revision, 18);
    assert.deepEqual(error.detail.changed_fields, ["next"]);
    return true;
  });
});

test("portal rejects unsafe integers and distinguishes HTTP errors from domain failures", async () => {
  const api = createApi(async path => path.endsWith("/taskList")
    ? Response.json({ generation: "9007199254740993", items: [] })
    : Response.json({ code: "unexpected" }, { status: 503 }));
  await assert.rejects(api.call("task_list", { all: true }), RangeError);
  await assert.rejects(api.call("task_list", { limit: Number.MAX_SAFE_INTEGER + 1 }), /MAX_SAFE_INTEGER/);
  await assert.rejects(api.settings(), api.isUnreachable);
});

function scriptedApi(pages) {
  const calls = [];
  const queue = [...pages];
  return {
    calls,
    call: async (operation, args) => {
      calls.push([operation, args]);
      const next = queue.shift();
      if (next instanceof Error) throw next;
      return next;
    },
    isError: (error, code) => error.code === code,
  };
}

const staleError = () => Object.assign(new Error("stale"), { code: "cursor_stale" });

test("readPages concatenates every page and passes the cursor on", async () => {
  const api = scriptedApi([
    { items: [1, 2], next_cursor: "a" }, { items: [3], next_cursor: "b" }, { items: [4], next_cursor: null },
  ]);
  assert.deepEqual(await readPages(api, "task_list", { all: true }), [1, 2, 3, 4]);
  assert.deepEqual(api.calls, [
    ["task_list", { all: true }], ["task_list", { all: true, cursor: "a" }], ["task_list", { all: true, cursor: "b" }],
  ]);
});

test("readContinuation joins the text and rejects a non-string or an unmoved cursor", async () => {
  const api = scriptedApi([{ text: "x", next_cursor: "b" }, { text: "y", next_cursor: null }]);
  assert.equal(await readContinuation(api, { project: "/p" }, "a"), "xy");
  assert.deepEqual(api.calls.map(([, args]) => args.cursor), ["a", "b"]);
  for (const start of [null, undefined, 3]) {
    const served = scriptedApi([{ text: "x", next_cursor: null }]);
    await assert.rejects(readContinuation(served, { project: "/p" }, start), /string cursor/);
    assert.equal(served.calls.length, 0);
  }
  await assert.rejects(readContinuation(scriptedApi([{ text: "x", next_cursor: "a" }]), { project: "/p" }, "a"),
    /Invalid task_read continuation/);
  await assert.rejects(readContinuation(scriptedApi([{ text: 1, next_cursor: null }]), { project: "/p" }, "a"),
    /Invalid task_read continuation/);
});

test("readLeadingPages reads up to count pages and stops when more() is false", async () => {
  const request = (api) => (cursor) => api.call("task_list", { cursor });
  const three = () => scriptedApi([
    { items: [1], next_cursor: "a" }, { items: [2], next_cursor: "b" }, { items: [3], next_cursor: "c" },
  ]);
  const bounded = three();
  assert.deepEqual(await readLeadingPages(bounded, request(bounded), 2, () => true), { items: [1, 2], cursor: "b", pages: 2 });
  const stopped = three();
  let reads = 0;
  assert.deepEqual(await readLeadingPages(stopped, request(stopped), 3, () => (reads += 1) < 2),
    { items: [1, 2], cursor: "b", pages: 2 });
  const whole = scriptedApi([{ items: [1], next_cursor: "a" }, { items: [2], next_cursor: null }]);
  assert.deepEqual(await readLeadingPages(whole, request(whole), 5, () => true), { items: [1, 2], cursor: null, pages: 2 });
});

test("readLeadingPages restarts from the first page after a stale cursor, three times at most", async () => {
  const request = (api) => (cursor) => api.call("task_list", { cursor });
  const recovers = scriptedApi([
    { items: [1], next_cursor: "a" }, staleError(), { items: [9], next_cursor: "z" }, staleError(), staleError(),
    { items: [5], next_cursor: null },
  ]);
  const result = await readLeadingPages(recovers, request(recovers), 2, () => true);
  assert.deepEqual(result, { items: [5], cursor: null, pages: 1 });
  assert.deepEqual(recovers.calls.map(([, args]) => args.cursor), [null, "a", null, "z", null, null]);
  const exhausted = scriptedApi([staleError(), staleError(), staleError(), staleError(), { items: [1], next_cursor: null }]);
  await assert.rejects(readLeadingPages(exhausted, request(exhausted), 1, () => true), { code: "cursor_stale" });
  assert.equal(exhausted.calls.length, 4);
  const other = scriptedApi([Object.assign(new Error("down"), { code: "unreachable" })]);
  await assert.rejects(readLeadingPages(other, request(other), 1, () => true), { code: "unreachable" });
  assert.equal(other.calls.length, 1);
});

const control = (connected) => ({ isConnected: connected });
const pageWith = (active) => ({ activeElement: active, headings: 0 });

const focusHeading = (page) => { page.headings += 1; };
const focusFor = (page) => createRefresh({ document: page }, shellState({}), { ...quiet, focusHeading }).watchFocus;

test("watchFocus follows the control focused at each permitted apply and hands the focus to the heading when it is removed", () => {
  const inside = new Set();
  const root = { contains: (node) => inside.has(node) };
  const body = control(true);
  const first = control(true);
  const second = control(true);
  for (const node of [first, second]) inside.add(node);
  const document = pageWith(first);
  const watch = focusFor(document)(root, () => true);
  assert.equal(watch.canApply(), true);
  document.activeElement = second;
  assert.equal(watch.canApply(), true);
  document.activeElement = body;
  assert.equal(watch.canApply(), true);
  second.isConnected = false;
  watch.settle();
  assert.equal(document.headings, 1, "The control focused at the last apply that found one is removed");
  const unchanged = pageWith(first);
  const quiet = focusFor(unchanged)(root, () => true);
  quiet.canApply();
  quiet.settle();
  assert.equal(unchanged.headings, 0, "A control that survives leaves the focus alone");
  const held = pageWith(first);
  const gated = focusFor(held)(root, () => false);
  assert.equal(gated.canApply(), false);
  first.isConnected = false;
  gated.settle();
  assert.equal(held.headings, 0, "A refused apply records nothing");
});
