import assert from "node:assert/strict";
import test from "node:test";
import { setImmediate as settle } from "node:timers/promises";
import { createWorkbenchSession } from "../dist/ui/index.js";
import { Daemon, ArtifactService, SearchService, FlowService, TaskService, input } from "ori-api";
import { readFile } from "node:fs/promises";
import { join } from "node:path";
import { parts, normalizeKey } from "../dist/ui/keys.js";
import { fixture, until } from "../../tests/fixture.mjs";
import { budgetDetail, budgetList } from "../dist/ui/vocabulary.js";
import { trackedUI, projectStatus, branchCounts, servedPage, recordSummary, add, clickCell, counted, down, end, enter, isSelected, f1, f2, home, left, owner, pageDown, pageUp, registerProject, right, save, startFlow, tab, ui, up, esc, shiftTab } from "./ui-support.mjs";

const ctrlG = "\x07", ctrlK = "\x0b";
const shifted = key => "\x1b[" + key.toLowerCase().charCodeAt(0) + ";2u";

async function pane(t, session = createWorkbenchSession(), project = "/one", projects = ["/one"], services = {}) {
  const queries = [];
  const empty = async () => servedPage([]);
  const client = {
    projects: {
      projectResolveJson: async () => ({ registered: false, root: undefined }),
      projectListJson: async () => ({ projects }),
      projectStatusJson: async () => projectStatus({ projects: [], counts: {} }),
    },
    tasks: { taskListJson: empty }, flows: { flowListJson: empty }, activity: { timelineJson: empty },
    artifacts: { artifactListJson: empty }, decisions: { taskDecisionsJson: empty }, ...services,
    search: { searchQueryJson: async request => { queries.push(request.text); return empty(); } },
  };
  const view = ui(t, { project }, { session, client: () => client, workingDirectory: () => process.cwd() });
  view.screen();
  if (!session.searchDrafts.size && !session.filterDrafts.size) view.send("R");
  assert.doesNotMatch(view.screen(), /Register project  ·/);
  await settle();
  assert.equal(view.session, session);
  return { ...view, queries };
}

test("Projects accepts a search without opening a project", async t => {
  const view = await pane(t);
  view.send("p");
  await settle();
  assert.match(view.screen(), /Register project/);
  view.send("/", ..."zebra", enter);
  await settle();
  assert.deepEqual(view.queries, ["zebra"]);
  assert.match(view.screen(), /Search ·/);
});

for (const key of [":", ctrlK, "/"]) test("input replaces Actions on " + JSON.stringify(key), async t => {
  const view = await pane(t);
  view.send(f1, key, ..."zebra", home, right, ctrlK);
  assert.match(view.screen(), /[:>] ?z/);
  view.send(ctrlG);
  assert.doesNotMatch(view.screen(), /:z |Search: z/);
});

for (const encode of [String, shifted]) test("capital shortcuts " + encode.name, async t => {
  const view = await pane(t);
  view.send(encode("N"));
  assert.match(view.screen(), /New task  ·/);
  view.send(ctrlG);
  await settle();
  view.send(encode("P"));
  await settle();
  assert.match(view.screen(), /Register project/);
  view.send(encode("R"));
  await settle();
  assert.match(view.screen(), /Register project  ·/);
});

test("budget formats distinguish a zero cap from an absent cap", () => {
  assert.equal(budgetList(3n, undefined), "3r");
  assert.equal(budgetList(2n, 0n), "2/0r");
  assert.equal(budgetDetail(2n, 0n, 0n), "2 of 0 rounds used");
  assert.equal(budgetDetail(0n, 0n, 0n), "0 of 0 rounds used");
  assert.equal(budgetDetail(2n, undefined, 0n), "2 rounds used");
});

test("Timeline L toggles logs and X clears the applied filter", async t => {
  const view = await pane(t);
  view.send("3");
  await settle();
  view.send("L");
  await settle();
  assert.match(view.screen(), /Logs/);
  view.send(shifted("X"));
  await settle();
  assert.doesNotMatch(view.screen(), /Logs/);
});

test("W closes an extra project tab", async t => {
  const session = createWorkbenchSession();
  session.projects.push("/two");
  const view = await pane(t, session, "/one", ["/one", "/two"]);
  view.send(tab);
  await settle();
  view.send(shifted("W"));
  assert.deepEqual(session.projects, []);
});

test("register becomes available on a successful empty read", async t => {
  const view = await pane(t, createWorkbenchSession(), undefined, []);
  view.send("R");
  await settle();
  assert.match(view.screen(), /Register project  ·/);
});

test("Search and commands keep pasted words separate", async t => {
  const view = await pane(t);
  const paste = "\x1b[200~a\nb\x1b[201~";
  view.send(":", paste);
  assert.match(view.screen(), /:a b/);
  view.send(f2, "/", paste, enter);
  await settle();
  assert.deepEqual(view.queries, ["a b"]);
});

test("Esc restores Search once per close, including the caret", async t => {
  const first = await pane(t);
  first.send("/", "a", "c", left, esc);
  const second = await pane(t, first.session);
  assert.match(second.screen(), /Search draft kept · \/ to resume/);
  second.send("/");
  assert.match(second.screen(), /Draft restored/);
  second.send(esc);
  const third = await pane(t, first.session);
  third.send("/", "b", enter);
  await settle();
  assert.deepEqual(third.queries, ["abc"]);
  assert.equal(first.session.searchDrafts.size, 0);
});

async function tags(t) {
  const view = await pane(t);
  view.send("4");
  await settle();
  view.send("f", tab, tab, tab, "a", "c", left, esc);
  return view.session;
}

test("Esc restores Tags focus and caret, then apply deletes the draft", async t => {
  const session = await tags(t);
  const view = await pane(t, session);
  assert.match(view.screen(), /Filter draft kept for Tasks · f to resume/);
  view.send("4");
  await settle();
  view.send("f");
  assert.match(view.screen(), /Draft restored/);
  view.send("b", save);
  await settle();
  assert.match(view.screen(), /tag:abc/);
  assert.equal(session.filterDrafts.size, 0);
});

for (const key of [f2, ctrlG]) test("explicit leave discards both editors " + JSON.stringify(key), async t => {
  const session = await tags(t);
  const first = await pane(t, session);
  first.send("/", "z", esc);
  const second = await pane(t, session);
  second.send("/", key, "4");
  await settle();
  second.send("f", key, esc);
  assert.equal(session.searchDrafts.size + session.filterDrafts.size, 0);
});

test("invalid dates survive a second close and L and X discard Timeline edits", async t => {
  const first = await pane(t);
  first.send("3");
  await settle();
  first.send("f", shiftTab, ..."2026-13-", save);
  assert.match(first.screen(), /Enter a date/);
  first.send(esc);
  const second = await pane(t, first.session);
  second.send("3");
  await settle();
  second.send("f");
  assert.match(second.screen(), /2026-13-/);
  second.send(esc);
  const third = await pane(t, first.session);
  third.send("3");
  await settle();
  const saved = new Map(first.session.filterDrafts);
  assert.equal(saved.size, 1);
  third.send("L");
  assert.equal(first.session.filterDrafts.size, 0);
  await settle();
  first.session.filterDrafts = saved;
  third.send("X");
  assert.equal(saved.size, 0);
});

test("scope notices do not restore across projects and removal drops drafts", async t => {
  const session = await tags(t);
  const first = await pane(t, session, "/two", ["/one", "/two"]);
  assert.match(first.screen(), /Filter draft kept for one Tasks/);
  first.send("/", "z", esc);
  const second = await pane(t, session, "/one", ["/one", "/two"]);
  assert.match(second.screen(), /Search draft kept in two · \/ to resume/);
  second.send("/");
  assert.doesNotMatch(second.screen(), /Draft restored/);
  await pane(t, session, "/three", ["/three"]);
  assert.equal(session.filterDrafts.size + session.searchDrafts.size, 0);
});

for (const close of ["?", "\x7f", left]) test("Keys is modal and closes on " + JSON.stringify(close), async t => {
  const view = await pane(t);
  view.send("a", "?");
  const top = view.screen();
  assert.match(top, /1 2 3 4 5 6/);
  assert.doesNotMatch(top, /Tab project/);
  view.send("4", tab, "a", "/", "N");
  assert.equal(view.screen(), top);
  const draw = width => view.pane.render(width).join("\n");
  assert(draw(100).split("\n").some(line => /Views.*(Tasks|Forms|Lists)/.test(line)));
  assert(!draw(99).split("\n").some(line => /Views.*(Tasks|Forms|Lists)/.test(line)));
  view.send("G");
  assert.match(draw(99), /F4 +maximize/);
  view.send("g");
  assert.equal(view.screen(), top);
  view.send(close);
  assert.doesNotMatch(view.screen(), /1 2 3 4 5 6/);
});

test("Projects footer names Search, commands, details and Keys", async t => {
  const view = await pane(t);
  view.send("P");
  await settle();
  assert.match(view.screen(), /d hide details.*\/ search.*: commands/s);
  assert.match(view.screen(), /\? keys · Esc close/);
});

for (const ending of ["resolve", "reject", "cancel", "offline"]) test("hold the settled footer until detail " + ending, async t => {
  const items = ["First", "Second"].map((title, i) => taskRecord("ORI-T-" + (i + 1), { title }));
  const pending = Promise.withResolvers();
  const view = await pane(t, createWorkbenchSession(), "/one", ["/one"], {
    tasks: {
      taskListJson: async request => servedPage(request.attention ? [] : items),
      taskHistoryJson: async () => ({ events: [] }),
      taskShowJson: async request => request.task === items[0].id ? { task: items[0] } : pending.promise,
    },
  });
  view.send("4");
  await settle();
  const footer = () => view.pane.render(106).slice(-3, -1).join("\n");
  const settled = footer();
  assert.match(settled, /e edit/);
  assert.doesNotMatch(settled, /L logs|v segment/);
  view.send("j");
  assert.equal(footer(), settled);
  view.send("e");
  assert.doesNotMatch(view.screen(), /Edit task  ·/);
  if (ending === "resolve") pending.resolve({ task: { ...items[1], historical: true } });
  if (ending === "reject") pending.reject(new Error("Detail unavailable"));
  if (ending === "cancel") view.send("3");
  if (ending === "offline") view.pane.setOnline(false);
  await settle();
  assert.doesNotMatch(footer(), /e edit/);
});

test("toggling logs twice restores the default filter", async t => {
  const view = await pane(t);
  view.send("3");
  await settle();
  view.send(shifted("L"));
  await settle();
  assert.match(view.screen(), /X clear/);
  view.send("L");
  await settle();
  assert.doesNotMatch(view.screen(), /X clear/);
});

test("help scrolls by line or page and closes on project removal", async t => {
  const projects = ["/one"];
  const view = await pane(t, createWorkbenchSession(), "/one", projects);
  view.send("?");
  const draw = () => view.pane.render(80).join("\n");
  const initial = draw();
  const step = initial.split("\n").length - 8;
  for (let i = 0; i < step; i++) view.send(down);
  const next = draw();
  view.send("g");
  assert.equal(draw(), initial);
  for (const [forward, reverse] of [[down, up], ["j", "k"], [pageDown, pageUp]]) {
    view.send(forward);
    assert.notEqual(draw(), initial);
    if (forward === pageDown) assert.equal(draw(), next);
    view.send(reverse);
    assert.equal(draw(), initial);
  }
  projects.pop();
  view.pane.refresh();
  await settle();
  assert.doesNotMatch(draw(), /1 2 3 4 5 6/);
});

function taskRecord(id, extra) {
  return recordSummary({ project: "/one", id, title: "Task " + id, type_: "task", status: "planned",
    ancestors: [], counts: {}, branchCounts: branchCounts(1n, 0n, 0n, 0n), with() { return this; }, ...extra });
}

for (const source of ["decision", "task", "flow", "Flows"]) test("o opens the owner from " + source, async t => {
  const root = taskRecord("BCN-M-1");
  const parent = taskRecord("BCN-T-2", { root, parent: root.id });
  const owner = source === "decision" ? parent : root;
  const child = taskRecord("BCN-T-4", {
    root, parent: parent.id, type_: source === "decision" ? "decision" : "task",
    options: ["North", "South"], flowState: source === "task" ? "running" : undefined,
  });
  const flow = { state: "running", revision: 1n, taskId: child.id, project: "/one", title: child.title,
    budgetRoot: root.id, openPasses: [], with() { return this; } };
  const reads = [];
  const view = await pane(t, createWorkbenchSession(), "/one", ["/one"], {
    decisions: { taskDecisionsJson: async () => servedPage(source === "decision" ? [child] : []) },
    tasks: {
      taskListJson: async request => servedPage(request.attention || source === "decision" ? [] : [child]),
      taskHistoryJson: async () => ({ events: [] }),
      taskShowJson: async request => {
        reads.push(request.task);
        return { task: request.task === owner.id ? owner : child };
      },
    },
    flows: {
      flowListJson: async request => servedPage(request.state === "active" ? [flow] : []),
      flowStatusJson: async () => ({ flow: { ...flow, budget: { used: 2n, open: 0n } } }),
    },
  });
  view.send(source === "decision" ? "2" : source === "task" ? "4" : "5");
  await settle();
  if (source !== "Flows") view.send(enter);
  assert(view.screen().includes("o open " + owner.id), view.screen());
  if (source === "decision") {
    const lines = view.pane.render(106);
    const y = lines.findIndex(line => line.includes("1–9 choose"));
    assert(y >= 0);
    clickCell(view.pane, { x: lines[y].indexOf("1–9 choose"), y, button: "left", width: 106, height: lines.length });
    assert.match(view.screen(), /Ctrl\+S review/);
    view.send("\x7f");
  }
  view.send("o");
  await settle();
  assert.equal(reads.at(-1), owner.id);
});

// More records than the first page of the Timeline holds.
const MORE_THAN_A_PAGE = 30;

test("] leaves an open record alone while its list has a next page", async t => {
  const fx = await fixture(t);
  for (let i = 0; i < MORE_THAN_A_PAGE; i++) await add(fx.client, fx.project, "Record " + i);
  const reads = counted(fx, "/timeline");
  const view = ui(t, fx, reads);
  await view.ready("Nothing needs you right now");
  view.send("3");
  await view.ready("] load more");
  view.send(enter);
  await view.ready("←/Bksp back");
  const before = view.screen();
  assert.doesNotMatch(before, /load more/);
  view.send("]");
  await view.ready("←/Bksp back");
  assert.equal(view.screen(), before);
  assert.equal(reads.bodies.filter(body => body.cursor).length, 0);
  view.send("a");
  assert.doesNotMatch(view.screen(), /Load more/);
});

for (const key of ["4", "3"]) test("X discards a kept filter draft of a view with no applied filter " + key, async t => {
  const first = await pane(t);
  first.send(key);
  await settle();
  first.send("f", ...(key === "4" ? [tab, tab, tab] : [shiftTab]), "z", esc);
  assert.equal(first.session.filterDrafts.size, 1);
  const second = await pane(t, first.session);
  second.send(key);
  await settle();
  second.send("X");
  assert.equal(second.session.filterDrafts.size, 0);
});

test("the wheel scrolls Keys help", async t => {
  const view = await pane(t);
  view.send("?");
  const draw = () => view.pane.render(80);
  const top = draw().join("\n");
  const wheel = delta => {
    const height = draw().length;
    view.pane.handleMouse({ type: "wheel", wheelDelta: delta, x: 10, y: Math.floor(height / 2), width: 80, height });
  };
  wheel(3);
  assert.notEqual(draw().join("\n"), top);
  wheel(-3);
  assert.equal(draw().join("\n"), top);
  clickCell(view.pane, { x: 10, y: 10, button: "left", width: 80, height: draw().length });
  assert.equal(draw().join("\n"), top);
});

const SHIFT_MODIFIED = [..."?:{}!"].map(symbol => [symbol, "\x1b[" + symbol.charCodeAt(0) + ";2u"]);

test("a shifted symbol sent with the shift modifier names the symbol", () => {
  for (const [symbol, data] of SHIFT_MODIFIED) assert.equal(normalizeKey(data), symbol);
});

test("? and : sent with the shift modifier open Keys and commands", async t => {
  const view = await pane(t);
  view.send("\x1b[63;2u");
  assert.match(view.screen(), /1 2 3 4 5 6/);
  view.send("\x1b[63;2u", "\x1b[58;2u");
  assert.match(view.screen(), /Enter run/);
});

function footerText(view, width) {
  const lines = view.pane.render(width);
  return lines.slice(lines.findLastIndex(line => line.startsWith("│ ──")) + 1, -1)
    .map(line => line.slice(2, -2).trimEnd()).join(" // ");
}

test("the assembled pane uses the Projects, command and input footers", async t => {
  const view = await pane(t);
  assert.equal(footerText(view, 80), "p projects · / search · : commands · r refresh · ? keys · Esc close");
  view.send("P");
  await settle();
  assert.equal(footerText(view, 80), "→/Enter open · R register · ↑↓ move · d hide details · / search · : commands // r refresh · ←/Bksp back · ? keys · Esc close");
  assert.equal(footerText(view, 40), "Enter open · / search · : commands // Bksp back · ? keys · Esc close");
  view.send("a");
  assert.equal(footerText(view, 40), "→/Enter choose · ↑↓ move // ←/Bksp back · ? keys · Esc close");
  view.send("?");
  assert.equal(footerText(view, 40), "↑↓ scroll · ←/Bksp back · Esc close");
  view.send("?", ctrlK);
  assert.equal(footerText(view, 80), "Enter run · ↑↓ move · F2 back · Esc close");
  view.send(ctrlG, "/");
  assert.equal(footerText(view, 40), "Enter search · F2 back · Esc close");
  view.send(f2, "4");
  await settle();
  view.send("f");
  assert.equal(footerText(view, 40), "Ctrl+S apply · Ctrl+R reset // Tab next field · F2 back · Esc close");
  view.send(tab, tab, tab);
  assert.equal(footerText(view, 40), "Ctrl+S apply · Ctrl+R reset // Tab next field · F2 back · Esc close");
  view.send(ctrlG, "N");
  assert.equal(footerText(view, 80), "Ctrl+S review · Tab next field · F2 back · Esc close");
  view.send("a", enter);
  assert.equal(footerText(view, 80), "Ctrl+S review · Tab next field · Enter new line · F2 back · Esc close");
  view.send(tab);
  assert.equal(footerText(view, 80), "Ctrl+S review · Tab next field · ←→ change · F2 back · Esc close");
  view.send(save);
  assert.equal(footerText(view, 80), "Ctrl+S confirm · ←/Bksp back · Esc close");
});

test("more options can be selected by clicking the option itself", async t => {
  const task = taskRecord("BCN-D-1", { type_: "decision", options: ["North", "South"] });
  const view = await pane(t, createWorkbenchSession(), "/one", ["/one"], {
    decisions: { taskDecisionsJson: async () => servedPage([task]) },
    flows: { flowStatusJson: async () => ({ flow: { state: "absent" } }) },
    tasks: { taskListJson: async () => servedPage([]),
      taskHistoryJson: async () => ({ events: [] }), taskShowJson: async () => ({ task }) },
  });
  view.send("2");
  await settle();
  view.send(enter);
  const lines = view.pane.render(106);
  const y = lines.findIndex(line => line.includes("South"));
  assert(y > 0, lines.join("\n"));
  clickCell(view.pane, { x: lines[y].indexOf("South"), y, button: "left", width: 106, height: lines.length });
  assert.match(view.screen(), /▸ 2  South/);
  assert.equal(footerText(view, 80), "Ctrl+S review · w write answer · e edit option · ↑↓ move · Bksp cancel // Esc close");
  view.send(enter);
  assert.match(view.screen(), /Ctrl\+S review/);
});

// The footers of the assembled workbench against the Pi rows of the shared fixture.
const sharedFixture = JSON.parse(await readFile(new URL("../../../tests/fixtures/footers.json", import.meta.url), "utf8"));
const WIDE_COLUMNS = 400;
// Terminal rows. The maximized pane takes four fewer: a tall one has two footer rows, a short one (eleven rows) has one.
const TALL_TERMINAL = 32;
const SHORT_TERMINAL = 15;
// A workbench on a project with the key of the fixture's IDs.
async function ledger(t) {
  const fx = await fixture(t);
  const project = await registerProject(fx, join(fx.dir, "beacon"), "BCN");
  return { ...fx, project };
}

async function opened(t, fx, overrides) {
  const view = trackedUI(t, fx, overrides);
  view.screen();
  await view.idle();
  return view;
}

async function go(view, ...keys) {
  view.send(...keys);
  await view.idle();
}

const SELECT_LIMIT = 10;

// Puts the selection on the row with `text`, wherever the list has it.
async function select(view, text) {
  const selected = () => view.screen().split("\n").find(line => line.includes("▌")) ?? "";
  await go(view, ..."g");
  for (let step = 0; !selected().includes(text); step++) {
    assert(step < SELECT_LIMIT, view.screen());
    await go(view, down);
  }
}

const task = (fx, title, extra) => add(fx.client, fx.project, title, extra);
const question = (fx, extra) => task(fx, "Which way?", { type: "decision", options: ["North", "South"], ...extra });
const storeFile = (fx, taskId) => fx.client.artifacts.artifactAddJson(input(ArtifactService.methods.artifactadd.In, {
  project: fx.project, author: owner, task: taskId, name: "map", filename: "map.bin", bytesBase64: Buffer.from("map").toString("base64"),
}));

// A root with a flow and a child whose own flow shares the root's budget.
async function sharedBudget(fx) {
  const root = await task(fx, "Harbour", { type: "milestone", status: "in-progress" });
  await fx.client.flows.flowStartJson(input(FlowService.methods.flowstart.In, { project: fx.project, task: root.id, author: owner }));
  const child = await task(fx, "Pier", { parent: root.id, status: "in-progress" });
  await fx.client.flows.flowStartJson(input(FlowService.methods.flowstart.In, { project: fx.project, task: child.id, author: owner }));
  await fx.client.flows.flowBudgetAdoptJson(input(FlowService.methods.flowbudgetadopt.In, {
    project: fx.project, task: root.id, author: owner, cap: 8n, used: 0n, deadline: undefined,
  }));
  return { "BCN-M-1": root.id, "BCN-T-4": child.id };
}

async function onView(t, key, arrange, overrides) {
  const fx = await ledger(t);
  const ids = await arrange?.(fx);
  const view = await opened(t, fx, overrides?.(fx));
  if (key) await go(view, key);
  return { fx, view, ids };
}

const onTasks = (t, arrange = fx => task(fx, "Quay"), overrides) => onView(t, "4", arrange, overrides);

// A reader over a record that refers to another one, so that it has references to step through.
async function reading(t) {
  const made = await onView(t, undefined, async fx => {
    const root = await task(fx, "Harbour", { status: "in-progress" });
    await task(fx, "Pier", { parent: root.id });
  });
  await go(made.view, enter);
  return made;
}

async function choosing(t) {
  const made = await onView(t, undefined, question);
  await go(made.view, enter);
  await go(made.view, "1");
  return made;
}

async function form(t, ...keys) {
  const made = await onTasks(t);
  await go(made.view, ...keys);
  return made;
}

function lossy(fx) {
  let lose = true;
  const daemon = new Daemon(fx.port, async (url, init) => {
    if (url.endsWith("/taskAnswer") && lose) {
      lose = false;
      throw new Error("Network unavailable");
    }
    return fetch(url, init);
  });
  return { client: signal => daemon.client(signal) };
}

// A written answer whose delivery is unknown, over a ledger that also has a task.
async function lostAnswer(t, ...keys) {
  const made = await onView(t, undefined, async fx => {
    await task(fx, "Quay");
    await question(fx);
  }, lossy);
  await go(made.view, "w", ..."West", save);
  await go(made.view, save);
  if (keys.length) await go(made.view, ...keys);
  return made;
}

// One more than a list, a section of Needs you, of Search and of an open record hold.
const OVER_LIST_PAGE = 51;
const OVER_ATTENTION_PAGE = 11;
const OVER_SEARCH_PAGE = 26;
const OVER_READER_PAGE = 17;

async function several(fx, count, title, extra) {
  for (let i = 0; i < count; i++) await task(fx, title + " " + i, extra);
}

const STATES = {
  "tasks": { build: t => onTasks(t) },
  "tasks-no-cue": { noCue: true, build: t => onTasks(t, async fx => {
    await task(fx, "Quay");
    await question(fx);
  }) },
  "tasks-child-leaf": { build: async t => {
    const made = await onTasks(t, async fx => task(fx, "Pier", { parent: (await task(fx, "Harbour")).id }));
    await go(made.view, "j");
    return made;
  } },
  "tree-branch-more": { build: t => onTasks(t, async fx =>
    several(fx, OVER_LIST_PAGE, "Pier", { parent: (await task(fx, "Harbour")).id })) },
  "tree-filtered": { build: async t => {
    const made = await onTasks(t, async fx => task(fx, "Pier", { parent: (await task(fx, "Harbour", { tags: ["quay"] })).id, tags: ["quay"] }));
    await go(made.view, "f", tab, tab, tab, ..."quay", save);
    return made;
  } },
  "tasks-archived": { build: async t => {
    const made = await onTasks(t, async fx => {
      const old = await task(fx, "Old pier");
      await fx.client.tasks.taskArchiveJson(input(TaskService.methods.taskarchive.In, { project: fx.project, task: old.id, author: owner, archiveDisposition: "cancelled" }));
    });
    await go(made.view, "v", "v");
    return made;
  } },
  "extra-tab": { build: async t => {
    const made = await onView(t, "p", async fx => { await task(fx, "Quay"); });
    const away = await registerProject(made.fx, join(made.fx.dir, "away"), "AWY");
    await add(made.fx.client, away, "Away");
    await go(made.view, "r");
    await select(made.view, "AWY");
    await go(made.view, enter);
    return made;
  } },
  "decisions-open": { build: t => onView(t, undefined, question) },
  "decisions-answered": { build: async t => {
    const made = await onView(t, "2", async fx => {
      const asked = await question(fx);
      const view = ui(t, fx);
      await view.ready("w write answer");
      view.send("w", ..."West", save, save);
      await view.ready("Saved " + asked.id);
      view.pane.dispose();
    });
    await go(made.view, "v");
    return made;
  } },
  "needs-task": { build: t => onView(t, undefined, fx => several(fx, OVER_ATTENTION_PAGE, "Quay", { status: "in-progress" })) },
  "needs-empty": { build: t => onView(t) },
  "timeline-filtered": { build: async t => {
    const made = await onView(t, "3", async fx => {
      for (let i = 0; i < MORE_THAN_A_PAGE; i++) await task(fx, "Record " + i);
    });
    await go(made.view, "L");
    return made;
  } },
  "flows": { build: t => onView(t, "5", fx => startFlow(fx.client, fx.project, "Survey")) },
  "flows-shared": { build: async t => {
    const made = await onView(t, "5", sharedBudget);
    await select(made.view, "Pier");
    return made;
  } },
  "files": { build: t => onView(t, "6", async fx => { await storeFile(fx, (await task(fx, "Quay")).id); }) },
  "search-results": { build: async t => {
    const made = await onView(t, undefined, fx => several(fx, OVER_SEARCH_PAGE, "Quay"));
    const { client, project } = made.fx;
    await until(async () => {
      const page = await client.search.searchQueryJson(input(SearchService.methods.searchquery.In, { project, text: "Quay", verbose: true, limit: 50n }));
      return !page.partial && !page.unavailableCount && new Set(page.items.map(item => item.taskId ?? item.task)).size === OVER_SEARCH_PAGE;
    }, "all Quay tasks indexed");
    await go(made.view, "/", ..."Quay", enter);
    await go(made.view, "f");
    await go(made.view, tab, right, save);
    return made;
  } },
  "uncertain-list": { build: async t => {
    const made = await lostAnswer(t);
    await go(made.view, "4");
    return made;
  } },
  "offline": { build: async t => {
    const made = await onTasks(t);
    made.view.pane.setOnline(false);
    await made.view.idle();
    return made;
  } },
  "reader-task": { build: reading },
  "reader-link-focused": { build: async t => {
    const made = await reading(t);
    await go(made.view, "}");
    return made;
  } },
  "reader-more": { build: async t => {
    const made = await onView(t, undefined, async fx => {
      const root = await task(fx, "Harbour", { status: "in-progress" });
      await several(fx, OVER_READER_PAGE, "Pier", { parent: root.id });
    });
    await go(made.view, enter);
    return made;
  } },
  "load-more-row": { build: async t => {
    const made = await onTasks(t, fx => several(fx, OVER_LIST_PAGE, "Quay"));
    await go(made.view, end);
    assert(isSelected(made.view.screen(), "Load more"), made.view.screen());
    return made;
  } },
  "reader-budget-child": { build: async t => {
    const made = await onView(t, "4", sharedBudget);
    await go(made.view, "j");
    await go(made.view, enter);
    return made;
  } },
  "reader-decision": { build: async t => {
    const made = await onView(t, undefined, async fx => {
      const root = await task(fx, "Harbour", { type: "milestone" });
      await question(fx, { parent: root.id });
      return { "BCN-M-1": root.id };
    });
    await go(made.view, enter);
    return made;
  } },
  "reader-event": { build: async t => {
    const made = await onView(t, "3", async fx => ({ "BCN-T-4": (await task(fx, "Quay")).id }));
    await go(made.view, enter);
    return made;
  } },
  "reader-flow-shared": { build: async t => {
    const made = await onView(t, "5", sharedBudget);
    await select(made.view, "Pier");
    await go(made.view, enter);
    return made;
  } },
  "reader-file": { build: async t => {
    const made = await onView(t, "6", async fx => {
      const quay = await task(fx, "Quay");
      await storeFile(fx, quay.id);
      return { "BCN-T-4": quay.id };
    });
    await go(made.view, enter);
    return made;
  } },
  "projects": { build: t => onView(t, "p", fx => task(fx, "Quay")) },
  "no-projects": { build: async t => ({ view: await pane(t, createWorkbenchSession(), undefined, []) }) },
  "choice": { build: choosing },
  "form-line": { build: t => form(t, "N") },
  "form-multiline": { build: t => form(t, "N", tab) },
  "form-note": { build: t => form(t, "c") },
  "form-choice": { build: t => form(t, "N", tab, tab) },
  "form-stale": { build: async t => {
    const made = await onTasks(t);
    await go(made.view, "e", "!");
    const [{ id }] = (await made.fx.client.tasks.taskListJson(input(TaskService.methods.tasklist.In, { project: made.fx.project }))).items;
    const { task: current } = await made.fx.client.tasks.taskShowJson(input(TaskService.methods.taskshow.In, { project: made.fx.project, task: id }));
    await made.fx.client.tasks.taskUpdateJson(input(TaskService.methods.taskupdate.In, {
      project: made.fx.project, task: id, author: owner, ifRevision: current.revision, title: "Port",
    }));
    made.view.pane.refresh();
    await made.view.ready("Changed elsewhere");
    return made;
  } },
  "staged": { build: async t => {
    const made = await form(t, "c", "x");
    await go(made.view, save);
    return made;
  } },
  "uncertain": { build: t => lostAnswer(t, "!") },
  "abandoning": { build: t => lostAnswer(t, "!", "d") },
  "filters-text": { build: t => form(t, "f", tab, tab, tab) },
  "filters-choice": { build: async t => {
    const made = await onView(t, "3");
    await go(made.view, "f", tab, tab, tab, tab);
    return made;
  } },
  "filters-multiple": { build: async t => {
    const made = await onTasks(t);
    await go(made.view, "/", ..."Quay", enter);
    await go(made.view, "f", tab, tab);
    return made;
  } },
  "search-query": { build: t => form(t, "/") },
  "palette": { build: t => form(t, ":") },
  "actions-menu": { build: t => form(t, "a") },
  "keys-help": { build: t => form(t, "?") },
  "writing": { build: async t => {
    const held = Promise.withResolvers();
    const made = await onTasks(t, fx => task(fx, "Quay"), fx => {
      const daemon = new Daemon(fx.port, async (url, init) => {
        if (url.endsWith("/taskNote")) await held.promise;
        return fetch(url, init);
      });
      return { client: signal => daemon.client(signal) };
    });
    t.after(() => held.resolve());
    await go(made.view, "c", "x", save);
    made.view.send(save);
    return made;
  } },
};

function fixtureHints(row) {
  return row.hints.map(id => {
    const override = row.overrides?.[id];
    if (override) return { id, label: override.label, short: override.short ?? undefined };
    return id === "details" ? { id, label: "hide details", short: "details" } : { id };
  });
}

// The last `count` lines above the border: the footer, so that a notice over it is not read as part of it.
function drawnFooter(view, columns, footerRows, count, ids) {
  view.tui.terminal.rows = footerRows === 1 ? SHORT_TERMINAL : TALL_TERMINAL;
  const lines = view.pane.render(columns);
  let text = lines.slice(-1 - count, -1).map(line => line.slice(2, -2).trimEnd()).join(" // ");
  for (const [expected, actual] of Object.entries(ids ?? {}).filter(([id]) => id.startsWith("BCN-"))) {
    assert.equal(actual.length, expected.length, actual);
    text = text.replaceAll(actual, expected);
  }
  return { text, screen: lines.join("\n") };
}

test("every Pi state of the fixture is built", () => {
  const states = new Set(sharedFixture.footers.filter(row => row.ui === "pi").map(row => row.state));
  assert.deepEqual([...states].sort(), Object.keys(STATES).sort());
});

const piRows = state => sharedFixture.footers.filter(row => row.ui === "pi" && row.state === state);

// Draws every row of the state and reports those that differ from what `expect` gives for it.
function differences(view, ids, rows, expect) {
  return rows.flatMap(row => {
    view.tui.terminal.rows = row.rows === 1 ? SHORT_TERMINAL : TALL_TERMINAL;
    const expected = expect(row);
    const drawn = drawnFooter(view, row.columns, row.rows, expected.split(" // ").length, ids);
    return drawn.text === expected ? [] : [row.columns + "x" + row.rows + "\n  drawn    " + drawn.text + "\n  expected " + expected];
  }).join("\n");
}

const listedLines = row => row.lines.join(" // ");

for (const [state, plan] of Object.entries(STATES)) test("workbench footer " + state, async t => {
  const rows = piRows(state);
  const { view, ids } = await plan.build(t);
  if (plan.noCue) for (const row of rows) assert.doesNotMatch(view.pane.render(row.columns).join("\n"), /v\/V/);
  // Every hint fits a very wide pane, so this compares the whole set the workbench offers.
  const wide = { ...rows[0], columns: WIDE_COLUMNS, rows: 2 };
  const expected = fixtureHints(wide).filter(hint => hint.id !== "segment").map(hint => {
    const { key, label } = parts(hint, false);
    return key + " " + label;
  });
  const drawn = drawnFooter(view, WIDE_COLUMNS, 2, 1, ids);
  if (wide.hints.includes("segment")) assert(drawn.screen.includes("v/V"), drawn.screen);
  assert.equal(drawn.text, expected.join(" · "));
  assert.equal(differences(view, ids, rows, listedLines), "");
});
