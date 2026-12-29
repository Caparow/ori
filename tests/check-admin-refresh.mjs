import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { registerHooks } from "node:module";
import test from "node:test";
import { createApi } from "../src/admin/api.js";
import { startDaemon } from "./support/daemon.mjs";

// Resolve the portal's root-relative imports without an HTTP server.
const hooks = registerHooks({
  resolve(specifier, context, next) {
    if (specifier.startsWith("/admin/")) return { url: new URL("../src" + specifier, import.meta.url).href, shortCircuit: true };
    return next(specifier, context);
  },
  load(url, context, next) {
    if (url.endsWith("/admin/vocabulary.js")) return { format: "module", source: "", shortCircuit: true };
    if (url.endsWith("/admin/app.js")) return {
      format: "module", source: readFileSync(new URL(url), "utf8").replace(/^boot\(window\);$/m, ""), shortCircuit: true,
    };
    return next(url, context);
  },
});
const { parseRoute, routeHref, createRouter } = await import("../src/admin/router.js");
const { projectIsEmpty } = await import("../src/admin/project.js");
const { mountTasks, mountFlows, mountProjects } = await import("../src/admin/workspace.js");
const { mountTree } = await import("../src/admin/tree.js");
const { decisionCard, decisionInspector, decisionDetail } = await import("../src/admin/decision_card.js");
const { linkSection, readLinks } = await import("../src/admin/forms.js");
const { mountDecisions } = await import("../src/admin/decision.js");
const { timelinePanel, mountTimeline } = await import("../src/admin/timeline.js");
const { mountNeeds } = await import("../src/admin/needs.js");
const { openSearch } = await import("../src/admin/search.js");
const { openCommands } = await import("../src/admin/commands.js");
const { fileSize, parseMarkdown } = await import("../src/admin/dom.js");
const { parseTagList, routeTags, toggleTag } = await import("../src/admin/tags.js");
const { readContinuation, readLeadingPages, readListPages, readPages } = await import("../src/admin/paging.js");
const { createStorage } = await import("../src/admin/shell.js");
const { createShellRefresh } = await import("../src/admin/app.js");
const { createLive } = await import("../src/admin/live.js");
const { retryRead } = await import("../src/admin/read_errors.js");
const { createLayerRefresh } = await import("../src/admin/layers.js");
const { fileList, openArtifactDialog } = await import("../src/admin/files.js");
hooks.deregister();

test("Live status subscriptions track online transitions until disposal", () => {
  const stream = new EventTarget();
  const window = { EventSource: class { constructor() { return stream; } } };
  const live = createLive(window, {}, {}, { statusChanged() {} });
  const changes = [];
  const unsubscribe = live.onStatus(() => changes.push(live.online()));
  live.watch();
  stream.dispatchEvent(new Event("open"));
  stream.dispatchEvent(new Event("error"));
  stream.dispatchEvent(new Event("open"));
  assert.deepEqual(changes, [true, false, true]);
  unsubscribe();
  live.offline();
  stream.dispatchEvent(new Event("open"));
  assert.equal(live.online(), false);
  assert.deepEqual(changes, [true, false, true]);
});

test("Storage keeps unrelated entries and tolerates denied reads and writes", () => {
  const data = new Map();
  const storage = createStorage({
    getItem: key => data.get(key) ?? null,
    setItem: (key, value) => data.set(key, value),
    removeItem: key => data.delete(key),
  });
  storage.write("theme", "dark");
  storage.write("selection", "A");
  storage.remove("selection");
  assert.equal(storage.read("theme"), "dark");
  assert.equal(storage.read("selection"), null);
  const denied = () => { throw new Error("Denied"); };
  const writes = [];
  const deniedWrites = {
    setItem() { writes.push("set"); denied(); },
    removeItem() { writes.push("remove"); denied(); },
  };
  const blocked = createStorage({ getItem: denied, ...deniedWrites });
  assert.equal(blocked.read("theme"), null);
  blocked.write("theme", "light");
  blocked.remove("theme");
  createStorage({ getItem: () => null, setItem: denied }).write("theme", "light");
  assert.deepEqual(writes, []);
  const readonly = createStorage({ getItem: () => '{"theme":"dark"}', ...deniedWrites });
  readonly.write("theme", "light");
  readonly.remove("theme");
  assert.deepEqual(writes, ["set", "remove"]);
});

test("Project tabs remain available for a project with files and no tasks", () => {
  const empty = { all_tasks: 0, archived_tasks: 0, artifacts: 0 };
  assert.equal(projectIsEmpty(empty), true);
  assert.equal(projectIsEmpty({ ...empty, artifacts: 1 }), false);
  assert.equal(projectIsEmpty({ ...empty, all_tasks: 1 }), false);
  assert.equal(projectIsEmpty({ ...empty, archived_tasks: 1 }), false);
});

test("File sizes use decimal B, KB and MB with a dot even in a German locale", () => {
  const sizes = [999, 1000, 1500, 2_345_678, 1_000_000_000].map(bytes => fileSize(bytes, "de-DE"));
  assert.deepEqual(sizes.map(size => size.display), ["999 B", "1 KB", "1.5 KB", "2.3 MB", "1000 MB"]);
  assert.equal(sizes[2].title, "1.500 bytes");
});

test("File sizes advance to the next unit when rounding reaches 1000", () => {
  for (const [bytes, expected] of [
    [999, "999 B"], [1000, "1 KB"],
    [999_949, "999.9 KB"], [999_950, "1 MB"], [999_999, "1 MB"], [1_000_000, "1 MB"],
  ]) {
    assert.equal(fileSize(bytes, "de-DE").display, expected, bytes + " bytes");
  }
});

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
const quietWindow = { document: { activeElement: null }, clearTimeout: () => {} };
const quiet = Object.freeze({
  viewRoot: { contains: () => false }, render: unexpected("render"), offline: unexpected("offline"),
  focusHeading: unexpected("focusHeading"),
  unreachable: createApi(assert.fail).isUnreachable, stale: (error) => error.code === "cursor_stale",
  drafts: { dirty: () => false }, idle: async () => {},
  loadOverview: async () => true, renderNav: () => {}, updateZone: () => {},
  interactionIdle: async () => {}, interacting: () => false,
});
function createQueue(state, { window, ...overrides }) {
  const shell = { ...quiet, ...overrides };
  const layers = createLayerRefresh(state.layers, shell.drafts, part => queue.enqueue(part));
  const queue = createShellRefresh(window ?? quietWindow, state, {
    ...shell, layers, getOverview: () => state.overview, route: () => state.route,
  });
  return queue;
}
function projectStatus(paths) {
  return { projects: paths.map(project => ({ project })), counts_complete: true, flow_states: {},
    counts: { open_tasks: 0, open_decisions: 0, blocked: 0, in_progress: 0, needs_input: 0, running_flows: 0, waiting_flows: 0,
      attention: 0, states: {}, projects: paths.length, active_projects: paths.length },
    more: { decisions_open: false, blocked: false, in_progress: false, needs_input: false, reviews: false },
    decisions_open: [], blocked: [], in_progress: [], needs_input: [], recent: [], items: [], priority_items: [] };
}

/** The shell's state with the shape app.js gives it. */
const shellState = (fields) => ({
  layers: [], restore: null,
  press: { pointers: new Set(), timer: 0, released: null, release: null, skipped: false, panels: new Set() },
  ...fields,
});

test("a refresh skipped for a dirty draft cannot defer scroll restoration until the draft closes", async () => {
  const project = "BCN";
  const state = shellState({
    route: { project }, overview: { status: projectStatus([project]) },
    mounted: { view: { refresh: async () => {} }, stale: new Set(), loading: false },
    restore: { scroll: 0, focus: null },
  });
  let scroll;
  let measured = false;
  let dirty = true;
  const { enqueue, applyRestore } = createQueue(state, {
    drafts: { dirty: () => dirty },
    window: { ...quietWindow, scrollTo: (_, y) => { assert(measured); scroll = y; } },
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
    route: { project }, overview: { status: projectStatus([project]) },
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

for (const step of ["overview", "view"]) {
  test("a refresh whose " + step + " read fails hands its changed projects to the next refresh", async () => {
    const projects = ["BCN", "ATL", "HRB"];
    const failure = new Error("stale");
    const applied = [];
    let failing = true;
    const fail = (at) => { if (failing && at === step) throw failure; };
    const state = shellState({
      route: { project: null }, overview: { status: projectStatus(projects) },
      mounted: { view: { refresh: async (change) => { fail("view"); applied.push([...change.projects].sort()); } },
        stale: new Set(["HRB"]), loading: false },
    });
    const { enqueue } = createQueue(state, { loadOverview: async () => { fail("overview"); return true; } });
    const live = (project) => enqueue({ fetch: true, projects: new Set([project]), view: false, layers: new Set() });
    await assert.rejects(live("BCN"), failure);
    failing = false;
    await live("ATL");
    assert.deepEqual(applied, [["ATL", "BCN", "HRB"]]);
    await live("ATL");
    assert.deepEqual(applied.at(-1), ["ATL"], "A successful refresh leaves nothing behind");
  });
}

for (const failedOnly of [[], ["HRB"]]) {
  test("a failed refresh of a dialog hands its changed projects to the next refresh" + (failedOnly.length ? " including a failed-only project" : ""), async () => {
    const failure = new Error("stale");
    const applied = [];
    let failing = true;
    const layer = { kind: "dialog", ref: { project: "BCN" }, stale: new Set(["ATL"]), handle: { root: () => ({ contains: () => false }) },
      object: { refresh: async (change) => { if (failing) throw failure; applied.push([...change.projects].sort()); } } };
    const state = shellState({
      route: { project: null }, overview: { status: projectStatus(["BCN", "ATL", ...failedOnly]) }, mounted: null, layers: [layer],
    });
    const { enqueue } = createQueue(state, {});
    await assert.rejects(enqueue({ fetch: true, projects: new Set(["BCN", ...failedOnly]), view: false, layers: new Set() }), failure);
    failing = false;
    await enqueue({ fetch: true, projects: new Set(["BCN"]), view: false, layers: new Set() });
    assert.deepEqual(applied, [["ATL", "BCN", ...failedOnly]]);
    await enqueue({ fetch: true, projects: new Set(["BCN"]), view: false, layers: new Set() });
    assert.deepEqual(applied.at(-1), ["BCN"]);
  });
}

test("an explicit reload that fails is not repeated over a later draft", async () => {
  const failure = new Error("stale");
  const applied = [];
  let failing = true;
  const state = shellState({
    route: { project: null }, overview: { status: projectStatus(["BCN"]) },
    mounted: { view: { refresh: async (change) => { if (failing) throw failure; applied.push(change.reload); } }, stale: new Set(), loading: false },
  });
  let dirty = false;
  const { enqueue } = createQueue(state, { drafts: { dirty: () => dirty } });
  const refresh = (reload) => enqueue({ fetch: false, projects: null, view: true, reload, layers: new Set() });
  await assert.rejects(refresh(true), failure);
  failing = false;
  dirty = true;
  await refresh(false);
  assert.deepEqual(applied, []);
  dirty = false;
  await refresh(false);
  assert.deepEqual(applied, [false]);
});

test("a refresh that a change made stale is repeated after a delay", async () => {
  const applied = [];
  const timers = [];
  let failures = 2;
  const state = shellState({
    route: { project: null }, overview: { status: projectStatus(["BCN"]) },
    mounted: { view: { refresh: async (change) => { applied.push([...change.projects]); } }, stale: new Set(), loading: false },
  });
  const window = { ...quietWindow, setTimeout: (run, delay) => timers.push({ run, delay }) };
  const { enqueue } = createQueue(state, { window, loadOverview: async () => {
    failures -= 1;
    if (failures >= 0) throw staleError();
    return true;
  } });
  await enqueue({ fetch: true, projects: new Set(["BCN"]), view: false, layers: new Set() });
  assert.deepEqual([applied, timers.length], [[], 1], "The page keeps its data and waits");
  assert.equal(timers[0].delay, 1000);
  timers.shift().run();
  await new Promise(setImmediate);
  assert.deepEqual([applied, timers.length], [[], 1]);
  assert.equal(timers[0].delay, 1000);
  timers.shift().run();
  await new Promise(setImmediate);
  assert.deepEqual([applied, timers.length], [[["BCN"]], 0]);
});

const workspaceRefresh = () => ({ fetch: true, projects: null, view: true, layers: new Set() });
const conflict = { code: "conflict", message: "Concurrent change", fix: "Retry" };

for (const [mount, reads, refusals] of [
  [mountTasks, ["taskList"], ["projectStatus", "next", "taskList"]],
  [mountNeeds, ["blocked", "waiting", "in_progress_roots"], ["blocked", "waiting", "in_progress_roots"]],
  [mountDecisions, ["open", "answered"], ["open", "answered"]],
]) {
  for (const refused of refusals) {
    test("A workspace conflict on " + refused + " retries the complete refresh", async t => {
      const calls = [];
      let refuse = false;
      const api = createApi(async (path, init) => {
        const args = JSON.parse(init.body);
        const read = args.cursor ?? args.attention ?? args.state ?? path.split("/").at(-1);
        calls.push(read);
        if (read === "settings") return Response.json({ semanticSearch: false });
        assert.equal(args.all, true);
        if (refuse && read === refused) {
          refuse = false;
          return Response.json(read === "next" ? conflict : { ...conflict, detail: null }, { status: 409 });
        }
        if (read === "projectStatus") return Response.json({
          projects: [{ project: "/ledger" }], countsComplete: true, flowStates: {},
          counts: { openTasks: 0, openDecisions: 0, blocked: 0, inProgress: 0, needsInput: 0, runningFlows: 0, waitingFlows: 0,
            attention: 0, states: {}, projects: 1, activeProjects: 1 },
          more: { decisionsOpen: false, blocked: false, inProgress: false, needsInput: false, reviews: false },
          decisionsOpen: [], blocked: [], inProgress: [], needsInput: [], recent: [], items: [], priorityItems: [],
        });
        return Response.json({ items: [], unavailable: [], nextCursor: read === "active" ? "next" : null });
      });
      const timers = [];
      const window = { ...quietWindow, setTimeout: (run, delay) => timers.push({ run, delay }) };
      let view;
      const { clock } = workspaceList(t, (ui, root, route) => view = mount({ ...ui, api }, root, route), {}, api.call);
      const live = createLive(window, api, clock, { statusChanged: lost => assert(!lost), showVectors() {} });
      await live.loadOverview();
      const previous = live.overview();
      const state = { ...shellState({ route: { project: null } }), get overview() { return live.overview(); },
        mounted: { view, stale: new Set(), loading: false } };
      const { enqueue } = createQueue(state, { window, loadOverview: live.loadOverview });
      const overview = ["projectStatus", "active", "next"];
      assert.deepEqual(calls.splice(0), ["projectStatus", "settings", "active", "next"]);
      refuse = true;
      await enqueue(workspaceRefresh());
      assert.equal(live.overview() === previous, overview.includes(refused), "Only complete overviews publish");
      assert.deepEqual(timers.map(timer => timer.delay), [1000]);
      const full = [...overview, ...reads];
      assert.deepEqual(calls.splice(0), mount === mountNeeds ? full : full.slice(0, full.indexOf(refused) + 1));
      await timers.shift().run();
      assert.deepEqual(calls, full);
      assert.notEqual(live.overview(), previous);
      assert.deepEqual(timers, []);
    });
  }
}

test("Other refusals propagate unchanged through the refresh queue", async () => {
  const propagate = async error => {
    const state = shellState({ overview: { status: projectStatus([]) }, mounted: null });
    const { enqueue } = createQueue(state, { loadOverview: async () => { throw error; } });
    await assert.rejects(enqueue(workspaceRefresh()), value => value === error);
  };
  await propagate(Object.assign(new Error(), conflict, { status: 409, workspaceConflict: true }));
  const all = { all: true };
  for (const [operation, args, body, status] of [
    ["task_list", { project: "/ledger" }, conflict, 409],
    ["project_status", all, { ...conflict, detail: { currentRevision: "2" } }, 409],
    ["task_decisions", all, conflict, 400],
    ["flow_list", all, { code: "conflict" }, 409],
    ["settings", {}, conflict, 409],
    ["project_add", { project: "/ledger" }, conflict, 409],
    ["timeline", all, conflict, 409],
  ]) {
    const api = createApi(async () => Response.json(body, { status }));
    const error = await api.call(operation, args).then(assert.fail, error => error);
    assert(api.isError(error, body.message ? "conflict" : "internal"), operation);
    assert.equal(error.status, status);
    await propagate(error);
  }
});

function timedRefresh(t, loadOverview) {
  t.mock.timers.enable({ apis: ["setTimeout"] });
  const retries = [];
  const window = { ...quietWindow, clearTimeout, setTimeout: (run, delay) => setTimeout(() => retries.push(run()), delay) };
  const state = shellState({ route: { project: null }, overview: { status: projectStatus(["BCN"]) }, mounted: null });
  return { ...createQueue(state, { window, loadOverview }), retries };
}

test("An explicit refresh waits for the read after a write and every delayed retry", async t => {
  const before = Promise.withResolvers();
  const after = Promise.withResolvers();
  let reads = 0;
  const { enqueue, enqueueAndWait, retries } = timedRefresh(t, async () => {
    reads += 1;
    if (reads === 1) return before.promise;
    if (reads <= 3) throw staleError();
    return after.promise;
  });
  const running = enqueue(workspaceRefresh());
  await new Promise(setImmediate);
  assert.equal(reads, 1);
  let completed = false;
  const waiting = enqueueAndWait(workspaceRefresh()).then(() => { completed = true; });
  before.resolve(true);
  await running;
  assert.deepEqual([reads, completed], [2, false]);
  for (let attempt = 0; attempt < 2; attempt++) {
    t.mock.timers.tick(999);
    assert.equal(retries.length, attempt);
    t.mock.timers.tick(1);
    await new Promise(setImmediate);
    assert.deepEqual([retries.length, reads, completed], [attempt + 1, attempt + 3, false]);
  }
  after.resolve(true);
  await waiting;
  assert(completed);
  t.mock.timers.tick(1000);
  assert.equal(retries.length, 2);
});

for (const attempt of ["initial", "timer", "earlier request"]) {
  test("Two explicit refreshes share the terminal failure from the " + attempt + " drain", async t => {
    const failure = new Error("Cannot refresh");
    let reads = 0;
    const { enqueue, enqueueAndWait, retries } = timedRefresh(t, async () => {
      reads += 1;
      if (attempt !== "initial" && reads === 1) throw staleError();
      throw failure;
    });
    const waiters = [enqueueAndWait(workspaceRefresh()), enqueueAndWait(workspaceRefresh())];
    let drain = enqueue(workspaceRefresh());
    if (attempt !== "initial") {
      await drain;
      t.mock.timers.tick(999);
      assert.equal(retries.length, 0);
      if (attempt === "timer") {
        t.mock.timers.tick(1);
        drain = retries[0];
      } else drain = enqueue(workspaceRefresh());
    }
    for (const result of await Promise.allSettled([...waiters, drain])) {
      assert.equal(result.status, "rejected");
      assert.equal(result.reason, failure);
    }
    t.mock.timers.tick(1000);
    assert.equal(retries.length, attempt === "timer" ? 1 : 0);
    assert.equal(reads, attempt === "initial" ? 1 : 2);
  });
}

test("a request that arrives during a failing refresh runs without waiting for another", { timeout: 2000 }, async () => {
  const failure = new Error("stale");
  const started = Promise.withResolvers();
  const reading = Promise.withResolvers();
  const applied = [];
  let reads = 0;
  const state = shellState({
    route: { project: null }, overview: { status: projectStatus(["BCN", "ATL"]) },
    mounted: { view: { refresh: async (change) => { applied.push([...change.projects].sort()); } }, stale: new Set(), loading: false },
  });
  const { enqueue } = createQueue(state, { loadOverview: async () => {
    reads += 1;
    if (reads === 1) { started.resolve(); await reading.promise; throw failure; }
    return true;
  } });
  const live = (project) => enqueue({ fetch: true, projects: new Set([project]), view: false, layers: new Set() });
  const first = live("BCN");
  await started.promise;
  live("ATL");
  reading.resolve();
  await assert.rejects(first, failure);
  assert.equal(reads, 2);
  assert.deepEqual(applied, [["ATL", "BCN"]]);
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
          branchCounts: { tasks: "1", decisions: "0", openDecisions: "0", artifacts: "0" }, ancestors: [], ancestorsOmitted: "0",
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
      route: { project }, overview: { status: projectStatus([project]) },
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

async function sentTaskInput(operation, fields) {
  let input;
  const api = createApi(async (_, init) => {
    input = JSON.parse(init.body);
    return new Response("", { status: 500 });
  });
  await assert.rejects(api.call(operation, { project: "/ledger", author: { kind: "owner" }, ...fields }),
    error => api.isError(error, "internal"));
  return input;
}

const reviewFields = { lens: "design", verdict: "pass", revision_reviewed: "rev-a" };
const task = "BCN-T-1";
test("Cleanup requests retain target owners, signed revisions, modes, status and nullable changes", async () => {
  const revision = "9223372036854775807";
  const items = [{ task, if_revision: revision }];
  const targets = [{ task, ifRevision: revision }];
  const patch = await sentTaskInput("task_update_bulk", { items, status: "closed", disposition: "rejected", reason: "Out of scope",
    add_tags: ["new"], remove_tags: ["old"], assignee: "Pat" });
  assert.deepEqual(patch.items, targets);
  assert.deepEqual([patch.status, patch.disposition, patch.reason, patch.addTags, patch.removeTags, patch.assignee],
    ["closed", "rejected", "Out of scope", ["new"], ["old"], { value: "Pat" }]);
  const clear = await sentTaskInput("task_update_bulk", { items, assignee: null });
  assert.deepEqual(clear.assignee, { value: null });
  assert.deepEqual([clear.status, clear.disposition, clear.reason], [null, null, null]);
  assert.equal((await sentTaskInput("task_update_bulk", { items, status: "paused" })).assignee, null);
  const preview = await sentTaskInput("task_delete", { items, dry_run: true, recursive: true });
  assert.deepEqual([preview.items, preview.dryRun, preview.recursive, preview.requestKey, preview.snapshot],
    [targets, true, true, null, null]);
  const files = [{ name: "a", if_revision: 1 }, { name: "a", task, if_revision: revision }];
  const owners = [{ name: "a", task: null, ifRevision: "1" }, { name: "a", task, ifRevision: revision }];
  const rename = await sentTaskInput("artifact_update", { items: files.map(item => ({ ...item, new_name: "b" })) });
  assert.deepEqual(rename.items, owners.map(item => ({ ...item, newName: "b" })));
  const prune = await sentTaskInput("artifact_delete", { items: files, dry_run: false, keep_current: true,
    snapshot: "preview", request_key: "approved" });
  assert.deepEqual([prune.items, prune.dryRun, prune.keepCurrent, prune.requestKey, prune.snapshot],
    [owners, false, true, "approved", "preview"]);
  assert.equal((await sentTaskInput("artifact_list", { retired: true })).retired, true);
});

test("Offline gating blocks all four cleanup operations before dispatch", async () => {
  const api = createApi(() => assert.fail("Offline request"));
  api.blockWrites(true);
  for (const operation of ["task_update_bulk", "task_delete", "artifact_update", "artifact_delete"]) {
    await assert.rejects(api.call(operation, {}), api.isUnreachable);
  }
});

for (const mode of ["omitted", "set", "cleared"]) {
  test("task_update encodes " + mode + " review fields", async () => {
    const fields = mode === "set" ? reviewFields : mode === "cleared"
      ? { lens: null, verdict: null, revision_reviewed: null } : {};
    const input = await sentTaskInput("task_update", { task, ...fields });
    const change = value => mode === "omitted" ? null : { value };
    assert.deepEqual([input.lens, input.verdict, input.revisionReviewed],
      [change(fields.lens), change(fields.verdict), change(fields.revision_reviewed)]);
  });
}

test("task_add and task_log keep plain review fields and task_answer keeps both answer forms", async () => {
  const add = await sentTaskInput("task_add", { type: "task", title: "Review", next: null, assignee: "Pat",
    position: "first", pr_url: "https://example.org", ...reviewFields });
  const log = await sentTaskInput("task_log", { task, text: "Checked", ...reviewFields });
  for (const input of [add, log]) {
    assert.deepEqual([input.lens, input.verdict, input.revisionReviewed], ["design", "pass", "rev-a"]);
  }
  assert.deepEqual([add.next, add.assignee, add.position, add.prUrl],
    [{ value: null }, { value: "Pat" }, { value: "first" }, { value: "https://example.org" }]);
  assert.deepEqual((await sentTaskInput("task_answer", { task, answer: "Yes" })).answer, { Literal: { text: "Yes" } });
  assert.deepEqual((await sentTaskInput("task_answer", { task, answer: 2 })).answer, { Choice: { option: "2" } });
});

test("artifact_show retains the revision cursor served beside the artifact", async () => {
  const args = { project: "/ledger", name: "report", versions: true };
  const api = createApi(async () => Response.json({ nextCursor: "older", artifact: {
    project: args.project, name: args.name, revision: "21", source: "stored", location: "report",
    path: "report", versions: [], more: true,
  } }));
  const page = await api.call("artifact_show", args);
  assert.equal(page.name, args.name);
  assert.equal(page.next_cursor, "older");
});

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
    ? Response.json({ generation: "9007199254740993", items: [], unavailable: [] })
    : Response.json({ code: "unexpected" }, { status: 503 }));
  await assert.rejects(api.call("task_list", { all: true }), RangeError);
  await assert.rejects(api.call("task_list", { limit: Number.MAX_SAFE_INTEGER + 1 }), /MAX_SAFE_INTEGER/);
  await assert.rejects(api.settings(), api.isUnreachable);
});

function taskRow(project, id, title) {
  return { project, id, title, type: "task", status: "planned", revision: 1, parent: null, tags: [], archived: false,
    context: false, has_children: false, child_done: 0, child_total: 0, needs_input: false, flow_state: null };
}

function listRow(operation, project, id, title) {
  if (operation === "task_decisions") return decisionRow(1, ["Choose"], { project, id, title });
  if (operation === "flow_list") return { project, task_id: id, title, state: "closed", revision: 1,
    budget: null, ancestors: [], ancestors_omitted: 0 };
  return taskRow(project, id, title);
}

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
    { items: [1, 2], next_cursor: "a", unavailable: [] }, { items: [3], next_cursor: "b", unavailable: [] },
    { items: [4], next_cursor: null, unavailable: [] },
  ]);
  assert.deepEqual(await readPages(api, "task_list", { all: true }), [1, 2, 3, 4]);
  assert.deepEqual(api.calls, [
    ["task_list", { all: true }], ["task_list", { all: true, cursor: "a" }], ["task_list", { all: true, cursor: "b" }],
  ]);
});

test("readPages restarts from the first page after a stale cursor", async () => {
  const pages = [
    { items: [1], unavailable: [unreadable("/stale")], next_cursor: "a" }, staleError(),
    { items: [2], unavailable: [unreadable("/lost")], next_cursor: "b" },
    { items: [3], unavailable: [unreadable("/other")], next_cursor: null },
  ];
  const api = scriptedApi(pages);
  assert.deepEqual(await readPages(api, "flow_list", { all: true }), [2, 3]);
  assert.deepEqual(api.calls.map(([, args]) => args.cursor), [undefined, "a", undefined, "b"]);

  const flows = scriptedApi(pages);
  const result = await readListPages(flows, "flow_list", { all: true }, 2, () => true);
  assert.deepEqual(result.items, [2, 3]);
  assert.deepEqual(result.unavailable, [unreadable("/lost"), unreadable("/other")]);
  assert.deepEqual(flows.calls, api.calls);
});

test("flow_list requires unavailable even on an empty page", async () => {
  const api = scriptedApi([{ items: [], next_cursor: null }]);
  await assert.rejects(readPages(api, "flow_list", { all: true }), TypeError);
});

test("readContinuation joins the text and rejects a non-string or an unmoved cursor", async () => {
  const api = scriptedApi([{ text: "x", eof: false, next_cursor: "b" }, { text: "y", eof: true, next_cursor: null }]);
  assert.equal(await readContinuation(api, { project: "/p" }, "a"), "xy");
  assert.deepEqual(api.calls.map(([, args]) => args.cursor), ["a", "b"]);
  for (const start of [null, undefined, 3]) {
    const served = scriptedApi([{ text: "x", eof: true, next_cursor: null }]);
    await assert.rejects(readContinuation(served, { project: "/p" }, start), /string cursor/);
    assert.equal(served.calls.length, 0);
  }
  await assert.rejects(readContinuation(scriptedApi([{ text: "x", next_cursor: "a" }]), { project: "/p" }, "a"),
    /Invalid task_read continuation/);
  await assert.rejects(readContinuation(scriptedApi([{ text: 1, next_cursor: null }]), { project: "/p" }, "a"),
    /Invalid task_read continuation/);
});

test("readLeadingPages keeps unavailable projects from every page of the successful attempt", async () => {
  const api = scriptedApi([
    { items: [], unavailable: [unreadable("/stale")], next_cursor: "old" }, staleError(),
    { items: [1], unavailable: [unreadable("/lost")], next_cursor: "new" },
    { items: [2], unavailable: [unreadable("/other")], next_cursor: null },
  ]);
  const result = await readLeadingPages(api, cursor => api.call("task_list", { cursor }), 2, () => true);
  assert.deepEqual(result.unavailable, [unreadable("/lost"), unreadable("/other")]);
});

test("readLeadingPages reads up to count pages and stops when more() is false", async () => {
  const request = (api) => (cursor) => api.call("task_list", { cursor });
  const three = () => scriptedApi([
    { items: [1], next_cursor: "a", unavailable: [] }, { items: [2], next_cursor: "b", unavailable: [] },
    { items: [3], next_cursor: "c", unavailable: [] },
  ]);
  const bounded = three();
  assert.deepEqual(await readLeadingPages(bounded, request(bounded), 2, () => true), { items: [1, 2], cursor: "b", pages: 2, unavailable: [] });
  const stopped = three();
  let reads = 0;
  assert.deepEqual(await readLeadingPages(stopped, request(stopped), 3, () => (reads += 1) < 2),
    { items: [1, 2], cursor: "b", pages: 2, unavailable: [] });
  const whole = scriptedApi([{ items: [1], next_cursor: "a", unavailable: [] }, { items: [2], next_cursor: null, unavailable: [] }]);
  assert.deepEqual(await readLeadingPages(whole, request(whole), 5, () => true), { items: [1, 2], cursor: null, pages: 2, unavailable: [] });
});

test("readLeadingPages restarts from the first page after a stale cursor, three times at most", async () => {
  const request = (api) => (cursor) => api.call("task_list", { cursor });
  const recovers = scriptedApi([
    { items: [1], next_cursor: "a", unavailable: [] }, staleError(),
    { items: [9], next_cursor: "z", unavailable: [] }, staleError(), staleError(),
    { items: [5], next_cursor: null, unavailable: [] },
  ]);
  const result = await readLeadingPages(recovers, request(recovers), 2, () => true);
  assert.deepEqual(result, { items: [5], cursor: null, pages: 1, unavailable: [] });
  assert.deepEqual(recovers.calls.map(([, args]) => args.cursor), [null, "a", null, "z", null, null]);
  const exhausted = scriptedApi([staleError(), staleError(), staleError(), staleError(), { items: [1], next_cursor: null, unavailable: [] }]);
  await assert.rejects(readLeadingPages(exhausted, request(exhausted), 1, () => true), { code: "cursor_stale" });
  assert.equal(exhausted.calls.length, 4);
  const other = scriptedApi([Object.assign(new Error("down"), { code: "unreachable" })]);
  await assert.rejects(readLeadingPages(other, request(other), 1, () => true), { code: "unreachable" });
  assert.equal(other.calls.length, 1);
});

const control = (connected) => ({ isConnected: connected });
const pageWith = (active) => ({ activeElement: active, headings: 0 });

const focusHeading = (page) => { page.headings += 1; };
const focusFor = (page) => createQueue(shellState({}), { window: { document: page }, focusHeading }).watchFocus;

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

// Only the DOM operations used to mount a list and activate its paging button.
class Element extends EventTarget {
  value = "";
  children = [];
  attributes = new Map();
  dataset = {};
  classList = { toggle() {} };
  style = { setProperty() {}, removeProperty() {} };
  constructor(doc, tag) {
    super();
    this.ownerDocument = doc;
    this.tag = tag;
  }
  get textContent() { return this.children.map(child => child.textContent ?? child).join(""); }
  get firstElementChild() { return this.children.find(child => child instanceof Element); }
  get firstChild() { return this.children[0] ?? null; }
  get lastChild() { return this.children.at(-1) ?? null; }
  get nextSibling() {
    const siblings = this.parentElement.children;
    return siblings[siblings.indexOf(this) + 1] ?? null;
  }
  get childElementCount() { return this.children.filter(child => child instanceof Element).length; }
  get hidden() { return this.attributes.has("hidden"); }
  set hidden(value) { this.toggleAttribute("hidden", value); }
  set textContent(text) { this.replaceChildren(text); }
  setAttribute(key, value) { this.attributes.set(key, value); }
  getAttribute(key) { return this.attributes.get(key) ?? null; }
  removeAttribute(key) { this.attributes.delete(key); }
  toggleAttribute(key, on) { if (on) this.setAttribute(key, ""); else this.removeAttribute(key); }
  scrollIntoView() {}
  focus() { this.ownerDocument.activeElement = this; }
  before(node) { this.parentElement.insertBefore(node, this); }
  closest(selector) { return this.layer ?? null; }
  attach(nodes) {
    for (const child of nodes) if (child instanceof Element) child.parentElement = this;
    return nodes;
  }
  append(...nodes) { this.children.push(...this.attach(nodes)); }
  prepend(...nodes) { this.children.unshift(...this.attach(nodes)); }
  resetFocusOnDetach() {
    const doc = this.ownerDocument;
    if (doc.activeElement === this || this.contains(doc.activeElement)) doc.activeElement = doc.body;
  }
  replaceChildren(...nodes) {
    for (const child of this.children) if (child instanceof Element) child.resetFocusOnDetach();
    this.children = this.attach(nodes);
  }
  insertBefore(node, next) {
    node.resetFocusOnDetach();
    node.parentElement = this;
    this.children = this.children.filter(child => child !== node);
    this.children.splice(next == null ? this.children.length : this.children.indexOf(next), 0, node);
  }
  remove() {
    this.resetFocusOnDetach();
    const siblings = this.parentElement.children;
    siblings.splice(siblings.indexOf(this), 1);
  }
  descendants() {
    return this.elements(false);
  }
  elements(includeHidden) {
    return this.children.flatMap(child => child instanceof Element && (includeHidden || !child.hidden)
      ? [child, ...child.elements(includeHidden)] : []);
  }
  contains(child) { return this.descendants().includes(child); }
  querySelector(selector) {
    const nodes = this.elements(true);
    const option = /^\[data-option="(\d+)"\]$/.exec(selector);
    if (option) return nodes.find(child => child.getAttribute("data-option") === option[1]) ?? null;
    if (selector === "[data-answer-conflict]" || selector === "[data-options-changed]") {
      const match = nodes.find(child => child.attributes.has(selector.slice(1, -1)));
      return match ?? null;
    }
    if (selector === "details" || selector === "h2") return nodes.find(child => child.tag === selector) ?? null;
    return nodes.find(child => "." + child.className === selector) ?? null;
  }
  querySelectorAll(selector) {
    if (selector === "details[open]") return this.descendants().filter(child => child.tag === "details" && child.open);
    if (selector === "[data-option]") return this.descendants().filter(child => child.attributes.has("data-option"));
    if (selector === "[data-focus]") return this.descendants().filter(child => child.attributes.has("data-focus"));
    if (selector === "[data-event-id]") return this.descendants().filter(child => child.attributes.has("data-event-id"));
    assert.equal(selector, "[role=treeitem]:not([hidden])");
    return this.descendants().filter(child => child.getAttribute("role") === "treeitem");
  }
}

function listRoot(t) {
  const doc = {
    activeElement: null,
    defaultView: { crypto, clearTimeout, TextEncoder, TextDecoder, Event, ResizeObserver: class { observe() {} disconnect() {} }, matchMedia: () => new EventTarget() },
    createElement: tag => new Element(doc, tag),
    createElementNS: (_, tag) => new Element(doc, tag),
    createTextNode: text => text,
  };
  globalThis.document = doc;
  globalThis.Node = Element;
  doc.body = doc.createElement("body");
  t.after(() => { delete globalThis.document; delete globalThis.Node; });
  return doc.createElement("main");
}

for (const [name, mount, project, filters, limit, focus] of [
  ["Project tree", mountTree, "/ledger", { filter: "all", q: " note ", ptag: "beta,alpha", pstatus: "planned" }, 256, "tree-text"],
  ["All tasks", mountTasks, null, { wfilter: "all", wq: " note ", wtag: "beta,alpha", wstatus: "planned" }, 50, "workspace-task-text"],
]) {
  test(name + " requests text-only context once without ancestor reads", async t => {
    const items = [
      { ...taskRow("/ledger", "L-T-1", "Context ancestor"), context: true, has_children: true },
      { ...taskRow("/ledger", "L-T-2", "Matching note"), parent: "L-T-1" },
    ];
    const api = scriptedApi([{ items, next_cursor: null, unavailable: [] }]);
    const setup = (ui, root, route) => mount(ui, root, { ...route, project });
    const { root, reload } = workspaceList(t, setup, { [project ? "q" : "wq"]: " note " }, api.call);
    await reload();
    assert.deepEqual(root.descendants().filter(el => el.getAttribute("role") === "treeitem").map(el => el.getAttribute("data-task-id")),
      items.map(row => row.id));
    assert.deepEqual(api.calls, [["task_list", { ...(project ? { project } : { all: true }), limit,
      view: "current", exclude_decisions: true, include_status_history: true, text: "note", tree_context: true }]]);
  });

  test(name + " preserves filter scope, toolbar and loaded depth on tag changes", async t => {
    const root = listRoot(t);
    const api = scriptedApi(Array.from({ length: 2 }, () => [
      { items: [], next_cursor: "next", unavailable: [] }, { items: [], next_cursor: null, unavailable: [] },
    ]).flat());
    let refresh;
    const change = { overview: { status: projectStatus([]) }, canApply: () => true };
    const ui = {
      taskView: { mode: "tree" },
      api, projects: { name: () => "Ledger" }, clock: { zone: "UTC" }, storage: { read: () => null },
      vocabulary: { kinds: {}, flows: {}, status: { planned: "Planned" } },
      router: { memory: () => ({ pages: 2 }) }, live: { reloadView: () => refresh = view.refresh(change) },
    };
    const view = mount(ui, root, { project, filters });
    await view.refresh(change);
    const input = root.descendants().find(node => node.getAttribute("data-focus") === focus);
    assert(input);
    const disclosure = root.descendants().find(node => node.attributes.has("data-task-filters"));
    const tag = () => root.descendants().find(node => node.getAttribute("data-focus") === (project ? "tree-subfilter:ptag" : "workspace:wtag:"));
    assert.equal(disclosure.getAttribute("aria-expanded"), "false");
    assert.equal(tag(), undefined);
    disclosure.dispatchEvent(new Event("click"));
    assert.equal(disclosure.getAttribute("aria-expanded"), "true");
    assert.equal(tag().textContent, "Tag: 2");
    const next = { ...filters, [project ? "ptag" : "wtag"]: "gamma" };
    assert(view.update({ project, filters: next }));
    await refresh;
    assert(root.contains(input));
    assert(root.contains(disclosure));
    assert.equal(disclosure.textContent, "Filters (2)");
    assert.equal(tag().textContent, "Tag: #gamma");
    const args = { ...(project ? { project } : { all: true }), limit, view: "all", text: "note",
      status: "planned", exclude_decisions: true, include_status_history: true, tree_context: true };
    assert.deepEqual(api.calls, [["alpha", "beta"], ["gamma"]].flatMap(tag => [
      ["task_list", { ...args, tag }], ["task_list", { ...args, tag, cursor: "next" }],
    ]));
    assert.equal(view.update({ project, filters: { ...next, [project ? "proot" : "wroot"]: "1" } }), false);
    view.dispose();
  });
}

for (const [name, mount, operation, heading] of [
  ["All tasks", mountTasks, "task_list", "Ori did not read the tasks."],
  ["Project tree", mountTree, "task_list", "Ori did not read the task tree."],
  ["Decisions", mountDecisions, "task_decisions", "Ori did not read the decisions."],
  ["Flows", mountFlows, "flow_list", "Ori did not read the flows."],
]) {
  test(name + " keeps loaded rows and retries exactly one page after a failed read", async t => {
    const root = listRoot(t);
    const project = "/ledger";
    const memory = { pages: 1 };
    const failure = Object.assign(new Error("Page unavailable"), { code: "internal" });
    const reads = [];
    let failedPage = 1;
    const overview = { status: projectStatus([project]) };
    overview.status.counts.open_decisions = 3;
    overview.status.flow_states.closed = 3;
    const change = { overview, reload: true, canApply: () => true };
    let refresh;
    const ui = {
      taskView: { mode: "tree" },
      api: {
        isError: (error, code) => error === failure && (code === null || code === error.code),
        isUnreachable: () => false,
        async call(method, args) {
          assert.equal(method, operation);
          const page = args.cursor ?? 1;
          reads.push(page);
          if (page === failedPage) throw failure;
          const id = "T-" + page;
          return { items: [listRow(method, project, id, "Record " + page)],
            next_cursor: page < 3 ? page + 1 : null, unavailable: [] };
        },
      },
      projects: { name: () => "Ledger", mark: () => "L" },
      vocabulary: { displayStatus: row => row.status, kinds: {}, closures: {}, status: { planned: "Planned" },
        findingSeverities: ["low", "medium", "high", "critical"],
        decisions: { planned: "Open" }, statusGlyphs: { planned: "○" }, flows: { closed: "Closed", absent: "Absent" } },
      clock: { zone: "UTC" }, drafts: { dirty: () => false }, storage: { read: () => null },
      router: { memory: () => memory, remember: fields => Object.assign(memory, fields), href: () => "/", projectPage: () => ({ project }) },
      live: { reloadView: () => refresh = view.refresh(change) },
    };
    ui.readErrors = { storage: ui.storage, name: ui.projects.name };
    const view = mount(ui, root, { project: mount === mountTree ? project : null, filters: { fstate: "closed", scope: "all" } });
    const more = () => root.descendants().find(el => el.tag === "button" && el.textContent === "Load more");
    if (mount === mountFlows) {
      await view.refresh(change);
      assert(root.textContent.includes("Ori did not read the flows."));
      assert.equal(more(), undefined);
    } else {
      await assert.rejects(view.refresh(change), failure);
    }
    failedPage = 2;
    reads.length = 0;
    await view.refresh(change);
    assert(root.textContent.includes("Record 1"));
    more().dispatchEvent(new Event("click"));
    assert.equal(memory.pages, 1, "History must not advance while the read is pending");
    await refresh;
    assert.deepEqual(reads, [1, 1, 2]);
    assert(root.textContent.includes("Record 1"));
    assert(root.textContent.includes(failure.message));
    assert.equal(root.querySelector(".refusal").firstElementChild.textContent, heading);
    assert.equal(memory.pages, 1);
    failedPage = 3;
    more().dispatchEvent(new Event("click"));
    await refresh;
    assert.deepEqual(reads, [1, 1, 2, 1, 2]);
    assert.equal(memory.pages, 2);
    assert(root.textContent.includes("Record 2"));
    assert(!root.textContent.includes(failure.message));
    assert(more());
    more().dispatchEvent(new Event("click"));
    await refresh;
    assert.equal(memory.pages, 2);
    assert(root.textContent.includes("Record 2"));
    assert(root.textContent.includes(failure.message));
    failedPage = null;
    more().dispatchEvent(new Event("click"));
    await refresh;
    assert.deepEqual(reads.slice(5), [1, 2, 3, 1, 2, 3]);
    assert.equal(memory.pages, 3);
    assert(root.textContent.includes("Record 3"));
    assert.equal(more(), undefined);
  });
}

for (const detailed of [false, true]) {
  test((detailed ? "File dialog" : "File table") + " loads older revisions and retains the cursor on failure", async t => {
    const root = listRoot(t);
    const ref = { project: "/ledger", task: null, name: "report" };
    const revision = number => ({ source: "stored", revision: number, recorded_at: null, size: null, sha256: null });
    const file = { ...ref, location: ref.name, path: ref.name, ...revision(21), task_id: null, version_count: 21 };
    const first = { ...file, versions: Array.from({ length: 20 }, (_, i) => revision(21 - i)), more: true, next_cursor: "older" };
    const last = { ...file, versions: [revision(1)], more: false, next_cursor: null };
    const api = scriptedApi([first, Object.assign(new Error("Read failed"), { code: "internal" }), last, first, last]);
    api.isError = (error, code) => error.code != null && (code === null || error.code === code);
    api.preview = createApi(async url => new Response("Preview of " + url)).preview;
    api.downloadUrl = (_, name, number) => "/" + name + "/" + number;
    const ui = { api, clock: { zone: "UTC" }, projects: { name: () => "Ledger" } };
    const settle = () => new Promise(resolve => setImmediate(resolve));
    let dialog;
    if (detailed) {
      dialog = await openArtifactDialog(ui, { show: element => root.append(element) }, ref);
    } else {
      const list = fileList(ui, { ...ref, task, items: () => [file] });
      root.append(list.el);
      await list.refresh({ canApply: () => true });
      const control = root.descendants().find(el => el.attributes.has("data-revision"));
      control.dispatchEvent(new Event("click"));
      assert.equal(control.getAttribute("aria-expanded"), "true");
      const details = root.descendants().find(el => el.tag === "details");
      details.open = true;
      details.dispatchEvent(new Event("toggle"));
      await settle();
    }
    const links = () => root.descendants().filter(el => el.tag === "a" && el.textContent.startsWith("Download r"));
    const more = () => root.descendants().find(el => el.tag === "button" && el.textContent === "Load more");
    for (let attempt = 0; attempt < 2; attempt += 1) {
      assert.equal(links().length, 20);
      assert(more(), "Older revisions must remain reachable");
      more().dispatchEvent(new Event("click"));
      await settle();
      assert.deepEqual(api.calls.at(-1), ["artifact_show", { project: ref.project, name: ref.name, versions: true, cursor: "older" }]);
      if (attempt === 0) assert(root.textContent.includes("Read failed"));
    }
    assert.equal(links().length, 21);
    assert.equal(links().at(-1).getAttribute("href"), "/report/1");
    assert(!more());
    assert(!root.textContent.includes("Read failed"));
    assert(!root.textContent.includes("Load more"), "Remove the button when the last page arrives");
    if (detailed) {
      assert(root.textContent.includes("Revisions and checksums 21"));
      await dialog.refresh({ canApply: () => true });
      assert.deepEqual(api.calls.map(([, args]) => args.cursor), [undefined, "older", "older", undefined, "older"]);
      assert.equal(links().length, 21);
    }
  });
}

test("File revisions replay the requested depth after a stale cursor", async t => {
  const root = listRoot(t);
  const ref = { project: "/ledger", task: null, name: "report" };
  const revision = revision => ({ revision, source: "stored", size: null, sha256: null, recorded_at: null });
  const page = (numbers, next_cursor) => ({ ...ref, location: ref.name, path: ref.name, ...revision(3), versions: numbers.map(revision),
    more: next_cursor !== null, next_cursor });
  const api = scriptedApi([page([3], "expired"), staleError(), page([3, 2], "fresh"), page([1], null)]);
  api.preview = createApi(async url => new Response("Preview of " + url)).preview;
  api.downloadUrl = (_, name, number) => "/" + name + "/" + number;
  const ui = { api, clock: { zone: "UTC" }, projects: { name: () => "Ledger" } };
  await openArtifactDialog(ui, { show: dialog => root.append(dialog) }, ref);
  const more = root.descendants().find(el => el.tag === "button" && el.textContent === "Load more");
  assert(more);
  more.dispatchEvent(new Event("click"));
  await new Promise(resolve => setImmediate(resolve));
  assert.deepEqual(api.calls.map(([, args]) => args.cursor), [undefined, "expired", undefined, "fresh"]);
  assert.deepEqual(root.descendants().filter(el => el.tag === "a").map(el => el.textContent),
    ["Download r3", "Download r2", "Download r1", "Save copy"]);
});

function revisionDialog(t) {
  const root = listRoot(t);
  const ref = { project: "/ledger", task: null, name: "report.txt" };
  const revision = number => ({ revision: number, source: "stored", size: 20, sha256: "digest-" + number, recorded_at: null });
  const page = (latest, offset, next_cursor) => ({ ...ref, location: ref.name, path: ref.name, ...revision(latest), next_cursor, more: next_cursor !== null,
    versions: Array.from({ length: Math.min(20, latest - offset) }, (_, i) => revision(latest - offset - i)) });
  return { root, ref, page };
}

test("File dialog repaints the current revision and preview after a stale revision cursor", async t => {
  const { root, ref, page } = revisionDialog(t);
  const api = revisionApi([page(21, 0, "expired"), staleError(), page(22, 0, "fresh"), page(22, 20, null)]);
  await openRevisionDialog(root, ref, api);
  await new Promise(resolve => setImmediate(resolve));
  assert.equal(root.querySelector(".file-preview-body").textContent, "Preview of /report.txt/21");
  clickLoadMore(root);
  await new Promise(resolve => setImmediate(resolve));
  assert(root.textContent.includes("Download r22"));
  assert.equal(root.querySelector(".file-facts").textContent, "Current revisionr22SHA-256digest-22");
  assert.equal(root.querySelector(".file-sha256").textContent, "digest-22");
  assert.equal(root.descendants().find(el => el.tag === "a" && el.textContent === "Save copy").getAttribute("href"), "/report.txt/22");
  assert.equal(root.querySelector(".file-preview-body").textContent, "Preview of /report.txt/22");
  assert(root.querySelector("details").open);
});

function unreadable(project) {
  return { project, error: { code: "project_unavailable", message: "Project unavailable", cause: "Access denied", fix: "Restore access." } };
}

for (const matched of [true, false]) {
  test("Command palette reports unavailable projects " + (matched ? "beside matches" : "without matches"), async t => {
    const root = listRoot(t);
    let pending;
    root.ownerDocument.defaultView.setTimeout = callback => { pending = callback; };
    async function read() {
      const callback = pending;
      pending = null;
      assert.equal(typeof callback, "function");
      await callback();
    }
    const items = matched ? [taskRow("/ledger", task, "Readable task")] : [];
    const api = scriptedApi([{ items, unavailable: [unreadable("/lost")] }, { items: [], unavailable: [] }]);
    const ui = { api, projects: { name: path => path.slice(1) } };
    openCommands(ui, { show(dialog) { dialog.isConnected = true; root.append(dialog); } }, "commands", [], []);
    await read();
    if (matched) assert(root.textContent.includes("Readable task"));
    assert(!root.textContent.includes("No matching commands."));
    assert(root.textContent.includes("lost could not be read: Access denied."));
    assert.deepEqual(root.descendants().filter(el => el.getAttribute("role") === "status").map(el => el.className), ["readerr"]);
    const retry = root.descendants().find(el => el.tag === "button" && el.textContent === "Retry");
    retry.dispatchEvent(new Event("click"));
    await read();
    assert.equal(api.calls.length, 2);
    assert(!root.textContent.includes("Access denied"));
    assert(root.textContent.includes("No matching commands."));
  });
}

test("Command palette collapses two unavailable projects and expands their individual banners", async t => {
  const root = listRoot(t);
  let read;
  root.ownerDocument.defaultView.setTimeout = callback => { read = callback; };
  const api = scriptedApi([{ items: [], unavailable: [unreadable("/lost"), unreadable("/other")] }]);
  const state = new Map();
  const storage = { read: key => state.get(key), write: (key, value) => state.set(key, value) };
  openCommands({ api, storage, projects: { name: path => path.slice(1) } },
    { show(dialog) { dialog.isConnected = true; root.append(dialog); } }, "commands", [], []);
  await read();
  const toggle = root.querySelector(".readerr readerr-toggle");
  assert.equal(toggle.getAttribute("aria-expanded"), "false");
  assert(toggle.textContent.includes("Unavailable projects: 2 · lost, other"));
  assert(!root.textContent.includes("Retry"));
  toggle.dispatchEvent(new Event("click"));
  assert.equal(root.descendants().filter(el => el.tag === "button" && el.textContent === "Retry").length, 2);
  assert.deepEqual(root.descendants().filter(el => el.getAttribute("role") === "status").map(el => el.className),
    ["readerr", "readerr"]);
});

for (const project of [null, "/ledger"]) {
  test("Decisions use served totals including historical unanswered records for " + (project ?? "all projects"), async t => {
    const mount = (ui, root, route) => mountDecisions(ui, root, { ...route, project });
    const calls = [];
    const { root, overview, reload } = workspaceList(t, mount, {}, async (_, args) => {
      calls.push(args.state);
      return { items: [], next_cursor: null, unavailable: [] };
    });
    Object.assign(overview.status.counts, { answered_decisions: 22, all_decisions: 25 });
    Object.assign(overview.status.projects[0], { open_decisions: 0, answered_decisions: 13, all_decisions: 14 });
    await reload();
    const badges = root.descendants().filter(el => el.className === "tabcount").map(el => el.textContent);
    assert.deepEqual(badges, project === null ? ["0", "22", "25"] : ["0", "13", "14"]);
    assert.deepEqual(calls, ["open"]);
  });
}

test("Decisions without served totals show only a lower bound for the answered page", async t => {
  const api = scriptedApi([
    { items: [], next_cursor: null, unavailable: [] },
    { items: [decisionRow(2, ["Choose"], { resolution: "answered" })], next_cursor: "older", unavailable: [] },
  ]);
  const { root, reload } = workspaceList(t, mountDecisions, {}, api.call);
  await reload();
  assert.deepEqual(api.calls.map(([, args]) => args.state), ["open", "answered"]);
  const badges = root.descendants().filter(el => el.className === "tabcount");
  assert.deepEqual(badges.filter(el => !el.hidden).map(el => el.textContent), ["0", "1+"]);
  assert.equal(badges.length, 2);
});

test("A project reported by both overview and list keeps the overview cause and one Retry", async t => {
  const page = unreadable("/lost");
  page.error.cause = "List read failed";
  const { root, overview, reload } = workspaceList(t, mountTasks, {}, async () =>
    ({ items: [], unavailable: [page], next_cursor: null }));
  overview.status.projects[1] = unreadable("/lost");
  await reload();
  assert(root.textContent.includes("lost could not be read: Access denied."));
  assert(!root.textContent.includes(page.error.cause));
  assert.equal(root.descendants().filter(el => el.textContent === "Retry").length, 1);
});

test("Tag picker includes the unavailable project count with partial counts", { timeout: 2000 }, async t => {
  listRoot(t);
  const { tagPicker } = await import("../src/admin/tags.js");
  const api = scriptedApi([{ items: [], unavailable: [unreadable("/lost"), unreadable("/other")] }]);
  const picker = tagPicker({ api }, { all: true }, [], () => {});
  while (!picker.el.textContent.includes("Partial tag counts")) await new Promise(setImmediate);
  assert(picker.el.textContent.includes("Partial tag counts · Unavailable projects: 2"));
});

async function mountSearchResults(t, root, api, project, search, href) {
  api.settings = async () => ({ semantic_search: true });
  const view = openSearch({ api, vocabulary: { kinds: {}, status: {}, flows: { absent: "Absent" } },
    projects: { name: () => "Ledger" }, router: { route: () => ({ project }), href } },
    { show(node) { node.isConnected = true; root.append(node); } }, { search });
  t.after(() => view.dispose());
  await view.refresh({ canApply: () => true });
}

for (const departed of [false, true]) {
  test("Retry finishes " + (departed ? "after leaving the page" : "on the same page"), async t => {
    const root = listRoot(t);
    const doc = root.ownerDocument;
    const button = doc.createElement("button");
    button.isConnected = true;
    button.dataset.focus = "retry-read:/lost";
    root.append(button);
    button.focus();
    const held = Promise.withResolvers();
    const receipts = [];
    const pending = retryRead({
      refresh: () => held.promise, name: path => path.slice(1), toast: text => receipts.push(text),
      refocus(document, key) { receipts.push(key); document.body.focus(); },
    }, button, "/lost", () => true);
    button.remove();
    button.isConnected = false;
    if (departed) root.focus();
    assert.deepEqual(receipts, []);
    held.resolve(!departed);
    await pending;
    assert.deepEqual(receipts, departed ? [] : ["retry-read:/lost", "lost is readable again."]);
    if (departed) assert.equal(doc.activeElement, root);
  });
}

function workspaceList(t, mount, filters, call) {
  const root = listRoot(t);
  const status = projectStatus(["/ledger", "/lost"]);
  const overview = { status, flows: [], flowUnavailable: [] };
  const toasts = [];
  let refresh;
  const reload = () => refresh = view.refresh({ overview, canApply: () => true }).then(() => true);
  const ui = {
    taskView: { mode: "tree" },
    api: { call, isError: (error, code) => error.code != null && (code === null || error.code === code),
      isNotFound: error => error.code === "not_found", isUnreachable: () => false },
    projects: { name: path => path.slice(1), mark: () => "L", key: () => "BCN" },
    vocabulary: { displayStatus: row => row.status, kinds: {}, closures: {}, status: { planned: "Planned" },
      findingSeverities: ["low", "medium", "high", "critical"],
      decisions: { planned: "Open" }, statusGlyphs: { planned: "○" }, flows: { closed: "Closed", absent: "Absent", running: "Running", waiting: "Waiting" },
      timelineGroups: [{ key: "status", events: ["status"], label: "Status", default: true }],
      eventVerbs: { status: "changed status" } },
    clock: { zone: "UTC", now: () => 0, date: value => new Date(value) },
    drafts: { dirty: () => false }, storage: { read: () => null },
    router: { page: () => ({}), href: () => "/", projectPage: () => ({}), memory: () => null, remember() {} },
    live: { refresh: reload, reloadView: reload },
    toast: text => toasts.push(text),
  };
  ui.readErrors = { storage: ui.storage, name: ui.projects.name, refresh: reload, toast: ui.toast };
  const view = mount(ui, root, { project: null, filters });
  const click = label => {
    const button = root.descendants().find(el => el.tag === "button" && el.textContent === label);
    assert(button, label);
    button.dispatchEvent(new Event("click"));
    return refresh;
  };
  return { root, overview, toasts, clock: ui.clock, reload, click, update: filters => {
    view.update({ filters });
    return refresh;
  } };
}

for (const [name, mount, filters, source] of [
  ["All tasks", mountTasks, {}, "task_list"],
  ["Decisions", mountDecisions, { scope: "all" }, "any"],
  ["Open decisions count", mountDecisions, { scope: "open" }, "answered"],
  ["Closed flows", mountFlows, { fstate: "closed" }, "closed"],
  ["Active flows", mountFlows, {}, "active"],
  ["Needs you blocked tasks", mountNeeds, {}, "blocked"],
  ["Needs you waiting flows", mountNeeds, {}, "waiting"],
  ["Needs you in progress", mountNeeds, {}, "in_progress_roots"],
  ["Needs you flow budgets", mountNeeds, {}, "active"],
]) {
  test(name + " shows a list failure once alongside readable projects", async t => {
    const lost = unreadable("/lost");
    const { root, overview, reload } = workspaceList(t, mount, filters, async (operation, args) => {
      assert.equal(args.all, true);
      const part = args.attention ?? args.state ?? operation;
      const record = listRow(operation, "/ledger", "T-1", "Readable record");
      if (part === "waiting") Object.assign(record, { state: "waiting", wait: { key: null, reason: "Approval" } });
      const items = args.state === "answered" || mount === mountNeeds && part !== source ? [] : [record];
      return { items, next_cursor: null, unavailable: part === source ? [lost] : [] };
    });
    if (source === "active") {
      overview.flowUnavailable = [lost];
      overview.flows = [{ ...listRow("flow_list", "/ledger", "T-1", "Readable record"), state: "running" }];
    }
    await reload();
    assert(root.textContent.includes("Readable record"));
    assert(root.textContent.includes("lost could not be read: Access denied. Restore access."));
    assert.equal(root.descendants().filter(el => el.textContent === "Retry").length, 1);
    if (mount !== mountTasks) assert(root.textContent.includes("Unavailable projects: 1"));
    assert.equal(overview.status.projects[1].error, undefined);
  });
}

for (const [name, mount] of [["Tasks", mountTasks], ["Decisions", mountDecisions]]) {
  test(name + " groups rows registered after the overview", async t => {
    const row = mount === mountDecisions ? decisionRow(1, ["First"]) : taskRow("/added", "L-T-1", "Added task");
    const { root, reload, overview } = workspaceList(t, mount, mount === mountDecisions ? { scope: "all" } : {},
      async () => ({ items: [{ ...row, project: "/added" }], unavailable: [], next_cursor: null }));
    await reload();
    const groups = root.descendants().filter(node => node.tag === "section" && node.getAttribute("data-project") === "/added");
    assert.equal(groups.length, 1);
    assert(groups[0].textContent.includes(row.title));
    assert.deepEqual(overview.status.projects.map(entry => entry.project), ["/ledger", "/lost"]);
  });
}

for (const ancestors of [null, [{ id: "L-T-2", title: "Parent" }]]) {
  test("Search separates a pinned log from a same-name file " + (ancestors ? "with" : "without") + " ancestry", async t => {
    const root = listRoot(t);
    const project = "/ledger";
    const task = "L-T-1";
    const pin = { project, task_id: task, artifact: "measurements", line: 1, highlights: [] };
    const items = [
      { ...pin, type: "event", field: "log", hit: "event:43", text: "Sample", snippet: "Sample", source_label: "Log",
        task_title: "Root task", task_archived: true, source: null, ancestors, ancestors_omitted: ancestors ? 0 : null,
        revision: "43", flow_state: null },
      { ...pin, type: "artifact", field: "file", hit: "file:2", text: "Sample", snippet: "Sample", source: "stored", revision: "2" },
    ];
    const api = scriptedApi([{ items, next_cursor: null, partial: false, coverage: [], unavailable_count: 0 }]);
    await mountSearchResults(t, root, api, project, "Sample", route => JSON.stringify(route.dialog));
    await new Promise(setImmediate);
    const links = root.descendants().filter(node => node.tag === "a" && node.className.includes("search-hit"));
    assert.deepEqual(links.map(link => JSON.parse(link.getAttribute("href"))), [
      { kind: "task", project, id: task, tab: "log" }, { kind: "artifact", project, task, name: pin.artifact },
    ]);
    assert.match(links[0].textContent, /Root task.*Log/);
    assert.doesNotMatch(links[0].textContent, /Linked|measurements|r43/);
    const path = links[0].querySelector(".search-where");
    if (ancestors) assert.equal(path.textContent, "Ledger / Parent");
    else assert.equal(path, null);
    assert.match(links[1].textContent, /Stored.*measurements.*r2/);
  });
}

test("Search paths use verbose hits without task reads", async t => {
  const root = listRoot(t);
  const task = { project: "/ledger", task_id: "L-T-1", task_title: "Note", task_archived: true,
    type: "task", field: "title", text: "Note", line: 1, artifact: null, source: null, snippet: "Note", highlights: [], flow_state: null,
    ancestors: [{ id: "L-T-3", title: "Parent" }], ancestors_omitted: 2 };
  const items = [task, { ...task, task_id: "L-T-2", ancestors: [], ancestors_omitted: 0 }]
    .map(hit => ({ ...hit, hit: hit.task_id }));
  const api = scriptedApi([{ items, next_cursor: null, partial: false, coverage: [], unavailable_count: 0 }]);
  await mountSearchResults(t, root, api, "/ledger", "Note", () => "/");
  await new Promise(resolve => setImmediate(resolve));
  assert.deepEqual(api.calls.map(([op]) => op), ["search_query"]);
  assert.equal(api.calls[0][1].verbose, true);
  assert.deepEqual(root.descendants().filter(el => el.className === "search-where").map(el => el.textContent),
    ["Ledger / … 2 levels / Parent", "Ledger"]);
});

test("Links use listed peers without task reads", async () => {
  const scope = { project: "/ledger", task: "A" };
  const items = [{ edge: { source: "B", relation: "block", target: "A" },
    peer: { id: "B", title: "Blocked", status: "planned", type: "task", archived: false, ancestor_historical: false } }];
  const api = scriptedApi([{ project: scope.project, generation: 1, items, next_cursor: null }]);
  const links = await readLinks({ api }, scope);
  assert.deepEqual(api.calls, [["task_links", scope]]);
  assert.deepEqual(links, items);
});

test("Answered decision detail reads only the pinned options continuation", async () => {
  const ref = { project: "/ledger", id: "L-Q-1" };
  const options = ["ABC", "灯".repeat(2000)];
  const detail = fullDecision(1, options, { author: { kind: "owner" }, resolution: "answered", options: [],
    answered_at: "2026-03-01", options_total: 2, continuations: [{ field: "/options", encoding: "json", cursor: "pinned", offset: 0, total: Buffer.byteLength(JSON.stringify(options)) }] });
  const api = scriptedApi([{ text: JSON.stringify(options), eof: true, next_cursor: null }]);
  const row = await decisionDetail({ api }, ref, detail);
  assert.deepEqual(api.calls, [["task_read", { project: ref.project, task: ref.id, cursor: "pinned" }]]);
  assert.deepEqual(row.asker, detail.author);
  assert.equal(row.answered_at, detail.answered_at);
  assert.equal(row.options_total, options.length);
  assert.deepEqual(row.option_previews, options.map(label => ({ label, truncated: false })));
});

for (const scope of ["all", "project"]) {
  test("Search labels task files and links to their owners in " + (scope === "all" ? "All Projects" : "one project"), async t => {
    const root = listRoot(t);
    const projects = scope === "all" ? ["/x/beacon", "/y/beacon"] : ["/x/beacon"];
    const ui = {
      vocabulary: { kinds: {}, status: {} },
      projects: { name: path => path.slice(1) },
      router: { route: () => ({ project: projects[0] }), href: route => JSON.stringify(route.dialog) },
      api: {
        settings: async () => ({ semantic_search: true }),
        async call(operation, args) {
          assert.equal(operation, "search_query");
          assert.equal(args.all === true, scope === "all");
          const items = projects.map(project => ({ project, hit: project, task_id: "BCN-T-1", artifact: "log.txt",
            revision: "2", type: "artifact", field: "location", text: "log.txt", line: 1, snippet: "log.txt", highlights: [], source_label: "Location",
            source: scope === "all" ? "linked" : "stored",
            location: scope === "all" ? "storage/" + "a".repeat(64) + "/log.txt" : "opaque" }));
          return { items, partial: false, coverage: [], unavailable_count: 0, next_cursor: null };
        },
      },
    };
    const view = openSearch(ui, { show(node) { node.isConnected = true; root.append(node); } },
      { search: "log.txt", sscope: scope });
    t.after(() => view.dispose());
    await view.refresh({ canApply: () => true });
    await new Promise(resolve => setImmediate(resolve));
    const links = root.descendants().filter(node => node.getAttribute("data-artifact") === "log.txt");
    for (const link of links) {
      assert.equal(link.querySelector(".search-file-kind").textContent, scope === "all" ? "Linked" : "Stored");
      assert.equal(Boolean(link.querySelector(".search-snippet")), scope === "all");
    }
    assert.deepEqual(links.map(link => JSON.parse(link.getAttribute("href"))),
      projects.map(project => ({ kind: "artifact", project, name: "log.txt", task: "BCN-T-1" })));
    assert.deepEqual(links.map(link => link.querySelector(".search-where").textContent), scope === "all"
      ? ["File on BCN-T-1 · x/beacon", "File on BCN-T-1 · y/beacon"] : ["File on BCN-T-1"]);
  });
}

for (const collapsed of [false, true]) {
  test("All tasks shows returned rows and counts alongside " + (collapsed ? "collapsed warnings" : "a warning until Retry confirms recovery"), async t => {
    const row = taskRow("/lost", "BCN-T-1", "Recovered task");
    const { root, overview, reload, click, toasts } = workspaceList(t, mountTasks, {}, async () =>
      ({ items: [row], next_cursor: null, unavailable: [] }));
    const projects = overview.status.projects;
    projects[1] = unreadable("/lost");
    if (collapsed) projects[0] = unreadable("/ledger");
    await reload();
    assert(root.textContent.includes("Recovered task"));
    assert(!root.textContent.includes("No tasks in this segment"));
    assert.equal(root.querySelector(".workspace-group-count").textContent, "1 task");
    assert(root.textContent.includes("1 shown, all loaded."));
    if (collapsed) {
      assert(root.textContent.includes("Unavailable projects: 2 · ledger, lost"));
      assert(!root.querySelector(".readerr"));
    } else {
      assert(root.querySelector(".readerr").textContent.includes("lost could not be read"));
      await click("Retry");
      assert.deepEqual(toasts, []);
      projects[1] = { project: "/lost" };
      await click("Retry");
      assert.deepEqual(toasts, ["lost is readable again."]);
      assert(!root.querySelector(".readerr"));
      assert(root.textContent.includes("Recovered task"));
    }
  });
}

test("Closed flows keeps Retry after a failed read of an empty list until recovery is confirmed", async t => {
  const partial = { items: [], next_cursor: null, unavailable: [unreadable("/lost")] };
  const pages = scriptedApi([partial, Object.assign(new Error("Flow read failed"), { code: "internal" }),
    partial, { items: [], next_cursor: null, unavailable: [] }]);
  const { root, reload, click, toasts } = workspaceList(t, mountFlows, { fstate: "closed" }, pages.call);
  await reload();
  await click("Retry");
  assert(root.textContent.includes("Flow read failed"));
  assert.deepEqual(toasts, []);
  await click("Retry");
  assert.deepEqual(toasts, []);
  await click("Retry");
  assert.deepEqual(toasts, ["lost is readable again."]);
  assert(!root.querySelector(".readerr"));
});

test("Flows cannot confirm overview recovery while the first list read still fails", async t => {
  const failure = Object.assign(new Error("Flow read failed"), { code: "internal" });
  const pages = scriptedApi([failure, failure]);
  const { overview, root, reload, click, toasts } = workspaceList(t, mountFlows, { fstate: "all" }, pages.call);
  overview.status.projects[1] = unreadable("/lost");
  await reload();
  overview.status.projects[1] = { project: "/lost" };
  await click("Retry");
  assert(root.textContent.includes("Flow read failed"));
  assert.deepEqual(toasts, []);
});

function timelinePage(id, next, unavailable) {
  return { items: [{ type: "status", event_id: "event-" + id, project: "/ledger", task_id: "T-" + id }],
    next_cursor: next, unavailable };
}

test("Projects includes open flows and keeps unreadable projects outside the count", async t => {
  const { root, overview, reload } = workspaceList(t, mountProjects, {}, assert.fail);
  const row = project => ({ project, open_tasks: 0, open_decisions: 0, states: {}, flow_states: {} });
  const entries = [row("/ledger"), row("/lost")];
  overview.status.projects = entries;
  await reload();
  assert(root.textContent.includes("No projects with open work"));
  entries[1] = unreadable("/lost");
  for (const state of ["running", "waiting", "paused"]) {
    entries[0].flow_states = { [state]: 1, closed: 1 };
    await reload();
    const listed = root.descendants().filter(node => node.className === "workspace-project-row");
    assert.deepEqual(listed.map(node => node.getAttribute("data-project")), ["/ledger", "/lost"]);
    assert.deepEqual(root.descendants().filter(node => node.className === "tabcount").map(node => node.textContent), ["1", "2"]);
  }
});

for (const [total, choice, omitted] of [[25, 23, 4], [25, null, 5], [2, 1, 0]]) {
  test("Answered decision counts undisplayed options for " + total + " and choice " + choice, t => {
    listRoot(t);
    const options = Array.from({ length: total }, (_, i) => "Choice " + (i + 1));
    const ui = { drafts: { track: () => ({}) },
      vocabulary: { displayStatus: row => row.resolution, decisions: { answered: "Answered" }, statusGlyphs: { answered: "●" } } };
    const answer = choice ? options[choice - 1] : "Written";
    const row = decisionRow(1, options, { resolution: "answered", answerer: { kind: "owner" }, answer, chosen_option: choice });
    const { el } = decisionCard(ui, row, { context: false, open: true });
    const ids = el.descendants().map(n => n.getAttribute("data-option-number")).filter(n => n !== null);
    assert.deepEqual(ids, [...options.slice(0, 20).map((_, i) => String(i + 1)), ...choice > 20 ? [String(choice)] : []]);
    assert.equal(el.textContent.includes(answer), true);
    if (omitted) assert(el.textContent.includes("+" + omitted + " more options"), el.textContent);
    else assert(!el.textContent.includes("more options"));
  });
}

test("Needs you uses the overview for totals and actual rows for jumps", async t => {
  const { root, overview, reload } = workspaceList(t, mountNeeds, {}, async () =>
    ({ items: [], next_cursor: null, unavailable: [] }));
  Object.assign(overview.status.counts, { blocked: 3, waiting_flows: 7 });
  await reload();
  const count = name => root.descendants().find(e => e.getAttribute("data-count") === name).textContent;
  assert.equal(count("blocked"), "3");
  assert.equal(count("waiting"), "7");
  assert(!root.textContent.includes("Nothing needs you"));
  assert.equal(root.descendants().filter(e => e.className === "needs-jump").length, 0);
});

for (const notice of ["none", "merged", "held"]) {
  for (const failed of [false, true]) {
    test("Workspace Timeline Load older with notice " + notice + (failed ? " and retry" : ""), async t => {
      const reads = [];
      const depths = [];
      let changed = false;
      let held = false;
      let pending;
      let queue;
      const setup = (ui, root, route) => {
        ui.router.remember = ({ pages }) => depths.push(pages);
        ui.live.reloadView = () => pending = queue.enqueue({ fetch: false, projects: null, view: true, reload: true, layers: new Set() });
        const view = mountTimeline(ui, root, route);
        const state = shellState({ route, overview: { status: projectStatus(["/ledger"]) }, mounted: { view, stale: new Set(), loading: false } });
        queue = createQueue(state, {
          interacting: () => held,
          loadOverview: async () => { changed = true; return true; },
        });
        return view;
      };
      let fail = failed;
      const { root, clock, reload, click } = workspaceList(t, setup, { period: "24h" }, async (_, args) => {
        reads.push(args);
        if (args.cursor && fail) {
          fail = false;
          throw Object.assign(new Error("Page failed"), { code: "internal" });
        }
        if (args.cursor === "old") return timelinePage(2, null, []);
        if (args.cursor === "new") return timelinePage(1, "old", []);
        return changed ? timelinePage(3, "new", []) : timelinePage(1, "old", []);
      });
      const ids = () => root.descendants().map(e => e.getAttribute("data-event-id")).filter(id => id !== null);
      await reload();
      clock.now = () => 60_000;
      const notify = () => queue.enqueue({ fetch: true, projects: new Set(["/ledger"]), view: false, layers: new Set() });
      if (notice === "held") {
        held = true;
        await notify();
        assert.deepEqual(ids(), ["event-1"]);
        held = false;
      }
      const alert = notice === "merged" ? notify() : null;
      click("Load older");
      if (alert) assert.equal(pending, alert);
      await pending;
      if (failed) {
        assert(root.textContent.includes("Page failed"));
        assert.deepEqual(ids(), ["event-1"]);
        assert.deepEqual(depths, []);
        click("Retry");
        await pending;
      }
      const extra = notice === "none" ? ["old"] : [undefined, "new"];
      assert.deepEqual(ids(), notice === "none" ? ["event-1", "event-2"] : ["event-3", "event-1"]);
      assert.deepEqual(reads.map(args => args.cursor), [undefined, ...failed ? extra : [], ...extra]);
      assert.deepEqual(depths, [2]);
      if (notice === "none") assert.deepEqual(reads.at(-1), { ...reads[0], cursor: "old" });
      else assert.notEqual(reads.at(-1).since, reads[0].since);
    });
  }
}

for (const outcome of ["failed", "superseded"]) {
  test("Timeline rebuilds both pages after a live change during a " + outcome + " append", async t => {
    const reads = [];
    let canApply = true;
    let changed = false;
    let depth = 1;
    const setup = (ui, root, route) => {
      ui.router.remember = ({ pages }) => { depth = pages; };
      const view = mountTimeline(ui, root, route);
      return { refresh: change => view.refresh({ ...change, projects: new Set(["/ledger"]), reload: !changed,
        invalidated: changed, canApply: () => canApply }) };
    };
    const { root, reload, click } = workspaceList(t, setup, {}, async (op, args) => {
      reads.push(args.cursor);
      if (!changed && args.cursor) {
        if (outcome === "failed") throw Object.assign(new Error("Read failed"), { code: "internal" });
        canApply = false;
      }
      const id = changed ? (args.cursor ? 1 : 3) : (args.cursor ? 2 : 1);
      return timelinePage(id, id === 3 ? "new" : "old", []);
    });
    await reload();
    await click("Load older");
    canApply = changed = true;
    await reload();
    assert.deepEqual(reads, [undefined, "old", undefined, "new"]);
    assert.equal(depth, 2);
    assert.deepEqual(root.descendants().filter(e => e.getAttribute("data-event-id") !== null).map(e => e.getAttribute("data-event-id")), ["event-3", "event-1"]);
    await reload();
    assert.equal(depth, 2);
    assert.deepEqual(reads.slice(4), [undefined, "new"]);
  });
}

for (const [name, mount, label] of [["Timeline", mountTimeline, "Load older"], ["Closed flows", mountFlows, "Load more"]]) {
  for (const outcome of ["failed", "superseded"]) {
    test(name + " keeps a page request after a " + outcome + " read until applied", async t => {
      let canApply = true;
      let depth = 1;
      const setup = (ui, root, route) => {
        ui.router.memory = () => ({ pages: depth });
        ui.router.remember = ({ pages }) => { depth = pages; };
        const view = mount(ui, root, route);
        return { refresh: change => view.refresh({ ...change, reload: true, canApply: () => canApply }) };
      };
      let lastPage;
      let attempts = 0;
      const { root, reload, click } = workspaceList(t, setup, { fstate: "closed" }, async (operation, args) => {
        const page = args.cursor ?? 1;
        lastPage = page;
        if (page === 2 && ++attempts === 1) {
          if (outcome === "failed") throw Object.assign(new Error("Read failed"), { code: "internal" });
          canApply = false;
        }
        if (mount === mountTimeline) return timelinePage(page, page + 1, []);
        return { items: [listRow(operation, "/ledger", "T-" + page, "Record " + page)], next_cursor: page + 1, unavailable: [] };
      });
      await reload();
      await click(label);
      assert.equal(lastPage, 2);
      assert.equal(depth, 1);
      assert(!root.textContent.includes("T-2"));
      canApply = true;
      await reload();
      assert.equal(lastPage, 2);
      assert.equal(depth, 2);
      assert(root.textContent.includes("T-2"));
      await reload();
      assert.equal(lastPage, 2);
      assert.equal(depth, 2);
    });
  }
}

test("Timeline marks only the last loaded day while older events remain", async t => {
  const event = (id, day) => ({ ...timelinePage(id, null, []).items[0], recorded_date: "2026-12-" + day });
  const pages = scriptedApi([
    { items: [event(1, 27), event(2, 26), event(3, 26)], next_cursor: "older", unavailable: [] },
    { items: [event(4, 26), event(5, 25)], next_cursor: "last", unavailable: [] },
    { items: [event(6, 24)], next_cursor: null, unavailable: [] },
  ]);
  const { root, reload, click } = workspaceList(t, mountTimeline, {}, pages.call);
  const counts = () => root.querySelector(".timeline-days").children.map(day => day.querySelector(".count-neutral").textContent);
  await reload();
  assert.deepEqual(counts(), ["1 event", "2+ events"]);
  await click("Load older");
  assert.deepEqual(counts(), ["1 event", "3 events", "1+ events"]);
  await click("Load older");
  assert.deepEqual(counts(), ["1 event", "3 events", "1 event", "1 event"]);
});

test("Timeline sends explicit empty groups and renders the page selected by the daemon", async t => {
  const pages = scriptedApi([{ items: [], next_cursor: null, unavailable: [] }, timelinePage(1, null, [])]);
  const mount = (ui, root, route) => {
    ui.vocabulary.timelineGroups.push({ key: "notes", events: ["note"], label: "Notes", default: true });
    return mountTimeline(ui, root, route);
  };
  const { root, reload, update } = workspaceList(t, mount, { types: "" }, pages.call);
  await reload();
  assert(root.textContent.includes("No events match these filters."));
  await update({ types: "note" });
  assert.deepEqual(pages.calls, [
    ["timeline", { all: true, groups: [], limit: 50 }],
    ["timeline", { all: true, groups: ["notes"], limit: 50 }],
  ]);
  assert(root.textContent.includes("T-1"));
});

for (const period of ["24h", "7d"]) {
  test("Timeline " + period + " keeps the cursor's original time range after a failed refresh", async t => {
    const requests = [];
    const { clock, root, reload, click } = workspaceList(t, mountTimeline, { period }, async (_, args) => {
      requests.push(args);
      if (requests.length === 2) throw Object.assign(new Error("Refresh failed"), { code: "internal" });
      if (args.cursor && args.since !== requests[0].since) throw staleError();
      return args.cursor ? timelinePage(2, null, []) : timelinePage(1, "older", []);
    });
    await reload();
    clock.now = () => 60_000;
    await reload();
    assert.notEqual(requests[0].since, requests[1].since);
    assert(root.textContent.includes("Refresh failed"));
    await click("Load older");
    assert.deepEqual(requests[2], { ...requests[0], cursor: "older" });
    assert(root.textContent.includes("T-2"));
  });
}

test("Timeline restart clears the stale page even if the new read fails", async t => {
  const pages = scriptedApi([timelinePage(1, "older", [unreadable("/lost")]), staleError(),
    Object.assign(new Error("Restart failed"), { code: "internal" }), timelinePage(2, null, [])]);
  const { root, reload, click } = workspaceList(t, mountTimeline, {}, pages.call);
  await reload();
  await click("Load older");
  await click("Restart from newest");
  assert(root.textContent.includes("Restart failed"));
  assert(!root.textContent.includes("T-1"));
  assert(!root.textContent.includes("Restart from newest"));
  assert(!root.querySelector(".readerr"));
  await click("Retry");
  assert(root.textContent.includes("T-2"));
});

for (const reason of ["unreadable", "removed"]) {
  test("Timeline keeps the chosen project for duplicate IDs when it becomes " + reason, async t => {
    const filters = { tl_task: "BCN-T-1", tl_project: "/lost" };
    const reads = [];
    const { root, overview, reload, click, update } = workspaceList(t, mountTimeline, filters, async (operation, args) => {
      if (operation === "task_projects") {
        assert.deepEqual(args, { all: true, task: "BCN-T-1" });
        const projects = overview.status.projects;
        return { projects: projects.filter(row => !row.error).map(row => row.project),
          unavailable: projects.filter(row => row.error) };
      }
      assert.equal(operation, "timeline");
      reads.push(args.project);
      return { items: [{ type: "status", event_id: "one", project: args.project, task_id: args.task }],
        next_cursor: null, unavailable: [] };
    });
    await reload();
    assert.deepEqual(reads, ["/lost"]);
    assert.equal(root.descendants().filter(el => el.getAttribute("aria-pressed") === "true" &&
      el.getAttribute("data-focus") === "timeline-project:/lost").length, 1);
    const projects = overview.status.projects;
    if (reason === "removed") projects.pop();
    else projects[1] = unreadable("/lost");
    await reload();
    assert.deepEqual(reads, ["/lost"], "No implicit switch to /ledger");
    assert.equal(root.querySelector(".timeline-days").childElementCount, 0);
    const choice = root.querySelector(".timeline-project-choice");
    assert(choice.textContent.includes(reason === "removed" ? "/lost is not a registered project" : "lost could not be read"));
    assert(root.textContent.includes("Choose a project above"));
    assert.deepEqual(choice.descendants().filter(el => el.tag === "button").map(el => el.getAttribute("data-focus")),
      ["timeline-project:/ledger"]);
    if (reason === "removed") {
      await update({ ...filters, tl_project: "/ledger" });
      assert.deepEqual(reads, ["/lost", "/ledger"]);
    } else {
      projects[1] = { project: "/lost" };
      await click("Retry");
      assert.deepEqual(reads, ["/lost", "/lost"]);
      assert(!root.querySelector(".readerr"));
    }
  });
}

for (const [code, message] of [
  ["project_unavailable", "lost could not be read"],
  ["not_found", "No task BCN-T-1 in lost"],
]) {
  test("Timeline requires a new choice after the chosen task lookup returns " + code, async t => {
    const filters = { tl_task: "BCN-T-1", tl_project: "/lost" };
    const reads = [];
    const { root, reload } = workspaceList(t, mountTimeline, filters, async (operation, args) => {
      if (operation === "task_projects") {
        return { projects: ["/ledger"], unavailable: code === "project_unavailable" ? [unreadable("/lost")] : [] };
      }
      reads.push(args.project);
      return timelinePage(1, null, []);
    });
    await reload();
    assert.deepEqual(reads, []);
    assert(root.textContent.includes(message));
    assert(root.textContent.includes("Choose a project above"));
    assert(root.descendants().some(el => el.getAttribute("data-focus") === "timeline-project:/ledger"));
    if (code === "project_unavailable") assert(root.querySelector(".readerr").textContent.includes("Retry"));
  });
}

test("Project Timeline restores served depth from the route and remembers only completed pages", async t => {
  const reads = [];
  const saved = [];
  const mount = (ui, root, route) => {
    ui.router.route = () => route;
    ui.router.memory = () => ({ pages: 2 });
    ui.router.remember = ({ pages }) => saved.push(pages);
    ui.live.refreshPanel = ui.live.reloadView;
    const panel = timelinePanel(ui, { project: "/ledger", task: null });
    panel.el.isConnected = true;
    root.append(panel.el);
    return panel;
  };
  const { reload, click } = workspaceList(t, mount, {}, async (_, args) => {
    reads.push(args.cursor);
    const page = args.cursor ?? 1;
    return timelinePage(page, page + 1, []);
  });
  await reload();
  assert.deepEqual(reads, [undefined, 2]);
  await click("Load older");
  assert.deepEqual(reads, [undefined, 2, 3]);
  assert.deepEqual(saved, [3]);
});

test("Project Timeline retries a failed task_projects read before loading events", async t => {
  const project = "/ledger";
  const task = "BCN-T-1";
  const failure = Object.assign(new Error("Ledger unavailable"), { code: "project_unavailable", fix: "Restore access." });
  const pages = scriptedApi([failure, { projects: [project], unavailable: [] }, timelinePage(1, null, [])]);
  let retry;
  const mount = (ui, root, route) => {
    ui.router.route = () => route;
    ui.live.refreshPanel = panel => retry = panel.refresh({ canApply: () => true });
    const panel = timelinePanel(ui, { project, task: null });
    panel.el.isConnected = true;
    root.append(panel.el);
    return panel;
  };
  const { root, reload } = workspaceList(t, mount, { tl_task: task }, pages.call);
  await reload();
  assert(root.textContent.includes(failure.message));
  const lookup = ["task_projects", { project, task }];
  assert.deepEqual(pages.calls, [lookup]);
  root.descendants().find(node => node.textContent === "Retry" && node.tag === "button").dispatchEvent(new Event("click"));
  await retry;
  assert.deepEqual(pages.calls, [lookup, lookup, ["timeline", { project, task, limit: 50 }]]);
  assert(!root.textContent.includes(failure.message));
  assert(root.textContent.includes("T-1"));
});

test("Timeline names a missing chosen project even without another match", async t => {
  const pages = scriptedApi([{ projects: [], unavailable: [] }]);
  const { root, overview, reload } = workspaceList(t, mountTimeline, { tl_task: "BCN-T-1", tl_project: "/lost" }, pages.call);
  overview.status.projects = [];
  await reload();
  assert(root.textContent.includes("/lost is not a registered project"));
  assert(!root.textContent.includes("Choose a project above"));
  assert.deepEqual(pages.calls, [["task_projects", { all: true, task: "BCN-T-1" }]]);
});

test("Timeline resolves a unique ID independent of the current project key", async t => {
  const pages = scriptedApi([{ projects: ["/ledger"], unavailable: [unreadable("/lost")] }, timelinePage(1, null, [])]);
  const { root, reload } = workspaceList(t, mountTimeline, { tl_task: "old-t-1" }, pages.call);
  await reload();
  assert.deepEqual(pages.calls, [
    ["task_projects", { all: true, task: "OLD-T-1" }],
    ["timeline", { project: "/ledger", task: "OLD-T-1", limit: 50 }],
  ]);
  assert(root.querySelector(".readerr").textContent.includes("lost could not be read"));
});

test("Timeline removes the project choice prompt when an ambiguous task ID becomes partial", async t => {
  const pages = scriptedApi([{ projects: ["/ledger", "/lost"], unavailable: [] }]);
  const { root, reload, update } = workspaceList(t, mountTimeline, { tl_task: "BCN-T-1" }, pages.call);
  await reload();
  assert(root.textContent.includes("Choose a project above"));
  await update({ tl_task: "BCN-T-" });
  assert(root.textContent.includes("Type a full task ID"));
  assert(!root.textContent.includes("Choose a project above"));
  assert.deepEqual(pages.calls, [["task_projects", { all: true, task: "BCN-T-1" }]]);
});

test("Timeline removes the date prompt when the range is corrected with a partial task ID", async t => {
  const filters = { period: "custom", since: "2026-01-02", until: "2026-01-01", tl_task: "BCN-T-" };
  const pages = scriptedApi([]);
  const { root, reload, update } = workspaceList(t, mountTimeline, filters, pages.call);
  await reload();
  assert(root.textContent.includes("Enter a valid date range"));
  await update({ ...filters, until: "2026-01-03" });
  assert(root.textContent.includes("Type a full task ID"));
  assert(!root.textContent.includes("Enter a valid date range"));
  assert.equal(pages.calls.length, 0);
});

test("Timeline keeps rows, Retry and the committed cursor while a task ID is partial", async t => {
  const pages = scriptedApi([timelinePage(1, "older", [unreadable("/lost")]), timelinePage(2, null, [])]);
  const { root, reload, update, click, clock } = workspaceList(t, mountTimeline, { period: "24h" }, pages.call);
  await reload();
  assert(root.textContent.includes("T-1"));
  assert(root.querySelector(".readerr").textContent.includes("Retry"));
  clock.now = () => 60_000;
  await update({ period: "24h", tl_task: "T-" });
  assert(root.textContent.includes("Type a full task ID"));
  assert(root.querySelector(".timeline-days").textContent.includes("T-1"));
  assert(root.querySelector(".readerr").textContent.includes("lost could not be read"));
  assert(root.querySelector(".readerr").textContent.includes("Retry"));
  assert.equal(pages.calls.length, 1);
  await click("Load older");
  assert.deepEqual(pages.calls[1], ["timeline", { ...pages.calls[0][1], cursor: "older" }]);
  assert(root.querySelector(".timeline-days").textContent.includes("T-1"));
  assert(root.querySelector(".timeline-days").textContent.includes("T-2"));
  assert(root.textContent.includes("Type a full task ID"));
  assert(root.querySelector(".readerr").textContent.includes("Retry"));
});

test("Timeline retains earlier failures when later pages report no unavailable projects", async t => {
  const pages = scriptedApi([timelinePage(1, "older", [unreadable("/lost")]),
    { items: [], next_cursor: "last", unavailable: [] }, timelinePage(2, null, [])]);
  const { root, reload, click } = workspaceList(t, mountTimeline, {}, pages.call);
  await reload();
  await click("Load older");
  await click("Load older");
  assert(root.textContent.includes("T-2"));
  assert(root.querySelector(".readerr").textContent.includes("Retry"));
});

test("Timeline clears the applied warnings and cursor on invalid dates", async t => {
  const pages = scriptedApi([timelinePage(1, "older", [unreadable("/lost")])]);
  const { root, reload, update } = workspaceList(t, mountTimeline, {}, pages.call);
  await reload();
  assert(root.querySelector(".readerr"));
  await update({ period: "custom", since: "2026-01-02", until: "2026-01-01" });
  assert(root.textContent.includes("Enter a valid date range"));
  assert(!root.textContent.includes("T-1"));
  assert(!root.textContent.includes("Load older"));
  assert(!root.querySelector(".readerr"));
  assert.equal(pages.calls.length, 1);
});

test("Timeline Retry waits for a successful read before announcing overview recovery", async t => {
  const pages = scriptedApi([timelinePage(1, null, []), Object.assign(new Error("Refresh failed"), { code: "internal" })]);
  const { overview, root, reload, click, toasts } = workspaceList(t, mountTimeline, {}, pages.call);
  overview.status.projects[1] = unreadable("/lost");
  await reload();
  overview.status.projects[1] = { project: "/lost" };
  await click("Retry");
  assert(root.textContent.includes("Refresh failed"));
  assert.deepEqual(toasts, []);
});

test("Timeline reconciles page and overview failures and announces only confirmed recovery", async t => {
  const lost = unreadable("/lost");
  const other = unreadable("/other");
  const pages = scriptedApi([
    timelinePage(1, "older", [lost]), timelinePage(2, null, [lost, other]),
    timelinePage(3, "next", []), Object.assign(new Error("Refresh failed"), { code: "internal" }),
    timelinePage(1, null, [lost]), timelinePage(1, null, [lost]), timelinePage(1, null, []), timelinePage(1, null, []),
  ]);
  const { root, overview, reload, click, toasts } = workspaceList(t, mountTimeline, {}, pages.call);
  await reload();
  assert(root.textContent.includes("T-1"));
  assert(root.textContent.includes("lost could not be read: Access denied. Restore access."));
  await click("Load older");
  assert(root.textContent.includes("Unavailable projects: 2 · lost, other"));
  await reload();
  assert(root.textContent.includes("Refresh failed"));
  assert(root.textContent.includes("T-2"));
  assert(!root.textContent.includes("T-3"));
  assert(root.textContent.includes("Unavailable projects: 2 · lost, other"));
  overview.status.projects[1] = lost;
  await reload();
  assert.equal(root.descendants().filter(el => el.textContent === "Retry").length, 1);
  overview.status.projects[1] = { project: "/lost" };
  await click("Retry");
  assert.deepEqual(toasts, []);
  overview.status.projects[1] = lost;
  await click("Retry");
  assert.deepEqual(toasts, []);
  overview.status.projects[1] = { project: "/lost" };
  await click("Retry");
  assert.deepEqual(toasts, ["lost is readable again."]);
  assert(!root.querySelector(".readerr"));
});

for (const retry of ["Retry", "Load older"]) {
  test("Timeline " + retry + " repeats a failed cursor and remembers only the successful page", async t => {
    const root = listRoot(t);
    const change = { overview: { status: projectStatus([]) }, canApply: () => true };
    const reads = [];
    const saved = [];
    const failure = Object.assign(new Error("History unavailable"), { code: "internal" });
    let refresh;
    const ui = {
      api: {
        isError: (error, code) => error === failure && (code === null || code === error.code),
        isUnreachable: () => false,
        async call(method, args) {
          assert.equal(method, "timeline");
          reads.push(args.cursor);
          if (reads.length === 2) throw failure;
          const page = args.cursor ?? 1;
          return timelinePage(page, page < 3 ? page + 1 : null, []);
        },
      },
      projects: { name: () => "Ledger" },
      vocabulary: { timelineGroups: [{ key: "status", events: ["status"], label: "Status", default: true }],
        eventVerbs: { status: "changed status" } },
      clock: { zone: "UTC", now: () => 0 },
      router: { memory: () => null, remember: ({ pages }) => saved.push(pages) },
      live: { reloadView: () => refresh = view.refresh(change) },
    };
    ui.readErrors = { name: ui.projects.name };
    const view = mountTimeline(ui, root, { filters: {} });
    const button = label => root.descendants().find(el => el.tag === "button" && el.textContent === label);
    await view.refresh(change);
    button("Load older").dispatchEvent(new Event("click"));
    await refresh;
    assert(root.textContent.includes("T-1"));
    assert(root.textContent.includes(failure.message));
    assert.deepEqual(reads, [undefined, 2]);
    assert.deepEqual(saved, []);
    assert(!button(retry).disabled);
    button(retry).dispatchEvent(new Event("click"));
    assert.deepEqual(saved, [], "The retry has not returned yet");
    await refresh;
    assert.deepEqual(reads, [undefined, 2, 2]);
    assert.deepEqual(saved, [2]);
    assert(root.textContent.includes("T-2"));
    assert(!root.textContent.includes(failure.message));
  });
}

test("Held refreshes retain their changes and disposal prevents applying an in-flight read", async () => {
  let pressed = true;
  const applied = [];
  const view = { async refresh({ canApply }) { applied.push(canApply()); } };
  const mount = { view, stale: new Set() };
  const state = shellState({ route: { project: null }, mounted: mount, overview: { status: projectStatus(["A"]) } });
  const { enqueue } = createQueue(state, { interacting: () => pressed });
  const request = () => enqueue({ fetch: false, projects: null, view: true, layers: new Set() });
  await request();
  assert.equal(state.press.skipped, true);
  assert.deepEqual([...mount.stale], ["A"]);
  pressed = false;
  await request();
  view.refresh = async ({ canApply }) => {
    state.mounted = null;
    applied.push(canApply());
  };
  await request();
  assert.deepEqual(applied, [false, true, false]);
});

test("An offline view schedules one overview read and recovers on success", async () => {
  const calls = [];
  const failure = new Error("offline");
  const view = { async refresh() {
    calls.push("view");
    if (calls.length === 1) throw failure;
  } };
  const state = shellState({ route: { project: null }, mounted: { view, stale: new Set() }, overview: { status: projectStatus([]) } });
  const { enqueue } = createQueue(state, {
    unreachable: error => error === failure, offline: () => calls.push("offline"),
    loadOverview: async () => { calls.push("overview"); return true; },
  });
  await enqueue({ fetch: false, projects: null, view: true, layers: new Set() });
  assert.deepEqual(calls, ["view", "offline", "overview", "view"]);
});

test("Preview requests require 200 for a whole file and 206 for a byte range", async () => {
  for (const truncated of [false, true]) {
    for (const status of [200, 206]) {
      const api = createApi(async (url, options) => {
        assert.equal(url, "/file");
        assert.deepEqual(options, truncated ? { headers: { Range: "bytes=0-65535" } } : {});
        return new Response("file", { status });
      });
      const preview = api.preview("/file", truncated ? 65537 : 65536);
      if (truncated === (status === 206)) {
        const result = await preview;
        assert.equal(result.truncated, truncated);
        assert.equal(new TextDecoder().decode(result.bytes), "file");
      } else await assert.rejects(preview, /Preview unavailable/);
    }
  }
});

for (const [length, count] of [[511, 20], [512, 20], [513, 20], [512, 21]]) {
  test("Decision previews with " + length + " scalars and " + count + " options read only cuts or omissions", async t => {
    const root = listRoot(t);
    const label = "🌊".repeat(length);
    const truncated = length > 512;
    const preview = "🌊".repeat(Math.min(length, 512));
    const options = [label, truncated ? preview + "B" : "B", ...Array.from({ length: count - 2 }, (_, i) => String(i))];
    const identity = { id: "T-Q-1", title: "Choice" };
    const row = decisionRow(1, options, { ...identity, desc: preview, desc_truncated: truncated,
      option_previews: options.slice(0, 20).map((value, index) => index === 0 || (truncated && index === 1)
        ? { label: preview, truncated } : { label: value, truncated: false }) });
    const reordered = [options[1], options[0], ...options.slice(2)];
    const api = scriptedApi([fullDecision(1, options, identity), fullDecision(2, reordered, identity)]);
    const ui = { api, drafts: { dirty: () => false, track: () => ({ discard() {} }) },
      vocabulary: { displayStatus: row => row.status, closures: {}, decisions: { planned: "Open" }, status: { planned: "Planned" }, statusGlyphs: { planned: "○" } } };
    const { el: card, update } = decisionCard(ui, row, { context: false, open: true });
    root.append(card);
    assert.equal(card.textContent.includes("Show the full context"), truncated);
    assert.equal(card.textContent.includes("Show 1 more options"), count === 21);
    assert.equal(card.querySelector('[data-option="1"]').firstChild, preview + (truncated ? "…" : ""));
    card.querySelectorAll("[data-option]")[0].dispatchEvent(new Event("click"));
    await new Promise(resolve => setImmediate(resolve));
    assert.deepEqual(api.calls, truncated || count > 20 ? [["task_show", { project: row.project, task: row.id }]] : []);
    const confirmation = card.descendants().find(node => node.getAttribute("role") === "status");
    assert.equal(confirmation.textContent, label);
    assert.equal(confirmation.className === "sr", !truncated);
    if (truncated) {
      update({ ...row, revision: 2 });
      await new Promise(resolve => setImmediate(resolve));
      assert(card.textContent.includes("The options changed. Choose an answer again."));
      assert.deepEqual(api.calls.map(([operation]) => operation), ["task_show", "task_show"]);
    }
  });
}

for (const index of [21, 1]) {
  test("Expanded decision option " + index + " keeps its full label after a title refresh", async t => {
    listRoot(t);
    const options = Array.from({ length: 25 }, (_, i) => i === 0 ? "A".repeat(513) : "Choice " + (i + 1));
    const row = decisionRow(1, options, { title: "Choose",
      option_previews: options.slice(0, 20).map(label => ({ label: label.slice(0, 512), truncated: label.length > 512 })) });
    const api = scriptedApi([fullDecision(1, options, { title: "Choose" }), fullDecision(2, options, { title: "New title" })]);
    const ui = { api, drafts: { dirty: () => false, track: () => ({}) },
      vocabulary: { displayStatus: row => row.status, closures: {}, decisions: { planned: "Open" }, status: { planned: "Planned" }, statusGlyphs: { planned: "○" } } };
    const { el: card, update } = decisionCard(ui, row, { context: false, open: true });
    card.descendants().find(node => node.textContent === "Show 5 more options").dispatchEvent(new Event("click"));
    await new Promise(setImmediate);
    const choose = async number => {
      card.querySelector('[data-option="' + number + '"]').dispatchEvent(new Event("click"));
      await new Promise(setImmediate);
      const confirmation = card.descendants().find(node => node.getAttribute("role") === "status");
      assert.equal(confirmation.textContent, options[number - 1]);
      assert.equal(confirmation.className, "sr");
    };
    await choose(22);
    update({ ...row, revision: 2, title: "New title" });
    await new Promise(setImmediate);
    await choose(index);
    assert.deepEqual(api.calls.map(([op]) => op), ["task_show", "task_show"]);
  });
}

for (const state of ["pending", "failed", "superseded"]) {
  test("Cancel uses the current decision previews when the new options read is " + state, async t => {
    listRoot(t);
    const previous = Array.from({ length: 25 }, (_, i) => "Old " + (i + 1));
    const current = Array.from({ length: 21 }, (_, i) => "New " + (i + 1));
    const row = (revision, options) => decisionRow(revision, options, { title: "Choose" });
    const read = Promise.withResolvers();
    const failure = Object.assign(new Error("Options unavailable"), { code: "internal" });
    const api = scriptedApi([fullDecision(1, previous, { title: "Choose" }), read.promise]);
    api.isError = (error, code) => error === failure && (code === null || code === error.code);
    const ui = { api, live: { refresh: () => assert.fail("The read already returned the next decision") }, drafts: { dirty: () => false, track: () => ({ discard() {} }) },
      vocabulary: { displayStatus: row => row.status, closures: {}, decisions: { planned: "Open" }, status: { planned: "Planned" }, statusGlyphs: { planned: "○" } } };
    const { el: card, update } = decisionCard(ui, row(1, previous), { context: false, open: true });
    const button = text => card.descendants().find(node => node.tag === "button" && node.textContent === text);
    button("Show 5 more options").dispatchEvent(new Event("click"));
    await new Promise(setImmediate);
    card.querySelector('[data-option="22"]').dispatchEvent(new Event("click"));
    await new Promise(setImmediate);
    assert.equal(button("Record answer").disabled, false);
    update(row(2, current));
    if (state === "failed") {
      read.reject(failure);
      await new Promise(setImmediate);
      assert(card.textContent.includes(failure.message));
    } else if (state === "superseded") {
      read.resolve(fullDecision(3, previous));
      await new Promise(setImmediate);
      assert(card.textContent.includes("Question 3"));
      assert.equal(button("Record answer").disabled, false);
      assert(card.querySelector('[data-option="22"]').textContent.includes("Old 22"));
      button("Cancel").dispatchEvent(new Event("click"));
      assert(card.textContent.includes("Question 3"));
      assert.deepEqual(api.calls.map(([op]) => op), ["task_show", "task_show"]);
      return;
    }
    assert.equal(button("Record answer").disabled, true);
    assert(!card.textContent.includes("Old "));
    assert(card.querySelector(".opts").textContent.includes("New 1"));
    button("Cancel").dispatchEvent(new Event("click"));
    assert(button("Show 1 more options"));
    assert(!card.textContent.includes("Old "));
    if (state === "pending") {
      read.resolve(fullDecision(2, current, { title: "Choose" }));
      await new Promise(setImmediate);
    }
    assert(card.querySelector('[data-option="1"]').textContent.includes("New 1"));
    assert.equal(card.querySelector('[data-option="22"]'), null);
    assert(!card.textContent.includes("The options changed"));
    assert.deepEqual(api.calls.map(([op]) => op), ["task_show", "task_show"]);
  });
}

test("An option conflict at submit displays the revision that supplied the replacement options", async t => {
  listRoot(t);
  const row = decisionRow(1, ["Old"], { title: "First question" });
  const api = scriptedApi([fullDecision(2, ["New"], { title: "Second question" })]);
  const ui = { api, drafts: { dirty: () => false, track: () => ({ discard() {} }) },
    vocabulary: { displayStatus: row => row.resolution, decisions: { open: "Open" }, statusGlyphs: { open: "○" } } };
  const { el: card } = decisionCard(ui, row, { context: false, open: true });
  card.isConnected = true;
  card.querySelector('[data-option="1"]').dispatchEvent(new Event("click"));
  await new Promise(setImmediate);
  card.descendants().find(node => node.tag === "form").dispatchEvent(new Event("submit"));
  await new Promise(setImmediate);
  assert.deepEqual(api.calls.map(([op]) => op), ["task_show"]);
  assert(card.textContent.includes("The options changed"));
  assert(card.querySelector('[data-option="1"]').textContent.includes("New"));
  assert(card.textContent.includes("Second question"));
});

function decisionRow(revision, options, changes = {}) {
  const id = changes.id ?? "L-Q-1";
  const title = changes.title ?? "Question " + revision;
  return { project: "/ledger", id, title, type: "decision", parent: null,
    root: { id, title }, free_response: options.length === 0,
    tags: [], status: "planned", resolution: "open", archived: false, ancestor_historical: false, revision,
    desc_truncated: false, options_total: options.length, option_previews: options.slice(0, 20).map(value => {
      const chars = Array.from(value);
      return { label: chars.slice(0, 512).join(""), truncated: chars.length > 512 };
    }),
    ...changes };
}

async function stagedDecision(t, initial, replies) {
  listRoot(t);
  const api = scriptedApi(replies);
  api.isError = (error, code) => error.code === "internal" && (code === null || code === error.code);
  const ui = { api, toast() {}, drafts: { dirty: () => false, track: () => ({ discard() {}, clear() {} }) },
    vocabulary: { displayStatus: row => row.resolution, decisions: { open: "Open", answered: "Answered" },
      statusGlyphs: { open: "○", answered: "●" } } };
  const { el: card, update } = decisionCard(ui, initial, { context: false, open: true });
  card.isConnected = true;
  card.querySelector('[data-option="1"]').dispatchEvent(new Event("click"));
  await new Promise(setImmediate);
  const button = text => card.descendants().find(node => node.tag === "button" && node.textContent === text);
  const submit = () => card.descendants().find(node => node.tag === "form").dispatchEvent(new Event("submit"));
  return { card, update, button, submit, calls: api.calls };
}

test("A queued refresh cannot roll back a newer decision read during submit", async t => {
  const first = decisionRow(1, ["Old"]);
  const read = Promise.withResolvers();
  const { card, update, submit, calls } = await stagedDecision(t, first, [read.promise]);
  submit();
  await new Promise(setImmediate);
  update({ ...first });
  read.resolve(fullDecision(2, ["New"]));
  await new Promise(setImmediate);
  assert(card.textContent.includes("The options changed"));
  assert(card.textContent.includes("Question 2"));
  assert(card.querySelector('[data-option="1"]').textContent.includes("New"));
  assert.deepEqual(calls.map(([op]) => op), ["task_show"]);
});

test("A refresh older than the answer receipt cannot restore open options after a failed reread", async t => {
  const first = decisionRow(1, ["Old"]);
  const write = Promise.withResolvers();
  const { card, update, submit, calls } = await stagedDecision(t, first,
    [fullDecision(1, ["Old"]), write.promise, optionFailure()]);
  card.descendants().find(node => node.tag === "form").closest = () => card;
  submit();
  await new Promise(setImmediate);
  update({ ...first });
  write.resolve(decisionReceipt(2, "Old"));
  await new Promise(setImmediate);
  assert.deepEqual(calls.map(([op]) => op), ["task_show", "task_answer", "task_show"]);
  assert(card.textContent.includes("Ori did not read L-Q-1."));
  assert.equal(card.querySelector(".opts"), null);
});

const manyChoices = Array.from({ length: 21 }, (_, i) => "Choice " + (i + 1));
const optionFailure = () => Object.assign(new Error("Options unavailable"), { code: "internal" });

test("An initial failed option read does not prevent a later revision from replacing the selection", async t => {
  const { card, update, calls } = await stagedDecision(t, decisionRow(1, manyChoices), [optionFailure()]);
  assert(card.textContent.includes("Options unavailable"));
  update(decisionRow(2, ["Replacement"]));
  await new Promise(setImmediate);
  assert(card.textContent.includes("The options changed"));
  assert(!card.textContent.includes("Options unavailable"));
  assert(!card.descendants().some(node => node.tag === "form"));
  assert.deepEqual(calls.map(([op]) => op), ["task_show"]);
});

test("A later matching validation clears the failed revision's error and keeps the reason", async t => {
  const { card, update, button } = await stagedDecision(t, decisionRow(1, manyChoices),
    [fullDecision(1, manyChoices), optionFailure(), fullDecision(3, manyChoices)]);
  const reason = card.descendants().find(node => node.getAttribute("name") === "reason");
  reason.value = "Keep this";
  update(decisionRow(2, manyChoices));
  await new Promise(setImmediate);
  assert(card.textContent.includes("Options unavailable"));
  assert(button("Record answer").disabled);
  update(decisionRow(3, manyChoices));
  await new Promise(setImmediate);
  assert.equal(button("Record answer").disabled, false);
  assert(!card.textContent.includes("Options unavailable"));
  assert(card.contains(reason));
  assert.equal(reason.value, "Keep this");
});

test("A decision change notice does not survive a revision restoring the original options", async t => {
  const { card, update } = await stagedDecision(t, decisionRow(1, ["First"]), []);
  update(decisionRow(2, ["Second"]));
  await new Promise(setImmediate);
  assert(card.textContent.includes("The options changed"));
  update(decisionRow(3, ["First"]));
  assert(!card.textContent.includes("The options changed"));
});

test("Retry validates only the current decision draft and clears its read error", async t => {
  const read = Promise.withResolvers();
  const { card, button, calls } = await stagedDecision(t, decisionRow(1, manyChoices), [optionFailure(), read.promise]);
  assert(button("Retry"));
  button("Retry").dispatchEvent(new Event("click"));
  assert(button("Record answer").disabled);
  assert(!card.textContent.includes("Options unavailable"));
  read.resolve(fullDecision(1, manyChoices));
  await new Promise(setImmediate);
  assert.equal(button("Record answer").disabled, false);
  assert.deepEqual(calls.map(([op]) => op), ["task_show", "task_show"]);
});

test("A newer decision revision validates without waiting for the older read", async t => {
  const pending = Promise.withResolvers();
  const { card, update, button, calls } = await stagedDecision(t, decisionRow(1, manyChoices),
    [pending.promise, fullDecision(2, manyChoices)]);
  update(decisionRow(2, manyChoices));
  await new Promise(setImmediate);
  assert.equal(button("Record answer").disabled, false);
  pending.reject(optionFailure());
  await new Promise(setImmediate);
  assert(!card.textContent.includes("Options unavailable"));
  assert.equal(button("Record answer").disabled, false);
  update(decisionRow(1, ["Old"]));
  assert(card.textContent.includes("Question 2"));
  assert.deepEqual(calls.map(([op]) => op), ["task_show", "task_show"]);
});

test("A decision read confirms the replacement draft on the same revision", async t => {
  const pending = Promise.withResolvers();
  const { card, button, calls } = await stagedDecision(t, decisionRow(1, manyChoices), [pending.promise]);
  card.querySelector('[data-option="2"]').dispatchEvent(new Event("click"));
  assert.equal(button("Record answer").disabled, true);
  assert.deepEqual(calls.map(([op]) => op), ["task_show"]);
  pending.resolve(fullDecision(1, manyChoices));
  await new Promise(setImmediate);
  assert(!card.textContent.includes("Options unavailable"));
  assert.equal(button("Record answer").disabled, false);
  assert.equal(card.descendants().find(node => node.getAttribute("role") === "status").textContent, "Choice 2");
});

for (const first of ["stale", "replacement"]) {
  test("A decision read confirms the replacement draft after a revision change, first " + first, async t => {
    const stale = Promise.withResolvers();
    const replacement = Promise.withResolvers();
    const { card, button, update, calls } = await stagedDecision(t, decisionRow(1, manyChoices), [stale.promise, replacement.promise]);
    card.querySelector('[data-option="2"]').dispatchEvent(new Event("click"));
    update(decisionRow(2, manyChoices));
    assert.deepEqual(calls.map(([op]) => op), ["task_show", "task_show"]);
    for (const read of first === "stale" ? [stale, replacement] : [replacement, stale]) {
      read.resolve(fullDecision(read === stale ? 1 : 2, manyChoices));
      await new Promise(setImmediate);
      assert(!card.textContent.includes("Options unavailable"));
      assert.equal(button("Record answer").disabled, read === stale && first === "stale");
    }
    assert.equal(button("Record answer").disabled, false);
    assert.equal(card.descendants().find(node => node.getAttribute("role") === "status").textContent, "Choice 2");
  });
}

test("A late option rejection after Cancel leaves the written draft alone", async t => {
  const pending = Promise.withResolvers();
  const { card, button } = await stagedDecision(t, decisionRow(1, manyChoices), [pending.promise]);
  button("Cancel").dispatchEvent(new Event("click"));
  button("Write custom answer").dispatchEvent(new Event("click"));
  const answer = card.descendants().find(node => node.getAttribute("name") === "answer");
  answer.value = "My draft";
  answer.dispatchEvent(new Event("input"));
  pending.reject(optionFailure());
  await new Promise(setImmediate);
  assert(card.contains(answer));
  assert.equal(answer.value, "My draft");
  assert.equal(button("Record answer").disabled, false);
});

test("The decision inspector's history advances with its card", t => {
  listRoot(t);
  const ui = { vocabulary: { displayStatus: row => row.resolution, decisions: { open: "Open" }, statusGlyphs: { open: "○" } } };
  const inspector = decisionInspector(ui, decisionRow(2, ["One", "Two"]), () => {});
  inspector.update(decisionRow(1, ["Old"]));
  assert(inspector.el.textContent.includes("Question 2"));
  assert(inspector.history.textContent.includes("Asked with 2 options"));
  inspector.update(decisionRow(3, ["One", "Two", "Three"]));
  assert(inspector.el.textContent.includes("Question 3"));
  assert(inspector.history.textContent.includes("Asked with 3 options"));
  assert(!inspector.history.textContent.includes("Asked with 2 options"));
});

test("A reopen refusal stays beside the new title in the open review", async t => {
  listRoot(t);
  const reply = Promise.withResolvers();
  const api = scriptedApi([reply.promise]);
  api.isError = (error, code) => code === null && error.code === "internal";
  const ui = { api, drafts: { track: () => ({}) },
    vocabulary: { displayStatus: row => row.resolution, decisions: { answered: "Answered" }, statusGlyphs: { answered: "●" } } };
  const row = { ...decisionRow(1, ["Yes"]), resolution: "answered", answerer: { kind: "owner" }, answer: "Yes", chosen_option: 1 };
  const { el: card, reopen, update } = decisionCard(ui, row, { context: false, open: true });
  reopen();
  card.descendants().find(node => node.tag === "form").dispatchEvent(new Event("submit"));
  update({ ...row, revision: 2, title: "New question" });
  reply.reject(Object.assign(new Error("Old refusal"), { code: "internal" }));
  await new Promise(setImmediate);
  assert(card.textContent.includes("New question"));
  assert(card.textContent.includes("Old refusal"));
  assert(card.descendants().some(node => node.tag === "form"));
  assert.deepEqual(api.calls.map(([op]) => op), ["task_reopen"]);
});

for (const state of ["answered", "archived"]) {
  test("Submit does not ask for another choice when the edited decision is " + state, async t => {
    const closed = state === "answered"
      ? { resolution: "answered", answerer: { kind: "owner" }, answer: "New", chosen_option: null }
      : { archived: true };
    const { card, submit, calls } = await stagedDecision(t, decisionRow(1, ["Old"]),
      [fullDecision(2, ["New"], closed)]);
    submit();
    await new Promise(setImmediate);
    assert(card.textContent.includes("Question 2"));
    assert(!card.textContent.includes("The options changed"));
    assert(!card.descendants().some(node => node.tag === "form"));
    assert.deepEqual(calls.map(([op]) => op), ["task_show"]);
  });
}

function taskDetail(row) {
  const decision = row.type === "decision";
  return { root: { id: row.id, title: row.title }, ...row, historical: false, needs_input: false,
    ancestors: [], ancestors_omitted: 0,
    counts: { children: 0, child_done: 0, child_total: 0, decisions: 0, notes: 0, logs: 0, artifacts: 0, links: 0 },
    branch_counts: { tasks: 1, open_decisions: decision && row.resolution === "open" ? 1 : 0, artifacts: 0, decisions: decision ? 1 : 0 } };
}

function fullDecision(revision, options, changes = {}) {
  return taskDetail(decisionRow(revision, options, { options, ...changes }));
}

function decisionReceipt(revision, answer) {
  return { project: "/ledger", id: "L-Q-1", title: "Question " + revision, type: "decision",
    status: answer === null ? "planned" : "closed", archived: false, revision, answer };
}

const answeredDecision = { resolution: "answered", answerer: { kind: "agent", agent: "Reviewer", session: "session" },
  chosen_option: 1, answer: "First" };

test("Answered cards mark truncated option previews", t => {
  const prefix = "🌊".repeat(512);
  const answer = prefix + "B";
  const row = decisionRow(1, [answer, prefix], { ...answeredDecision, answer });
  const { card } = mountDecision(t, row, []);
  const labels = card.descendants().filter(node => node.className === "option-label");
  assert.equal(labels[0].textContent, prefix + "…");
  assert.equal(labels[1].textContent, prefix);
});

function mountDecision(t, initial, replies, inspector = false) {
  const root = listRoot(t);
  const api = scriptedApi(replies);
  api.isError = (error, code) => error instanceof Error && (code === null || code === error.code);
  const state = { dirty: false, head: initial, settled: 0, toasts: [] };
  const settle = () => { state.dirty = false; state.settled++; };
  const ui = {
    api, toast: text => state.toasts.push(text), live: { refresh: () => assert.fail("The card already has the read result") },
    drafts: { dirty: () => state.dirty, track: () => ({ clear: settle, discard: settle, markDirty() { state.dirty = true; } }) },
    vocabulary: { displayStatus: row => row.resolution, decisions: { open: "Open", answered: "Answered" },
      statusGlyphs: { open: "○", answered: "●" } },
  };
  const handle = inspector ? decisionInspector(ui, initial, row => { state.head = row; })
    : decisionCard(ui, initial, { context: false, open: true });
  const card = handle.el;
  card.isConnected = true;
  root.append(card);
  const find = predicate => card.descendants().find(predicate);
  const button = text => find(node => node.tag === "button" && node.textContent === text);
  const option = index => card.querySelector('[data-option="' + index + '"]');
  const field = name => find(node => node.getAttribute("name") === name);
  const click = control => {
    const target = typeof control === "string" ? button(control) : control;
    assert(target, "Missing button " + control);
    target.focus();
    target.dispatchEvent(new Event("click"));
  };
  const type = (name, text) => {
    const input = field(name);
    input.focus();
    input.value = text;
    state.dirty = true;
    input.dispatchEvent(new Event("input"));
  };
  const form = () => find(node => node.tag === "form");
  const submit = () => form().dispatchEvent(new Event("submit"));
  return { ...handle, card, root, api, state, find, button, option, field, click, type, form, submit };
}

for (const edit of ["title", "options", "answered"]) {
  test("Dirty decision adopts a newer row from a full option read (" + edit + ")", async t => {
    const pending = Promise.withResolvers();
    const view = mountDecision(t, decisionRow(1, manyChoices), [pending.promise, pending.promise], true);
    view.click(view.option(1));
    view.type("reason", "Keep my reason");
    view.click(view.option(2));
    const options = edit === "options" ? ["Replacement"] : manyChoices;
    pending.resolve(fullDecision(2, options, edit === "answered" ? answeredDecision : {}));
    await new Promise(setImmediate);
    assert(view.card.textContent.includes("Question 2"));
    assert.equal(view.state.head.revision, 2);
    assert(view.history.textContent.includes("Asked with " + options.length + " options"));
    if (edit === "title") {
      assert.equal(view.field("reason").value, "Keep my reason");
      assert.equal(view.button("Record answer").disabled, false);
      assert.equal(view.option(2).getAttribute("aria-pressed"), "true");
    } else {
      assert(!view.form());
      assert(view.card.textContent.includes("Keep my reason"));
      assert(view.card.textContent.includes(edit === "options" ? "The options changed" : "while you were typing"));
    }
    assert.deepEqual(view.api.calls.map(([op]) => op), ["task_show"]);
  });
}

for (const action of ["same revision", "pick"]) {
  test("Decision expansion survives " + action + " during the option read", async t => {
    const pending = Promise.withResolvers();
    const view = mountDecision(t, decisionRow(1, manyChoices), [pending.promise, pending.promise]);
    view.click("Show 1 more options");
    if (action === "pick") view.click(view.option(3));
    else view.update(decisionRow(1, manyChoices));
    pending.resolve(fullDecision(1, manyChoices));
    await new Promise(setImmediate);
    assert(view.option(21));
    if (action === "pick") {
      assert.equal(view.button("Record answer").disabled, false);
      assert.equal(view.find(node => node.getAttribute("role") === "status").textContent, "Choice 3");
    }
    assert.equal(view.api.calls.length, 1);
  });
}

for (const field of ["options", "context"]) {
  test("Failed decision " + field + " expansion has one error and Retry", async t => {
    const row = { ...decisionRow(1, manyChoices), desc: "Short", desc_truncated: true };
    const view = mountDecision(t, row, [optionFailure(), optionFailure(), fullDecision(1, manyChoices, { desc: "Long context" })]);
    view.click(field === "context" ? "Show the full context" : "Show 1 more options");
    for (let attempt = 0; attempt < 2; attempt++) {
      await new Promise(setImmediate);
      assert.equal(view.card.descendants().filter(node => node.getAttribute("role") === "alert").length, 1);
      view.click("Retry");
    }
    await new Promise(setImmediate);
    assert(!view.card.textContent.includes("Options unavailable"));
    if (field === "options") assert(view.option(21));
    else assert(view.card.textContent.includes("Long context"));
  });
}

for (const closure of ["archived", "ancestor_historical"]) {
  test("Reopen closes on " + closure + " and restores the action when readable again", t => {
    const row = { ...decisionRow(1, ["First"]), ...answeredDecision };
    const view = mountDecision(t, row, []);
    view.click("Reopen decision");
    const next = { ...row, revision: closure === "archived" ? 2 : 1 };
    view.update({ ...next, [closure]: true });
    assert(!view.form());
    assert(!view.button("Reopen decision"));
    view.update({ ...row, revision: closure === "archived" ? 3 : 1 });
    assert(view.button("Reopen decision"));
  });
}

for (const draft of ["option", "written", "reopen"]) {
  test("Closing the branch keeps the unsent " + draft + " and reason", t => {
    const row = { ...decisionRow(1, ["First"]), ...draft === "reopen" ? answeredDecision : {} };
    const view = mountDecision(t, row, []);
    view.click(draft === "reopen" ? "Reopen decision" : draft === "written" ? "Write custom answer" : view.option(1));
    if (draft === "written") view.type("answer", "My reply");
    view.type("reason", "Draft reason");
    view.update({ ...row, ancestor_historical: true });
    assert(!view.form());
    const alert = view.find(node => node.getAttribute("role") === "alert");
    assert(alert.className.includes("decision-conflict"));
    assert(alert.textContent.includes("ancestor"));
    const unsent = view.card.querySelector(".decision-unsent");
    assert(unsent.textContent.includes("Draft reason"));
    if (draft !== "reopen") assert(unsent.textContent.includes(draft === "written" ? "My reply" : "First"));
    assert.equal(view.card.ownerDocument.activeElement, alert);
    assert.equal(view.state.settled, 0);
  });
}

for (const focus of ["other card", "expander"]) {
  test("Option expansion preserves focus on the " + focus, async t => {
    const wait = Promise.withResolvers();
    const view = mountDecision(t, decisionRow(1, manyChoices), [wait.promise]);
    const other = view.card.ownerDocument.createElement("button");
    view.root.append(other);
    view.click("Show 1 more options");
    const held = view.button("Show 1 more options");
    assert.equal(held.getAttribute("aria-disabled"), "true");
    if (focus === "other card") other.focus();
    wait.resolve(fullDecision(1, manyChoices));
    await new Promise(setImmediate);
    assert(view.option(21));
    assert.equal(view.card.ownerDocument.activeElement, focus === "other card" ? other : view.option(21));
  });
}

test("A covered inspector keeps its validated draft when shown again", async t => {
  const wait = Promise.withResolvers();
  const view = mountDecision(t, decisionRow(1, manyChoices), [wait.promise], true);
  view.click(view.option(1));
  const other = view.card.ownerDocument.createElement("button");
  other.focus();
  view.card.isConnected = false;
  wait.resolve(fullDecision(1, manyChoices));
  await new Promise(setImmediate);
  view.card.isConnected = true;
  assert.equal(view.button("Record answer").disabled, false);
  assert.equal(view.card.ownerDocument.activeElement, other);
});

test("An inspector option change takes focus from its dialog controls", t => {
  const view = mountDecision(t, decisionRow(1, ["First"]), [], true);
  view.card.layer = view.root;
  const control = view.card.ownerDocument.createElement("button");
  view.root.append(control);
  view.click(view.option(1));
  control.focus();
  view.update(decisionRow(2, ["Second"]));
  assert.equal(view.card.ownerDocument.activeElement, view.card.querySelector("[data-options-changed]"));
});

test("Written toggle disables Record and zero options open a written form", t => {
  const view = mountDecision(t, decisionRow(1, ["First"]), []);
  view.click("Write custom answer");
  view.type("answer", "Draft");
  view.click("Back to options");
  view.update(decisionRow(2, ["First"]));
  assert.equal(view.button("Record answer").disabled, true);
  view.click("Write custom answer");
  assert.equal(view.field("answer").value, "Draft");
  assert.equal(view.button("Record answer").disabled, false);
  view.form().layer = view.root;
  view.click("Cancel");
  view.update(decisionRow(3, []));
  assert(view.field("answer"));
  view.update(decisionRow(4, ["First"]));
  assert(!view.form());
  assert(view.option(1));
});

for (const reason of ["", "Because"]) {
  test("The newest queued answer retains the pressed " + (reason ? "dirty" : "clean") + " choice", async t => {
    const read = Promise.withResolvers();
    const view = mountDecision(t, decisionRow(1, ["First"]), [read.promise], true);
    view.click(view.option(1));
    if (reason) view.type("reason", reason);
    view.submit();
    view.update({ ...decisionRow(3, ["First"]), ...answeredDecision });
    read.resolve(fullDecision(2, ["First"], answeredDecision));
    await new Promise(setImmediate);
    assert(view.card.textContent.includes("Question 3"));
    assert(view.card.textContent.includes("Your answer was not recorded."));
    assert(view.card.textContent.includes("before you pressed Record answer"));
    const unsent = view.card.querySelector(".decision-unsent");
    assert(unsent.textContent.includes("First"));
    if (reason) assert(unsent.textContent.includes(reason));
    assert.equal(view.state.head.revision, 3);
    assert(view.history.textContent.includes("Answered First"));
    assert.deepEqual(view.api.calls.map(([op]) => op), ["task_show"]);
  });
}

for (const recovery of ["refresh", "Retry"]) {
  test("A failed post-write read recovers by " + recovery + " without stale actions", async t => {
    const first = decisionRow(1, ["First"]);
    const read = Promise.withResolvers();
    const view = mountDecision(t, first, [fullDecision(1, ["First"]), decisionReceipt(2, "First"),
      read.promise, fullDecision(3, ["Again", "Next"])], true);
    view.click(view.option(1));
    view.form().layer = view.root;
    view.submit();
    await new Promise(setImmediate);
    view.update({ ...first });
    read.reject(optionFailure());
    await new Promise(setImmediate);
    assert.deepEqual(view.state.toasts, ['Recorded "First" for L-Q-1.']);
    assert(!view.option(1));
    assert(view.card.textContent.includes("Options unavailable"));
    view.update(first);
    assert(!view.option(1));
    if (recovery === "Retry") view.click("Retry");
    else view.update(decisionRow(3, ["Again", "Next"]));
    await new Promise(setImmediate);
    assert(view.card.textContent.includes("Question 3"));
    assert(view.option(1).textContent.includes("Again"));
    assert(!view.card.textContent.includes("Options unavailable"));
    assert.equal(view.state.head.revision, 3);
    assert(view.history.textContent.includes("Asked with 2 options"));
  });
}

const changedDecision = () => Object.assign(new Error("Changed elsewhere"), { code: "conflict" });

for (const kind of ["written", "reopen"]) {
  test("A " + kind + " conflict keeps the draft for confirmation on the new revision", async t => {
    const reopen = kind === "reopen";
    const before = reopen ? answeredDecision : {};
    const after = reopen ? {} : { ...answeredDecision, answer: "My reply", chosen_option: null };
    const view = mountDecision(t, { ...decisionRow(1, ["First"]), ...before }, [
      changedDecision(), fullDecision(2, ["First"], before), decisionReceipt(3, reopen ? null : "My reply"),
      fullDecision(3, ["First"], after),
    ], true);
    if (reopen) view.reopen();
    else {
      view.click("Write custom answer");
      view.type("answer", "My reply");
    }
    view.type("reason", "Remember");
    const form = view.form();
    view.submit();
    await new Promise(setImmediate);
    assert.equal(view.api.calls[0][1].if_revision, 1);
    assert(view.card.textContent.includes("Question 2"));
    assert(view.card.textContent.includes("Changed elsewhere"));
    assert.equal(view.form(), form);
    assert.equal(view.field("reason").value, "Remember");
    if (!reopen) assert.equal(view.field("answer").value, "My reply");
    view.submit();
    await new Promise(setImmediate);
    const operation = reopen ? "task_reopen" : "task_answer";
    assert.deepEqual(view.api.calls.map(([op]) => op), [operation, "task_show", operation, "task_show"]);
    assert.equal(view.api.calls[2][1].if_revision, 2);
    assert.equal(view.api.calls[2][1].reason, "Remember");
    const retry = view.api.calls[2][1];
    if (!reopen) assert.equal(retry.answer, "My reply");
    assert(retry.request_key);
    assert(!view.form());
    assert(!view.card.textContent.includes("Changed elsewhere"));
    assert.equal(view.state.head.revision, 3);
    assert(view.card.textContent.includes("Question 3"));
    assert.equal(view.history.textContent.includes("Answered"), !reopen);
  });
}

for (const kind of ["answer", "reopen"]) {
  for (const success of [true, false]) {
    test("A pending " + kind + " locks its form through " + (success ? "success" : "failure"), async t => {
      const reopen = kind === "reopen";
      const request = Promise.withResolvers();
      const row = { ...decisionRow(1, ["First", "Second"]), ...reopen ? answeredDecision : {} };
      const view = mountDecision(t, row, [
        ...reopen ? [] : [fullDecision(1, ["First", "Second"])], request.promise,
        fullDecision(3, ["First"], reopen ? {} : answeredDecision),
      ]);
      if (reopen) view.reopen();
      else view.click(view.option(1));
      view.type("reason", "Keep");
      const form = view.form();
      const submit = form.descendants().find(node => node.getAttribute("type") === "submit");
      const reason = view.field("reason");
      view.submit();
      view.submit();
      await new Promise(setImmediate);
      assert.equal(form.getAttribute("aria-busy"), "true");
      assert.equal(submit.getAttribute("aria-disabled"), "true");
      assert.equal(reason.readOnly, true);
      view.click("Cancel");
      if (!reopen) view.click(view.option(2));
      assert.equal(view.form(), form);
      assert.equal(view.api.calls.length, reopen ? 1 : 2);
      view.update({ ...row, revision: 2, title: "Edited" });
      if (success) request.resolve(decisionReceipt(3, reopen ? null : "First"));
      else request.reject(optionFailure());
      await new Promise(setImmediate);
      assert.equal(form.getAttribute("aria-busy"), null);
      assert.equal(submit.getAttribute("aria-disabled"), null);
      assert.equal(reason.readOnly, false);
      if (success) assert(!view.form());
      else {
        assert.equal(view.form(), form);
        assert(view.card.textContent.includes("Options unavailable"));
        assert(view.card.textContent.includes("Edited"));
        assert.equal(reason.value, "Keep");
        if (!reopen) {
          assert.equal(view.option(1).getAttribute("aria-pressed"), "true");
          assert.equal(view.option(2).getAttribute("aria-pressed"), "false");
          assert.equal(view.api.calls[1][1].answer, 1);
        }
      }
    });
  }
}

test("A queued archive preserves a pressed choice and takes focus on write failure", async t => {
  const wait = Promise.withResolvers();
  const view = mountDecision(t, decisionRow(1, ["First"]), [fullDecision(1, ["First"]), wait.promise]);
  view.click(view.option(1));
  view.submit();
  await new Promise(setImmediate);
  view.update({ ...decisionRow(2, ["First"]), archived: true });
  wait.reject(optionFailure());
  await new Promise(setImmediate);
  assert(!view.form());
  assert(view.card.querySelector(".decision-unsent").textContent.includes("First"));
  assert.equal(view.card.ownerDocument.activeElement, view.card.querySelector("[data-answer-conflict]"));
});

test("Removing all options preserves the changed-options notice and reason above the written form", t => {
  const view = mountDecision(t, decisionRow(1, ["First"]), []);
  view.click(view.option(1));
  view.type("reason", "Keep this reason");
  view.update(decisionRow(2, []));
  assert(view.field("answer"));
  const notice = view.card.querySelector("[data-options-changed]");
  assert(notice);
  assert(notice.textContent.includes("The options changed"));
  assert(notice.textContent.includes("Keep this reason"));
  const nodes = view.card.descendants();
  assert(nodes.includes(notice) && nodes.indexOf(notice) < nodes.indexOf(view.form()));
});

test("Clearing a lost reopen review leaves focus in the surviving decision form", t => {
  const view = mountDecision(t, { ...decisionRow(1, ["First"]), ...answeredDecision }, []);
  view.reopen();
  view.type("reason", "Reopen this");
  view.update(decisionRow(2, ["First"]));
  view.click(view.option(1));
  view.type("reason", "New reason");
  const reason = view.field("reason");
  assert(view.card.querySelector("[data-answer-conflict]"));
  view.update(decisionRow(3, ["First"]));
  assert(!view.card.querySelector("[data-answer-conflict]"));
  assert(view.card.contains(reason));
  assert(view.card.ownerDocument.activeElement === reason);
});

test("An older decision reply releases the expander for a new request", async t => {
  const view = mountDecision(t, decisionRow(2, manyChoices), [fullDecision(1, manyChoices), fullDecision(2, manyChoices)]);
  view.click("Show 1 more options");
  await new Promise(setImmediate);
  assert.equal(view.button("Show 1 more options").getAttribute("aria-disabled"), "false");
  assert(!view.option(21));
  view.click("Show 1 more options");
  await new Promise(setImmediate);
  assert(view.option(21));
  assert.equal(view.api.calls.length, 2);
});

test("A written draft gains and loses option controls as the question changes", t => {
  const view = mountDecision(t, decisionRow(1, []), []);
  view.type("answer", "Still here");
  view.update(decisionRow(2, ["First"]));
  assert(view.button("Cancel"));
  assert(view.button("Back to options"));
  view.update(decisionRow(3, []));
  assert(!view.button("Cancel"));
  assert(!view.button("Back to options"));
  assert.equal(view.field("answer").value, "Still here");
});

test("A failed conflict read offers Retry alongside the written refusal", async t => {
  const view = mountDecision(t, decisionRow(1, ["First"]), [changedDecision(), optionFailure(), fullDecision(2, ["First"])]);
  view.click("Write custom answer");
  view.type("answer", "Keep");
  view.submit();
  await new Promise(setImmediate);
  assert(view.card.textContent.includes("Changed elsewhere"));
  view.click("Retry");
  await new Promise(setImmediate);
  assert(view.card.textContent.includes("Question 2"));
  assert.equal(view.field("answer").value, "Keep");
  assert(view.card.textContent.includes("Changed elsewhere"));
  assert(!view.card.textContent.includes("Options unavailable"));
});

test("Detached option verification cannot send an answer", async t => {
  const read = Promise.withResolvers();
  const view = mountDecision(t, decisionRow(1, ["First"]), [read.promise]);
  view.click(view.option(1));
  view.submit();
  view.card.isConnected = false;
  read.resolve(fullDecision(1, ["First"]));
  await new Promise(setImmediate);
  assert.deepEqual(view.api.calls.map(([op]) => op), ["task_show"]);
});

test("Expansion resets on a newer decision without an open draft", async t => {
  const view = mountDecision(t, decisionRow(1, manyChoices), [fullDecision(1, manyChoices), fullDecision(2, manyChoices)]);
  view.click("Show 1 more options");
  await new Promise(setImmediate);
  assert(view.option(21));
  view.update(decisionRow(2, manyChoices));
  view.click(view.option(1));
  await new Promise(setImmediate);
  assert(view.button("Show 1 more options"));
  assert(!view.option(21));
});

test("A new answer at the same revision closes the draft and retains the conflict across later edits", t => {
  const view = mountDecision(t, decisionRow(1, ["First"]), []);
  view.click(view.option(1));
  view.type("reason", "Still needed");
  view.update({ ...decisionRow(1, ["First"]), ...answeredDecision });
  assert(!view.form());
  assert(view.card.textContent.includes("Still needed"));
  view.update({ ...decisionRow(2, ["First"]), ...answeredDecision });
  assert(view.card.textContent.includes("Still needed"));
});

test("The same label at a different option number does not confirm our choice", async t => {
  const options = ["First", "First"];
  const answered = fullDecision(3, options, { resolution: "answered", answerer: { kind: "owner" },
    chosen_option: 2, answer: "First", reason: "Their reason" });
  const view = mountDecision(t, decisionRow(1, options), [answered], true);
  view.click(view.option(1));
  view.type("reason", "My unrecorded reason");
  view.submit();
  await new Promise(setImmediate);
  assert.deepEqual(view.state.toasts, []);
  assert(view.card.querySelector("[data-answer-conflict]"));
  assert(view.card.querySelector(".decision-unsent").textContent.includes("My unrecorded reason"));
});

for (const label of ["Other", "First"]) {
  test("Verification compares the owner's option number and label (" + label + ")", async t => {
    const answered = fullDecision(3, [label], { resolution: "answered", answerer: { kind: "owner" },
      chosen_option: 1, answer: label, reason: "Their reason" });
    const view = mountDecision(t, decisionRow(1, ["First"]), [answered], true);
    view.click(view.option(1));
    view.type("reason", "My unrecorded reason");
    view.submit();
    await new Promise(setImmediate);
    assert.deepEqual(view.api.calls.map(([op]) => op), ["task_show"]);
    assert(view.card.querySelector(".answer-line").textContent.includes(label));
    assert(view.card.textContent.includes("Their reason"));
    if (label === "First") {
      assert.deepEqual(view.state.toasts, ['Recorded "First" for L-Q-1.']);
      assert.equal(view.card.querySelector("[data-answer-conflict]"), null);
    } else {
      assert.deepEqual(view.state.toasts, []);
      assert(view.card.textContent.includes("Your answer was not recorded."));
      const unsent = view.card.querySelector(".decision-unsent");
      assert(unsent.textContent.includes("option 1 “First”"));
      assert(unsent.textContent.includes("My unrecorded reason"));
    }
  });
}

for (const loaded of [false, true]) {
  for (const changed of [false, true]) {
    test("Owner answer with " + (changed ? "changed" : "unchanged") + " long preview and " +
      (loaded ? "loaded" : "pending") + " options", async t => {
      const label = "🌊".repeat(513);
      const next = changed ? "B" + label : label;
      const read = Promise.withResolvers();
      const view = mountDecision(t, decisionRow(1, [label]), [read.promise], true);
      view.click(view.option(1));
      view.type("reason", "My reason");
      if (loaded) {
        read.resolve(fullDecision(1, [label]));
        await new Promise(setImmediate);
      }
      const answer = Array.from(next).slice(0, 512).join("");
      view.update(decisionRow(37, [next], { ...answeredDecision, answerer: { kind: "owner" }, answer }));
      if (!loaded) {
        read.resolve(fullDecision(1, [label]));
        await new Promise(setImmediate);
      }
      assert(view.card.querySelector(".answer-line").textContent.includes(answer));
      assert.equal(view.form(), undefined);
      assert(view.card.querySelector("[data-answer-conflict]"));
      const lost = view.card.querySelector(".decision-unsent");
      assert(lost.textContent.includes(loaded ? label : "🌊".repeat(512)));
      assert(lost.textContent.includes("My reason"));
    });
  }
}

for (const edit of ["label suffix", "option 21"]) {
  test("An owner answer during the option read preserves the draft after an unseen edit to " + edit, async t => {
    const prefix = "x".repeat(512);
    const options = edit === "label suffix" ? [prefix + "A", "Bravo"] : manyChoices;
    const next = options.with(edit === "label suffix" ? 0 : 20, prefix + "B");
    const read = Promise.withResolvers();
    const view = mountDecision(t, decisionRow(1, options), [read.promise]);
    view.click(view.option(1));
    view.type("reason", "Unsent");
    read.resolve(fullDecision(3, next, { ...answeredDecision, answerer: { kind: "owner" }, answer: next[0] }));
    await new Promise(setImmediate);
    assert.deepEqual(view.api.calls.map(([op]) => op), ["task_show"]);
    assert.deepEqual(view.state.toasts, []);
    assert(view.card.querySelector("[data-answer-conflict]"));
    assert(view.card.querySelector(".decision-unsent").textContent.includes("Unsent"));
  });
}

test("A newer open row with the same long preview keeps the draft without a change notice", async t => {
  const options = ["x".repeat(512) + "A", "Bravo"];
  const read = Promise.withResolvers();
  const view = mountDecision(t, decisionRow(1, options), [read.promise]);
  view.click(view.option(1));
  view.type("reason", "Keep");
  read.resolve(fullDecision(3, options));
  await new Promise(setImmediate);
  assert.equal(view.card.querySelector("[data-options-changed]"), null);
  assert.equal(view.field("reason").value, "Keep");
  assert.equal(view.button("Record answer").disabled, false);
  assert.deepEqual(view.api.calls.map(([op]) => op), ["task_show"]);
});

for (const suffix of ["A", "B"]) {
  test("Owner verification compares complete options beyond the answer excerpt (" + suffix + ")", async t => {
    const answer = "a".repeat(4096);
    const options = [answer + "A"];
    const text = JSON.stringify(options);
    const continuation = { field: "/options", offset: 0, total: text.length, encoding: "json", cursor: "options" };
    const page = { text, eof: true, next_cursor: null };
    const next = [answer + suffix];
    const view = mountDecision(t, decisionRow(1, options), [
      fullDecision(1, options, { options: [], continuations: [continuation] }), page,
      fullDecision(37, next, { ...answeredDecision, answerer: { kind: "owner" }, answer, options: [],
        continuations: [continuation, { field: "/answer", offset: 4096, total: 4097, cursor: "answer" }] }),
      { ...page, text: JSON.stringify(next) },
    ], true);
    view.click(view.option(1));
    await new Promise(setImmediate);
    view.submit();
    await new Promise(setImmediate);
    assert.deepEqual(view.api.calls.map(([op]) => op), ["task_show", "task_read", "task_show", "task_read"]);
    assert.equal(view.state.toasts.length, suffix === "A" ? 1 : 0);
    assert.equal(Boolean(view.card.querySelector("[data-answer-conflict]")), suffix !== "A");
  });
}

test("A changed truncation flag distinguishes options with identical preview text", async t => {
  const prefix = "a".repeat(512);
  const view = mountDecision(t, decisionRow(1, [prefix + "A"]), [optionFailure()], true);
  view.click(view.option(1));
  view.type("reason", "My reason");
  await new Promise(setImmediate);
  view.update(decisionRow(23, [prefix], { ...answeredDecision, answerer: { kind: "owner" }, answer: prefix }));
  assert(view.card.querySelector("[data-answer-conflict]"));
  assert(view.card.querySelector(".decision-unsent").textContent.includes("option 1 “" + prefix + "…”"));
});

test("An edit to another option prevents an owner match at the same number", t => {
  const view = mountDecision(t, decisionRow(1, ["First", "Second"]), [], true);
  view.click(view.option(1));
  view.type("reason", "My reason");
  view.update(decisionRow(23, ["First", "Other"], { ...answeredDecision, answerer: { kind: "owner" } }));
  assert(view.card.querySelector("[data-answer-conflict]"));
});

test("A matching written answer from another session keeps the recorded reason", t => {
  const view = mountDecision(t, decisionRow(1, []), [], true);
  view.type("answer", "Same text");
  view.type("reason", "My reason");
  view.update({ ...decisionRow(2, []), resolution: "answered", answerer: { kind: "owner" },
    answer: "Same text", chosen_option: null, reason: "Their reason" });
  assert.equal(view.card.querySelector("[data-answer-conflict]"), null);
  assert(view.card.textContent.includes("Their reason"));
});

test("A selection alone closes without a conflict when another session answers", t => {
  const view = mountDecision(t, decisionRow(1, ["First"]), [], true);
  view.click(view.option(1));
  view.update({ ...decisionRow(2, ["First"]), ...answeredDecision });
  assert(view.card.querySelector(".answer-line"));
  assert.equal(view.card.querySelector("[data-answer-conflict]"), null);
});

test("A blank written answer leaves only the unsent reason", t => {
  const view = mountDecision(t, decisionRow(1, ["First"]), [], true);
  view.click("Write custom answer");
  view.type("reason", "My reason");
  view.update({ ...decisionRow(2, ["First"]), ...answeredDecision });
  const unsent = view.card.querySelector(".decision-unsent");
  assert.equal(unsent.childElementCount, 1);
  assert.equal(unsent.textContent, "My reason");
});

for (const reason of ["My reason", ""]) {
  test("Changed options preserve the custom answer " + (reason ? "with a reason" : "without a reason"), async t => {
    const view = mountDecision(t, decisionRow(1, ["First"]), [fullDecision(2, ["Changed"])], true);
    view.click("Write custom answer");
    view.type("answer", "My unsent text");
    if (reason) view.type("reason", reason);
    view.click("Back to options");
    view.click(view.option(1));
    view.submit();
    await new Promise(setImmediate);
    assert.deepEqual(view.api.calls.map(([op]) => op), ["task_show"]);
    const notice = view.card.querySelector("[data-options-changed]");
    assert(notice.textContent.includes("The options changed. Choose an answer again."));
    if (reason) assert(notice.textContent.includes(reason));
    assert(notice.textContent.includes("My unsent text"));
    assert.equal(notice.childElementCount, reason ? 2 : 1);
  });
}

test("Archiving preserves custom text behind an option and its reason", t => {
  const view = mountDecision(t, decisionRow(1, ["First"]), [], true);
  view.click("Write custom answer");
  view.type("answer", "My custom text");
  view.type("reason", "My reason");
  view.click("Back to options");
  view.click(view.option(1));
  view.update({ ...decisionRow(2, ["Other"]), archived: true });
  const unsent = view.card.querySelector(".decision-unsent");
  assert(unsent.textContent.includes("option 1 “First”"));
  assert(unsent.textContent.includes("My reason"));
  assert(unsent.textContent.includes("My custom text"));
});

test("Shortcuts respect dialog scope, link precedence and decision ownership", t => {
  const root = listRoot(t);
  const ui = {
    api: {}, clock: { zone: "UTC" }, router: { memory: () => null }, live: { reloadView() {} },
    vocabulary: { displayStatus: row => row.status, closures: {}, decisions: { planned: "Open" }, status: { planned: "Planned" }, statusGlyphs: { planned: "○" },
      timelineGroups: [{ key: "status", label: "Status", default: true, events: ["status"] }] },
  };
  let cleared = false;
  ui.router.route = () => ({ filters: { scope: "answered" } });
  ui.router.go = route => { cleared = route.filters.scope === "open"; return false; };
  const page = mountDecisions(ui, root, { project: null, filters: { scope: "answered" } });
  const links = linkSection(ui, { project: "/ledger", id: "A" }, null).root;
  const timeline = timelinePanel(ui, { project: "/ledger", task: "A" }).el;
  const inspector = decisionRow(1, ["Yes"], { id: "A", title: "Question" });
  const detail = decisionInspector(ui, inspector, () => {}).el;
  const inline = decisionCard(ui, { ...inspector, id: "B" }, { context: false, open: true }).el;
  const action = (key, layer, selectors) => {
    for (const [selector, target] of Object.entries(selectors).reverse()) {
      const node = selector === ".dcard" ? target.dataset.taskId === inspector.id ? detail : inline : target;
      const event = Object.assign(new Event("keydown", { cancelable: true }), { key });
      if (!node.dispatchEvent(event)) return target;
    }
    if (!layer && page.shortcut(key)) return root;
    return undefined;
  };
  assert.equal(action("x", null, {}), root);
  assert(cleared);
  assert.equal(action("x", {}, {}), undefined);
  assert.equal(action("x", {}, { ".timeline-panel": timeline }), timeline);
  assert.equal(action("x", {}, { ".timeline-panel": timeline, "[data-links]": links }), links);
  const card = { dataset: { taskId: "A" } };
  assert.equal(action("R", {}, { ".dcard": card }), undefined);
  card.dataset.taskId = "B";
  assert.equal(action("R", {}, { ".dcard": card }), card);
});

test("Route parsing retains view filters in order and omits unknown keys", () => {
  const keys = ["filter", "q", "ptype", "pstatus", "pflow", "ptag", "proot", "scope", "types", "period",
    "since", "until", "tl_task", "tl_project", "wfilter", "wq", "wtype", "wstatus", "wflow", "wtag", "wroot",
    "fstate", "pfilter", "search", "sscope", "mode", "stype", "sstatus", "sfield", "stag", "sclosed"];
  const params = keys.map(key => key + "=x");
  const url = new URL("https://local/?unknown=1&" + [...params].reverse().join("&"));
  assert.equal(routeHref(parseRoute(url)), "/?" + params.join("&"));
});

test("form, Search and tool are exclusive when parsing and navigating", () => {
  for (const [query, active] of [["form=edit&tool=help&search=port", "form"], ["tool=help&search=port", "search"]]) {
    const route = parseRoute(new URL("https://local/?" + query));
    assert.deepEqual(["form", "search", "tool"].filter(k => route[k] !== null), [active]);
    assert.deepEqual(parseRoute(new URL(routeHref(route), "https://local/")), route);
  }
});

test("Search preserves its opener and underlying task across filter entries only", () => {
  const under = { kind: "task", project: "/one", id: "T-1", tab: "work" };
  const win = new EventTarget();
  const pushed = { from: "decision", index: 1 };
  const history = {
    state: { id: "search", index: 2, under, pushed },
    replaceState(entry) { this.state = entry; },
    pushState(entry) { this.state = entry; },
  };
  Object.assign(win, { crypto, history, scrollY: 0, document: { activeElement: null },
    location: { href: "https://local/?tproject=/one&decision=Q-2&search=port" } });
  const { router, adopt } = createRouter(win, { arrive() {}, confirmPage: () => true, confirmLayers: () => true });
  adopt();
  const search = { search: "port", mode: "exact" };
  router.go({ ...router.route(), search }, { replace: false });
  assert.deepEqual(history.state.pushed, pushed);
  assert.deepEqual(history.state.under, under);
  assert.equal(history.state.index, 3);
  const tasks = router.page("tasks", null, null, {});
  assert.equal(tasks.tool, null);
  router.go({ ...tasks, search }, { replace: false });
  assert.equal(history.state.pushed, undefined);
  assert.equal(history.state.under, undefined);
});

test("Back and Forward restore distinct expansion snapshots in router memory", () => {
  const win = new EventTarget();
  const entries = [];
  let index = 0;
  Object.assign(win, { crypto, scrollY: 0, document: { activeElement: null }, location: { href: "https://local/" },
    history: {
      get state() { return entries[index]; },
      replaceState(entry) { entries[index] = entry; },
      pushState(entry) { entries[++index] = entry; },
      go(delta) { index += delta; win.dispatchEvent(new Event("popstate")); },
    } });
  const { router, adopt } = createRouter(win, {
    arrive() {}, closeSheet() {}, confirmPage: () => true, confirmLayers: () => true,
  });
  adopt();
  const first = [{ project: "/ledger", id: "A" }];
  router.remember({ expanded: first });
  router.go(router.route(), { replace: false });
  router.remember({ expanded: [] });
  win.history.go(-1);
  assert.deepEqual(router.memory().expanded, first);
  win.history.go(1);
  assert.deepEqual(router.memory().expanded, []);
});

for (const [name, mount, key] of [["Project", mountTree, "q"], ["Workspace", mountTasks, "wq"]]) {
  test(name + " expansion distinguishes history, filtered overrides and reload with duplicate task IDs", async t => {
    const items = ["/ledger", "/lost"].map(project => ({
      ...taskRow(project, "A", "Parent"), has_children: true, child_total: 1,
    }));
    const saved = { "/ledger": { A: false }, "/lost": { A: true } };
    let memory = { expanded: [{ project: "/ledger", id: "A" }] };
    const open = name === "Project" ? ["true"] : ["true", "true"];
    const restored = name === "Project" ? ["true"] : ["true", "false"];
    const defaults = name === "Project" ? ["false"] : ["false", "true"];
    const setup = (ui, root, route) => {
      ui.router.memory = () => memory;
      ui.storage.read = key => key === "tree.expanded" ? saved : null;
      ui.storage.write = key => assert.notEqual(key, "tree.expanded");
      return mount(ui, root, { ...route, project: mount === mountTree ? "/ledger" : null });
    };
    const read = async () => ({ items: mount === mountTree ? items.slice(0, 1) : items, next_cursor: null, unavailable: [] });
    const { root, reload, update } = workspaceList(t, setup, {}, read);
    const expanded = () => root.querySelectorAll("[role=treeitem]:not([hidden])").map(item => item.getAttribute("aria-expanded"));
    await reload();
    assert.deepEqual(expanded(), restored);
    await update({ [key]: "A" });
    assert.deepEqual(expanded(), open);
    const group = root.querySelector(".tree-rows");
    const item = group.querySelector(".row");
    item.dataset.taskId = "A";
    group.closest = selector => ["[role=treeitem]", "button.disc"].includes(selector) ? item : null;
    group.dispatchEvent(new Event("click"));
    root.ownerDocument.activeElement = null;
    await reload();
    assert.deepEqual(expanded(), defaults);
    await update({});
    assert.deepEqual(expanded(), restored);
    memory = null;
    const fresh = workspaceList(t, setup, {}, read);
    await fresh.reload();
    assert.deepEqual(fresh.root.querySelectorAll("[role=treeitem]:not([hidden])").map(item => item.getAttribute("aria-expanded")), defaults);
  });
}

async function openRevisionDialog(root, ref, api) {
  api.preview = createApi(async url => new Response("Preview of " + url)).preview;
  api.downloadUrl = (_, name, number) => "/" + name + "/" + number;
  const ui = { api, clock: { zone: "UTC" }, projects: { name: () => "Ledger" } };
  const dialog = await openArtifactDialog(ui, { show: node => root.append(node) }, ref);
  root.querySelector("details").open = true;
  return dialog;
}

function revisionApi(pages) {
  const api = scriptedApi(pages);
  api.isError = (error, code) => error.code != null && (code === null || error.code === code);
  api.isUnreachable = createApi(assert.fail).isUnreachable;
  return api;
}

function clickLoadMore(root) {
  const more = root.descendants().find(el => el.tag === "button" && el.textContent === "Load more");
  more.dispatchEvent(new Event("click"));
  return more;
}

test("An unreachable file refresh rejects for offline recovery and keeps the loaded revisions", async t => {
  const { root, ref, page } = revisionDialog(t);
  const offline = createApi(async () => new Response("", { status: 503 }));
  const failure = await offline.settings().catch(error => error);
  assert(offline.isUnreachable(failure));
  const api = revisionApi([page(21, 0, "older21"), failure, failure]);
  const dialog = await openRevisionDialog(root, ref, api);
  const rows = root.descendants().filter(el => el.tag === "tr");
  const refreshing = dialog.refresh({ canApply: () => true });
  const queued = clickLoadMore(root);
  await assert.rejects(refreshing, error => error === failure);
  assert.equal(queued.disabled, false);
  assert.equal(rows.length, 21);
  assert(rows.every(row => root.contains(row)));
  assert(!root.querySelector(".refusal"));
  const more = clickLoadMore(root);
  await new Promise(setImmediate);
  assert(root.querySelector(".refusal").textContent.includes(failure.message));
  assert.equal(more.disabled, false);
});

for (const source of ["refresh", "Load more"]) {
  test("A thrown " + source + " drops the rejected queued refresh before the next Load more", async t => {
    const { root, ref, page } = revisionDialog(t);
    const offline = createApi(async () => new Response("", { status: 503 }));
    const unreachable = await offline.settings().catch(error => error);
    assert(offline.isUnreachable(unreachable));
    const failure = source === "refresh" ? unreachable : new RangeError("Unsafe integer");
    const api = revisionApi([page(21, 0, "older21"), failure, page(21, 20, null), unreachable]);
    const dialog = await openRevisionDialog(root, ref, api);
    const first = source === "refresh" ? dialog.refresh({ canApply: () => true }) : null;
    if (!first) clickLoadMore(root);
    const queued = dialog.refresh({ canApply: () => true });
    if (first) await assert.rejects(first, error => error === failure);
    await assert.rejects(queued, error => error === failure);
    clickLoadMore(root);
    await new Promise(setImmediate);
    assert(root.textContent.includes("Revisions and checksums 21"));
    assert.deepEqual(api.calls.map(([, args]) => args.cursor),
      [undefined, first ? undefined : "older21", "older21"]);
  });
}

test("A thrown file refresh releases Load more and drops the queued extension", async t => {
  const { root, ref, page } = revisionDialog(t);
  const latest = Promise.withResolvers();
  const api = revisionApi([page(21, 0, "older21"), latest.promise, page(23, 0, "older23")]);
  const dialog = await openRevisionDialog(root, ref, api);
  const refreshing = dialog.refresh({ canApply: () => true });
  const more = clickLoadMore(root);
  assert.equal(more.disabled, true);
  latest.reject(new RangeError("Unsafe integer"));
  await assert.rejects(refreshing, RangeError);
  assert.equal(more.disabled, false);
  assert.equal(more.textContent, "Load more");
  await dialog.refresh({ canApply: () => true });
  assert.deepEqual(api.calls.map(([, args]) => args.cursor), [undefined, undefined, undefined]);
  assert.equal(root.querySelector(".file-sha256").textContent, "digest-23");
});

test("A file refresh overlapping Load more shows a failed second page and keeps loaded rows", async t => {
  const { root, ref, page } = revisionDialog(t);
  const latest = Promise.withResolvers();
  const failure = Object.assign(new Error("Second page failed"), { code: "internal" });
  const api = revisionApi([page(21, 0, "older21"), latest.promise]);
  const request = api.call;
  api.call = async (operation, args) => {
    if (api.calls.length < 2) return request(operation, args);
    if (args.cursor === "older21") return page(21, 20, null);
    if (args.cursor === "older23") throw failure;
    return page(23, 0, "older23");
  };
  const dialog = await openRevisionDialog(root, ref, api);
  const refreshing = dialog.refresh({ canApply: () => true });
  const more = clickLoadMore(root);
  assert.equal(more.textContent, "Loading…");
  await new Promise(setImmediate);
  latest.resolve(page(23, 0, "older23"));
  await assert.doesNotReject(refreshing);
  assert(root.textContent.includes("Second page failed"));
  assert(root.textContent.includes("Load more"));
  assert.equal(root.querySelector(".file-sha256").textContent, "digest-23");
  assert.equal(root.descendants().filter(el => el.tag === "a" && el.textContent.startsWith("Download r")).length, 20);
  const downloads = root.descendants().filter(el => el.tag === "a" && el.textContent.startsWith("Download r"));
  assert.deepEqual(downloads.map(link => [link.textContent, link.getAttribute("href")]),
    Array.from({ length: 20 }, (_, i) => ["Download r" + (23 - i), "/" + ref.name + "/" + (23 - i)]));
});

test("A file refresh after failed Load more reads only the committed depth", async t => {
  const { root, ref, page } = revisionDialog(t);
  const failure = Object.assign(new Error("Page failed"), { code: "internal" });
  const api = revisionApi([page(21, 0, "older21"), failure, page(23, 0, "older23"), page(23, 20, null)]);
  const dialog = await openRevisionDialog(root, ref, api);
  clickLoadMore(root);
  await new Promise(setImmediate);
  assert(root.textContent.includes("Page failed"));
  await dialog.refresh({ canApply: () => true });
  assert.deepEqual(api.calls.map(([, args]) => args.cursor), [undefined, "older21", undefined]);
  assert.equal(root.querySelector(".file-sha256").textContent, "digest-23");
  assert(root.textContent.includes("Load more"));
  clickLoadMore(root);
  await new Promise(setImmediate);
  assert(root.textContent.includes("Revisions and checksums 23"));
});

test("A failed file refresh drops a queued Load more until the user retries", async t => {
  const { root, ref, page } = revisionDialog(t);
  const latest = Promise.withResolvers();
  const failure = Object.assign(new Error("Refresh failed"), { code: "internal" });
  const api = revisionApi([page(21, 0, "older21"), latest.promise, page(21, 20, null),
    page(21, 0, "older21"), page(21, 20, null)]);
  const dialog = await openRevisionDialog(root, ref, api);
  const refreshing = dialog.refresh({ canApply: () => true });
  const more = clickLoadMore(root);
  assert.equal(more.textContent, "Loading…");
  latest.reject(failure);
  await refreshing;
  assert.equal(api.calls.length, 2);
  assert(root.textContent.includes("Refresh failed"));
  assert.equal(more.textContent, "Load more");
  more.dispatchEvent(new Event("click"));
  await new Promise(setImmediate);
  assert.equal(api.calls.at(-1)[1].cursor, "older21");
  assert(root.textContent.includes("Revisions and checksums 21"));
  assert(root.textContent.includes("Refresh failed"));
  await dialog.refresh({ canApply: () => true });
  assert(!root.textContent.includes("Refresh failed"));
});

test("A queued file refresh uses the committed depth and leaves a failed Load more available", async t => {
  const { root, ref, page } = revisionDialog(t);
  const extension = Promise.withResolvers();
  const latest = Promise.withResolvers();
  const failure = Object.assign(new Error("Page failed"), { code: "internal" });
  const api = revisionApi([page(21, 0, "older21"), extension.promise, latest.promise, page(23, 20, null)]);
  const dialog = await openRevisionDialog(root, ref, api);
  const more = clickLoadMore(root);
  const refreshing = dialog.refresh({ canApply: () => true });
  extension.reject(failure);
  await new Promise(setImmediate);
  assert(root.textContent.includes("Page failed"));
  assert.equal(more.textContent, "Load more");
  latest.resolve(page(23, 0, "older23"));
  await refreshing;
  assert.deepEqual(api.calls.map(([, args]) => args.cursor), [undefined, "older21", undefined]);
  assert.equal(root.querySelector(".file-sha256").textContent, "digest-23");
  assert(root.textContent.includes("Page failed"));
  clickLoadMore(root);
  assert(!root.textContent.includes("Page failed"));
  await new Promise(setImmediate);
  assert.equal(api.calls.at(-1)[1].cursor, "older23");
  assert(root.textContent.includes("Revisions and checksums 23"));
});

test("A failed multi-page file refresh leaves the committed revisions and cursor in place", async t => {
  const { root, ref, page } = revisionDialog(t);
  const failure = Object.assign(new Error("Refresh failed"), { code: "internal" });
  const api = revisionApi([page(41, 0, "older41"), page(41, 20, "last41"), page(42, 0, "older42"), failure, page(41, 40, null)]);
  const dialog = await openRevisionDialog(root, ref, api);
  clickLoadMore(root);
  await new Promise(setImmediate);
  await assert.doesNotReject(dialog.refresh({ canApply: () => true }));
  assert(root.textContent.includes("Refresh failed"));
  assert(root.textContent.includes("Revisions and checksums 40+"));
  assert.equal(root.querySelector(".file-sha256").textContent, "digest-41");
  clickLoadMore(root);
  await new Promise(setImmediate);
  assert.equal(api.calls.at(-1)[1].cursor, "last41");
  assert(root.textContent.includes("Revisions and checksums 41"));
});

test("Disposing a file dialog stops a multi-page refresh before the next cursor", async t => {
  const { root, ref, page } = revisionDialog(t);
  const latest = Promise.withResolvers();
  const api = revisionApi([page(21, 0, "older21"), page(21, 20, null), latest.promise]);
  const dialog = await openRevisionDialog(root, ref, api);
  clickLoadMore(root);
  await new Promise(setImmediate);
  assert(root.textContent.includes("Revisions and checksums 21"));
  const refreshing = dialog.refresh({ canApply: () => true });
  dialog.dispose();
  latest.resolve(page(23, 0, "older23"));
  await refreshing;
  assert.deepEqual(api.calls.map(([, args]) => args.cursor), [undefined, "older21", undefined]);
  assert.equal(root.querySelector(".file-sha256").textContent, "digest-21");
});

test("Overlapping file refreshes keep the newest owner for an unchanged file", async t => {
  const { root, ref, page } = revisionDialog(t);
  const earlier = Promise.withResolvers();
  const owner = revision => taskDetail({ ...taskRow(ref.project, "T-1", "Owner " + revision), revision });
  const file = page(21, 0, "older21");
  const api = revisionApi([file, owner(1), file, earlier.promise, file, owner(3)]);
  const dialog = await openRevisionDialog(root, { ...ref, task: "T-1" }, api);
  const first = dialog.refresh({ canApply: () => true });
  await new Promise(setImmediate);
  const second = dialog.refresh({ canApply: () => true });
  await new Promise(setImmediate);
  earlier.resolve(owner(2));
  await Promise.all([first, second]);
  assert.match(root.textContent, /Owner 3/);
});

test("A refresh overlapping stale revision replay keeps the newest preview and the extended depth", async t => {
  const { root, ref, page } = revisionDialog(t);
  const replay = Promise.withResolvers();
  const latest = Promise.withResolvers();
  const api = revisionApi([page(21, 0, "expired"), staleError(), page(22, 0, "older22"), replay.promise]);
  const request = api.call;
  api.call = async (operation, args) => {
    if (api.calls.length < 4) return request(operation, args);
    return args.cursor === "older23" ? page(23, 20, null) : latest.promise;
  };
  const dialog = await openRevisionDialog(root, ref, api);
  clickLoadMore(root);
  await new Promise(setImmediate);
  assert.deepEqual(api.calls.map(([, args]) => args.cursor), [undefined, "expired", undefined, "older22"]);
  const refreshing = dialog.refresh({ canApply: () => true });
  replay.resolve(page(22, 20, null));
  await new Promise(setImmediate);
  assert.equal(root.querySelector(".file-sha256").textContent, "digest-22");
  latest.resolve(page(23, 0, "older23"));
  await refreshing;
  await new Promise(setImmediate);
  assert.equal(root.querySelector(".file-preview-body").textContent, "Preview of /report.txt/23");
  assert.equal(root.descendants().find(el => el.textContent === "Save copy" && el.tag === "a").getAttribute("href"), "/report.txt/23");
  assert.equal(root.querySelector(".file-sha256").textContent, "digest-23");
  assert.equal(root.descendants().filter(el => el.tag === "a" && el.textContent.startsWith("Download r")).length, 23);
  assert(root.querySelector("details").open);
});

test("A refresh ready before stale revision replay waits and retains the requested second page", async t => {
  const { root, ref, page } = revisionDialog(t);
  const replay = Promise.withResolvers();
  const api = revisionApi([page(21, 0, "expired"), staleError(), page(22, 0, "older22"), replay.promise,
    page(23, 0, "older23"), page(23, 20, null)]);
  const dialog = await openRevisionDialog(root, ref, api);
  clickLoadMore(root);
  await new Promise(setImmediate);
  assert.equal(api.calls.at(-1)[1].cursor, "older22");
  const refreshing = dialog.refresh({ canApply: () => true });
  await new Promise(setImmediate);
  assert.equal(api.calls.length, 4);
  replay.resolve(page(22, 20, null));
  await refreshing;
  assert.equal(root.querySelector(".file-sha256").textContent, "digest-23");
  await new Promise(setImmediate);
  const downloads = root.descendants().filter(el => el.tag === "a" && el.textContent.startsWith("Download r"));
  assert.equal(downloads.length, 23);
  assert.deepEqual(downloads.map(el => el.textContent), Array.from({ length: 23 }, (_, i) => "Download r" + (23 - i)));
  assert.equal(root.querySelector(".file-preview-body").textContent, "Preview of /report.txt/23");
  assert.equal(root.descendants().find(el => el.textContent === "Save copy" && el.tag === "a").getAttribute("href"), "/report.txt/23");
  assert(root.querySelector("details").open);
});

test("Two overlapping file refreshes settle without retrying each other's paints", async t => {
  const { root, ref, page } = revisionDialog(t);
  const earlier = Promise.withResolvers();
  const api = revisionApi([page(21, 0, null), earlier.promise, page(23, 0, null)]);
  const dialog = await openRevisionDialog(root, ref, api);
  const first = dialog.refresh({ canApply: () => true });
  const second = dialog.refresh({ canApply: () => true });
  earlier.resolve(page(22, 0, null));
  await Promise.all([first, second]);
  assert.equal(api.calls.length, 3);
  assert.equal(root.querySelector(".file-sha256").textContent, "digest-23");
});

test("Disposing a file dialog prevents a pending refresh and stale replay from repainting", async t => {
  const { root, ref, page } = revisionDialog(t);
  const replay = Promise.withResolvers();
  const latest = Promise.withResolvers();
  const api = revisionApi([page(21, 0, "expired"), staleError(), page(22, 0, "older22"), replay.promise, latest.promise]);
  const dialog = await openRevisionDialog(root, ref, api);
  clickLoadMore(root);
  await new Promise(setImmediate);
  const refreshing = dialog.refresh({ canApply: () => true });
  replay.reject(staleError());
  await new Promise(setImmediate);
  assert.equal(api.calls.at(-1)[1].cursor, undefined);
  dialog.dispose();
  latest.resolve(page(23, 0, "older23"));
  await refreshing;
  await new Promise(setImmediate);
  assert.equal(root.querySelector(".file-sha256").textContent, "digest-21");
  assert.equal(api.calls.length, 5);
});

for (const reason of ["ancestor_historical", "archived"]) {
  test("Filtered All excludes " + reason + " decisions from Open while keeping their cards", async t => {
    const row = decisionRow(1, ["Yes"], { id: "D-1", title: "Question", [reason]: true });
    const { root, reload, update } = workspaceList(t, mountDecisions, { scope: "all" }, async (_, args) => {
      assert.equal(args.text, "Question");
      return { items: args.state === "any" ? [row] : [], next_cursor: null, unavailable: [] };
    });
    root.querySelector(".ctrl-input").value = "Question";
    await reload();
    const badge = scope => root.descendants().find(el => el.getAttribute("data-scope") === scope).querySelector(".tabcount").textContent;
    assert.equal(badge("all"), "1");
    assert(root.querySelector(".dcard"));
    const open = badge("open");
    await update({ scope: "open" });
    assert.equal(badge("open"), "0");
    assert.equal(open, badge("open"));
  });
}

test("Workspace toolbar and empty-state Clear filters restore distinct focus targets on Back", async t => {
  const mount = async () => {
    const { root, reload } = workspaceList(t, mountTasks, { wq: "absent" }, async () => ({ items: [], next_cursor: null, unavailable: [] }));
    await reload();
    return root.descendants().filter(node => node.tag === "button" && node.textContent === "Clear filters");
  };
  const before = await mount();
  assert.equal(before.length, 2);
  const keys = before.map(button => button.getAttribute("data-focus"));
  assert(keys.every(Boolean), JSON.stringify(keys));
  assert.notEqual(keys[0], keys[1]);
  const after = await mount();
  const doc = after[0].ownerDocument;
  doc.getElementById = id => ({ querySelectorAll: () => id === "main" ? after : [] });
  for (const button of after) button.checkVisibility = () => true;
  for (const [index, focus] of keys.entries()) {
    const state = shellState({ mounted: { loading: false, view: {} }, restore: { focus, scroll: null } });
    createQueue(state, { window: { document: doc } }).applyRestore();
    assert.equal(doc.activeElement, after[index]);
  }
});
