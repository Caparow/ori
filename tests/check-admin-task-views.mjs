import assert from "node:assert/strict";
import { mkdtemp, realpath, rm } from "node:fs/promises";
import { tmpdir } from "node:os";
import { join, resolve } from "node:path";
import { mouseClick, mousePress, pressKey } from "./support/input.mjs";
import { OWNER, pageProbes } from "./support/page.mjs";
import { adminApi, finishSuite, methodPath, pageProgress, portalSession, readRequest, registerProject, startFixture, withParkedProjects } from "./support/portal.mjs";

const binary = resolve(process.argv[2] || "./result/bin/ori");
const directory = await realpath(await mkdtemp(join(tmpdir(), "ori-task-views-")));
const session = portalSession(directory);
const { cdp, evaluate, wait, viewport, navigate, captureRequests } = session;
const { attr, exists, text, shown, gone, node, visible } = pageProbes(evaluate, wait);
const js = JSON.stringify;
const press = key => pressKey(cdp, key);
const click = selector => mousePress(cdp, evaluate, wait, selector);
const focus = selector => node(selector, "focus()");
const active = selector => evaluate("document.activeElement.matches(" + js(selector) + ")");
const all = (selector, property) => evaluate("[...document.querySelectorAll(" + js(selector) + ")].map(e=>e." + property + ")");
const TREE = "[role=treeitem]";
const PICKER = '.tree-tools [role=group][aria-label="Task view"] button';

async function openTasks(base, project, filters) {
  const scope = project ? { view: "project", project, tab: "tasks" } : { view: "tasks" };
  await navigate(base + "?" + new URLSearchParams({ ...scope, ...filters }));
  await shown(TREE);
  assert.deepEqual(await all(PICKER, "innerText"), ["Tree", "Table", "Kanban", "Swimlanes"]);
  assert.deepEqual(await all(PICKER + '[aria-pressed=true]', "dataset.taskView"), ["tree"]);
}

const ROW = "table.task-table tbody tr";
const CARD = ".kanban .swim-card";
const SORT = "select.task-table-sort";
const HINT = ".flow-hint:popover-open";
const DIALOG = "#modal[open]";
const HEADER = ".task-table thead";
const DESKTOP = [1440, 900];
const TABLE = { mode: "table", item: ROW, opener: "button.task-table-open", parent: ".task-table-parent" };
const KANBAN = { mode: "kanban", item: CARD, opener: "button.swim-card-open", parent: ".swim-parent-btn" };
const LANES = { ...KANBAN, mode: "swimlanes", item: ".swim-lane .swim-card" };
const picker = mode => PICKER + "[data-task-view=" + mode + "]";
const task = id => "[data-task-id=" + js(id) + "]";
const column = key => HEADER + " th > button[data-sort=" + key + "]";
const idsIn = selector => all(selector, "dataset.taskId");
const current = (view, id) => view.item + task(id) + " " + view.opener + "[aria-current=true]";
const frame = () => evaluate("new Promise(resolve => requestAnimationFrame(() => requestAnimationFrame(() => resolve(true))))");

async function localClick(selector) {
  const url = await evaluate("location.href");
  const requests = await captureRequests(async () => {
    await click(selector);
    await frame();
  });
  assert.deepEqual(requests.map(r => new URL(r.url).pathname).filter(path => path !== "/favicon.svg"), [], selector + " reuses loaded tasks");
  assert.equal(await evaluate("location.href"), url);
}

async function switchTo(mode) {
  await localClick(picker(mode));
  assert.deepEqual(await all(PICKER + '[aria-pressed=true]', "dataset.taskView"), [mode]);
  if (mode !== "tree") {
    assert(await active(picker(mode)), "Switch keeps picker focus");
    assert(!await exists(TREE));
  }
}

async function drawer(opener, project, id) {
  await shown(DIALOG + " [data-dialog=task][data-task=" + js(id) + "]");
  assert.equal(await evaluate("new URL(location.href).searchParams.get('tproject')"), project);
  await press("Escape");
  await gone(DIALOG);
  await wait(() => active(opener), "Return to " + opener);
}

async function assertHit(selector) {
  await frame();
  assert(await active(selector), "Focus remains on " + selector);
  assert(await evaluate(`(()=>{
    const e=document.activeElement, r=e.getBoundingClientRect();
    return e.contains(document.elementFromPoint(r.x+r.width/2,r.y+r.height/2));
  })()`), selector + " is visible and clear of sticky headings");
}

async function keys(view, project, ids) {
  const { item, opener, parent } = view;
  const child = item + task(ids.pass_child);
  const title = child + " " + opener;
  const link = child + " " + parent;
  const stop = item + " " + opener + '[tabindex="0"]';
  assert(!await exists(item + " button button"));
  assert.deepEqual(await all(child + " button.task-tag", "tabIndex"), [-1, -1]);
  assert.equal(await text(child + " .task-tag-more"), "+1");
  await focus(title);
  for (const [down, up] of [["j", "k"], ["ArrowDown", "ArrowUp"]]) {
    await press(down);
    assert(await active(item + task(ids.wait_child) + " " + opener));
    await press(up);
    assert(await active(title));
  }
  await press(" ");
  await shown(HINT);
  assert.match(await text(HINT), /Running/);
  assert(!await exists(DIALOG));
  assert(await exists(current(view, ids.pass_child)));
  await press("Tab");
  assert(await active(link));
  await press("Enter");
  await drawer(link, project, ids.milestone);
  assert(await exists(current(view, ids.milestone)));
  await click(child + " .flow-info");
  await shown(HINT);
  assert(!await exists(DIALOG));
  await press("Escape");
  await gone(HINT);
  await focus(title);
  await press("Enter");
  await drawer(title, project, ids.pass_child);
  assert.deepEqual(await all(stop, "matches(':focus')"), [true]);
  for (const key of ["End", "Home"]) {
    await press(key);
    await assertHit(stop);
    const items = await idsIn(item);
    assert(await active(item + task(key === "Home" ? items[0] : items.at(-1)) + " " + opener));
  }
}

async function sizes(view, project, child) {
  const table = view === TABLE;
  const panel = table ? ".task-table-panel" : ".swim-panel";
  const bar = table ? SORT : ".swim-narrow-bar";
  const wide = table ? project ? 768 : 900 : 541;
  const target = view.item + task(child);
  const first = table ? column("title") : target + " " + view.opener;
  await focus(first);
  for (const width of [1280, 820, 521, 520, 390, 320, 1440]) {
    await viewport(width, 760);
    await frame();
    assert.equal(await visible(bar), await node(panel, "clientWidth") < wide, view.mode + " at " + width);
    assert(await active(table && await visible(bar) ? SORT : first), "Focus at " + width);
    assert.equal(await evaluate("document.documentElement.scrollWidth"), width);
    if (project) assert(await visible("#view aside.rail"));
    assert.equal(await exists(target + " button.task-tag"), width > 520);
    if (width <= 520) {
      for (const control of [view.opener, view.parent, ".flow-info"]) {
        assert(await node(target + " " + control, "getBoundingClientRect().height") >= 40, control + " at " + width);
      }
    }
  }
}

async function tableReflow(project, ids) {
  const wide = project ? 1394 : 1194;
  const resize = async (width, selector) => {
    await viewport(width, 680);
    await assertHit(selector);
  };
  await viewport(wide, 680);
  await frame();
  await evaluate("scrollTo(0,0)");
  // Keep the stationary pointer away from dots moving under it during reflow.
  await cdp("Input.dispatchMouseEvent", { type: "mouseMoved", x: 1, y: 1 });
  const first = ROW + ":first-child " + TABLE.opener;
  await focus(first);
  await press(" ");
  await shown(HINT);
  await resize(wide - 1, first);
  assert(!await exists(HINT), "Moving the flow dot dismisses the old hint");
  assert.equal(await evaluate("scrollY"), 0, "Keep the scroll position when the task still fits");
  await resize(wide, first);

  const child = ROW + task(ids.chain[9]);
  const opener = child + " " + TABLE.opener;
  await focus(opener);
  await press("ArrowUp");
  await press("ArrowDown");
  await assertHit(opener);
  await resize(wide - 1, opener);
  await press("Tab");
  await resize(wide, child + " " + TABLE.parent);
  await press("Enter");
  await shown(DIALOG + " [data-dialog=task]");
  const close = DIALOG + ' button[aria-label="Close"]';
  await focus(close);
  const y = await evaluate("scrollY");
  await viewport(wide - 1, 680);
  await frame();
  assert(await active(close));
  assert.equal(await evaluate("scrollY"), y, "Reflow leaves the dialog in control");
  await press("Escape");
  await gone(DIALOG);
  await assertHit(child + " " + TABLE.parent);
  await resize(wide, child + " " + TABLE.parent);
  const dot = child + " .flow-info";
  await focus(dot);
  await resize(wide - 1, dot);
  await resize(wide, dot);
  await focus(opener);
  await resize(wide - 1, opener);
  await resize(wide, opener);

  await focus(column("severity"));
  await press("Enter");
  await evaluate("scrollTo(0,950)");
  await assertHit(column("severity"));
  await resize(wide - 1, SORT);
  assert(await active(SORT + ":focus-visible"));
  const outlineTop = await evaluate(`(() => {
    const control = document.activeElement, style = getComputedStyle(control);
    return control.getBoundingClientRect().top - parseFloat(style.outlineWidth) - parseFloat(style.outlineOffset);
  })()`);
  assert(outlineTop >= await node(".top", "getBoundingClientRect().bottom"), "The full sort focus outline clears the sticky header");
  await resize(wide, column("severity"));
  await focus(".tree-tools input");
  await evaluate("scrollTo(0,950)");
  await viewport(wide - 1, 680);
  await frame();
  assert(await active(".tree-tools input"));
  assert.equal(await evaluate("scrollY"), 950, "Reflow leaves the toolbar alone");
  await viewport(...DESKTOP);
}

async function scope(base, project, fixture) {
  const { projects, ids: { BCN: ids } } = fixture;
  await session.layout(...DESKTOP, project ? "light" : "dark");
  await openTasks(base, project, {});
  const ancestor = TREE + task(ids.root);
  if (await attr(ancestor, "aria-expanded") === "true") await click(ancestor + " .disc");
  const expected = await all(TREE, "dataset.focus.slice('tree:'.length)");
  await switchTo("table");
  assert.deepEqual(await all(ROW, "dataset.project+'#'+e.dataset.taskId"), expected);
  assert.deepEqual(await all(HEADER + " button[data-sort]", "dataset.sort").then(keys => keys.sort()),
    (project ? ["title", "status", "severity", "assignee"] : ["title", "project", "status", "severity", "assignee"]).sort());
  assert.match(await text(ROW + task(ids.defect)), /High/);
  assert.match(await text(ROW + task(ids.root)), /Harbour engineer/);
  assert(!await exists(HEADER + " [aria-sort]"));
  await keys(TABLE, projects.BCN, ids);
  await sizes(TABLE, project, ids.pass_child);
  await tableReflow(project, ids);
  await switchTo("swimlanes");
  await shown(".swim-lane-head");
  assert.equal((await idsIn(LANES.item + ":has(.swim-track)")).length, expected.length);
  assert(!await exists(".swim-col-head,.swim-narrow-bar"));
  await switchTo("kanban");
  assert(await visible(".kanban .swim-grid"));
  assert(!await exists(".swim-lane,.swim-lane-head,.swim-axis,.swim-track"));
  assert.equal(await exists(".swim-card-project"), !project);
  assert.deepEqual((await all(CARD, "dataset.project+'#'+e.dataset.taskId")).sort(), expected.sort());
  assert.deepEqual(await all(".swim-col-head", "dataset.status"), ["planned", "in-progress", "blocked", "paused"]);
  await keys(KANBAN, projects.BCN, ids);
  await sizes(KANBAN, project, ids.pass_child);
  await focus(CARD + task(ids.pass_child) + " " + KANBAN.opener);
  await press("ArrowRight");
  assert(await active(CARD + " .swim-card-open[data-status=blocked]"));
  await press("ArrowLeft");
  assert(await active(CARD + " .swim-card-open[data-status=in-progress]"));
  await click(CARD + task(ids.pass_child) + " .flow-info");
  await press("Escape");
  await switchTo("table");
  assert(await exists(current(TABLE, ids.pass_child)));
  await switchTo("tree");
  assert(await active(ancestor + '[aria-selected=true][aria-expanded=false]'));
  assert(!await visible(TREE + task(ids.pass_child)));
  await switchTo("kanban");
  await click(CARD + task(ids.pass_child) + ' button[data-task-tag="lens"]');
  await wait(async () => (await idsIn(CARD)).length === 1, "Inline tag filters cards");
  await switchTo("table");
  assert.deepEqual(await idsIn(ROW), [ids.pass_child], "Context ancestors stay out of matches");
  const link = ROW + " " + TABLE.parent;
  await click(link);
  await drawer(link, projects.BCN, ids.milestone);
  await click(ROW + ' button[data-task-tag="lens"]');
  await shown(ROW + task(ids.root));
}

async function expansionHistory(base, project, id) {
  await viewport(...DESKTOP);
  const root = TREE + task(id);
  const group = ".workspace-task-group[data-project=" + js(project) + "]";
  const expanded = () => attr(root, "aria-expanded");
  const restored = {};
  for (const [mode, ready] of [["tree", root], ["swimlanes", ".swim-lane"], ["table", ROW], ["kanban", CARD]]) {
    await openTasks(base, null, {});
    if (await expanded() === "false") await click(root + " .disc");
    await click(root + " .disc");
    assert.equal(await expanded(), "false");
    const snapshot = await evaluate("history.state.expanded");
    assert(!snapshot.some(ref => ref.project === project && ref.id === id));
    await click(group + " .workspace-open-project");
    await shown(".tree-panel " + root);
    if (await expanded() === "false") await click(root + " .disc");
    assert.equal(await expanded(), "true");
    if (mode !== "tree") await switchTo(mode);
    await evaluate("history.back()");
    await shown(".workspace-tasks-panel " + ready);
    assert.deepEqual(await evaluate("history.state.expanded"), snapshot);
    if (mode !== "tree") await switchTo("tree");
    await shown(group + " " + root);
    restored[mode] = await expanded();
  }
  assert.deepEqual(restored, { tree: "false", swimlanes: "false", table: "false", kanban: "false" });
}

async function projectIdentity(base, id) {
  await openTasks(base, null, { wroot: "1" });
  const treeOrder = await all(TREE, "dataset.focus.slice('tree:'.length)");
  const projects = await all(".workspace-task-group", "dataset.project");
  const names = await all(".workspace-task-group", "querySelector('.workspace-group-head b').textContent");
  assert.equal(new Set(names).size, names.length);
  await switchTo("table");
  assert.deepEqual(await all(ROW, "dataset.project+'#'+e.dataset.taskId"), treeOrder);
  await localClick(column("project"));
  const projectOrder = await all(ROW, "dataset.project");
  const sorted = names.toSorted((a,b) => a.localeCompare(b, "en", { numeric: true, sensitivity: "base" }));
  assert.deepEqual([...new Set(projectOrder)].map(path => names[projects.indexOf(path)]), sorted);
  for (const view of [TABLE, KANBAN, LANES]) {
    if (view !== TABLE) await switchTo(view.mode);
    const duplicates = view.item + task(id);
    const openers = duplicates + " " + view.opener;
    assert.equal((await idsIn(duplicates)).length, 3);
    for (const path of await all(duplicates, "dataset.project")) {
      const item = duplicates + "[data-project=" + js(path) + "]";
      const opener = item + " " + view.opener;
      const name = names[projects.indexOf(path)];
      if (view === LANES) assert.equal(await node(item, 'closest(".swim-lane").getAttribute("aria-label")'), name);
      else {
        assert((await text(item)).includes(name));
        assert((await attr(opener, "aria-label")).includes(name));
      }
      await click(opener);
      await drawer(opener, path, id);
      assert.deepEqual(await all(openers + "[aria-current=true]", "matches(':focus')"), [true]);
    }
  }
}

async function sortAndRefresh(base, api, project) {
  const add = async (title, fields) => (await api("task_add", { project, type: "defect", title, author: OWNER, ...fields })).id;
  const a = await add("Berth 10", { severity: "low", assignee: "Crew 10", status: "in-progress" });
  const b = await add("berth 2", { severity: "critical", assignee: "crew 2" });
  const c = await add("Berth 2", { severity: "medium", status: "paused" });
  const d = await add("Survey", { type: "task" });
  await openTasks(base, project, {});
  const original = await idsIn(TREE);
  assert.deepEqual(original.toSorted(), [a, b, c, d].sort());
  const tied = (left, right) => original.filter(id => id === left || id === right);
  await switchTo("table");
  for (const [key, ascending, descending] of [
    ["title", [...tied(b, c), a, d], [d, a, ...tied(b, c)]],
    ["severity", [a, c, b, d], [b, c, a, d]],
    ["assignee", [b, a, ...tied(c, d)], [a, b, ...tied(c, d)]],
    ["status", [...tied(b, d), a, c], [c, a, ...tied(b, d)]],
  ]) {
    for (const [order, expected] of [["ascending", ascending], ["descending", descending], ["", original]]) {
      await localClick(column(key));
      assert.deepEqual(await idsIn(ROW), expected, key + " " + order);
      assert.deepEqual(await all(HEADER + " th[aria-sort]", "ariaSort"), order ? [order] : []);
      assert(await active(column(key)));
    }
  }
  await localClick(column("title"));
  await switchTo("kanban");
  await switchTo("table");
  assert.deepEqual(await idsIn(ROW), [...tied(b, c), a, d]);
  await focus(column("title"));
  await viewport(390, 760);
  await shown(SORT);
  assert.equal(await node(SORT, "value"), "title:asc");
  assert(await active(SORT));
  // Native typeahead selects the next Task option. ArrowDown alone does not commit a choice on macOS.
  await cdp("Input.dispatchKeyEvent", { type: "char", text: "t" });
  assert.equal(await node(SORT, "value"), "title:desc");
  assert.deepEqual(await idsIn(ROW), [d, a, ...tied(b, c)]);
  await viewport(...DESKTOP);
  await shown(column("title"));
  await wait(() => active(column("title")), "Resize returns to the active column");
  const opener = id => ROW + task(id) + " " + TABLE.opener;
  const update = (task, fields) => api("task_update", { project, task, author: OWNER, ...fields });
  await focus(opener(b));
  await update(b, { title: "Yard" });
  await wait(async () => (await idsIn(ROW))[0] === b, "Live title sort");
  assert(await active(opener(b)));
  await press("Enter");
  await shown(DIALOG + " [data-dialog=task]");
  await update(b, { status: "closed", disposition: "rejected", reason: "Outside the port" });
  await gone(opener(b));
  await press("Escape");
  await gone(DIALOG);
  await wait(() => active(opener(d)), "The next task in sorted order replaces a removed opener");
  await click('[data-focus="tree-filter:all"]');
  await shown(ROW + task(b) + " .chip[data-status=rejected]");
  await switchTo("kanban");
  await shown(CARD + task(b) + " .chip[data-status=rejected]");
  assert.equal(await attr(CARD + task(b) + " " + KANBAN.opener, "data-status"), "closed");
}

async function movedDrawerReturn(base, api, project, chain) {
  await viewport(1440, 680);
  for (const view of [TABLE, KANBAN, LANES]) {
    const id = view === TABLE ? chain[6] : chain[14];
    const item = view.item + task(id);
    const title = item + " " + view.opener;
    let paused = false;
    for (const scope of [null, project]) {
      await openTasks(base, scope, {});
      await switchTo(view.mode);
      if (view === TABLE) await localClick(column("title"));
      for (const close of ["button", "scrim", "Escape"]) {
        const trigger = close === "scrim" ? item + " " + view.parent : title;
        await click(trigger);
        await shown(DIALOG + " [data-dialog=task]");
        paused = !paused;
        const name = (paused ? "ZZZ " : "000 ") + view.mode + " " + close;
        const fields = view === TABLE ? {} : { status: paused ? "paused" : "planned" };
        await api("task_update", { project, task: id, title: name, author: OWNER, ...fields });
        await wait(async () => await text(title) === name, "Task moved behind the drawer");
        if (close === "button") await click(DIALOG + ' button[aria-label="Close"]');
        else if (close === "scrim") await mouseClick(cdp, { x: 200, y: 330 });
        else await press("Escape");
        await gone(DIALOG);
        await assertHit(trigger + '[tabindex="0"]');
      }
    }
  }
}

async function unreadable(base, projects) {
  const error = ".workspace-read-error";
  await withParkedProjects([projects.ATL2], async () => {
    await openTasks(base, null, {});
    for (const mode of ["table", "kanban"]) {
      await switchTo(mode);
      await shown(error + " button");
      assert.deepEqual(await all(error + " button", "innerText"), ["Retry"]);
    }
  });
  await click(error + " button");
  await gone(error);
  await withParkedProjects([projects.ATL, projects.ATL2], async () => {
    await openTasks(base, null, {});
    for (const mode of ["kanban", "table"]) {
      await switchTo(mode);
      assert.match(await text(".tree-read-errors"), /Unavailable projects: 2/);
      assert(!await exists(error));
    }
  });
}

async function paging(base, api, project) {
  await registerProject(api, project, "BAY");
  const tasks = [];
  for (let n = 1; n <= 257; n += 1) {
    const title = "Dock " + n;
    const row = await api("task_add", { project, type: "task", title, author: OWNER, tags: n <= 51 ? ["dock"] : [] });
    tasks.push(row.id);
  }
  await openTasks(base, project, {});
  const before = await idsIn(TREE);
  const scope = { project, view: "current", exclude_decisions: true, include_status_history: true, limit: 256 };
  let page = await api("task_list", scope);
  assert.deepEqual(before, page.items.map(item => item.id));
  assert(page.next_cursor);
  const sorted = tasks.filter(id => before.includes(id));
  await switchTo("table");
  await localClick(column("title"));
  assert.deepEqual(await idsIn(ROW), sorted);
  assert((await text(".task-table-count")).includes(before.length + "+"));
  const refusal = await session.interceptRequests("*" + methodPath("task_list"), ({ postData }) => {
    if (readRequest(postData).cursor) return { fulfill: { status: 500, headers: { "Content-Type": "application/json" },
      body: js({ code: "internal", message: "Cannot read the next page.", fix: null, detail: null }) } };
  });
  try {
    await click(".task-table-load");
    await shown("#view .refusal");
    assert.deepEqual(await idsIn(ROW), sorted);
  } finally {
    await refusal.remove();
  }
  await switchTo("kanban");
  assert(await visible("#view .refusal"));
  assert.equal(await node('.swim-col-head[data-status=blocked] .swim-col-count', "firstChild.data"), "0+");
  await switchTo("table");
  const progress = pageProgress();
  const loaded = new Set(before);
  while (page.next_cursor) {
    progress([page.next_cursor]);
    page = await api("task_list", { ...scope, cursor: page.next_cursor });
    for (const item of page.items) loaded.add(item.id);
    await click(".task-table-load");
    await wait(async () => (await idsIn(ROW)).length === loaded.size, "Load " + loaded.size + " sorted tasks");
    assert.deepEqual(await idsIn(ROW), tasks.filter(id => loaded.has(id)));
  }
  await gone(".task-table-load");
  assert.deepEqual(await idsIn(ROW), tasks);
  assert(!await exists("#view .refusal,.task-table-load"));
  assert(await active(ROW + " " + TABLE.opener));
  await switchTo("kanban");
  assert.deepEqual((await idsIn(CARD)).slice(0, before.length), before, "Table sort leaves the loaded order intact");
  assert(!await exists(".swim-load"));

  await openTasks(base, null, { wtag: "dock" });
  const first = await idsIn(TREE);
  assert.equal(first.length, 50);
  await switchTo("table");
  assert.deepEqual(await idsIn(ROW), first);
  await switchTo("swimlanes");
  await switchTo("kanban");
  await viewport(390, 760);
  const paused = '.swim-narrow-btn[data-status="paused"]';
  await shown(paused);
  await click(paused);
  assert.equal(await node(paused + " .swim-pill-count", "firstChild.data"), "0+");
  await click("button[data-task-filters]");
  await shown(".tree-subfilters select");
  assert.equal(await node(".tree-subfilters select", "value"), "");
  await click("button[data-task-filters]");
  assert(!await visible(CARD));
  await click(".swim-load");
  await gone(".swim-load");
  assert(await active(picker("kanban")));
  assert.match(await text(".swim-panel [role=status]"), /All 51 tasks loaded\. 0 paused tasks visible\./);
  await click('.swim-narrow-btn[data-status=""]');
  await shown(CARD);
  await switchTo("table");
  assert.deepEqual((await idsIn(ROW)).sort(), tasks.slice(0, 51).sort());
  assert(!await exists(".task-table-load"));
}

let seeded;
let failure;
try {
  seeded = await startFixture(binary, await realpath(await mkdtemp(join(directory, "fixture-"))), []);
  const { projects, ids, port } = seeded.fixture;
  const base = "http://127.0.0.1:" + port + "/";
  const api = adminApi(port);
  const duplicate = join(directory, "ATL");
  await registerProject(api, duplicate, "ATL");
  await api("task_add", { project: duplicate, type: "task", title: "Chart the approach channel", author: OWNER });
  await api("task_update", { project: projects.BCN, task: ids.BCN.pass_child, tags: ["safety", "lens", "review"], author: OWNER });
  await session.start();
  await expansionHistory(base, projects.BCN, ids.BCN.root);
  await scope(base, projects.BCN, seeded.fixture);
  await scope(base, null, seeded.fixture);
  await projectIdentity(base, ids.ATL.root);
  await unreadable(base, projects);
  await sortAndRefresh(base, api, projects.HRB);
  await movedDrawerReturn(base, api, projects.BCN, ids.BCN.chain);
  await paging(base, api, join(directory, "BAY"));
  assert.deepEqual(session.errors, []);
  console.log("Table and Kanban verified across both Tasks views.");
} catch (error) {
  failure = error;
  throw error;
} finally {
  await finishSuite(session, failure, [() => seeded?.stop(), () => rm(directory, { recursive: true, force: true })]);
}
