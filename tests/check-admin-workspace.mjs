import assert from "node:assert/strict";
import { mkdir, mkdtemp, realpath, rename, rm } from "node:fs/promises";
import { tmpdir } from "node:os";
import { join, resolve } from "node:path";
import { adminApi, readRequest, methodPath, clippedByAncestor, ownerWrites, portalSession, startFixture } from "./support/portal.mjs";

const binary = resolve(process.argv[2] || "./result/bin/ori");
const directory = await realpath(await mkdtemp(join(tmpdir(), "ori-admin-workspace-")));
const session = portalSession(directory);
const { evaluate, wait, navigate, reload, forEachLayout, checkScreen, previewsActivate, captureRequests } = session;
const js = JSON.stringify;
const PHONE_WIDTH = 390;
const OWNER = Object.freeze({ kind: "owner" });
const TASKS = "#view [data-view=tasks]";
const FLOWS = "#view [data-view=flows]";
const PROJECTS = "#view [data-view=projects]";
const MODAL = "dialog#modal[open]";
const REGISTER = MODAL + " [data-form=register]";
const GROUP = TASKS + " .workspace-task-group";
const TREE_ROW = " [role=treeitem]";
const LOAD = TASKS + ' [data-focus="workspace-load-more"]';
const SEARCH = TASKS + ' [data-focus="workspace-task-text"]';
const FLOW_ROW = FLOWS + " .qrow";
const PROJECT_ROW = PROJECTS + " .workspace-project-row";
const FIX = "Check the project folder, restore access and refresh.";
const ORDER = Object.freeze({ waiting: 0, running: 1, paused: 2, closed: 3 });
const SEGMENTS = Object.freeze(["active", "waiting", "running", "paused", "closed", "all"]);
let seeded;

const address = (base, view, filters = {}) => base + "?" + new URLSearchParams({ view, ...filters });
const query = (key) => evaluate("new URL(location.href).searchParams.get(" + js(key) + ")");
const prop = (selector, part) => evaluate("document.querySelector(" + js(selector) + ")?." + part + " ?? null");
const attr = (selector, name) => prop(selector, "getAttribute(" + js(name) + ")");
const exists = (selector) => evaluate("Boolean(document.querySelector(" + js(selector) + "))");
const ready = (selector) => wait(() => exists(selector), selector);
const text = (selector) => prop(selector, "innerText");
const contains = (selector, part) => wait(async () => (await text(selector))?.includes(part), selector + " contains " + part);
const click = (selector) => evaluate("document.querySelector(" + js(selector) + ").click()");
const withProject = (selector, project) => selector + "[data-project=" + js(project) + "]";
const group = (project) => withProject(GROUP, project);
const taskRow = (project, id) => group(project) + TREE_ROW + "[data-task-id=" + js(id) + "]";
const flowRow = (project, id) => withProject(FLOW_ROW, project) + "[data-task-id=" + js(id) + "]";
const focus = (key, value = "") => '[data-focus=' + js("workspace:" + key + ":" + value) + "]";
const count = () => evaluate("document.querySelectorAll(" + js(GROUP + TREE_ROW) + ").length");

function calls(requests, operation) {
  return requests.filter(({ url }) => new URL(url).pathname === methodPath(operation))
    .map(({ postData }) => readRequest(postData));
}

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
  assert(width <= 1036, view + " panel width " + width);
  if (await evaluate("innerWidth") >= 1440) assert.equal(width, 1036, view + " panel is 1036 px wide at 1440, as in the mock");
}

async function screen(known) {
  await checkScreen(known);
  assert(await evaluate("document.documentElement.scrollWidth <= innerWidth"), "No horizontal overflow");
  await previewsActivate();
}

async function loadMore() {
  const previous = await count();
  await click(LOAD);
  await wait(async () => await count() > previous, "Load more appends workspace task rows");
}

async function taskGroups(base, fixture, status) {
  await navigate(address(base, "tasks"));
  await ready(GROUP);
  const sub = await text("#view [data-view=tasks] .page-head .sub");
  assert(sub.includes("Every project's tree, in the same order as on its project page"), sub);
  assert.doesNotMatch(sub, /open top-level/i, "All tasks subtitle omits physical open top-level count");
  const { BCN, ATL, ATL2 } = fixture.projects;
  while (await exists(LOAD)) await loadMore();
  assert(await exists(taskRow(ATL, "ATL-T-1")) && await exists(taskRow(ATL2, "ATL-T-1")), "Both ATL-T-1 rows are loaded");
  const decisionIds = [...fixture.ids.BCN.decisions, fixture.ids.BCN.many_options, fixture.ids.BCN.written_open,
    fixture.ids.BCN.duplicate_labels, fixture.ids.BCN.answered, fixture.ids.BCN.written, ...fixture.ids.ATL.decisions];
  const presentIds = new Set(await evaluate(`[...document.querySelectorAll(${js(GROUP + TREE_ROW)})].map(e=>e.dataset.taskId)`));
  assert.deepEqual(decisionIds.filter((id) => presentIds.has(id)), [], "Zero decisions in All tasks");
  const groups = await evaluate(`[...document.querySelectorAll(${js(GROUP)})].map(e=>({
    project:e.dataset.project, shown:e.querySelector('.workspace-group-head .faint').innerText,
    matches:e.querySelectorAll('[role=treeitem]:not(.context)').length, open:e.querySelector('.workspace-open-project').innerText
  }))`);
  const want = status.projects.filter((row) => [BCN, ATL, ATL2].includes(row.project)).map((row) => row.project);
  assert.deepEqual(groups.map((entry) => entry.project), want, "One group per project in daemon order");
  for (const entry of groups) {
    assert.equal(entry.shown, entry.matches + " shown");
    assert.equal(entry.open, "Open project");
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
    const candidates=document.querySelectorAll(${js(GROUP + TREE_ROW + '[aria-expanded=true] + [role=treeitem]:not(.context)')});
    const child=[...candidates].find(e=>Number(e.getAttribute('aria-level'))>Number(e.previousElementSibling.getAttribute('aria-level')));
    if(!child)return null;
    return {project:child.closest('.workspace-task-group').dataset.project,
      parent:child.previousElementSibling.dataset.taskId,task:child.dataset.taskId};
  })()`);
  assert(branch, "A matching child under an expanded parent on page one");
  const match = taskRow(branch.project, branch.task);
  const disc = taskRow(branch.project, branch.parent) + " button.disc";
  const collapse = async () => {
    assert(await exists(disc));
    assert(await exists(match + ":not([hidden])"));
    await click(disc);
    await ready(match + "[hidden]");
  };
  await collapse();
  await loadMore();
  await collapse();
  await api("task_note", { project: branch.project, task: branch.task, text: "Check progress", author: OWNER });
  await ready(match + ":not([hidden])");
}

async function filteredReload(base, fixture) {
  const project = fixture.projects.BCN;
  const ids = fixture.ids.BCN;
  const root = taskRow(project, ids.root);
  const child = taskRow(project, ids.pass_child);
  const disc = root + " button.disc";
  const loadBranch = async () => {
    while (!await exists(child) && await exists(LOAD)) await loadMore();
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
    return args;
  };

  await setFilter("wfilter", "all", () => ready(taskRow(project, ids.closed)), "view", "all",
    () => click(focus("wfilter", "all")));
  await setFilter("wfilter", "archived", () => ready(taskRow(project, ids.archived)), "view", "archived",
    () => click(focus("wfilter", "archived")));
  await setFilter("wfilter", null, () => ready(taskRow(project, ids.root)), "view", "current",
    () => click(focus("wfilter", "open")));

  const type = await setFilter("wtype", "sub_task", () => ready(taskRow(project, ids.root) + ".context"),
    "type", "sub_task", () => fill(focus("wtype"), "sub_task", "change"));
  assert.equal(type.tree_context, true);
  const context = taskRow(project, ids.root);
  const match = taskRow(project, ids.pass_child);
  assert.equal(await attr(context, "class"), "row context");
  assert(await evaluate(`getComputedStyle(document.querySelector(${js(context + " .title")})).color !==
    getComputedStyle(document.querySelector(${js(match + " .title")})).color`), "An ancestor of a match is dimmed");
  assert.equal(await prop(match, "hidden"), false);
  const groupCount = await evaluate(`document.querySelectorAll(${js(group(project) + TREE_ROW + ":not(.context)")}).length`);
  assert.equal(await text(group(project) + " .workspace-group-head .faint"), groupCount + " shown");

  await setFilter("wtype", "task", () => ready(context + ":not(.context)"), "type", "task",
    () => fill(focus("wtype"), "task", "change"));
  const description = context + " .desc";
  const roots = await setFilter("wroot", "1", () => ready(context + ":not([aria-expanded]) .desc"),
    "root", true, () => click(focus("wroot")));
  assert.match(await prop(description, "textContent"), /^Verify the light sequence\./);
  const wide = await prop(TASKS + " .workspace-tasks-panel", "clientWidth") > 680;
  assert.equal(await prop(description, "checkVisibility()"), wide, "Descriptions appear only above 680px");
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
  await click(TASKS + " .workspace-task-filters .link-btn");
  await ready(taskRow(project, ids.root));
  const cleared = await evaluate("Object.keys(Object.fromEntries(new URL(location.href).searchParams))");
  assert.deepEqual(cleared, ["view"], "Clear filters resets every workspace task filter");

  await setFilter("wq", "Ship the beacon firmware", () => wait(async () =>
    await exists(taskRow(project, ids.root)) && !await exists(taskRow(project, ids.blocks_many)), "Text filter results"),
  "text", "Ship the beacon firmware", () => fill(SEARCH, "Ship the beacon firmware", "input"));
  assert.equal(await exists(taskRow(project, ids.blocks_many)), false);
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
  assert(listCalls.some((body) => typeof body.cursor === "string"), "Paging sends continuation cursor");
  const shown = await count();
  assert(shown > 50, "Workspace task paging fetched more than the first 50");
  const loadedPairs = await evaluate(`[...document.querySelectorAll(${js(GROUP + TREE_ROW)})].map(e=>e.closest('[data-project]').dataset.project+'\\n'+e.dataset.taskId)`);
  assert.equal(new Set(loadedPairs).size, loadedPairs.length, "Zero duplicate rows across pages");
  const decisionSet = new Set([...fixture.ids.BCN.decisions, fixture.ids.BCN.answered, fixture.ids.BCN.written, ...fixture.ids.ATL.decisions]);
  assert(loadedPairs.every((pair) => !decisionSet.has(pair.split("\n")[1])), "Zero decisions in All view");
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
    e.dataset.project,e.dataset.taskId,e.querySelector('.fstate').dataset.state,e.querySelector('time')?.dateTime??null])`);
  const expected = (key) => forState(key).sort((a, b) =>
    ORDER[a.state] - ORDER[b.state] || (b.since ? Date.parse(b.since) : -Infinity) - (a.since ? Date.parse(a.since) : -Infinity))
    .map((row) => [row.project, row.task_id, row.state, row.since]);
  assert(forState("running").length > 1 && new Set(forState("running").map((row) => row.since)).size > 1,
    "The fixture can distinguish newest-first ordering within a state");
  assert.deepEqual(await visible(), expected("active"), "Flow state order and newest since first within a state");
  assert.match(await text(FLOWS + " .more-row"), new RegExp("^" + forState("active").length + " shown, all loaded"));

  const { root, pass_child: child, paused, wait_child: waiting, closed_flow: closed } = fixture.ids.BCN;
  const project = fixture.projects.BCN;
  assert.match(await text(flowRow(project, waiting) + " .reason"), /Waiting for harbour-master-reply: Harbour master confirms the characteristic\./);
  assert.match(await text(flowRow(project, paused) + " .reason"), /Handoff: Pier sections 1-4 surveyed\./);
  assert.equal(await text(flowRow(project, child) + " .ctx"), "BCN / Release the harbour beacon / Commission the lantern");
  assert.match(await text(flowRow(project, root) + " .side-meta"), /since\s/);
  const budget = flowRow(project, root) + " .workspace-flow-budget";
  assert.equal(await attr(budget + " .meter", "data-size"), "mini");
  const due = await evaluate(`new Date(${js(fixture.dates.deadline)}).toLocaleDateString('en-GB',{day:'numeric',month:'short'})`);
  assert.equal(await text(budget + " .budget-text"), "3 of 8 rounds, 1 in progress, due " + due);
  assert.equal(await text(flowRow(project, child) + " .workspace-flow-budget"), "Counts against the budget of " + root);

  const request = await captureRequests(async () => {
    await click(focus("fstate", "closed"));
    await ready(flowRow(project, closed));
  });
  assert.deepEqual(request.filter(({ url, method }) => method === "POST" && new URL(url).pathname.startsWith("/admin/api/")), [],
    "A segment change reuses the overview and makes no operation request");
  assert.equal(await query("fstate"), "closed");
  assert.deepEqual(await visible(), expected("closed"));
  assert.equal(await text(flowRow(project, closed) + " .reason"), "Outcome: Fog signal tested and accepted.");
  for (const key of ["waiting", "running", "paused", "all"]) {
    await click(focus("fstate", key));
    await wait(async () => await attr(focus("fstate", key), "aria-pressed") === "true", "Flow segment " + key);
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

async function projectPages(base, fixture, flows, register, api) {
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
    assert.match(await text(selector + " .workspace-project-name"), new RegExp("Key " + row.key));
    assert.equal(await text(selector + " .workspace-project-name .id"), row.project);
    for (const [state, amount] of Object.entries(row.states)) {
      assert((await text(selector + " .workspace-project-counts")).toLowerCase().includes(amount + " " + state.replace("-", " ")));
    }
    const active = flows.filter((flow) => flow.project === row.project && flow.state !== "closed").length;
    if (active) assert.match(await text(selector + " .workspace-project-counts"), new RegExp(active + " active flow"));
    const states = ["planned", "in-progress", "blocked", "paused"].filter((state) => row.states[state] > 0)
      .map((state) => row.states[state] + " " + state.replace("-", " ")).join(", ");
    if (states) {
      assert.equal(await text(selector + " .workspace-project-counts"),
        states + (active ? "; " + active + (active === 1 ? " active flow" : " active flows") : ""),
        "Counts read planned, in progress, blocked, paused, then active flows");
    }
    if (row.open_decisions) assert.match(await text(selector + " .need"), new RegExp(row.open_decisions + " open decision"));
    if (row.last_activity_at) assert.equal(await attr(selector + " time", "datetime"), row.last_activity_at);
  }
  assert.equal(await text(harbour + " .workspace-project-side"), "No changes yet");
  assert.equal(await text(harbour + " .workspace-project-counts"), "No tasks yet");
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
  if (!register) {
    await session.clickByName("button", "Close");
    await wait(async () => !await exists(MODAL), "Close Register a project");
    return;
  }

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
  const parked = project + "-unreadable";
  const cases = [
    ["tasks", group(project), taskRow(project, fixture.ids.ATL2.root)],
    ["projects", withProject(PROJECT_ROW, project), withProject(PROJECT_ROW, project) + " time"],
  ];
  for (const [view, row, recovered] of cases) {
    await rename(project, parked);
    try {
      await navigate(address(base, view));
      await contains(row + " .readerr", "Cannot read the project folder");
      assert((await text(row + " .readerr")).includes(FIX), view + " shows the daemon fix");
      assert.equal(await text(row + " .readerr button"), "Retry");
      assert(await exists(withProject(view === "tasks" ? GROUP : PROJECT_ROW, fixture.projects.BCN)), "Other projects stay visible");
      await checkScreen(fixture.known);
    } finally {
      await rename(parked, project);
    }
    await click(row + " .readerr button");
    await ready(recovered);
    await wait(async () => !await exists(row + " .readerr"), view + " Retry clears the project error");
    await contains("#toasts", "ATL2 is readable again.");
    await screen(fixture.known);
  }
}

async function liveRows(base, api, fixture, label) {
  const project = fixture.projects.ATL2;
  await navigate(address(base, "tasks", { wq: label }));
  await contains(TASKS, "No task in any project matches these filters.");
  const since = new Date().toISOString();
  const result = await api("task_add", { project, type: "task", title: label, author: OWNER });
  const selector = taskRow(project, result.id);
  await contains(selector, label);
  assert.equal(await text(group(project) + " .workspace-group-head .faint"), "1 shown");
  await ownerWrites(api, project, since);
  await screen(fixture.known);

  await navigate(address(base, "flows"));
  await ready(FLOW_ROW);
  const flow = flowRow(project, result.id);
  assert.equal(await exists(flow), false);
  await api("flow_start", { project, task: result.id, author: OWNER });
  await contains(flow + " .fstate", "Flow running");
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
  assert.match(await text(row + " .workspace-project-counts"), new RegExp(planned + " planned"));
  await ownerWrites(api, project, since);
  await screen(fixture.known);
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
    const controls = await evaluate(`[...document.querySelectorAll(${js(container + " > *")})].flatMap((node)=>{
      const target=node.tagName==='LABEL'?[node.querySelector('select,input,.input-wrap')]:[node];
      return target.filter((e)=>e&&e.checkVisibility()).map((e)=>({tag:e.tagName,cls:e.className,h:e.getBoundingClientRect().height}));
    })`);
    assert(controls.length > 0, "Visible outer controls in " + container);
    for (const c of controls) near(c.h, 32, container + " height " + c.tag + "." + c.cls, 1);
  };
  const measureRows = () => evaluate(`[...document.querySelectorAll(${js(GROUP + TREE_ROW)})].filter((e)=>!e.hidden).map((e)=>{
    const box=(s)=>{const n=e.querySelector(s);if(!n||!n.checkVisibility())return null;const r=n.getBoundingClientRect();
      return {left:r.left,right:r.right,top:r.top,bottom:r.bottom,width:r.width,height:r.height};};
    const idEl=e.querySelector('.id'), chipEl=e.querySelector('.chip');
    return {project:e.closest('[data-project]').dataset.project,id:e.dataset.taskId,level:Number(e.getAttribute('aria-level')),
      idBox:box('.id'),titleBox:box('.title'),chip:box('.chip'),main:box('.rowmain'),
      idClipped:(${clippedByAncestor})(idEl),
      chipClipped:(${clippedByAncestor})(chipEl),
      guides:[...e.querySelectorAll('.guide')].filter((g)=>g.checkVisibility()).map((g)=>g.getBoundingClientRect().right)};})`);

  await navigate(address(base, "tasks"));
  await ready(GROUP);
  await checkToolbar(TASKS + " .tree-tools");
  await checkToolbar(TASKS + " .workspace-task-filters");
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
  const rootAfter = rows.find((r) => r.project === BCN && r.id === fixture.ids.BCN.root);
  assert(rootAfter.titleBox.left > rootBefore.titleBox.left,
    "Earlier BCN row widens when longer ID arrives on page 2: " + rootBefore.titleBox.left + " -> " + rootAfter.titleBox.left);
  const bcnMax = Math.max(...rows.filter((r) => r.project === BCN).map((r) => r.id.length));
  const atlMax = Math.max(...rows.filter((r) => r.project === ATL).map((r) => r.id.length));
  assert(bcnMax > atlMax, "Two projects have different max ID lengths: " + bcnMax + " vs " + atlMax);

  for (const r of rows) {
    assert(r.titleBox && r.titleBox.width > 0, r.id + " positive title width");
    assert.equal(r.idClipped, false, r.id + " ID unclipped");
    assert.equal(r.chipClipped, false, r.id + " chip unclipped");
    if (panelWidth <= 680) {
      assert(r.chip.top >= r.main.bottom - 0.5, r.id + " chip below row 1 at <=680px");
      near(r.chip.left, r.idBox.left, r.id + " narrow chip left === ID left", 1);
      for (const gr of r.guides) assert(gr <= r.chip.left + 0.5, r.id + " guide strictly left of chip");
    }
  }
  for (const level of new Set(rows.map((r) => r.level))) {
    const atLevel = rows.filter((r) => r.level === level);
    same(atLevel.map((r) => r.idBox.left), "Cross-group ID left at level " + level, 1);
    same(atLevel.map((r) => r.titleBox.left), "Cross-group title left at level " + level, 1);
    same(atLevel.map((r) => r.chip.left), "Cross-group chip left at level " + level, 1);
  }
  if (panelWidth > 680) {
    same(rows.map((r) => r.chip.left), "Global chip left across all groups and depths", 1);
    const cols = await evaluate(`(()=>{
      const task=document.querySelector('#view .tree-cols .col-task');
      const status=document.querySelector('#view .tree-cols .col-status');
      if(!task||!status||!task.checkVisibility()||!status.checkVisibility())return null;
      const tr=task.getBoundingClientRect(), sr=status.getBoundingClientRect();
      return {taskLeft:tr.left+parseFloat(getComputedStyle(task).paddingLeft),statusLeft:sr.left};
    })()`);
    assert(cols, "Workspace tree column headers visible above 680px");
    const l1 = rows.find((r) => r.level === 1);
    near(cols.taskLeft, l1.idBox.left, "Workspace col-task left === level-1 ID left", 1);
    near(cols.statusLeft, l1.chip.left, "Workspace col-status left === chip left", 1);
  } else {
    assert.equal(await evaluate("Boolean(document.querySelector('#view .tree-cols')?.checkVisibility())"), false,
      "Workspace tree headers hidden at <= 680px");
  }

  // Amendment 6: workspace group header and footer count loaded matches excluding context rows, unchanged on collapse.
  const bcnHeadBefore = await text(group(BCN) + " .workspace-group-head .faint");
  const footBefore = await text(TASKS + " .more-row");
  await click(taskRow(BCN, fixture.ids.BCN.root) + " button.disc");
  await wait(async () => await attr(taskRow(BCN, fixture.ids.BCN.root), "aria-expanded") === "false", "BCN root collapsed");
  assert.equal(await text(group(BCN) + " .workspace-group-head .faint"), bcnHeadBefore, "Group header count unchanged on collapse");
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
  const cancelled = await captureRequests(async () => {
    assert(await evaluate(`(()=>{
      const input=document.querySelector(${js(SEARCH)});
      input.value='zzzz-cancel';
      input.dispatchEvent(new Event('input',{bubbles:true}));
      const clear=document.querySelector(${js(TASKS + " .tree-tools .input-clear:not([hidden])")});
      if(clear)clear.click();
      return Boolean(clear);
    })()`), "Clear button visible on input");
    await new Promise((done) => setTimeout(done, 260));
  });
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

try {
  seeded = await startFixture(binary, await realpath(await mkdtemp(join(directory, "fixture-"))), []);
  const { fixture } = seeded;
  const base = "http://127.0.0.1:" + fixture.port + "/";
  const api = adminApi(fixture.port);
  const longId = await seedExtraTasks(api, fixture);
  await session.start();
  let layout = 0;
  await forEachLayout(async ({ width, scheme }) => {
    layout += 1;
    if (width === PHONE_WIDTH) {
      await phonePages(base, fixture);
      await workspaceTreeColumns(base, fixture, longId);
      assert.deepEqual(session.errors, []);
      return;
    }
    const status = await api("project_status", { all: true, limit: 100 });
    const flows = (await api("flow_list", { all: true })).items;
    await taskGroups(base, fixture, status);
    await workspaceTreeColumns(base, fixture, longId);
    await filteredPaging(base, api);
    await filteredReload(base, fixture);
    await filters(base, fixture);
    await taskHistory(base, fixture);
    await plainTaskHistory(base);
    await reloadScroll(base);
    await flowPages(base, flows, fixture);
    await errorsAndRetry(base, fixture);
    // Submitting changes the fixture's registered count. Exercise the same form on every layout and submit on the last.
    await projectPages(base, fixture, flows, layout === 4, api);
    await liveRows(base, api, fixture, "Workspace live task " + width + " " + scheme);
    assert.deepEqual(session.errors, []);
  }, { phone: true });
  console.log("Workspace task trees, flow segments, project rows, read errors, history and live refresh verified.");
} finally {
  try {
    await session.close();
  } finally {
    if (seeded) await seeded.stop();
    await rm(directory, { recursive: true, force: true });
  }
}
