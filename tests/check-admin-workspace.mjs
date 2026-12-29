import { TREE_PROBLEMS_SOURCE } from "./support/browse.mjs";
import { clearPendingFilter, dotColours, press, queryCollapse, returnsToRow, rovingStop } from "./support/tree-scenarios.mjs";
import assert from "node:assert/strict";
import { httpFetch } from "./support/browser.mjs";
import { mkdir, mkdtemp, realpath, rm, writeFile } from "node:fs/promises";
import { tmpdir } from "node:os";
import { join, resolve } from "node:path";
import { startDaemon, stopProcess } from "./support/daemon.mjs";
import { mousePress, pressKey } from "./support/input.mjs";
import { OWNER, pageProbes } from "./support/page.mjs";
import { DESKTOP_VIEWPORT_WIDTH, FLOW_MOTION_SOURCE, FLOW_PULSE_MS, FLOW_STATES, PHONE_DEVICE_WIDTH, STAGE_MAX_WIDTH, TOUCH_VIEWPORT_WIDTH } from "./support/design.mjs";
import { adminApi, finishSuite, readRequest, calls, pageProgress, clippedByAncestor, ownerWrites, PHONE, portalSession, startFixture, registerProject, withParkedProjects, TOUCH_HEIGHT } from "./support/portal.mjs";

const binary = resolve(process.argv[2] || "./result/bin/ori");
const directory = await realpath(await mkdtemp(join(tmpdir(), "ori-admin-workspace-")));
const session = portalSession(directory);
const { evaluate, wait, navigate, reload, forEachLayout, checkScreen, previewsActivate, captureRequests } = session;
const js = JSON.stringify;
const TASKS = "#view [data-view=tasks]";
const FLOWS = "#view [data-view=flows]";
const PROJECTS = "#view [data-view=projects]";
const MODAL = "dialog#modal[open]";
const REGISTER = MODAL + " [data-form=register]";
const GROUP = TASKS + " .workspace-task-group";
const TREE_ROW = " [role=treeitem]";
const LOAD = TASKS + ' [data-focus="workspace-load-more"]';
const SEARCH = TASKS + ' [data-focus="workspace-task-text"]';
const TASK_FILTERS = '#view button[data-task-filters]';
const FLOW_ROW = FLOWS + " .qrow";
const PROJECT_ROW = PROJECTS + " .workspace-project-row";
const HEAD = " .workspace-group-head";
const COUNT = HEAD + " .workspace-group-count";
const UNFILTERED_EMPTY = "No tasks in this segment";
const UNFILTERED_EMPTY_HINT = "Switch the archive segment or create a new task.";
const COLLAPSED_KEY = "workspace.collapsed";
const FIX = "Check the project folder and restore access, or restore the .ori folder and its ledger from a consistent backup, then retry.";
const ORDER = Object.freeze({ waiting: 0, running: 1, paused: 2, closed: 3 });
const SEGMENTS = Object.freeze(["active", "waiting", "running", "paused", "closed", "all"]);
let seeded;

const address = (base, view, filters = {}) => base + "?" + new URLSearchParams({ view, ...filters });
const query = (key) => evaluate("new URL(location.href).searchParams.get(" + js(key) + ")");
const { node: prop, exists, text, attr, contains, ready } = pageProbes(evaluate, wait);
async function click(selector) {
  const result = await session.cdp("Runtime.evaluate", {
    expression: "document.querySelector(" + js(selector) + ").click()", userGesture: true,
  });
  assert(!result.exceptionDetails, result.exceptionDetails?.exception.description);
}
const withProject = (selector, project) => selector + "[data-project=" + js(project) + "]";
const group = (project) => withProject(GROUP, project);
const taskRow = (project, id) => group(project) + TREE_ROW + "[data-task-id=" + js(id) + "]";
const flowRow = (project, id) => withProject(FLOW_ROW, project) + "[data-task-id=" + js(id) + "]";
const focus = (key, value = "") => '[data-focus=' + js("workspace:" + key + ":" + value) + "]";
const count = () => evaluate("document.querySelectorAll(" + js(GROUP + TREE_ROW) + ").length");


async function fill(selector, next, event) {
  await ready(selector);
  await evaluate(`(()=>{
    const e=document.querySelector(${js(selector)});
    e.focus();
    e.value=${js(next)};
    e.dispatchEvent(new Event(${js(event)}, {bubbles:true}));
  })()`);
}

async function panelWidth(view) {
  const width = await evaluate("Math.round(document.querySelector('#view [data-view=" + view + "] .panel').getBoundingClientRect().width)");
  assert(width <= STAGE_MAX_WIDTH, view + " panel width " + width);
  if (await evaluate("innerWidth") === DESKTOP_VIEWPORT_WIDTH) assert.equal(width, 1148, view + " fills the stage");
}

async function screen(known) {
  await checkScreen(known);
  assert(await evaluate("document.documentElement.scrollWidth <= innerWidth"), "No horizontal overflow");
  await previewsActivate();
}

async function loadMore() {
  const previous = await count();
  await mousePress(session.cdp, evaluate, wait, LOAD);
  await wait(async () => await count() > previous, "Load more appends workspace task rows");
}

async function loadTaskPages(until) {
  const progress = pageProgress();
  while (await exists(LOAD) && !await until()) {
    progress(await evaluate(`[...document.querySelectorAll(${js(GROUP + TREE_ROW)})].map(row=>
      [row.closest("[data-project]").dataset.project,row.dataset.taskId])`));
    await loadMore();
  }
}

const taskPairs = () => evaluate(`[...document.querySelectorAll(${js(GROUP + TREE_ROW)})].map(e=>e.closest('[data-project]').dataset.project+'\\n'+e.dataset.taskId)`);

function assertNoDecisions(fixture, pairs) {
  const { BCN, ATL } = fixture.ids;
  const decisions = [
    ...[...BCN.decisions, BCN.many_options, BCN.written_open, BCN.duplicate_labels, BCN.answered, BCN.written]
      .map(id => fixture.projects.BCN + "\n" + id),
    ...ATL.decisions.map(id => fixture.projects.ATL + "\n" + id),
  ];
  assert.deepEqual(decisions.filter(pair => pairs.includes(pair)), [], "Zero decisions in All tasks");
}

async function taskGroups(base, fixture, status) {
  await navigate(address(base, "tasks"));
  await ready(GROUP);
  const sub = await text("#view [data-view=tasks] .page-head .sub");
  assert(sub.includes("Hierarchical task ledger across all readable projects"), sub);
  assert.doesNotMatch(sub, /open top-level/i, "All tasks subtitle omits physical open top-level count");
  const { BCN, ATL, ATL2 } = fixture.projects;
  await loadTaskPages(() => false);
  assert(await exists(taskRow(ATL, "ATL-T-1")) && await exists(taskRow(ATL2, "ATL-T-1")), "Both ATL-T-1 rows are loaded");
  const loadedPairs = await taskPairs();
  assertNoDecisions(fixture, loadedPairs);
  const groups = await evaluate(`[...document.querySelectorAll(${js(GROUP)})].map(e=>({
    project:e.dataset.project, name:e.querySelector('.workspace-group-head b').textContent,
    count:e.querySelector('.workspace-group-count').textContent,
    matches:e.querySelectorAll('[role=treeitem]:not(.context)').length, open:e.querySelector('.workspace-open-project').title,
    inRows:e.querySelectorAll('.tree-project').length
  }))`);
  const want = status.projects.filter((row) => [BCN, ATL, ATL2].includes(row.project)).map((row) => row.project);
  assert.deepEqual(groups.map((entry) => entry.project), want, "One group per project in daemon order");
  for (const entry of groups) {
    assert.equal(entry.count, entry.matches === 1 ? "1 task" : entry.matches + " tasks", "A complete unfiltered group counts its tasks");
    assert.equal(entry.open, entry.project);
    assert.equal(entry.inRows, 0, "Rows carry no project label");
  }
  assert.deepEqual(await evaluate(`[...document.querySelectorAll(${js(GROUP + ' [data-task-id="ATL-T-1"]')})]
    .map(e=>[e.closest('[data-project]').dataset.project,e.querySelector('.title').textContent]).sort()`),
  [[ATL, "Chart the approach channel"], [ATL2, "Rebuild the outer breakwater"]], "Repeated IDs have different project scopes");

  const ids = fixture.ids.BCN;
  const root = taskRow(BCN, ids.root);
  const child = taskRow(BCN, ids.milestone);
  assert.equal(await attr(root, "aria-expanded"), "true");
  assert.equal(await attr(child, "aria-level"), "2");
  await click(root + " .disc");
  assert.equal(await attr(root, "aria-expanded"), "false");
  assert.equal(await prop(child, "hidden"), true);
  await click(root + " .disc");
  assert.equal(await prop(child, "hidden"), false);
  assert.equal(await text(root + " .need"), "Needs input");
  assert.equal(await attr(root + " .chip", "data-status"), "in-progress");
  assert.equal(await attr(taskRow(BCN, ids.defect) + " .sev", "data-severity"), "high");
  assert.equal(await text(taskRow(BCN, ids.defect) + ' [data-tag="blocks"]'), "Blocks " + ids.pass_child);
  const many = taskRow(BCN, ids.blocks_many);
  assert.equal(await text(many + ' [data-tag="blocks"]'), "Blocks " + ids.block_targets.slice(0, 3).join(", ") + " +2");
  assert.equal(await text(taskRow(BCN, ids.blocks_parent) + ' [data-tag="blocks"]'), "Blocks parent");
  assert.equal(await text(many + " .who"), "E");
  assert.equal(await attr(many + " .who", "title"), "Assigned to Electrician");

  const duplicate = taskRow(ATL2, "ATL-T-1");
  await click(duplicate + " .rowmain");
  await ready(MODAL + ' [data-dialog=task][data-task="ATL-T-1"]');
  assert.equal(await query("tproject"), ATL2);
  assert.equal(await text(MODAL + " h2"), "Rebuild the outer breakwater");
  await checkScreen(fixture.known);
  await session.clickByName("button", "Close");
  await wait(async () => !await exists(MODAL), "The task dialog closes");
  await screen(fixture.known);

  await click(group(ATL) + " .workspace-open-project");
  await wait(async () => await query("project") === ATL && await query("tab") === "tasks", "Open project opens the group's project");
}

async function filteredPaging(base, api) {
  await navigate(address(base, "tasks", { wtype: "task" }));
  await ready(LOAD);
  const branch = await evaluate(`(()=>{
    const rows=[...document.querySelectorAll(${js(GROUP + TREE_ROW + ":not([hidden])")})];
    const index=rows.findIndex((child,i)=>i && !child.classList.contains("context") &&
      rows[i-1].ariaExpanded==="true" && Number(child.ariaLevel)===Number(rows[i-1].ariaLevel)+1);
    if(index<0)return null;
    return {project:rows[index].closest('.workspace-task-group').dataset.project,
      parent:rows[index-1].dataset.taskId,task:rows[index].dataset.taskId};
  })()`);
  assert(branch, "A matching child under an expanded parent on page one");
  const match = taskRow(branch.project, branch.task);
  const disc = taskRow(branch.project, branch.parent) + " button.disc";
  assert(await exists(disc));
  assert(await exists(match + ":not([hidden])"));
  await click(disc);
  await ready(match + "[hidden]");
  await loadMore();
  assert(await exists(match + "[hidden]"), "A branch collapsed under a filter stays collapsed after Load more");
  await replaced(() => api("task_note", { project: branch.project, task: branch.task, text: "Check progress", author: OWNER }));
  assert(await exists(match + "[hidden]"), "A branch collapsed under a filter stays collapsed after an owner write");
  await fill(SEARCH, " ", "input");
  await ready(match + ":not([hidden])");
}

/** Wait until the rows are rendered again after action, which changes the ledger. */
async function replaced(action) {
  await evaluate("window.replacedMark=document.querySelector(" + js(GROUP + " .tree-rows") + ")");
  await action();
  await wait(() => evaluate("!window.replacedMark.isConnected"), "A live refresh renders the groups again");
}

async function filteredReload(base, fixture) {
  const project = fixture.projects.BCN;
  const ids = fixture.ids.BCN;
  const root = taskRow(project, ids.root);
  const child = taskRow(project, ids.pass_child);
  const disc = root + " button.disc";
  const loadBranch = async () => {
    await loadTaskPages(() => exists(child));
    assert(await exists(child), "Workspace lens task loaded");
    assert(await exists(disc), "Workspace root disclosure loaded");
  };
  await navigate(address(base, "tasks"));
  await ready(GROUP + TREE_ROW);
  await loadBranch();
  assert(await exists(child + ":not([hidden])"));
  await click(disc);
  await ready(child + "[hidden]");
  const snapshot = await evaluate("history.state.expanded");
  assert(Array.isArray(snapshot));
  await fill(SEARCH, "lens", "input");
  await ready(child + ":not([hidden])");
  assert.equal(await query("wq"), "lens");
  await reload();
  await ready(child + ":not([hidden])");
  await ready(disc);
  await click(disc);
  await ready(child + "[hidden]");
  assert.deepEqual(await evaluate("history.state.expanded"), snapshot, "Filtered toggle preserves workspace history");
  await reload();
  await ready(child + ":not([hidden])");
  const filtered = await count();
  await click(TASKS + " .tree-tools .input-clear");
  await wait(async () => await query("wq") === null && await count() > filtered, "Unfiltered workspace rendered");
  await loadBranch();
  assert.equal(await attr(root, "aria-expanded"), "false");
  assert(await exists(child + "[hidden]"), "Clearing restores the workspace collapse");
  await click(disc);
  await ready(child + ":not([hidden])");
}

async function filters(base, fixture) {
  const project = fixture.projects.BCN;
  const ids = fixture.ids.BCN;
  await navigate(address(base, "tasks"));
  await ready(group(project));

  const setFilter = async (key, value, until, field, expected, action) => {
    const requests = await captureRequests(async () => {
      await action();
      await until();
    });
    assert.equal(await query(key), value, key + " in the URL");
    const args = calls(requests, "task_list").find((body) => body[field] === expected && !Object.hasOwn(body, "cursor"));
    assert(args, field + "=" + js(expected) + " in " + js(calls(requests, "task_list")));
    assert.equal(args.all, true);
    assert.equal(args.limit, 50);
    assert.equal(args.include_status_history, true);
    return args;
  };

  await setFilter("wfilter", "all", () => ready(taskRow(project, ids.closed)), "view", "all",
    () => click(focus("wfilter", "all")));
  await setFilter("wfilter", "archived", () => ready(taskRow(project, ids.archived)), "view", "archived",
    () => click(focus("wfilter", "archived")));
  await setFilter("wfilter", null, () => ready(taskRow(project, ids.root)), "view", "current",
    () => click(focus("wfilter", "open")));

  await mousePress(session.cdp, evaluate, wait, TASK_FILTERS);
  const type = await setFilter("wtype", "sub_task", () => ready(taskRow(project, ids.root) + ".context"),
    "type", "sub_task", () => fill(focus("wtype"), "sub_task", "change"));
  assert.equal(type.tree_context, true);
  assert.equal(await text(TASK_FILTERS), "Filters (1)");
  assert(await prop(focus("wtype") + ":focus", "checkVisibility()"), "Type stays visible and focused after filtering");
  const context = taskRow(project, ids.root);
  const match = taskRow(project, ids.pass_child);
  assert.equal(await attr(context, "class"), "row context");
  assert(await evaluate(`getComputedStyle(document.querySelector(${js(context + " .title")})).color !==
    getComputedStyle(document.querySelector(${js(match + " .title")})).color`), "An ancestor of a match is dimmed");
  assert.equal(await prop(match, "hidden"), false);
  const groupCount = await evaluate(`document.querySelectorAll(${js(group(project) + TREE_ROW + ":not(.context)")}).length`);
  assert.equal(await text(group(project) + COUNT), groupCount + " matching", "A context filter counts the matching rows");

  await setFilter("wtype", "task", () => ready(context + ":not(.context)"), "type", "task",
    () => fill(focus("wtype"), "task", "change"));
  assert.equal(await text(focus("wroot")), "Top-level only");
  const roots = await setFilter("wroot", "1", () => ready(context + ":not([aria-expanded])"),
    "root", true, () => click(focus("wroot")));
  await click(context + " .title");
  await contains(MODAL, "Verify the light sequence.");
  await session.clickByName("button", "Close");
  await wait(async () => !await exists(MODAL), "Root detail returns to filters");
  assert.equal(roots.type, "task");
  assert.equal(Object.hasOwn(roots, "tree_context"), false);
  assert.equal(await evaluate(`[...document.querySelectorAll(${js(GROUP + TREE_ROW)})].every(e=>e.getAttribute('aria-level')==='1'&&!e.hasAttribute('aria-expanded'))`), true);

  assert.deepEqual(await evaluate(`[...document.querySelector(${js(focus("wstatus"))}).options].map(o=>o.value)`),
    ["", "planned", "in-progress", "blocked", "paused", "closed"]);
  await setFilter("wstatus", "blocked",
    () => ready(taskRow(fixture.projects.ATL2, fixture.ids.ATL2.root)), "status", "blocked",
    () => fill(focus("wstatus"), "blocked", "change"));
  await setFilter("wflow", "waiting", () => contains(TASKS, "No task in any project matches these filters."),
    "flow_state", "waiting", () => fill(focus("wflow"), "waiting", "change"));
  assert.equal(await count(), 0);
  assert.equal(await text(TASK_FILTERS), "Filters (4)");
  await mousePress(session.cdp, evaluate, wait, TASKS + " .tree-tools [data-clear-filters]");
  await ready(taskRow(project, ids.root));
  assert.equal(await text(TASK_FILTERS), "Filters");
  assert.equal(await attr(TASK_FILTERS, "aria-expanded"), "true");
  const cleared = await evaluate("Object.keys(Object.fromEntries(new URL(location.href).searchParams))");
  assert.deepEqual(cleared, ["view"], "Clear filters resets every workspace task filter");

  await setFilter("wq", "Ship the beacon firmware", () => wait(async () =>
    await exists(taskRow(project, ids.root)) && !await exists(taskRow(project, ids.blocks_many)), "Text filter results"),
  "text", "Ship the beacon firmware", () => fill(SEARCH, "Ship the beacon firmware", "input"));
  assert.equal(await exists(taskRow(project, ids.blocks_many)), false);
  await navigate(base + "?" + new URLSearchParams({ view: "project", project, tab: "tasks" }));
  await mousePress(session.cdp, evaluate, wait, TASK_FILTERS);
  await ready('[data-focus="tree-subfilter:proot"]');
  assert.equal(await text('[data-focus="tree-subfilter:proot"]'), "Top-level only");
  await screen(fixture.known);
}

async function taskHistory(base, fixture) {
  await navigate(address(base, "tasks"));
  await ready(GROUP);
  await click(focus("wfilter", "all"));
  await ready(LOAD);
  const pageRequests = await captureRequests(() => loadMore());
  const listCalls = calls(pageRequests, "task_list");
  assert(listCalls.every((body) => body.exclude_decisions === true), "All tasks requests exclude_decisions: true");
  assert(listCalls.every((body) => body.include_status_history === true), "All task pages include status history");
  assert(listCalls.some((body) => typeof body.cursor === "string"), "Paging sends continuation cursor");
  const shown = await count();
  assert(shown > 50, "Workspace task paging fetched more than the first 50");
  const loadedPairs = await taskPairs();
  assert.equal(new Set(loadedPairs).size, loadedPairs.length, "Zero duplicate rows across pages");
  assertNoDecisions(fixture, loadedPairs);
  const scroll = 360;
  // The shell restores focus after scroll without preventScroll, so a focused control above the fold would undo the scroll.
  await evaluate("document.activeElement.blur(); scrollTo(0," + scroll + ")");
  const restored = async () => await count() === shown && await query("wfilter") === "all" &&
    await evaluate("history.state.pages === 2 && scrollY === " + scroll);
  await click('#sidebar [data-focus="view:flows"]');
  await ready(FLOWS);
  await evaluate("history.back()");
  await wait(restored, "Back restores workspace task filters, scroll and loaded pages");
  await evaluate("history.back()");
  await wait(async () => await attr(focus("wfilter", "open"), "aria-pressed") === "true", "Back selects open tasks");
  await evaluate("history.forward()");
  await wait(restored, "Forward restores workspace task filters, scroll and loaded pages");
  assert.equal(await attr(focus("wfilter", "all"), "aria-pressed"), "true");
  await reload();
  await wait(restored, "Reload restores workspace task filters, scroll and loaded pages");
  assert.equal(await attr(focus("wfilter", "all"), "aria-pressed"), "true");
  await screen(fixture.known);
}

async function plainTaskHistory(base) {
  await navigate(address(base, "tasks"));
  await ready(GROUP);
  await evaluate(`document.querySelector(${js(focus("wfilter", "all"))}).focus({preventScroll:true})`);
  await click(focus("wfilter", "all"));
  await ready(LOAD);
  await loadMore();
  const shown = await count();
  await evaluate("scrollTo(0, 360)");
  assert.equal(await evaluate("scrollY"), 360, "The page is tall enough to scroll");
  await evaluate("history.back()");
  await wait(async () => await attr(focus("wfilter", "open"), "aria-pressed") === "true", "Back selects open tasks");
  await evaluate("history.forward()");
  await wait(async () => await count() === shown && await evaluate("scrollY") === 360,
    "Forward restores the loaded pages and the scroll with the focus above the fold");
}

async function reloadScroll(base) {
  await navigate(address(base, "tasks"));
  await ready(GROUP);
  await evaluate("scrollTo(0, 300)");
  assert.equal(await evaluate("scrollY"), 300, "The page is tall enough to scroll");
  await reload();
  await wait(async () => await evaluate("scrollY") === 300, "Reload restores the scroll of an entry never left");
}

async function phonePages(base, fixture) {
  await navigate(base);
  for (const view of ["tasks", "flows", "projects"]) {
    await ready("#top .browse");
    await click("#top .browse");
    await ready('#sidebar[data-sheet="open"]');
    await ready('#sidebar [data-focus="view:' + view + '"]');
    await click('#sidebar [data-focus="view:' + view + '"]');
    await ready("#view [data-view=" + view + "]");
    assert.equal(await query("view"), view);
    await wait(() => evaluate("Boolean(document.querySelector('#view [data-view=" + view + "] .workspace-task-group, #view [data-view=" + view + "] .qrow, #view [data-view=" + view + "] .workspace-project-row'))"), view + " rows");
    assert(await evaluate("document.documentElement.scrollWidth <= innerWidth"), view + ": no horizontal overflow");
    await checkScreen(fixture.known);
  }
}

async function flowPages(base, flows, fixture) {
  await navigate(address(base, "flows"));
  await ready(FLOW_ROW);
  assert.equal(await attr(focus("fstate", "active"), "aria-pressed"), "true");
  assert.equal(await query("fstate"), null);
  await panelWidth("flows");
  const segmentCounts = await evaluate(`[...document.querySelectorAll(${js(FLOWS + " .seg button")})].map(e=>
    [e.dataset.focus.split(':').at(-1),Number(e.querySelector('.tabcount').innerText)])`);
  const forState = (key) => flows.filter(({ state }) => key === "all" || (key === "active" ? state !== "closed" : key === state));
  assert.deepEqual(segmentCounts, SEGMENTS.map((key) => [key, forState(key).length]));

  const visible = () => evaluate(`[...document.querySelectorAll(${js(FLOW_ROW)})].map(e=>[
    e.dataset.project,e.dataset.taskId,e.querySelector('.fstate').dataset.state])`);
  const expected = (key) => forState(key).sort((a, b) =>
    ORDER[a.state] - ORDER[b.state] || (b.since ? Date.parse(b.since) : -Infinity) - (a.since ? Date.parse(a.since) : -Infinity))
    .map((row) => [row.project, row.task_id, row.state]);
  assert(forState("running").length > 1 && new Set(forState("running").map((row) => row.since)).size > 1,
    "The fixture can distinguish newest-first ordering within a state");
  assert.deepEqual(await visible(), expected("active"), "Flow state order and newest since first within a state");
  assert.match(await text(FLOWS + " .more-row"), new RegExp("^" + forState("active").length + " shown, all loaded"));

  const { root, pass_child: child, paused, wait_child: waiting, closed_flow: closed } = fixture.ids.BCN;
  const project = fixture.projects.BCN;
  assert.match(await text(flowRow(project, waiting) + " .ctx"), /Waiting for harbour-master-reply: Harbour master confirms the characteristic\./);
  assert.match(await text(flowRow(project, paused) + " .ctx"), /Handoff: Pier sections 1-4 surveyed\./);
  assert.equal(await text(flowRow(project, child) + " .ctx"), "BCN");
  assert.match(await attr(flowRow(project, root), "title"), /^Since /);
  const budget = flowRow(project, root) + " .workspace-flow-budget";
  assert.equal(await attr(budget + " .meter", "data-size"), "mini");
  const due = await evaluate(`new Date(${js(fixture.dates.deadline)}).toLocaleDateString('en-GB',{day:'numeric',month:'short'})`);
  assert.equal(await text(budget + " .budget-text"), "4/8 rounds");
  const budgetTitle = await attr(budget + " .budget-text", "title");
  assert(budgetTitle.includes("3 of 8 rounds used, 1 in progress") && budgetTitle.includes(due), budgetTitle);
  assert.equal(await text(flowRow(project, child) + " .workspace-flow-budget"), "↳ " + root);

  const request = await captureRequests(async () => {
    await click(focus("fstate", "closed"));
    await ready(flowRow(project, closed));
  });
  assert.deepEqual(request.filter(({ url, method }) => method === "POST" && new URL(url).pathname.startsWith("/admin/api/")), [],
    "A segment change reuses the overview and makes no operation request");
  assert.deepEqual(calls(request, "flow_list"), [{ all: true, state: "closed", limit: 50 }]);
  assert.equal(await query("fstate"), "closed");
  assert.deepEqual(await visible(), expected("closed"));
  assert((await text(flowRow(project, closed) + " .ctx")).endsWith("Outcome: Fog signal tested and accepted."));
  for (const key of ["waiting", "running", "paused", "active", "all"]) {
    const requests = await captureRequests(async () => {
      await click(focus("fstate", key));
      await wait(async () => await attr(focus("fstate", key), "aria-pressed") === "true" &&
        js(await visible()) === js(expected(key)), "Flow segment " + key);
    });
    const posts = requests.filter(({ url, method }) => method === "POST" && new URL(url).pathname.startsWith("/api/"));
    assert.equal(posts.length, key === "all" ? 1 : 0, "Operation count on " + key);
    assert.deepEqual(calls(requests, "flow_list"), key === "all" ? [{ all: true, limit: 50 }] : []);
    assert.deepEqual(await visible(), expected(key));
  }
  const buttons = await evaluate(`[...document.querySelectorAll(${js(FLOWS + " button")})].map(e=>
    e.matches('.qrow,.seg button'))`);
  assert(buttons.length > SEGMENTS.length && buttons.every(Boolean), "All flows has no write controls");
  await click(flowRow(project, root));
  await ready(MODAL + " [data-dialog=task][data-tab=flow][data-task=" + js(root) + "]");
  assert.equal(await query("tproject"), project);
  assert.equal(await query("dtab"), "flow");
  await checkScreen(fixture.known);
  await session.clickByName("button", "Close");
  await wait(async () => !await exists(MODAL), "The Flow dialog closes");
  await screen(fixture.known);
}

async function projectPages(base, fixture, flows, api) {
  await navigate(address(base, "projects"));
  await ready(PROJECT_ROW);
  const status = await api("project_status", { all: true, limit: 100 });
  const visible = () => evaluate(`[...document.querySelectorAll(${js(PROJECT_ROW)})].map(e=>e.dataset.project)`);
  assert.equal(await attr(focus("pfilter", "open"), "aria-pressed"), "true");
  const openRows = status.projects.filter((row) => row.open_tasks > 0);
  assert.equal(await text(focus("pfilter", "open") + " .tabcount"), String(openRows.length));
  assert.equal(await text(focus("pfilter", "all") + " .tabcount"), String(status.projects.length));
  await panelWidth("projects");
  assert.deepEqual(await visible(), openRows.map((row) => row.project));
  await click(focus("pfilter", "all"));
  const harbour = withProject(PROJECT_ROW, fixture.projects.HRB);
  await ready(harbour);
  assert.equal(await query("pfilter"), "all");
  assert.equal((await visible()).length, 4);
  assert.deepEqual(await visible(), status.projects.map((row) => row.project));
  for (const row of status.projects) {
    const selector = withProject(PROJECT_ROW, row.project);
    assert.equal(await text(selector + " .workspace-project-name .faint"), row.key);
    assert.equal(await text(selector + " .workspace-project-name .id"), row.project);
    const counts = selector + " .workspace-project-counts";
    const states = await attr(counts, "title");
    for (const [state, amount] of Object.entries(row.states)) {
      assert(states.split(", ").includes(amount + " " + state.replace("-", " ")));
    }
    const active = flows.filter((flow) => flow.project === row.project && flow.state !== "closed").length;
    assert((await text(counts)).includes(row.open_tasks + " open"));
    assert((await text(counts)).includes(active + " flow"));
    assert((await text(counts)).includes(" · " + row.open_decisions + " dec · "));
    assert.equal(await text(counts), row.open_tasks + " open · " + row.open_decisions + " dec · " + active + (active === 1 ? " flow" : " flows"));
    if (row.last_activity_at) assert.equal(await attr(selector + " time", "datetime"), row.last_activity_at);
  }
  assert.equal(await text(harbour + " .workspace-project-side"), "No changes yet");
  assert.match(await text(harbour + " .workspace-project-counts"), /0 open/);
  await screen(fixture.known);

  await click(withProject(PROJECT_ROW, fixture.projects.BCN) + " a");
  await ready("#view [data-view=project]");
  assert.equal(await query("project"), fixture.projects.BCN);
  await evaluate("history.back()");
  await ready(harbour);
  await click(PROJECTS + ' [data-focus="workspace-register"]');
  await ready(REGISTER);
  assert.equal(await query("form"), "register");
  await checkScreen(fixture.known);
  await session.clickByName("button", "Close");
  await wait(async () => !await exists(MODAL), "Close Register project");
}

async function submitRegistration(base, api, fixture) {
  await navigate(address(base, "projects"));
  await ready(PROJECTS);
  await click(PROJECTS + ' [data-focus="workspace-register"]');
  await ready(REGISTER);
  const project = join(directory, "Registered");
  await mkdir(project);
  await fill(REGISTER + " input[name=project]", project, "input");
  await fill(REGISTER + " input[name=key]", "REG", "input");
  await session.clickByName("button", "Register");
  await wait(async () => await query("project") === project && !await exists(MODAL), "The register form opens the new project");
  const registered = await api("project_status", { project });
  assert.equal(registered.key, "REG", "The daemon registered the directory through the form");
  await screen(fixture.known);
}

async function errorsAndRetry(base, fixture) {
  const project = fixture.projects.ATL2;
  const cases = [
    ["tasks", group(project), taskRow(project, fixture.ids.ATL2.root)],
    ["projects", withProject(PROJECT_ROW, project), withProject(PROJECT_ROW, project) + " time"],
  ];
  for (const [view, row, recovered] of cases) {
    await withParkedProjects([project], async () => {
      await navigate(address(base, view));
      if (view === "projects") {
        await contains(row + " .workspace-project-error", "Cannot read the project: ");
        assert.equal(await exists(row + " .readerr"), false, "The Projects row states the failure in one line, with no banner");
        assert.equal(await exists(row + " button"), false, "The Projects row has no Retry; the project page holds it");
        assert.equal(await text(row + " .chip"), "Unreadable");
        assert(await exists(withProject(PROJECT_ROW, fixture.projects.BCN)), "Other projects stay visible");
        await checkScreen(fixture.known);
        return;
      }
      await contains(row + " .readerr", "could not be read: ");
      const banner = await text(row + " .readerr");
      assert.match(banner.replaceAll(project, "PROJECT_DIRECTORY"), /could not be read: [^.]*\.\s+[A-Z]/, view + " joins the cause into one sentence: " + banner);
      assert(!banner.includes("Cannot read the project: "), view + " states the failure once: " + banner);
      assert(banner.includes(FIX), view + " shows the daemon fix");
      assert.equal(await text(row + " .readerr button"), "Retry");
      assert(await exists(withProject(GROUP, fixture.projects.BCN)), "Other projects stay visible");
      await checkScreen(fixture.known);
    });
    if (view === "projects") continue;
    await click(row + " .readerr button");
    await ready(recovered);
    await wait(async () => !await exists(row + " .readerr"), view + " Retry clears the project error");
    await contains("#toasts", "ATL2 is readable again.");
    await screen(fixture.known);
  }
  await navigate(address(base, "projects"));
  await ready(withProject(PROJECT_ROW, project) + " time");
  assert.equal(await exists(withProject(PROJECT_ROW, project) + " .workspace-project-error"), false, "A readable project row has no error line");
  await screen(fixture.known);
}

/** Every status chip prints the glyph the daemon serves for its status; Paused reads ◇. */
async function chipGlyphs(base, fixture) {
  await navigate(address(base, "tasks", { wfilter: "all" }));
  await ready(taskRow(fixture.projects.BCN, fixture.ids.BCN.paused));
  const chips = await evaluate(`import("/admin/vocabulary.js").then((vocabulary) =>
    [...document.querySelectorAll("#view .chip[data-status]")].map((chip) => ({ status: chip.dataset.status,
      glyph: chip.querySelector(".chip-glyph")?.textContent ?? null, served: vocabulary.statusGlyphs[chip.dataset.status] })))`);
  assert(chips.length > 0, "Status chips are on the page");
  const blocked = taskRow(fixture.projects.BCN, fixture.ids.BCN.defect) + ' .chip[data-status="blocked"] .chip-glyph';
  assert.equal(await text(blocked), chips.find(chip => chip.status === "blocked").served);
  for (const chip of chips) if (chip.status !== "blocked" || chip.glyph !== null) assert.equal(chip.glyph, chip.served, "The " + chip.status + " chip prints the served glyph");
}

/** Running pulses a halo; Waiting and Paused glow by opacity; Inactive and Closed stay still; reduced motion stops all. */
async function dotMotion(base, fixture) {
  await navigate(address(base, "tasks", { wfilter: "all" }));
  await ready(taskRow(fixture.projects.BCN, fixture.ids.BCN.paused));
  const animations = async () => {
    const samples = await evaluate(`(()=>{${FLOW_MOTION_SOURCE}
      return ${js(FLOW_STATES)}.map(state=>{
        const dot=document.querySelector('#view .flow-dot[data-state=' + state + ']');
        return [state,getComputedStyle(dot).animationName,flowMotion(dot)];
      });
    })()`);
    for (const [state, name, { duration, snapshots }] of samples) {
      assert.equal(duration, name === "none" ? 0 : FLOW_PULSE_MS[state], state);
      assert.equal(new Set(snapshots).size, duration ? 3 : 0, state);
    }
    return Object.fromEntries(samples);
  };
  const moving = await animations();
  assert.notEqual(moving.running, "none", "Running animates");
  assert.notEqual(moving.waiting, "none", "Waiting animates");
  assert.equal(moving.paused, moving.waiting, "Waiting and Paused share one animation");
  assert.notEqual(moving.waiting, moving.running, "Running differs from the glow of Waiting and Paused");
  assert.deepEqual([moving.inactive, moving.closed], ["none", "none"], "Inactive and Closed stay still");
  await session.cdp("Emulation.setEmulatedMedia", { features: [{ name: "prefers-reduced-motion", value: "reduce" }] });
  try {
    assert.deepEqual(await animations(), { running: "none", waiting: "none", paused: "none", inactive: "none", closed: "none" });
  } finally {
    await session.cdp("Emulation.setEmulatedMedia", { features: [{ name: "prefers-reduced-motion", value: "no-preference" }] });
  }
}

/** Task rows draw their flow mark from the task's own flow_state, not from the flow list. */
async function marksFromServedState(base, fixture, api) {
  const marks = () => evaluate(`Array.from(document.querySelectorAll('#view .row .flow-dot'), dot =>
    [dot.closest("[data-project]").dataset.project,dot.closest('.row').dataset.taskId,dot.dataset.state]).sort()`);
  const tasksUrl = address(base, "tasks", { wfilter: "all" });
  const observe = () => captureRequests(async () => {
    await navigate(tasksUrl);
    await ready(taskRow(fixture.projects.BCN, fixture.ids.BCN.paused));
  });
  const first = await observe();
  const pages = await Promise.all(calls(first, "task_list").map(args => api("task_list", args)));
  const served = await marks();
  assert.deepEqual(served, pages.flatMap(page => page.items.map(row => [row.project, row.id, row.flow_state ?? "inactive"])).sort());
  for (const state of ["running", "waiting", "paused"]) assert(served.some((mark) => mark[2] === state), state + " mark present " + js(served));
  const empty = await api.wire("flow_list", { all: true, limit: 1 });
  empty.items = [];
  empty.nextCursor = null;
  let intercepted = 0;
  const override = await session.interceptRequests("*/api/FlowService/flowList*", () => {
    intercepted += 1;
    return { fulfill: { status: 200, headers: { "Content-Type": "application/json" }, body: js(empty) } };
  });
  try {
    await observe();
    assert.equal(intercepted, calls(first, "flow_list").length, "Every flow list read was replaced");
    assert.deepEqual(await marks(), served, "Row marks do not depend on the flow list");
  } finally {
    await override.remove();
  }
}

const UNAVAILABLE_NOTE = "Unavailable projects: 1";

/** Totals keep their numbers and carry the count of unreadable projects beside them. */
async function unavailableTotals(base, fixture) {
  const project = fixture.projects.ATL2;
  const own = { needs: "#view .needs-unavailable", decisions: "#view .decision-unavailable", flows: "#view .flow-unavailable",
    projects: "#view .project-unavailable" };
  await withParkedProjects([project], async () => {
    for (const view of ["tasks", "needs", "decisions", "timeline", "flows", "projects"]) {
      await navigate(address(base, view));
      if (own[view]) {
        await contains(own[view], UNAVAILABLE_NOTE);
        assert.equal(await text(own[view]), UNAVAILABLE_NOTE);
      }
      else await ready("#view .readerr");
      assert.equal(await text("#sidebar .side-unavailable"), "", view + " shows its own unreadable statement, so the sidebar shows no count");
      assert.equal(await evaluate("document.body.innerText.split('Unavailable projects').length - 1"), own[view] ? 1 : 0, view + " states the count once");
      assert.match(await text('#sidebar [data-focus="view:decisions"] span:last-child'), /^\d+$/, "The sidebar keeps its number");
    }
    await navigate(address(base, "project", { project: fixture.projects.BCN }));
    await contains("#sidebar .side-unavailable", UNAVAILABLE_NOTE);
    assert.equal(await text("#sidebar .side-unavailable"), UNAVAILABLE_NOTE);
    await navigate(address(base, "project", { project: project }));
    await ready("#view .project-callout");
    assert.equal(await text("#sidebar .side-unavailable"), "", "An unreadable project's own page shows no sidebar count");
    await navigate(address(base, "projects"));
    await ready(withProject(".workspace-project-row", project));
    const listed = await evaluate("document.querySelectorAll('.workspace-project-row').length");
    assert.equal(await text(focus("pfilter", "open") + " .tabcount"), String(listed - 1),
      "An unreadable project stays listed and is not counted under With open work");
    await navigate(address(base, "needs"));
    await ready("#view [data-count=decisions]");
    assert.match(await text("#view [data-count=decisions]"), /^\d+$/, "The Open decisions metric keeps its number");
  });
  await navigate(address(base, "needs"));
  await ready("#view [data-count=decisions]");
  assert.equal(await exists(".unavailable-projects"), false, "A readable workspace shows no unavailable count");
}

async function liveRows(base, api, fixture, label) {
  const project = fixture.projects.ATL2;
  await navigate(address(base, "tasks", { wq: label }));
  await contains(TASKS, "No task in any project matches these filters.");
  const since = new Date().toISOString();
  const result = await api("task_add", { project, type: "task", title: label, author: OWNER });
  const selector = taskRow(project, result.id);
  await contains(selector, label);
  assert.equal(await text(group(project) + COUNT), "1 shown", "A text query counts rows shown");
  await ownerWrites(api, project, since);
  await screen(fixture.known);

  await navigate(address(base, "flows"));
  await ready(FLOW_ROW);
  const flow = flowRow(project, result.id);
  assert.equal(await exists(flow), false);
  await api("flow_start", { project, task: result.id, author: OWNER });
  await contains(flow + " .fstate", "Running");
  assert.equal(await text(flow + " .t"), label);
  await screen(fixture.known);

  await navigate(address(base, "projects"));
  const row = withProject(PROJECT_ROW, project);
  await ready(row);
  const before = await attr(row + " time", "datetime");
  await api("task_add", { project, type: "task", title: label + " follow-up", author: OWNER });
  await wait(async () => {
    const updated = await attr(row + " time", "datetime");
    return updated && updated !== before;
  }, "Live refresh updates the project row's last change");
  const latest = await api("project_status", { all: true, limit: 100 });
  const planned = latest.projects.find((entry) => entry.project === project).states.planned;
  assert.match(await attr(row + " .workspace-project-counts", "title"), new RegExp("\\b" + planned + " planned\\b"));
  await ownerWrites(api, project, since);
  await screen(fixture.known);
}

/** A live refresh rebuilds the lists and keeps the page head, so a focused heading is not replaced. */
async function pageHeadKept(base, api, fixture, label) {
  const project = fixture.projects.BCN;
  for (const view of ["flows", "projects"]) {
    const root = "#view [data-view=" + view + "]";
    await navigate(address(base, view));
    await ready(root + " [data-list=items]");
    await evaluate(`{const heading=document.querySelector(${js(root + " h1")});
      heading.tabIndex=-1;heading.focus();heading.dataset.mark="kept";
      document.querySelector(${js(root + " [data-list=items]")}).dataset.mark = "old"}`);
    await api("task_note", { project, task: fixture.ids.BCN.root, text: label + " " + view, author: OWNER });
    await wait(async () => await prop(root + " [data-list=items]", "dataset.mark") === null, "The " + view + " list is rebuilt by the refresh");
    assert.equal(await prop(root + " h1", "dataset.mark"), "kept", "The " + view + " page head survives the refresh");
    assert(await evaluate(`document.activeElement===document.querySelector(${js(root + " h1")})`), "Heading keeps focus");
  }
}

const headingFocused = (message) => wait(() => evaluate("document.activeElement.matches('#view h1')"), message);

/** In All flows a focused row that a live update removes from the segment hands the focus to the heading. */
async function flowFocusRemoved(base, api, fixture, label) {
  const project = fixture.projects.ATL2;
  const { id } = await api("task_add", { project, type: "task", title: label, author: OWNER });
  await api("flow_start", { project, task: id, author: OWNER });
  await navigate(address(base, "flows"));
  const row = flowRow(project, id);
  await ready(row);
  await evaluate("document.querySelector(" + js(row) + ").focus()");
  await api("flow_close", { project, task: id, outcome: "Closed by the check.", author: OWNER });
  await wait(async () => !await exists(row), "The closed flow leaves the Active segment");
  await headingFocused("The page heading takes the focus when the focused flow row leaves the segment");
}

async function seedExtraTasks(api, fixture) {
  const project = fixture.projects.BCN;
  let last = "";
  // Planned roots sort newest first. Siblings follow creation order under the existing defect.
  for (let n = 1; n <= 80 && last.length < 9; n += 1) {
    last = (await api("task_add", { project, type: "task", parent: fixture.ids.BCN.blocks_many,
      title: "Harbour maintenance check " + n, author: OWNER })).id;
  }
  assert(last.length >= 9, "Seeded a 9+ char ID for page-2 widening: " + last);
  return last;
}

async function workspaceTreeColumns(base, fixture, longId) {
  const { BCN, ATL, ATL2 } = fixture.projects;
  const near = (a, b, what, tol = 1) => assert(Math.abs(a - b) <= tol, what + ": " + a + " vs " + b);
  const same = (values, what, tol = 1) => {
    assert(values.length > 0, what + ": no values");
    near(Math.min(...values), Math.max(...values), what, tol);
  };
  const checkToolbar = async (container) => {
    assert(await exists(container), "Toolbar container exists: " + container);
    const controls = await evaluate(`[...document.querySelector(${js(container)})
      .querySelectorAll(".input-wrap,.seg,select,button:not(.seg button,.input-clear)")]
      .filter(e=>e.checkVisibility()).map(e=>({tag:e.tagName,cls:e.className,h:e.getBoundingClientRect().height}))`);
    assert(controls.length > 0, "Visible outer controls in " + container);
    const touch = await evaluate("innerWidth <= " + TOUCH_VIEWPORT_WIDTH);
    for (const c of controls) {
      if (touch) assert(c.h >= TOUCH_HEIGHT - 1, container + " touch target " + c.tag + "." + c.cls + ": " + c.h);
      else near(c.h, 32, container + " height " + c.tag + "." + c.cls, 1);
    }
  };
  const measureRows = () => evaluate(`[...document.querySelectorAll(${js(GROUP + TREE_ROW)})].filter((e)=>!e.hidden).map((e)=>{
    const box=(s)=>{const n=e.querySelector(s);if(!n||!n.checkVisibility())return null;const r=n.getBoundingClientRect();
      return {left:r.left,right:r.right,top:r.top,bottom:r.bottom,width:r.width,height:r.height};};
    const idEl=e.querySelector('.id'), chipEl=e.querySelector('.chip');
    return {project:e.closest('[data-project]').dataset.project,id:e.dataset.taskId,level:Number(e.getAttribute('aria-level')),
      idBox:box('.id'),titleBox:box('.title'),chip:box('.chip'),main:box('.rowmain'),
      idClipped:(${clippedByAncestor})(idEl),
      chipClipped:(${clippedByAncestor})(chipEl),
      glyph:e.querySelector('.disc').textContent,expanded:e.getAttribute('aria-expanded'),disc:box('.disc'),row:e.getBoundingClientRect().left};})`);

  await navigate(address(base, "tasks"));
  await ready(GROUP);
  await checkToolbar(TASKS + " .tree-tools");
  await mousePress(session.cdp, evaluate, wait, TASK_FILTERS);
  await checkToolbar(TASKS + " .workspace-task-filters");
  await mousePress(session.cdp, evaluate, wait, TASK_FILTERS);
  const readIdCol = () => evaluate("document.querySelector('#view .workspace-tasks-panel')?.style.getPropertyValue('--id-col') ?? ''");
  const noGroupOverride = () => evaluate(`[...document.querySelectorAll('#view .workspace-task-group, #view .tree-rows')].every((e)=>e.style.getPropertyValue('--id-col')==='')`);
  assert.equal(await exists(taskRow(BCN, longId)), false, "The long ID has not loaded on page 1");
  assert.equal(await readIdCol(), "8ch", "Page 1 sets --id-col to 8ch on common tree container");
  assert.equal(await noGroupOverride(), true, "Individual groups do not override --id-col on page 1");
  const beforeRows = await measureRows();
  const rootBefore = beforeRows.find((r) => r.project === BCN && r.id === fixture.ids.BCN.root);
  assert(rootBefore, "BCN root visible on page 1");

  await ready(LOAD);
  await loadMore();
  await ready(taskRow(BCN, longId));
  await ready(group(ATL));
  await ready(group(ATL2));
  assert.equal(await readIdCol(), longId.length + "ch", "Page 2 widens common --id-col to " + longId.length + "ch");
  assert.equal(await noGroupOverride(), true, "Individual groups do not override --id-col after paging");

  const panelWidth = await evaluate("document.querySelector('#view .workspace-tasks-panel')?.getBoundingClientRect().width ?? 0");
  assert(panelWidth > 0, "Workspace tasks panel visible");
  const rows = await measureRows();
  assert.deepEqual(await evaluate(TREE_PROBLEMS_SOURCE), []);
  const rootAfter = rows.find((r) => r.project === BCN && r.id === fixture.ids.BCN.root);
  assert(rootAfter.titleBox.left >= rootBefore.titleBox.left,
    "Earlier BCN row keeps its minimum width or widens when longer ID arrives on page 2: " + rootBefore.titleBox.left + " -> " + rootAfter.titleBox.left);
  const bcnMax = Math.max(...rows.filter((r) => r.project === BCN).map((r) => r.id.length));
  const atlMax = Math.max(...rows.filter((r) => r.project === ATL).map((r) => r.id.length));
  assert(bcnMax > atlMax, "Two projects have different max ID lengths: " + bcnMax + " vs " + atlMax);

  for (const r of rows) {
    assert(r.titleBox && r.titleBox.width > 0, r.id + " positive title width");
    assert.equal(r.idClipped, false, r.id + " ID unclipped");
    assert.equal(r.chipClipped, false, r.id + " chip unclipped");
    assert.equal(r.glyph, r.expanded === null ? "·" : r.expanded === "true" ? "▾" : "▸");
    if (panelWidth <= 480) {
      assert(r.chip.top >= r.main.bottom - 0.5, r.id + " chip below row 1 at <=480px");
      near(r.chip.left, r.idBox.left, r.id + " narrow chip left === ID left", 1);
    }
  }
  for (const level of new Set(rows.map((r) => r.level))) {
    const atLevel = rows.filter((r) => r.level === level);
    same(atLevel.map((r) => r.idBox.left), "Cross-group ID left at level " + level, 1);
    same(atLevel.map((r) => r.titleBox.left), "Cross-group title left at level " + level, 1);
    same(atLevel.map((r) => r.chip.left), "Cross-group chip left at level " + level, 1);
  }
  if (panelWidth > 480) {
    same(rows.map((r) => r.chip.left), "Global chip left across all groups and depths", 1);
  }
  // Amendment 6: workspace group header and footer count loaded matches excluding context rows, unchanged on collapse.
  const bcnHeadBefore = await text(group(BCN) + COUNT);
  const footBefore = await text(TASKS + " .more-row");
  await click(taskRow(BCN, fixture.ids.BCN.root) + " button.disc");
  await wait(async () => await attr(taskRow(BCN, fixture.ids.BCN.root), "aria-expanded") === "false", "BCN root collapsed");
  assert.equal(await text(group(BCN) + COUNT), bcnHeadBefore, "Group header count unchanged on collapse");
  assert.equal(await text(TASKS + " .more-row"), footBefore, "Workspace footer count unchanged on collapse");
  const child = taskRow(BCN, fixture.ids.BCN.milestone);
  await evaluate(`history.replaceState({...history.state,selection:${js({ project: BCN, id: fixture.ids.BCN.milestone })}},'')`);
  await reload();
  await ready(taskRow(BCN, longId));
  assert(await exists(child + '[hidden][aria-selected="true"][tabindex="-1"]'), "Restored selection hidden under collapsed root");
  assert.equal(await evaluate(`document.querySelectorAll(${js(group(BCN) + " [role=treeitem][tabindex='0']:not([hidden])")}).length`), 1,
    "Visible tabindex=0 row exists after collapse in All tasks");
  await click(taskRow(BCN, fixture.ids.BCN.root) + " button.disc");
  await wait(async () => await attr(taskRow(BCN, fixture.ids.BCN.root), "aria-expanded") === "true", "BCN root re-expanded");

  // Restoration reproduces widened --id-col.
  await reload();
  await ready(taskRow(BCN, longId));
  await ready(group(ATL2));
  assert.equal(await readIdCol(), longId.length + "ch", "Reload reproduces widened --id-col in All tasks");
  const restoredRoot = (await measureRows()).find((r) => r.project === BCN && r.id === fixture.ids.BCN.root);
  near(restoredRoot.titleBox.left, rootAfter.titleBox.left, "Reload reproduces widened title left in All tasks", 1);

  // .input-clear resets wq and cancels pending debounce.
  const cancelled = await captureRequests(() => clearPendingFilter(evaluate, SEARCH, "zzzz-cancel"));
  assert(!calls(cancelled, "task_list").some((body) => body.text === "zzzz-cancel"), "Clear cancels debounced fetch");
  assert.equal(await query("wq"), null, "Clear removes wq from URL");
  assert.equal(await prop(SEARCH, "value"), "", "Clear empties input");
  await fill(SEARCH, "Ship the beacon firmware", "input");
  await wait(async () => await exists(taskRow(BCN, fixture.ids.BCN.root)) && !await exists(taskRow(BCN, fixture.ids.BCN.blocks_many)),
    "Debounced workspace text filter applied");
  assert.equal(await readIdCol(), fixture.ids.BCN.root.length + "ch", "Filtering shrinks the common ID column");
  await click(TASKS + " .tree-tools .input-clear");
  await ready(taskRow(BCN, fixture.ids.BCN.blocks_many));
  assert.equal(await query("wq"), null);
}

const collapsedGroups = () => evaluate(`JSON.parse(sessionStorage.getItem("ori.portal") ?? "{}")[${js(COLLAPSED_KEY)}] ?? null`);
const toggleOf = (project) => group(project) + " button[data-focus=" + js("workspace-group:" + project) + "]";
const forgetCollapsed = () => evaluate(`(()=>{const raw=JSON.parse(sessionStorage.getItem("ori.portal") ?? "{}");
  delete raw[${js(COLLAPSED_KEY)}];sessionStorage.setItem("ori.portal",JSON.stringify(raw))})()`);
const focused = () => evaluate("document.activeElement?.dataset.focus ?? null");

/** The group header collapses its tree without rendering again; the state is per project and kept in the session. */
async function groupCollapse(base, fixture, api) {
  const { BCN, ATL, ATL2 } = fixture.projects;
  await navigate(base);
  await forgetCollapsed();
  await navigate(address(base, "tasks"));
  await ready(GROUP);
  await loadTaskPages(() => false);
  await ready(taskRow(ATL2, "ATL-T-1"));
  const name = await text(group(BCN) + HEAD + " b");
  const button = toggleOf(BCN);
  assert.equal(await prop(button, "tagName"), "BUTTON");
  assert.equal(await attr(button, "aria-expanded"), "true");
  assert.equal(await text(button), "▾");
  assert.equal(await attr(button, "aria-label"), "Collapse " + name);
  const controls = await attr(button, "aria-controls");
  assert(controls);
  assert.equal(await evaluate("document.querySelectorAll(" + js("#" + controls) + ").length"), 1);
  assert.equal(await attr(group(BCN) + " > .tree", "id"), controls, "aria-controls names the tree");
  assert.equal(await prop(group(BCN) + " > .tree", "hidden"), false);

  const hiddenTrees = () => evaluate(`[...document.querySelectorAll(${js(GROUP)})].filter(e=>e.querySelector(':scope > .tree').hidden).map(e=>e.dataset.project)`);
  await evaluate(`window.groupButton=document.querySelector(${js(button)});groupButton.focus({preventScroll:true})`);
  await press(session, "Enter", 0);
  await wait(async () => await attr(button, "aria-expanded") === "false", "Enter collapses the group");
  assert.equal(await evaluate(`window.groupButton===document.querySelector(${js(button)})&&document.activeElement===groupButton`), true,
    "The button stays in place with focus");
  assert.equal(await prop(group(BCN) + " > .tree", "hidden"), true);
  assert.equal(await text(button), "▸");
  assert.equal(await attr(button, "aria-label"), "Expand " + name);
  assert.deepEqual(await collapsedGroups(), [BCN]);
  assert(await exists(group(BCN) + " > .tree [role=treeitem]"), "A collapsed group keeps its rows in the document");
  assert(await evaluate(`document.querySelector(${js(group(BCN) + COUNT)}).checkVisibility()&&
    document.querySelector(${js(group(BCN) + " .workspace-open-project")}).checkVisibility()`), "Count and link stay visible");
  await press(session, " ", 0);
  await wait(async () => await attr(button, "aria-expanded") === "true", "Space expands the group");
  assert.equal(await evaluate("document.activeElement===groupButton"), true);
  assert.deepEqual(await collapsedGroups(), []);

  await click(toggleOf(ATL));
  assert.deepEqual(await collapsedGroups(), [ATL]);
  await click(toggleOf(ATL2));
  assert.deepEqual([...await collapsedGroups()].sort(), [ATL, ATL2].sort());
  assert.deepEqual((await hiddenTrees()).sort(), [ATL, ATL2].sort());
  await click(toggleOf(ATL));
  assert.deepEqual(await collapsedGroups(), [ATL2], "ATL and ATL2 collapse independently");
  assert.deepEqual(await hiddenTrees(), [ATL2]);

  const expectedOrder = await evaluate(`[...document.querySelectorAll(${js(GROUP)})].flatMap(g=>[
    g.querySelector('button.disc').dataset.focus,g.querySelector('.workspace-open-project').dataset.focus,
    ...g.querySelector(':scope > .tree').hidden?[]:[g.querySelector('[role=treeitem][tabindex="0"]').dataset.focus]])`);
  assert.equal(expectedOrder.length, 8, "Three header buttons, three links and two tree stops: " + js(expectedOrder));
  await evaluate(`document.querySelector(${js(GROUP + " button.disc")}).focus({preventScroll:true})`);
  const order = [];
  for (let step = 0; step < expectedOrder.length; step += 1) {
    order.push(await focused());
    await press(session, "Tab", 0);
  }
  assert.deepEqual(order, expectedOrder, "Tab visits each header button, link and tree stop; a collapsed tree has none");

  const selectedBefore = fixture.ids.BCN.root;
  await evaluate(`document.querySelector(${js(taskRow(BCN, selectedBefore))}).focus({preventScroll:true})`);
  await press(session, " ", 0);
  await click(toggleOf(BCN));
  assert.equal(await attr(taskRow(BCN, selectedBefore), "aria-selected"), "true", "A selection inside a hidden group is kept");
  await click(toggleOf(BCN));

  await click(toggleOf(BCN));
  for (const [filter, change] of [["all", () => click(focus("wfilter", "all"))], ["open", () => evaluate("history.back()")], ["open", reload]]) {
    await change();
    await wait(async () => await query("wfilter") === (filter === "all" ? "all" : null) &&
      await attr(focus("wfilter", filter), "aria-pressed") === "true" &&
      await exists(taskRow(BCN, fixture.ids.BCN.closed)) === (filter === "all"), filter + " filter applied");
    await ready(group(ATL2) + TREE_ROW);
    assert.deepEqual((await hiddenTrees()).sort(), [BCN, ATL2].sort(), "Filters, Back and reload keep the collapsed groups");
  }
  await fill(SEARCH, "Calibrate the lens", "input");
  await wait(async () => !await exists(group(ATL2)) && await exists(taskRow(BCN, fixture.ids.BCN.pass_child)), "A text query applies");
  assert.equal(await prop(group(BCN) + " > .tree", "hidden"), true, "A query does not reopen a collapsed group");
  await click(TASKS + " .tree-tools .input-clear");
  await ready(group(ATL2) + TREE_ROW);

  await evaluate(`document.querySelector(${js(toggleOf(BCN))}).focus({preventScroll:true})`);
  await replaced(() => api("task_note", { project: BCN, task: fixture.ids.BCN.pass_child, text: "Refresh with collapsed groups", author: OWNER }));
  assert.equal(await focused(), "workspace-group:" + BCN, "Focus stays on the button after a refresh");
  assert.deepEqual((await hiddenTrees()).sort(), [BCN, ATL2].sort(), "A refresh keeps the collapsed groups");

  for (const invalid of ['"text"', '{"a":true}', "7"]) {
    await evaluate(`(()=>{const raw=JSON.parse(sessionStorage.getItem("ori.portal"));raw[${js(COLLAPSED_KEY)}]=JSON.parse(${js(invalid)});
      sessionStorage.setItem("ori.portal",JSON.stringify(raw))})()`);
    await reload();
    await ready(group(ATL2) + TREE_ROW);
    assert.deepEqual(await hiddenTrees(), [], "Stored " + invalid + " reads as empty");
  }
  await forgetCollapsed();
}

async function groupCounts(base, fixture) {
  const { BCN } = fixture.projects;
  const counts = () => evaluate(`[...document.querySelectorAll(${js(GROUP)})].map(e=>({project:e.dataset.project,
    text:e.querySelector('.workspace-group-count').textContent,rows:e.querySelectorAll('[role=treeitem]:not(.context)').length}))`);
  await navigate(address(base, "tasks", { wq: "Calibrate the lens" }));
  await wait(async () => (await counts()).length === 1, "One group matches the query");
  assert.deepEqual(await counts(), [{ project: BCN, text: "3 shown", rows: 1 }], "One match and two ancestors read 3 shown, never matching");
  await navigate(address(base, "tasks", { wstatus: "blocked" }));
  await ready(GROUP + TREE_ROW);
  const blocked = await counts();
  assert(blocked.length > 1 && blocked.every((entry) => entry.text === entry.rows + " matching"), js(blocked));
}

/** A group that cannot be read keeps its header, shows the read error and is listed under every filter. */
async function unreadableHeader(base, fixture) {
  const project = fixture.projects.ATL2;
  await withParkedProjects([project], async () => {
    for (const filters of [{ wq:"no task has this title" }, {}, { wfilter:"all" }, { wfilter:"archived" },
      { wstatus:"blocked" }, { wflow:"waiting" }, { wtype:"task" }, { wroot:"1" }]) {
      await navigate(address(base, "tasks", filters));
      if (filters.wq) await contains(TASKS, NO_MATCHES);
      const head = group(project) + HEAD;
      await ready(head);
      assert.equal(await text(head + " .disc"), "!");
      assert.equal(await prop(head + " .disc", "tagName"), "SPAN", "An unreadable group has no collapse button");
      assert.equal(await text(group(project) + COUNT), "Unreadable");
      assert(await evaluate(`(()=>{const probe=document.createElement("span");probe.style.color="var(--blocked)";document.body.append(probe);
        const colour=getComputedStyle(probe).color;probe.remove();
        return getComputedStyle(document.querySelector(${js(group(project) + COUNT)})).color===colour})()`), "unreadable uses --blocked");
      assert.equal(await text(group(project) + " .readerr button"), "Retry");
      assert.deepEqual(await evaluate(TREE_PROBLEMS_SOURCE), []);
    }
  });
}

/** Saves a screenshot of the page when ORI_SHOTS names a directory. */
async function shot(name) {
  if (!process.env.ORI_SHOTS) return;
  await evaluate("document.fonts.ready.then(()=>new Promise((r)=>requestAnimationFrame(()=>requestAnimationFrame(r))))");
  const { data } = await session.cdp("Page.captureScreenshot", { format: "png" });
  await writeFile(join(process.env.ORI_SHOTS, name), Buffer.from(data, "base64"));
}

/** A long unbreakable path in a project's read error does not push the badges of the project list out of the sidebar. */
async function sidebarBadges() {
  const long = await ledger("sidebar_badges_with_a_long_unbroken_directory_name", { SBA: 1, SBB: 1 });
  const ledgerDirectory = join(long.paths.SBA, ".ori");
  try {
    await withParkedProjects([ledgerDirectory], async () => {
      await navigate(address(long.base, "tasks"));
      await ready("#sidebar .proj-entry .count-you.err");
      const entry = '#sidebar .proj-entry:has(.count-you.err)';
      const status = await long.api("project_status", { all: true });
      const unreadableProject = status.projects.find((row) => row.project === long.paths.SBA);
      assert.equal(unreadableProject.key, null);
      assert.equal(unreadableProject.default_key, "SIDEBARBADGESWITHALONGUNBROKENDIRECTORYNAMESBA");
      for (const width of [820, 1440]) {
        await session.viewport(width, 900);
        const unreadable = await evaluate(`(()=>{
          const row=document.querySelector(${js(entry)}), side=document.querySelector("#sidebar").getBoundingClientRect();
          const mark=row.querySelector(".err").getBoundingClientRect();
          return { children: row.children.length, text: row.innerText, markText: row.querySelector(".mark").textContent,
            inside: mark.left >= side.left && mark.right <= side.right, buttons: row.querySelectorAll("button").length };
        })()`);
        assert.equal(unreadable.children, 1, width + ": the entry is one line, no message box");
        assert.equal(unreadable.buttons, 0, width + ": no Retry in the sidebar");
        assert(!unreadable.text.includes("Cannot read") && !unreadable.text.includes("Retry"), width + ": " + unreadable.text);
        assert.equal(unreadable.markText, unreadableProject.default_key.slice(0, 2));
        assert(unreadable.inside, width + ": the ! mark stays inside the sidebar");
      }
      await shot("sidebar-unreadable.png");
      await navigate(address(long.base, "projects"));
      const row = withProject(PROJECT_ROW, long.paths.SBA);
      await ready(row);
      assert.equal(await exists(row + " .workspace-project-name .faint"), false);
      await navigate(address(long.base, "tasks", { search: "" }));
      await ready(".search-suggestions button");
      const suggestions = await evaluate("[...document.querySelectorAll('.search-suggestions button')].map(button => button.textContent)");
      assert.deepEqual(suggestions, ["SBB"], "an unreadable project is not suggested for search");
      await navigate(address(long.base, "tasks"));
      await ready(entry + " .proj");
      await evaluate(`document.querySelector(${js(entry + " .proj")}).click()`);
      await ready("#view .project-callout");
      const callout = await text("#view .project-callout");
      assert(callout.includes(FIX) && callout.includes("Cannot read the project: ") && callout.includes("Retry"), callout);
      await shot("project-unreadable.png");
      await navigate(address(long.base, "needs"));
      await ready("#view .readerr");
      assert((await text("#view .readerr")).includes("Retry"), "The Needs banner carries Retry");
      await shot("needs-unreadable.png");
      await navigate(address(long.base, "tasks"));
      await ready(entry);
      const entries = await evaluate(`[...document.querySelectorAll("#sidebar .proj-entry")].map(e=>e.dataset.project)`);
      assert.deepEqual(entries.sort(), Object.values(long.paths).sort());
      assert.deepEqual(await evaluate(`(()=>{
        const side=document.querySelector("#sidebar").getBoundingClientRect(), list=document.querySelector("#sidebar .projects");
        return { overflow: list.scrollWidth - list.clientWidth,
          clipped: [...document.querySelectorAll("#sidebar .proj-entry .count-you")].filter((badge) => badge.getBoundingClientRect().right > side.right).length };
      })()`), { overflow: 0, clipped: 0 }, "Sidebar project badges stay inside the panel beside an unreadable project");
    });
  } finally {
    await long.stop();
  }
}

const NO_MATCHES = "No task in any project matches these filters.";

/** Start a daemon with its own state directory; register and fill projects with fill(api, directory). */
async function ledger(name, projects) {
  const home = join(directory, name + "-home");
  await mkdir(home);
  const { daemon, base, port } = await startDaemon({ binary, home, port: "0", extraArguments: [], wait, name });
  const stop = () => stopProcess(daemon, "SIGTERM");
  try {
    const api = adminApi(port);
    const paths = {};
    for (const [key, pairs] of Object.entries(projects)) {
      paths[key] = join(directory, name + "-" + key);
      await registerProject(api, paths[key], key);
      for (let n = 1; n <= pairs; n += 1) {
        const parent = (await api("task_add", { project: paths[key], type: "task", title: "Inspect mooring ring " + n, author: OWNER })).id;
        await api("task_add", { project: paths[key], type: "sub_task", title: "Grease mooring ring " + n, parent, author: OWNER });
      }
    }
    return { base, api, paths, stop };
  } catch (error) {
    await stop().catch(problem => console.error(problem));
    throw error;
  }
}

async function activeProjects() {
  const sample = await ledger("flow_states", { RUN: 0, WAIT: 0, PAUSE: 0, DONE: 0, LOST: 0 });
  const { api, paths, base } = sample;
  try {
    for (const [key, operation, args] of [
      ["RUN", null, {}], ["WAIT", "flow_await", { reason: "Ready?", wait_key: "reply" }],
      ["PAUSE", "flow_pause", { checkpoint: "Checked" }], ["DONE", "flow_close", { outcome: "Done" }],
    ]) {
      const project = paths[key];
      const { id } = await api("task_add", { project, type: "task", title: key, status: "in-progress", author: OWNER });
      const scope = { project, task: id, author: OWNER };
      await api("flow_start", scope);
      if (operation) await api(operation, { ...scope, ...args });
      await api("task_update", { ...scope, status: "closed", disposition: "completed", reason: "Accepted" });
    }
    await withParkedProjects([paths.LOST], async () => {
      await navigate(address(base, "projects"));
      await ready(PROJECT_ROW);
      assert.equal(await text(focus("pfilter", "open") + " .tabcount"), "3");
      assert.equal(await text(focus("pfilter", "all") + " .tabcount"), "5");
      const shown = await evaluate(`[...document.querySelectorAll(${js(PROJECT_ROW)})].map(row=>row.dataset.project)`);
      assert.deepEqual(new Set(shown), new Set([paths.RUN, paths.WAIT, paths.PAUSE, paths.LOST]));
      assert.equal(shown.length, 4);
      const status = await api("project_status", { all: true });
      assert.equal(status.counts.active_projects, 3);
      assert(status.projects.every(row => row.project === paths.LOST ? row.error : row.open_tasks === 0));
    });
  } finally {
    await sample.stop();
  }
}

async function emptyLedger() {
  const empty = await ledger("empty", { EMA: 0, EMB: 0 });
  try {
    await navigate(address(empty.base, "tasks"));
    await contains(TASKS, UNFILTERED_EMPTY);
    await contains(TASKS, UNFILTERED_EMPTY_HINT);
    assert.equal(await exists(TASKS + " .empty-tree button"), false, "The unfiltered sentence has no Clear filters");
    assert.equal(await exists(GROUP), false);
    for (const params of [{ wfilter: "all" }, { wfilter: "archived" }]) {
      await navigate(address(empty.base, "tasks", params));
      await contains(TASKS, UNFILTERED_EMPTY);
      await contains(TASKS, UNFILTERED_EMPTY_HINT);
      assert.equal(await exists(TASKS + " .empty-tree button"), false, "No filter is set: " + js(params));
    }
    for (const params of [{ wstatus: "blocked" }, { wq: "nothing" }, { wroot: "1" }]) {
      await navigate(address(empty.base, "tasks", params));
      await contains(TASKS, NO_MATCHES);
      assert.equal(await text(TASKS + " .empty-tree button"), "Clear filters", js(params));
    }
  } finally {
    await empty.stop();
  }
}

/** The walk over every flow starts again when another project changes between two of its pages. */
async function flowWalk() {
  const FLOWS_STARTED = 201; // One more than a page of the walk.
  const walked = await ledger("flow_walk", { FWA: 0, FWB: 0 });
  try {
    const start = async (project) => {
      const task = (await walked.api("task_add", { project, type: "task", title: "Sound the channel", author: OWNER })).id;
      await walked.api("flow_start", { project, task, author: OWNER });
    };
    for (let n = 0; n < FLOWS_STARTED; n += 1) await start(walked.paths.FWA);
    await navigate(address(walked.base, "flows"));
    const active = () => evaluate(`document.querySelector(${js(focus("fstate", "active") + " .tabcount")})?.innerText`);
    await wait(async () => await active() === String(FLOWS_STARTED), "Every flow is counted");
    await evaluate(`window.bannerShown=false;new MutationObserver(()=>{if(!document.querySelector('#banner').hidden)window.bannerShown=true;})
      .observe(document.querySelector('#banner'),{attributes:true,attributeFilter:['hidden']})`);
    const continued = [];
    const intercept = await session.interceptRequests("*/api/FlowService/flowList*", ({ postData }) => {
      continued.push(postData.includes('"cursor":"'));
      return continued.length === 1 ? "hold" : "continue";
    });
    await start(walked.paths.FWA);
    await wait(() => intercept.held() === 1, "The first page is read");
    await start(walked.paths.FWB);
    await intercept.release();
    await wait(async () => await active() === String(FLOWS_STARTED + 2), "The flows of both projects are counted");
    await intercept.remove();
    assert.deepEqual(continued.slice(0, 4), [false, true, false, true], "The walk restarted from its first page");
    assert.equal(await evaluate("window.bannerShown"), false, "The stale cursor is not reported");
  } finally {
    await walked.stop();
  }
}

/** The first read of the overview fails, or a project changes during it: the page still reaches the current data. */
async function firstRead() {
  const FLOW_LIST = "*/api/FlowService/flowList*";
  const TASKS_COUNTED = '#sidebar [data-focus="view:tasks"] .n';
  const first = await ledger("first_read", { FRA: 2 });
  try {
    const project = first.paths.FRA;
    const add = () => first.api("task_add", { project, type: "task", title: "Trim the wick", author: OWNER });
    const flowPage = (cursor) => httpFetch(new URL("/api/FlowService/flowList", first.base), { method: "POST",
      headers: { "Content-Type": "application/json" }, body: js({ all: true, limit: 1, ...cursor === null ? {} : { cursor } }) });
    for (let n = 0; n < 2; n += 1) await first.api("flow_start", { project, task: (await add()).id, author: OWNER });
    const { nextCursor } = await (await flowPage(null)).json();
    await add();
    const stale = await flowPage(nextCursor);
    const body = await stale.text();
    assert(!stale.ok && body.includes("cursor_stale"), body);

    let failures = 0;
    const failing = await session.interceptRequests(FLOW_LIST, () => {
      failures += 1;
      return { fulfill: { status: stale.status, headers: { "Content-Type": "application/json" }, body } };
    });
    await navigate(address(first.base, "tasks"));
    await contains("#view .refusal", "Ori did not read the workspace.");
    assert.equal(await text("#view h1"), "All tasks", "The heading of the requested page stays");
    assert(!(await text("#view")).includes("Connecting"), "The failure replaces the connection message");
    const shown = failures;
    await wait(() => failures > shown, "The read is repeated without an action");
    await failing.remove();
    await add();
    await ready(GROUP);
    await wait(async () => await text(TASKS_COUNTED) === "6", "The page shows the current counts");
    assert.equal(await exists("#view .refusal"), false);

    const held = await session.interceptRequests(FLOW_LIST, () => "hold");
    await navigate(address(first.base, "tasks"));
    await wait(() => held.held() === 1, "The flows of the first read are held");
    try {
      await session.waitForChange(project, add);
    } finally {
      await held.remove();
    }
    await wait(async () => await text(TASKS_COUNTED) === "7", "A change during the first read is shown");
    assert.deepEqual(session.errors, []);
  } finally {
    await first.stop();
  }
}

/** The closed flows are read when their segment opens, one page at a time. */
async function closedFlows() {
  const CLOSED_FLOWS = 51; // One more than a page of the view.
  const closed = await ledger("closed_flows", { CFA: 0 });
  try {
    const project = closed.paths.CFA;
    for (let n = 0; n <= CLOSED_FLOWS; n += 1) {
      const task = (await closed.api("task_add", { project, type: "task", title: "Sound the channel", author: OWNER })).id;
      await closed.api("flow_start", { project, task, author: OWNER });
      if (n > 0) await closed.api("flow_close", { project, task, outcome: "Sounded", author: OWNER });
    }
    const requests = await captureRequests(async () => {
      await navigate(address(closed.base, "flows"));
      await contains(FLOWS + " .more-row", "1 shown, all loaded.");
    });
    assert.deepEqual(calls(requests, "flow_list").map(({ state }) => state), ["active"], "Only active flows are read");
    const tabs = () => evaluate(`[...document.querySelectorAll(${js(FLOWS + " .seg .tabcount")})].map(e=>e.innerText).join()`);
    assert.equal(await tabs(), "1,0,1,0,51,52");
    let reads = 0;
    const failing = await session.interceptRequests("*/api/FlowService/flowList*", ({ postData }) => {
      if (!postData.includes('"closed"')) return "continue";
      reads += 1;
      return reads > 1 ? "continue" : { fulfill: { status: 500, headers: { "Content-Type": "application/json" },
        body: js({ code: "internal", message: "The flows are unreadable.", fix: null, detail: null }) } };
    });
    await click(focus("fstate", "closed"));
    await contains(FLOWS + " [data-list=items] .refusal", "Ori did not read the flows.");
    assert.equal(await query("fstate"), "closed");
    assert.equal(await attr(focus("fstate", "closed"), "aria-pressed"), "true", "The failed segment is the selected one");
    assert.equal(await exists(FLOW_ROW), false, "No rows of another segment");
    await click(focus("fstate", "closed"));
    await contains(FLOWS + " .more-row", "50 shown.");
    assert.equal(reads, 2, "A second click reads again");
    assert.equal(await exists(FLOWS + " .refusal"), false);
    await failing.remove();
    const expected = (await closed.api("flow_list", { all:true, state:"closed", limit:CLOSED_FLOWS })).items
      .map(row => [row.project, row.task_id, row.state]);
    assert.equal(expected.length, CLOSED_FLOWS);
    const identities = () => evaluate(`[...document.querySelectorAll(${js(FLOW_ROW)})].map(e=>
      [e.dataset.project,e.dataset.taskId,e.querySelector(".fstate").dataset.state])`);
    const rows = () => evaluate(`document.querySelectorAll(${js(FLOW_ROW)}).length`);
    assert.equal(await rows(), 50);
    assert.deepEqual(await identities(), expected.slice(0, 50));
    await mousePress(session.cdp, evaluate, wait, '[data-focus="workspace-flows-more"]');
    await contains(FLOWS + " .more-row", "51 shown, all loaded.");
    assert.deepEqual(await identities(), expected);
    assert.equal(await exists('[data-focus="workspace-flows-more"]'), false);
    await reload();
    await contains(FLOWS + " .more-row", "51 shown, all loaded.");
    assert.deepEqual(await identities(), expected);
    await click(focus("fstate", "all"));
    await contains(FLOWS + " .more-row", "50 shown.");
    assert.deepEqual(session.errors, []);
  } finally {
    await closed.stop();
  }
}

async function pagedLedger() {
  const paged = await ledger("paged", { PGA: 20, PGB: 40 });
  try {
    const [first, second] = [paged.paths.PGA, paged.paths.PGB];
    const counts = () => evaluate(`Object.fromEntries([...document.querySelectorAll(${js(GROUP)})].map(e=>[e.dataset.project,
      e.querySelector('.workspace-group-count').textContent]))`);
    await navigate(address(paged.base, "tasks"));
    await ready(LOAD);
    const loaded = (await paged.api("task_list", {
      all: true, view: "current", exclude_decisions: true, include_status_history: true, limit: 50,
    })).items;
    const last = loaded.at(-1).project;
    const expected = {};
    for (const project of new Set(loaded.map((row) => row.project))) {
      const rows = loaded.filter((row) => row.project === project).length;
      expected[project] = project === last ? rows + " shown" : rows + " tasks";
    }
    assert.deepEqual(await counts(), expected, "Only the group of the last loaded row is incomplete");
    assert.equal(Object.values(expected).filter((value) => value.endsWith(" shown")).length, 1);
    assert(Object.keys(expected).length === 2, "The first page spans both projects: " + js(expected));
    await loadTaskPages(() => false);
    assert.deepEqual(await counts(), { [first]: "40 tasks", [second]: "80 tasks" }, "Complete groups count their tasks");

    await navigate(address(paged.base, "tasks", { wroot: "1" }));
    await ready(LOAD);
    const incomplete = await counts();
    assert.equal(Object.keys(incomplete).length, 2, "Roots-only pages interleave the projects");
    assert(Object.values(incomplete).every((value) => value.endsWith(" shown")), "Every group is incomplete: " + js(incomplete));
    await loadTaskPages(() => false);
    assert.deepEqual(await counts(), { [first]: "20 matching", [second]: "40 matching" });

    await navigate(address(paged.base, "tasks", { wq: "mooring ring" }));
    await ready(LOAD);
    await loadTaskPages(() => false);
    assert.deepEqual(await counts(), { [first]: "40 shown", [second]: "80 shown" }, "A text query counts rows shown");

    await navigate(address(paged.base, "tasks"));
    await navigate(address(paged.base, "tasks", { wq: "mooring ring" }));
    await ready(LOAD);
    const pairs = await evaluate(`(()=>{const rows=[...document.querySelectorAll(${js(GROUP + TREE_ROW + ":not([hidden])")})];
      return rows.flatMap((row,i)=>rows[i+1]&&row.ariaExpanded==='true'&&+rows[i+1].ariaLevel===+row.ariaLevel+1?
        [{parent:row.dataset.taskId,child:rows[i+1].dataset.taskId,project:row.closest('.workspace-task-group').dataset.project}]:[])})()`);
    assert(pairs.length >= 2, "Two branches on page one");
    const [one, two] = pairs;
    await queryCollapse({
      session, evaluate, wait, rows: GROUP + TREE_ROW, row: (id) => TASKS + " [role=treeitem][data-task-id=" + js(id) + "]",
      exists, click, text: "mooring ring", editedText: "mooring rin", setText: (value) => fill(SEARCH, value, "input"),
      branch: one.parent, child: one.child, other: two.parent, otherChild: two.child,
      write: () => paged.api("task_note", { project: one.project, task: one.child, text: "Check mooring", author: OWNER }),
      loadMore,
    });
  } finally {
    await paged.stop();
  }
}

const SEGMENT_WIDTHS = Object.freeze([320, 390, TOUCH_VIEWPORT_WIDTH - 1, TOUCH_VIEWPORT_WIDTH, TOUCH_VIEWPORT_WIDTH + 1, 820, 1440]);
const SEGMENT_HEIGHT = 40;
const SEGMENT_MIN = 32;

/** Flows segments: the count stands under the label at every width; at 520px and below spare width is shared evenly. */
/** The segments of the Flows and Projects views read as the mock's: the count under the label, 40px tall, spanning the row on a phone. */
async function segmentLayout(base, view, expectedCount) {
  const page = "#view [data-view=" + view + "]";
  await navigate(address(base, view));
  await ready(page + " > .seg button");
  for (const width of SEGMENT_WIDTHS) await session.atViewport(width, async () => {
    const seg = await evaluate(`(()=>{const segment=document.querySelector(${js(page + " > .seg")}),buttons=[...segment.querySelectorAll("button")];
      const widths=buttons.map((b)=>b.getBoundingClientRect().width),tops=buttons.map((b)=>Math.round(b.getBoundingClientRect().top));
      const flex=buttons.map((b)=>b.style.flex);buttons.forEach((b)=>{b.style.flex="0 0 auto";b.style.minWidth="0px"});
      const natural=buttons.map((b)=>b.getBoundingClientRect().width);buttons.forEach((b,i)=>{b.style.flex=flex[i];b.style.minWidth=""});
      const stacked=buttons.map((b)=>{const range=document.createRange();range.selectNodeContents(b.firstChild);
        return b.querySelector(".tabcount").getBoundingClientRect().top-range.getBoundingClientRect().bottom});
      return {count:buttons.length,stacked,height:segment.getBoundingClientRect().height,widths,natural,tops,
        heights:buttons.map(b=>b.getBoundingClientRect().height),gap:segment.parentElement.clientWidth-segment.offsetWidth,overflow:buttons.map((b)=>b.scrollWidth-b.clientWidth),
        segment:segment.scrollWidth-segment.clientWidth,page:document.documentElement.scrollWidth-innerWidth}})()`);
    assert.equal(seg.count, expectedCount, expectedCount + " " + view + " segments at " + width);
    assert.equal(new Set(seg.tops).size, 1, "One line at " + width + js(seg));
    assert(seg.overflow.every((v) => v <= 0) && seg.segment <= 0 && seg.page <= 0, "No overflow at " + width + js(seg));
    assert(seg.stacked.every((v) => v >= -1), "The count stands under the label at " + width + js(seg));
    assert(Math.abs(seg.height - SEGMENT_HEIGHT) <= 1.5 || width <= TOUCH_VIEWPORT_WIDTH, "Segment height is the stacked 40px at " + width + js(seg));
    assert(seg.widths.every((v) => v >= SEGMENT_MIN), "Segments are at least 32px wide at " + width + js(seg));
    if (width <= TOUCH_VIEWPORT_WIDTH) {
      assert(seg.heights.every(height => height >= TOUCH_HEIGHT), "Each phone segment is at least 40px high " + js(seg));
      assert(Math.abs(seg.gap) <= 1, "Phone segments span the content width " + js(seg));
      const insets = await evaluate(`[...document.querySelectorAll(${js(page + " > .seg button")})].map((b)=>{
        const range=document.createRange();range.selectNodeContents(b.firstChild);
        const label=range.getBoundingClientRect(),count=b.querySelector(".tabcount").getBoundingClientRect(),box=b.getBoundingClientRect();
        return {top:Math.min(label.top,count.top)-box.top,bottom:box.bottom-Math.max(label.bottom,count.bottom)}})`);
      assert(insets.every(({ top, bottom }) => Math.abs(top - bottom) <= 0.5), "Label and count are centred in the button at " + width + js(insets));
      const spare = seg.widths.map((v, i) => v - seg.natural[i]).filter((_, i) => seg.widths[i] > SEGMENT_MIN + 0.5);
      assert(Math.max(...spare) - Math.min(...spare) <= 1, "Spare width is shared evenly at " + width + js(spare));
    }
  });
}

const PHONE_PROJECT_FACTS_GAP = 8;

/** On a phone a project row stacks its counts PHONE_PROJECT_FACTS_GAP px under the name block, as the mock does. */
async function projectRowStack(base) {
  await session.atViewport(TOUCH_VIEWPORT_WIDTH, async () => {
    await navigate(address(base, "projects"));
    await ready(PROJECT_ROW + " .workspace-project-counts");
    const gap = await evaluate(`(()=>{const row=document.querySelector(${js(PROJECT_ROW)} + ":has(.workspace-project-counts)");
      return row.querySelector(".workspace-project-facts").getBoundingClientRect().top-row.querySelector(".workspace-project-name").getBoundingClientRect().bottom})()`);
    assert(Math.abs(gap - PHONE_PROJECT_FACTS_GAP) <= 0.5, "The counts stand " + PHONE_PROJECT_FACTS_GAP + "px under the name block: " + gap);
  });
}

/** An unreadable project's row states the cause, then the Unreadable chip on a phone; wide, the chip stands on the first line. */
async function unreadableProjectRow(base, fixture) {
  const project = fixture.projects.ATL2;
  await withParkedProjects([project], async () => {
    for (const width of [DESKTOP_VIEWPORT_WIDTH, TOUCH_VIEWPORT_WIDTH]) await session.atViewport(width, async () => {
      await navigate(address(base, "projects"));
      const row = withProject(PROJECT_ROW, project);
      await ready(row + " .workspace-project-error");
      const boxes = await evaluate(`(()=>{const row=document.querySelector(${js(row)});const box=(selector)=>row.querySelector(selector).getBoundingClientRect();
        return {name:box(".workspace-project-name b").top,message:{top:box(".workspace-project-error").top,bottom:box(".workspace-project-error").bottom},chip:box(".chip[data-status=blocked]").top}})()`);
      if (width === DESKTOP_VIEWPORT_WIDTH) assert(boxes.chip < boxes.message.top && boxes.name < boxes.message.top, "Wide, the chip shares the first line and the cause follows" + js(boxes));
      else assert(boxes.message.bottom <= boxes.chip + 1, "On a phone the cause precedes the chip" + js(boxes));
    });
  });
}

async function treeBehaviour(base, fixture) {
  const { BCN, ATL2 } = fixture.projects;
  await navigate(address(base, "tasks", { wfilter: "all" }));
  await ready(GROUP + TREE_ROW);
  await loadTaskPages(() => false);
  const scope = (project) => ({ session, evaluate, wait, rows: GROUP + TREE_ROW, row: (id) => taskRow(project, id) });
  await dotColours(scope(BCN));
  await rovingStop(scope(BCN), fixture.ids.BCN.root, fixture.ids.BCN.milestone);
  await returnsToRow(scope(ATL2), "ATL-T-1");
}

/** The Tag popover stays open across selections, Enter and Clear; Esc closes it without navigating (W19). */
async function tagPopover(base, api, project, task) {
  // More than eight tags, so the popover offers its input.
  const tags = ["api", "auth", ...Array.from({ length: 9 }, (_, i) => "zone" + i)];
  await api("task_update", { project, task, tags, author: OWNER });
  const POPOVER = "#view .tag-popover";
  const pill = (tag) => POPOVER + ' [data-task-tag=' + js(tag) + ']';
  const open = () => evaluate("Boolean(document.querySelector(" + js(POPOVER + ":popover-open") + "))");
  const active = (selector) => evaluate("document.activeElement.matches(" + js(selector) + ")");
  const mouse = (selector) => mousePress(session.cdp, evaluate, wait, selector);
  const escape = async (chip, where) => {
    const entry = () => evaluate("[location.href,history.state.index,history.length]");
    const before = await entry();
    await evaluate(`window.escapeCalls=[];
      for(const name of ["go","back","forward"]){
        history[name]=(...args)=>{window.escapeCalls.push(name);History.prototype[name].apply(history,args)};
      }`);
    try {
      await pressKey(session.cdp, "Escape", 0);
      await wait(async () => !await open() && await active(chip), where + ": Esc closes and returns focus to Tag");
      assert.deepEqual(await evaluate("window.escapeCalls"), [], where + ": Esc dispatches no history traversal");
      assert.deepEqual(await entry(), before, where + ": Esc does not navigate");
    } finally {
      await evaluate("delete history.go;delete history.back;delete history.forward;delete window.escapeCalls");
    }
  };
  const rows = () => evaluate("document.querySelectorAll('#view [role=treeitem]').length");
  for (const [width, height] of [[1280, 800], PHONE]) {
    await session.viewport(width, height);
    for (const [params, chip, key] of [
      [{ project, tab: "tasks" }, '#view [data-focus="tree-subfilter:ptag"]', "ptag"],
      [{ view: "tasks" }, "#view " + focus("wtag"), "wtag"],
    ]) {
      const where = width + " " + key;
      await navigate(base + "?" + new URLSearchParams(params));
      await ready("#view [role=treeitem]");
      // The project page replaces its tab bar with the counted one after the rows appear.
      if (params.project !== undefined) await ready("#view .project-tabs .tabcount");
      const unfiltered = await rows();
      const chosen = (value, label) => wait(async () => await query(key) === value && await text(chip) === label,
        where + " " + label);
      const stays = async (what) => assert(await open(), where + ": popover stays open after " + what);
      await mouse(TASK_FILTERS);
      await mouse(chip);
      assert(await open(), where + ": the Tag chip click opens the popover");
      await ready(pill("api"));
      await mouse(pill("api"));
      await chosen("api", "Tag: #api");
      await stays("the first tag");
      await ready("#view [role=treeitem].context");
      // The row's flow hint is an auto popover too, and showing it would close this one.
      const dot = await wait(() => evaluate(`(()=>{for(const e of document.querySelectorAll('#view [role=treeitem] .flow-info')){
        const r=e.getBoundingClientRect(),x=r.left+r.width/2,y=r.top+r.height/2;
        if(e.contains(document.elementFromPoint(x,y)))return{x,y}}return null})()`), where + " an uncovered flow dot");
      await session.cdp("Input.dispatchMouseEvent", { type: "mouseMoved", ...dot });
      await evaluate("new Promise(r=>requestAnimationFrame(()=>requestAnimationFrame(r)))");
      await stays("hovering a flow dot");
      await mouse(pill("auth"));
      await chosen("api,auth", "Tag: 2");
      assert.equal(await text(TASK_FILTERS), "Filters (1)", "Multiple tags count as one active category");
      await wait(async () => await attr(pill("auth"), "aria-pressed") === "true", where + " pressed");
      await wait(async () => await rows() < unfiltered, where + " rows follow the selection");
      await stays("the second tag");
      assert(await active(pill("auth")), where + ": focus stays on the chosen tag");
      // With focus on a button and an earlier history entry, Esc closes the popover and nothing else.
      assert(await evaluate("history.state.index > 0"), where + ": the selections pushed entries");
      await escape(chip, where + " on a tag");
      await mouse(chip);
      await ready(pill("zone3"));
      await fill(POPOVER + " input", "zone3", "input");
      await pressKey(session.cdp, "Enter", 0);
      await chosen("api,auth,zone3", "Tag: 3");
      assert.deepEqual(await evaluate("[document.querySelector(" + js(POPOVER + " input") + ").value,document.querySelectorAll(" +
        js(POPOVER + " .task-tag[hidden]") + ").length]"), ["", 0], where + ": Enter clears the input and the list filter");
      await stays("Enter");
      await escape(chip, where + " in the input");
      await mouse(chip);
      await ready(pill("zone3"));
      await mouse(POPOVER + " .tag-picker>.link-btn");
      await chosen(null, "Tag");
      assert.equal(await text(TASK_FILTERS), "Filters");
      await stays("Clear");
      assert(await evaluate("Boolean(document.activeElement.closest('.tag-popover'))"), where + ": Clear keeps focus in the popover");
      await escape(chip, where + " after Clear");
      await mouse(chip);
      await wait(open, where + " reopen");
      await mouse(chip);
      await wait(async () => !await open(), where + " the Tag chip closes");
      await mouse(chip);
      await wait(open, where + " reopen");
      await mouse("#view h1");
      await wait(async () => !await open(), where + " outside click closes");
    }
  }
  await session.viewport(DESKTOP_VIEWPORT_WIDTH, 900);
  await api("task_update", { project, task, tags: [], author: OWNER });
}

/** A tag-only change keeps the tree's selection: the stored one after Clear, the landed entry's on Back. */
async function tagSelection(base, api, project, task) {
  await api("task_update", { project, task, tags: ["api"], author: OWNER });
  const mouse = (selector) => mousePress(session.cdp, evaluate, wait, selector);
  const chip = '#view [data-focus="tree-subfilter:ptag"]';
  const row = (id) => "#view [role=treeitem][data-task-id=" + js(id) + "]";
  const shownIds = () => evaluate("[...document.querySelectorAll('#view [role=treeitem]')].filter(e=>!e.hidden).map(e=>e.dataset.taskId)");
  const selected = (id) => wait(async () => await attr(row(id), "aria-selected") === "true", id + " is selected");
  async function select(id) {
    await evaluate("document.querySelector(" + js(row(id)) + ").focus()");
    await pressKey(session.cdp, " ", 0);
    await selected(id);
  }
  /** Choose in the Tag popover, wait for the rows of the new selection and close the popover. */
  async function choose(target, done) {
    await mouse(chip);
    await ready("#view .tag-popover [data-task-tag=api]");
    await mouse(target);
    await wait(done, "Rows follow the tag selection");
    await pressKey(session.cdp, "Escape", 0);
    await wait(async () => !await exists("#view .tag-popover:popover-open"), "Tag popover closed");
  }
  await navigate(base + "?" + new URLSearchParams({ project, tab: "tasks" }));
  await ready("#view .project-tabs .tabcount");
  await ready(row(task));
  await mouse(TASK_FILTERS);
  const all = await shownIds();
  const filter = (done) => choose("#view .tag-popover [data-task-tag=api]", done);
  const clear = (done) => choose("#view .tag-popover .tag-picker>.link-btn", done);
  await filter(async () => (await shownIds()).length < all.length);
  const filtered = await shownIds();
  const [first, second] = all.filter((id) => !filtered.includes(id));
  const unfiltered = async () => (await shownIds()).length === all.length;
  await clear(unfiltered);

  await select(first);
  await filter(async () => !await exists(row(first)));
  await clear(unfiltered);
  await selected(first);
  assert.equal(await attr(row(first), "tabindex"), "0", "The selected row keeps the tab stop");

  // Selecting the selected row remembers nothing, so record the first row in this entry by leaving it and returning.
  await select(second);
  await select(first);
  await filter(async () => !await exists(row(first)));
  await clear(unfiltered);
  await select(second);
  await evaluate("history.back()");
  await wait(async () => await query("ptag") === "api" && !await exists(row(second)), "Back to the filtered entry");
  await evaluate("history.back()");
  await wait(async () => await query("ptag") === null && await unfiltered(), "Back to the unfiltered entry");
  await selected(first);
  await api("task_update", { project, task, tags: [], author: OWNER });
}

let failure;
try {
  seeded = await startFixture(binary, await realpath(await mkdtemp(join(directory, "fixture-"))), []);
  const { fixture } = seeded;
  const base = "http://127.0.0.1:" + fixture.port + "/";
  const api = adminApi(fixture.port);
  const longId = await seedExtraTasks(api, fixture);
  await session.start();
  const project = fixture.projects.BCN;
  const task = fixture.ids.BCN.pass_child;
  await api("task_update", { project, task, tags: ["api", "auth", "ux"], author: OWNER });
  await navigate(address(base, "tasks", { wtag: "AUTH" }));
  const tagged = taskRow(project, task);
  await ready(tagged);
  assert.equal(await text(tagged + " .task-tag-more"), "+1");
  assert.equal(await attr(tagged + " button.task-tag", "tabindex"), "-1");
  const selection = await captureRequests(async () => {
    await mousePress(session.cdp, evaluate, wait, tagged + ' button[data-task-tag="api"]');
    await ready(TASK_FILTERS + "[aria-expanded=false]:focus");
    assert.equal(await text(TASK_FILTERS), "Filters (1)");
    await mousePress(session.cdp, evaluate, wait, TASK_FILTERS);
    await ready(focus("wtag") + "[aria-pressed=true]");
    await contains(focus("wtag"), "Tag: 2");
    await ready(tagged);
  });
  assert.deepEqual(calls(selection, "task_list").find(row => row.tree_context)?.tag, ["api", "auth"]);
  assert.equal(await query("wtag"), "api,auth");
  assert(!await exists(MODAL));
  await click(focus("wtag"));
  await contains(TASKS, "Matches all selected tags");
  await ready(TASKS + ' .tag-popover [data-task-tag=auth]');
  await wait(async () => await prop(TASKS + ' .tag-popover [data-task-tag=auth]', "textContent") === "#auth (1)", "Tag count");
  await session.viewport(520, 800);
  await ready(tagged + " span.task-tag");
  assert(!await exists(tagged + " button.task-tag"));
  await session.viewport(DESKTOP_VIEWPORT_WIDTH, 900);
  await ready(tagged + " button.task-tag");
  await tagPopover(base, api, project, fixture.ids.BCN.chain.at(-1));
  await tagSelection(base, api, project, task);
  const status = await api.wire("project_status", { all: true, limit: 100 });
  status.counts.attention = String(Number(status.counts.attention) + 1);
  const projectRow = status.projects.find(row => !row.error);
  projectRow.attention = String(Number(projectRow.attention) + 1);
  status.counts.waitingFlows = String(Number(status.counts.waitingFlows) + 2);
  projectRow.waitingFlows = String(Number(projectRow.waitingFlows) + 2);
  const override = await session.interceptRequests("*/api/ProjectService/projectStatus", ({ postData }) =>
    readRequest(postData).all ? { fulfill: { status: 200, headers: { "Content-Type": "application/json" }, body: js(status) } } : "continue");
  try {
    await navigate(base);
    const total = '#sidebar [data-focus="view:needs"] .count-you';
    await ready(total);
    assert.deepEqual([await text(total), await text('.proj-entry[data-project=' + js(projectRow.project) + '] .count-you')],
      [String(status.counts.attention), String(projectRow.attention)]);
    const projectBadge = '.proj-entry[data-project=' + js(projectRow.project) + '] .count-you';
    assert((await attr(total, "title")).split(", ").includes(status.counts.waitingFlows + " waiting flows"));
    assert((await attr(projectBadge, "title")).split(", ").includes(projectRow.waitingFlows + " waiting flows"));
  } finally {
    await override.remove();
  }
  let layout = 0;
  await forEachLayout(async ({ width, scheme }) => {
    layout += 1;
    if (width === PHONE_DEVICE_WIDTH) {
      await phonePages(base, fixture);
      await workspaceTreeColumns(base, fixture, longId);
      assert.deepEqual(session.errors, []);
      return;
    }
    const status = await api("project_status", { all: true, limit: 100 });
    const flows = (await api("flow_list", { all: true })).items;
    await taskGroups(base, fixture, status);
    await workspaceTreeColumns(base, fixture, longId);
    if (layout === 1) {
      await emptyLedger();
      await activeProjects();
      await pagedLedger();
      await flowWalk();
      await firstRead();
      await closedFlows();
      await sidebarBadges();
    }
    await filteredPaging(base, api);
    await groupCollapse(base, fixture, api);
    await groupCounts(base, fixture);
    await treeBehaviour(base, fixture);
    await filteredReload(base, fixture);
    await filters(base, fixture);
    await taskHistory(base, fixture);
    await plainTaskHistory(base);
    await reloadScroll(base);
    await flowPages(base, flows, fixture);
    if (layout === 1) {
      await segmentLayout(base, "flows", 6);
      await segmentLayout(base, "projects", 2);
      await unreadableProjectRow(base, fixture);
      await projectRowStack(base);
    }
    await unreadableHeader(base, fixture);
    await errorsAndRetry(base, fixture);
    await chipGlyphs(base, fixture);
    await dotMotion(base, fixture);
    await marksFromServedState(base, fixture, api);
    await unavailableTotals(base, fixture);
    await projectPages(base, fixture, flows, api);
    await liveRows(base, api, fixture, "Workspace live task " + width + " " + scheme);
    await pageHeadKept(base, api, fixture, "Workspace head " + width + " " + scheme);
    await flowFocusRemoved(base, api, fixture, "Workspace focus " + width + " " + scheme);
    assert.deepEqual(session.errors, []);
  }, { phone: true });
  // Registration changes the count used by every layout.
  await submitRegistration(base, api, fixture);
  assert.deepEqual(session.errors, []);
  console.log("Workspace task trees, flow segments, project rows, read errors, history and live refresh verified.");
} catch (error) {
  failure = error;
  throw error;
} finally {
  await finishSuite(session, failure, [() => seeded?.stop(), () => rm(directory, { recursive: true, force: true })]);
}
