// Run with Node 22+ and Chrome or Chromium: node tests/check-admin-layout.mjs ./result/bin/ori
// Project page and task tree (M3a): tree geometry and markers, selection guides, live marker removal, roles and
// keyboard, filter, Open/All/Archived, Load more, stored and remembered state, Back/Forward, project header and tab
// counts, the empty project, the Waiting for your answer rail, task tags and the Files tab.
import assert from "node:assert/strict";
import { mkdir, mkdtemp, realpath, rm } from "node:fs/promises";
import { tmpdir } from "node:os";
import { join, resolve } from "node:path";
import { adminApi, portalSession, startFixture } from "./support/portal.mjs";

const ori = resolve(process.argv[2] || "./result/bin/ori");
const STEP = 16;
const HALF_STEP = 8;
const TOLERANCE = 0.5;
const PHONE_WIDTH = 760;
const LIVE_MS = 2000;
const POLL_MS = 50;
const SCROLL_Y = 600;
const LOAD_TASKS = 300;
const HOLD_MS = 700;
const MODIFIERS = Object.freeze(["altKey", "metaKey", "ctrlKey"]);
const IMPORT_COMMAND = "ori project import SNAPSHOT";
const OWNER = Object.freeze({ kind: "owner" });
const KEYS = Object.freeze({
  ArrowDown: ["ArrowDown", 40],
  ArrowUp: ["ArrowUp", 38],
  ArrowLeft: ["ArrowLeft", 37],
  ArrowRight: ["ArrowRight", 39],
  Enter: ["Enter", 13],
  Escape: ["Escape", 27],
});
const js = JSON.stringify;

const directory = await realpath(await mkdtemp(join(tmpdir(), "ori-admin-layout-")));
const session = portalSession(directory);
const { wait, evaluate, cdp, errors, forEachLayout, checkScreen, navigate } = session;
let started = null;

const query = () => evaluate("Object.fromEntries(new URL(location.href).searchParams)");
const row = (id) => `#view [role=treeitem][data-task-id=${js(id)}]`;
const exists = (selector) => evaluate(`Boolean(document.querySelector(${js(selector)}))`);
const shownIds = () => evaluate("[...document.querySelectorAll('#view [role=treeitem]')].filter((e)=>!e.hidden).map((e)=>e.dataset.taskId)");
const focusedId = () => evaluate("document.activeElement?.closest('[role=treeitem]')?.dataset.taskId??null");
const stateOf = () => evaluate("history.state");
const modalRoot = (selector) => exists(`dialog#modal[open] ${selector}`);
/** Run expression as a user gesture, as a click does: entries pushed meanwhile carry user activation. */
async function gesture(expression) {
  const v = await cdp("Runtime.evaluate", { expression, userGesture: true, awaitPromise: true });
  assert(!v.exceptionDetails, expression + ": " + js(v.exceptionDetails));
}
const toastShows = (text) => wait(() => evaluate(`document.querySelector('#toasts').innerText.includes(${js(text)})`), "Toast " + text);

async function key(name) {
  const [code, keyCode] = KEYS[name];
  const text = name === "Enter" ? "\r" : undefined;
  await cdp("Input.dispatchKeyEvent", { type: "keyDown", key: name, code, windowsVirtualKeyCode: keyCode, text });
  await cdp("Input.dispatchKeyEvent", { type: "keyUp", key: name, code, windowsVirtualKeyCode: keyCode });
}

/** Press and release the mouse at the centre of the one visible element that matches selector. */
async function press(selector) {
  const point = await wait(() => evaluate(`(()=>{const e=[...document.querySelectorAll(${js(selector)})].filter((x)=>x.checkVisibility());
    if(e.length!==1)return null;e[0].scrollIntoView({block:'center',inline:'nearest'});
    const r=e[0].getBoundingClientRect(),x=r.left+r.width/2,y=r.top+r.height/2;
    return e[0].contains(document.elementFromPoint(x,y))?{x,y}:null})()`), "One uncovered " + selector);
  for (const type of ["mousePressed", "mouseReleased"]) {
    await cdp("Input.dispatchMouseEvent", { type, ...point, button: "left", clickCount: 1 });
  }
}

async function closeModal() {
  await key("Escape");
  await wait(() => evaluate("!document.querySelector('dialog#modal').open"), "Modal closed");
}

/** Open the project page on tab with a fresh sessionStorage and wait for its first refresh. */
async function openProject(base, project, params) {
  await navigate(base);
  await evaluate("sessionStorage.clear()");
  await navigate(base + "?" + new URLSearchParams({ project, tab: "tasks", ...params }));
  await projectReady();
}

async function projectReady() {
  await wait(() => evaluate(`(()=>{const v=document.querySelector('#view section[data-view=project]');
    return Boolean(v&&(v.querySelector('.project-empty,.tree [role=treeitem],.empty-tree')||v.querySelector('#project-panel[data-tab]:not([data-tab=tasks])'))
      &&v.querySelector('.sub time,.project-empty'));})()`), "Project page refreshed");
}

/** Geometry of the shown rows. */
function measure() {
  return evaluate(`[...document.querySelectorAll('#view [role=treeitem]')].filter((e)=>!e.hidden).map((e)=>{
    const box=(s)=>{const n=e.querySelector(s);if(!n||!n.checkVisibility())return null;const r=n.getBoundingClientRect();
      return {left:r.left,right:r.right,top:r.top,bottom:r.bottom,centre:r.left+r.width/2};};
    return {id:e.dataset.taskId,level:Number(e.getAttribute('aria-level')),expanded:e.getAttribute('aria-expanded'),
      selected:e.getAttribute('aria-selected'),cell:box('.cell'),disc:box('.disc'),idBox:box('.id'),dot:box('.flowdot'),
      chip:box('.chip'),need:box('.need'),main:box('.rowmain'),gut:box('.gut'),
      guides:[...e.querySelectorAll('.guide')].map((g)=>{const r=g.getBoundingClientRect();
        return {level:Number(g.dataset.level),centre:r.left+r.width/2,colour:getComputedStyle(g).backgroundColor};})};})`);
}

function near(a, b, what) {
  assert(Math.abs(a - b) <= TOLERANCE, what + ": " + a + " vs " + b);
}

function same(values, what) {
  assert(values.length > 0, what + ": no values");
  near(Math.min(...values), Math.max(...values), what);
}

/** Guides drop from the ancestor disclosures; disclosure, ID, flow dot, chip and Needs input keep fixed columns. */
async function geometry(width) {
  const rows = await measure();
  assert(rows.length > 0, "Rows shown");
  const ancestors = [];
  for (const r of rows) {
    const depth = r.level - 1;
    ancestors.length = depth;
    near(r.disc.centre, r.cell.left + depth * STEP + HALF_STEP, r.id + " disclosure centre");
    assert.equal(r.guides.length, depth, r.id + " guides");
    for (const guide of r.guides) near(guide.centre, ancestors[guide.level].disc.centre, r.id + " guide " + guide.level);
    ancestors[depth] = r;
  }
  for (const level of new Set(rows.map((r) => r.level))) {
    same(rows.filter((r) => r.level === level).map((r) => r.idBox.left), "ID left at level " + level);
  }
  same(rows.filter((r) => r.dot).map((r) => r.dot.centre), "Flow dot centre");
  same(rows.map((r) => r.chip.left), "Chip left");
  const needs = rows.filter((r) => r.need);
  if (width > PHONE_WIDTH) {
    same(needs.map((r) => r.chip.left - r.need.right), "Needs input to chip distance");
    return;
  }
  // Below 760 px the chip wraps onto its own line under the ID and title, starting at the gutter.
  assert.equal(needs.length, 0, "Needs input is not shown below 760 px");
  for (const r of rows) {
    assert(r.chip.top >= r.main.bottom - TOLERANCE, r.id + " chip below the title line: " + js(r));
    near(r.chip.left, r.gut.left, r.id + " chip starts at the gutter");
  }
}

/** Guides of the selected row's subtree differ in colour from every other guide and follow the selection. */
async function selectionGuides(fixture) {
  const ids = fixture.ids.BCN;
  const marked = async () => {
    const rows = await measure();
    const selected = rows.find((r) => r.selected === "true");
    const index = rows.indexOf(selected);
    const depth = selected.level - 1;
    const inside = [];
    for (const r of rows.slice(index + 1)) {
      if (r.level <= selected.level) break;
      inside.push(r.guides.find((g) => g.level === depth));
    }
    const others = rows.flatMap((r) => r.guides).filter((g) => !inside.includes(g));
    assert(inside.length > 0, "Selected subtree has guides");
    for (const guide of inside) {
      assert(others.every((g) => g.colour !== guide.colour), "Selected guide colour " + guide.colour + " is unique");
    }
    return { colour: inside[0].colour, centres: inside.map((g) => g.centre), rows };
  };
  await press(row(ids.milestone) + " .gut");
  await wait(async () => await evaluate(`document.querySelector(${js(row(ids.milestone))}).getAttribute('aria-selected')`) === "true", "Milestone selected");
  const first = await marked();
  await press(row(ids.spec) + " .gut");
  await wait(async () => await evaluate(`document.querySelector(${js(row(ids.spec))}).getAttribute('aria-selected')`) === "true", "Spec selected");
  const second = await marked();
  assert.notDeepEqual(second.centres, first.centres, "The darker guides follow the selection");
  const before = first.rows.find((r) => r.id === ids.pass_child).guides.find((g) => g.level === 1);
  const after = second.rows.find((r) => r.id === ids.pass_child).guides.find((g) => g.level === 1);
  assert.equal(before.colour, first.colour);
  assert.notEqual(after.colour, first.colour, "A guide leaves the darker colour when the selection moves");
}

/** Tree roles, levels, expansion attributes and exactly one tab stop. */
async function roles() {
  const found = await evaluate(`(()=>{const tree=document.querySelector('#view [role=tree]');
    const items=[...tree.querySelectorAll('[role=treeitem]')];
    return {label:tree.getAttribute('aria-label'),items:items.length,
      levels:items.every((e)=>Number(e.getAttribute('aria-level'))>=1),
      parents:items.filter((e)=>e.querySelector('button.disc')).every((e)=>['true','false'].includes(e.getAttribute('aria-expanded'))),
      leaves:items.filter((e)=>!e.querySelector('button.disc')).every((e)=>!e.hasAttribute('aria-expanded')),
      selected:items.every((e)=>['true','false'].includes(e.getAttribute('aria-selected'))),
      stops:[...tree.querySelectorAll('*')].filter((e)=>e.tabIndex>=0).map((e)=>e.outerHTML.slice(0,60))};})()`);
  assert(found.items > 0 && found.levels && found.parents && found.leaves && found.selected, js(found));
  assert.equal(found.stops.length, 1, "One tab stop in the tree: " + js(found.stops));
}

/** ↑ ↓ ← → move and expand; Enter opens the task dialog. */
async function keyboard(fixture) {
  const ids = fixture.ids.BCN;
  await press(row(ids.root) + " .gut");
  await wait(async () => await focusedId() === ids.root, "Root focused");
  await key("ArrowDown");
  assert.equal(await focusedId(), ids.milestone);
  assert.equal(await evaluate(`document.querySelector(${js(row(ids.milestone))}).getAttribute('aria-selected')`), "true");
  await key("ArrowLeft");
  assert.equal(await evaluate(`document.querySelector(${js(row(ids.milestone))}).getAttribute('aria-expanded')`), "false");
  assert(!(await shownIds()).includes(ids.pass_child), "Collapsed children are hidden");
  await key("ArrowRight");
  assert.equal(await evaluate(`document.querySelector(${js(row(ids.milestone))}).getAttribute('aria-expanded')`), "true");
  assert.equal(await focusedId(), ids.milestone);
  await key("ArrowRight");
  assert.equal(await focusedId(), ids.pass_child, "Right on an expanded row moves to its first child");
  await key("ArrowLeft");
  assert.equal(await focusedId(), ids.milestone, "Left on a leaf moves to its parent");
  await key("ArrowUp");
  assert.equal(await focusedId(), ids.root);
  await key("Enter");
  await wait(() => modalRoot(`[data-dialog=task][data-task=${js(ids.root)}]`), "Enter opens the task dialog");
  await closeModal();
  // Alt, Meta and Ctrl with an arrow belong to the browser (Back is Alt+← and Cmd+←).
  for (const modifier of MODIFIERS) {
    const result = await evaluate(`(()=>{const e=document.querySelector(${js(row(ids.root))});e.focus();
      const k=new KeyboardEvent('keydown',{key:'ArrowLeft',bubbles:true,cancelable:true,${modifier}:true});e.dispatchEvent(k);
      return {prevented:k.defaultPrevented,expanded:e.getAttribute('aria-expanded'),focus:document.activeElement===e};})()`);
    assert.deepEqual(result, { prevented: false, expanded: "true", focus: true }, modifier + "+ArrowLeft is left to the browser");
  }
}

/** The text filter keeps the ancestors of matches, replaces the URL entry and empties with a way back. */
async function textFilter(fixture) {
  const ids = fixture.ids.BCN;
  const length = await evaluate("history.length");
  // Typing runs through the shell's queue: one task_list in flight, the keys typed meanwhile join one follow-up.
  const texts = [];
  const state = { hold: true };
  const lists = await session.interceptRequests("*/admin/api/call/task_list*", ({ postData }) => {
    texts.push(JSON.parse(postData).text ?? null);
    return state.hold ? "hold" : "continue";
  });
  await evaluate("document.querySelector('#view .tree-tools input').focus()");
  for (const letter of "lens") await cdp("Input.insertText", { text: letter });
  await wait(() => texts.length > 0, "The first filtered task_list");
  await new Promise((done) => setTimeout(done, HOLD_MS));
  assert.equal(texts.length, 1, "One task_list in flight while typing: " + js(texts));
  state.hold = false;
  await lists.release();
  await wait(async () => js(await shownIds()) === js([ids.root, ids.milestone, ids.pass_child]), "Filter shows the match and its ancestors");
  await new Promise((done) => setTimeout(done, HOLD_MS));
  assert(texts.length <= 2 && texts.at(-1) === "lens", "At most one coalesced follow-up: " + js(texts));
  await lists.remove();
  assert.equal((await query()).q, "lens");
  assert.equal(await evaluate("history.length"), length, "Typing replaces the entry");
  await session.uniqueItems();
  await cdp("Input.insertText", { text: "zzzz" });
  await wait(() => evaluate("document.querySelector('#view .empty-tree')?.innerText.includes('Nothing in BCN matches “lenszzzz”.')"), "Empty filter text");
  await evaluate("[...document.querySelectorAll('#view .empty-tree button')].find((b)=>b.innerText==='Clear the filter').click()");
  await wait(async () => (await shownIds()).includes(ids.closed_flow), "Clearing the filter shows the tree");
  assert.equal((await query()).q, undefined);
  assert.equal(await evaluate("document.querySelector('#view .tree-tools input').value"), "");
}

/** Open, All and Archived change the rows; Back and Forward restore them. */
async function views(fixture) {
  const ids = fixture.ids.BCN;
  const shown = async () => new Set(await shownIds());
  let rows = await shown();
  assert(!rows.has(ids.closed) && !rows.has(ids.answered) && !rows.has(ids.archived), "Open hides closed, answered and archived");
  await gesture("document.querySelector(\'[data-focus=\"tree-filter:all\"]\').click()");
  await wait(async () => (await shown()).has(ids.closed), "All shows the closed task");
  rows = await shown();
  assert(rows.has(ids.answered), "All shows the answered decision");
  assert.equal((await query()).filter, "all");
  assert.equal(await evaluate(`document.querySelector(${js(row(ids.answered) + " .chip")}).dataset.status`), "answered");
  assert(!(await exists(row(ids.answered) + " .need")), "An answered decision does not need input");
  assert(await evaluate(`document.querySelector(${js(row(ids.closed))}).classList.contains('closed')`));
  assert.equal(await evaluate("document.activeElement.dataset.focus"), "tree-filter:all", "Focus follows the pressed filter");
  await gesture("document.querySelector(\'[data-focus=\"tree-filter:archived\"]\').click()");
  await wait(async () => js(await shownIds()) === js([ids.archived]), "Archived shows the archived task only");
  await evaluate("history.back()");
  await wait(async () => (await shown()).has(ids.closed) && (await query()).filter === "all", "Back to All");
  await evaluate("history.back()");
  await wait(async () => !(await shown()).has(ids.closed) && (await query()).filter === undefined, "Back to Open");
  await evaluate("history.forward()");
  await wait(async () => (await shown()).has(ids.closed) && (await query()).filter === "all", "Forward to All");
}

/** Tags, Needs input and chips on tree rows (P38). */
async function tags(fixture, width) {
  const ids = fixture.ids.BCN;
  const read = (id) => evaluate(`(()=>{const e=document.querySelector(${js(row(id))});
    const v=(s)=>[...e.querySelectorAll(s)].filter((n)=>n.checkVisibility()).map((n)=>({text:n.innerText,title:n.title}));
    return {sev:v('.sev'),tag:[...e.querySelectorAll('.tag')].map((n)=>({text:n.textContent,title:n.title,shown:n.checkVisibility()})),
      who:v('.who'),need:e.querySelectorAll('.need').length,chip:e.querySelector('.chip').dataset.status};})()`);
  const defect = await read(ids.defect);
  assert.deepEqual(defect.sev.map((t) => t.text), ["High"]);
  assert.deepEqual(defect.tag.map((t) => [t.text, t.title]), [["Blocks " + ids.pass_child, "Blocks " + ids.pass_child]]);
  const many = await read(ids.blocks_many);
  const shown = ids.block_targets.slice(0, 3).join(", ");
  const more = ids.block_targets.length - 3;
  assert.deepEqual(many.tag.map((t) => [t.text, t.title]), [["Blocks " + shown + " +" + more, "Blocks " + shown + " and " + more + " more"]]);
  assert.deepEqual(many.sev.map((t) => t.text), ["Medium"]);
  const parent = await read(ids.blocks_parent);
  assert.deepEqual(parent.tag.map((t) => t.text), ["Blocks parent"]);
  assert.equal(parent.tag[0].title, "Blocks completion of its parent; no block links");
  assert.deepEqual(parent.sev.map((t) => t.text), ["Critical"]);
  const root = await read(ids.root);
  assert.deepEqual(root.who, [{ text: "H", title: "Assigned to Harbour engineer" }]);
  assert.deepEqual(many.who, [{ text: "E", title: "Assigned to Electrician" }]);
  const tagsShown = [defect, many, parent].every((r) => r.tag.every((t) => t.shown));
  assert.equal(tagsShown, width > PHONE_WIDTH, "Blocks tags are shown above 760 px only");
  for (const id of [...ids.decisions, ids.written_open, ids.many_options]) {
    const decision = await read(id);
    assert.equal(decision.need, 0, id + " omits redundant Needs input on open decision");
    assert.equal(decision.chip, "open");
  }
  assert.equal((await read(ids.closed_flow)).need, 0);
}

/** Project header and tab counts follow project_status {project}. */
async function header(fixture, api) {
  const project = fixture.projects.BCN;
  const status = await api("project_status", { project });
  const vocabulary = await evaluate("import('/admin/vocabulary.js').then((v)=>v.status)");
  const counts = ["planned", "in-progress", "blocked", "paused"].filter((k) => status.counts.states[k] > 0)
    .map((k) => status.counts.states[k] + " " + vocabulary[k].toLowerCase()).join(", ");
  const head = await evaluate(`(()=>{const v=document.querySelector('#view section[data-view=project]');
    const sub=v.querySelector('.page-head .sub');
    return {crumbs:v.querySelector('.crumbs').innerText,crumbHref:v.querySelector('.crumbs a').getAttribute('href'),
      h1:v.querySelector('h1').innerText,parts:[...sub.children].map((e)=>e.innerText),
      time:sub.querySelector('time')?.getAttribute('datetime'),
      tabs:[...v.querySelectorAll('[role=tab]')].map((t)=>({tab:t.dataset.tab,count:t.querySelector('.tabcount')?.innerText??null,
        selected:t.getAttribute('aria-selected')}))};})()`);
  assert.equal(head.h1, "BCN");
  assert.equal(head.crumbs, "All projects / BCN");
  assert.equal(head.crumbHref, "/?view=projects");
  assert.equal(head.parts[0], project);
  assert.equal(head.parts[1], "Key BCN");
  assert.equal(head.parts[2], counts);
  assert(head.parts[3].startsWith("Last change "), head.parts[3]);
  assert.equal(Date.parse(head.time), Date.parse(status.last_activity_at));
  assert(head.parts.at(-1).startsWith("Times in "), head.parts.at(-1));
  assert.deepEqual(head.tabs, [
    { tab: "tasks", count: null, selected: "true" },
    { tab: "decisions", count: String(status.counts.open_decisions), selected: "false" },
    { tab: "timeline", count: null, selected: "false" },
    { tab: "files", count: String(status.counts.artifacts), selected: "false" },
  ]);
  return status;
}

/** Waiting for your answer: "ID for {parent title}, {time}" rows that open the decision dialog (R3-4). */
async function waitingRail(fixture, status) {
  const rail = await evaluate(`(()=>{const s=document.querySelector('#view aside.rail .project-waiting');
    const more=s.querySelector('.project-waiting-more');
    return {count:s.querySelector('h3 small').innerText,more:more?{text:more.innerText,href:more.getAttribute('href')}:null,
      rows:[...s.querySelectorAll('.qrow')].map((r)=>({id:r.dataset.taskId,
      list:r.dataset.list,preview:r.dataset.preview,title:r.querySelector('.t').innerText,ctx:r.querySelector('.ctx').innerText,
      time:r.querySelector('.ctx time')?.getAttribute('datetime')}))};})()`);
  assert.equal(rail.count, String(status.counts.open_decisions));
  const expectedWaiting = status.decisions_open.slice(0, 5);
  assert.equal(rail.rows.length, expectedWaiting.length);
  if (status.counts.open_decisions > 5) {
    assert.equal(rail.more?.text, "Show " + (status.counts.open_decisions - 5) + " more in Decisions");
    const moreParams = new URL(rail.more.href, "http://127.0.0.1/").searchParams;
    assert.equal(moreParams.get("tab"), "decisions");
    assert.equal(moreParams.get("scope"), null);
  } else {
    assert.equal(rail.more, null);
  }
  for (const [index, decision] of expectedWaiting.entries()) {
    const shown = rail.rows[index];
    assert.equal(shown.id, decision.id);
    assert.equal(shown.list, "preview");
    assert.equal(shown.preview, "decision");
    assert.equal(shown.title, decision.title);
    assert(shown.ctx.startsWith(decision.id + " for " + decision.parent_title + ", "), shown.ctx);
    assert.equal(Date.parse(shown.time), Date.parse(decision.created_at));
  }
  const first = status.decisions_open[0].id;
  await press(`#view .project-waiting .qrow[data-task-id=${js(first)}]`);
  await wait(() => modalRoot(`[data-dialog=decision][data-decision=${js(first)}]`), "The rail row opens the decision dialog");
  await session.singleDialog();
  await closeModal();
}

/** Answering a branch's only open decision removes its markers within 2 s; IDs and guides stay in place. */
async function liveAnswer(fixture, api, index) {
  const project = fixture.projects.BCN;
  const branch = (await api("task_add", { project, type: "task", title: "Check the beacon housing " + index,
    status: "in-progress", author: OWNER })).id;
  const decision = (await api("task_add", { project, type: "decision", title: "Which housing seal " + index + "?",
    parent: branch, options: ["Rubber", "Silicone"], author: OWNER })).id;
  await wait(() => exists(row(decision) + ' .chip[data-status="open"]'), "The new open decision is shown");
  assert(!(await exists(row(decision) + " .need")), "Decision rows use the Open status chip without a duplicate Needs input pill");
  assert(await exists(row(branch) + " .need") || (await evaluate("innerWidth")) <= PHONE_WIDTH, "The branch needs input");
  const before = await measure();
  await api("task_answer", { project, task: decision, answer: 1, author: OWNER });
  const started = Date.now();
  for (;;) {
    const gone = !(await exists(row(decision))) && !(await exists(row(branch) + " .need"));
    if (gone) break;
    assert(Date.now() - started <= LIVE_MS, "Markers removed within 2 s");
    await new Promise((done) => setTimeout(done, POLL_MS));
  }
  const after = await measure();
  for (const r of after) {
    const old = before.find((b) => b.id === r.id);
    assert(old, r.id + " was shown before");
    near(r.idBox.left, old.idBox.left, r.id + " ID x after the answer");
    assert.deepEqual(r.guides.map((g) => g.level), old.guides.map((g) => g.level));
    r.guides.forEach((g, k) => near(g.centre, old.guides[k].centre, r.id + " guide x after the answer"));
  }
}

/** Load more appends a page; the loaded pages survive a reload (history memory). */
async function loadMore(base, load) {
  await openProject(base, load.path, {});
  const foot = () => evaluate("document.querySelector('#view .more-row').innerText");
  const first = (await shownIds()).length;
  assert(first > 0 && first < load.total, "First page " + first);
  assert.match(await foot(), new RegExp("^Load more\\s+" + first + " shown\\. Use"));
  await press("#view .more-row button");
  await wait(async () => (await shownIds()).length > first, "Load more appends rows");
  await wait(async () => /shown, all loaded\./.test(await foot()) || (await shownIds()).length > first, "Footer");
  const pages = (await stateOf()).pages;
  assert.equal(pages, 2);
  const loaded = (await shownIds()).length;
  await session.reload();
  await projectReady();
  await wait(async () => (await shownIds()).length === loaded, "The reload loads the remembered pages");
  assert.match(await foot(), new RegExp("^(Load more\\s+)?" + loaded + " shown"));
  if (loaded === load.total) assert.match(await foot(), /all loaded/);

  // Check 5: Back over a segment change lands on the remembered pages, selection and expansion.
  await press(row(load.parent) + " .disc");
  await wait(async () => !(await shownIds()).includes(load.child), "Parent collapsed");
  const target = (await shownIds()).at(-1);
  await press(row(target) + " .gut");
  await wait(async () => await focusedId() === target, "Second-page row selected");
  const rows = (await shownIds()).length;
  await gesture("document.querySelector('[data-focus=\"tree-filter:all\"]').click()");
  await wait(async () => (await query()).filter === "all" && (await shownIds()).length < rows, "All loads its first page");
  await evaluate("history.back()");
  await wait(async () => (await query()).filter === undefined && (await shownIds()).length === rows, "Back loads the remembered pages");
  assert.equal((await stateOf()).pages, 2);
  assert.equal(await evaluate(`document.querySelector(${js(row(target))}).getAttribute('aria-selected')`), "true");
  assert.equal(await evaluate(`document.querySelector(${js(row(load.parent))}).getAttribute('aria-expanded')`), "false");
  assert(!(await shownIds()).includes(load.child), "The collapsed branch stays collapsed");
}

/** Open a project page from the sidebar, through the navigation sheet below 760 px. */
async function sidebarProject(project) {
  if (await evaluate("innerWidth") <= PHONE_WIDTH) await press("#top .browse");
  await press(`#sidebar .proj-entry[data-project=${js(project)}] a`);
}

/** Expansion and selection per project come back from ui.storage on a new visit. */
async function storedState(base, fixture) {
  const ids = fixture.ids.BCN;
  const chain = ids.chain[0];
  await openProject(base, fixture.projects.BCN, {});
  await press(row(chain) + " .disc");
  await wait(async () => !(await shownIds()).includes(ids.chain[1]), "Chain collapsed");
  await press(row(ids.blocks_many) + " .gut");
  await sidebarProject(fixture.projects.ATL);
  await projectReady();
  const atl = fixture.ids.ATL.root;
  assert((await shownIds()).includes(fixture.ids.ATL.milestone), "ATL keeps its own default expansion");
  await press(row(atl) + " .disc");
  await wait(async () => !(await shownIds()).includes(fixture.ids.ATL.milestone), "ATL root collapsed");
  await sidebarProject(fixture.projects.BCN);
  await projectReady();
  assert.equal((await stateOf()).selection, undefined, "A new entry has no view memory");
  assert(!(await shownIds()).includes(ids.chain[1]), "BCN keeps its collapsed chain");
  assert((await shownIds()).includes(ids.milestone), "BCN keeps its other branches open");
  assert.equal(await evaluate(`document.querySelector(${js(row(ids.blocks_many))}).getAttribute('aria-selected')`), "true");
  await sidebarProject(fixture.projects.ATL);
  await projectReady();
  assert(!(await shownIds()).includes(fixture.ids.ATL.milestone), "ATL keeps its collapsed root");
}

/** Back and Forward restore the tab, the Files tab, the selection, the focus and the scroll position. */
async function history(base, fixture) {
  const ids = fixture.ids.BCN;
  const project = fixture.projects.BCN;
  await openProject(base, project, {});
  await evaluate(`window.scrollTo(0, ${SCROLL_Y})`);
  const target = ids.paused;
  await gesture(`document.querySelector(${js(row(target) + " .gut")}).click()`);
  await wait(async () => await focusedId() === target, "Row focused");
  const scroll = await evaluate("scrollY");
  assert(scroll > 0, "The page scrolled");
  assert.deepEqual((await stateOf()).selection, { project, id: target });
  await gesture("document.getElementById(\'project-tab-files\').click()");
  await wait(() => exists(`#project-panel[data-tab=files] [data-component=file-list][data-project=${js(project)}]`), "Files tab mounts fileList with the project scope");
  assert.equal((await query()).tab, "files");
  assert.equal(await evaluate("document.querySelector('#project-tab-files').getAttribute('aria-selected')"), "true");
  await evaluate("history.back()");
  await wait(async () => (await query()).tab === "tasks" && await exists(row(target)), "Back to Tasks");
  await wait(async () => await focusedId() === target, "Back restores the focused row");
  near(await evaluate("scrollY"), scroll, "Back restores the scroll position");
  assert.equal(await evaluate(`document.querySelector(${js(row(target))}).getAttribute('aria-selected')`), "true");
  await evaluate("history.forward()");
  await wait(() => exists("#project-panel[data-tab=files] [data-component=file-list]"), "Forward to Files");
  await gesture("document.getElementById(\'project-tab-decisions\').click()");
  await wait(async () => (await query()).tab === "decisions", "Decisions tab");
  assert.equal(await evaluate("document.activeElement.id"), "project-tab-decisions", "Focus follows the chosen tab");
  await evaluate("history.back()");
  await wait(() => exists("#project-panel[data-tab=files] [data-component=file-list]"), "Back to Files");
  await evaluate("history.back()");
  await wait(async () => (await query()).tab === "tasks" && await exists(row(target)), "Back to Tasks again");

  // Leave Tasks with a focused tab and a scroll position that Timeline must not inherit.
  await projectReady();
  await gesture(`document.getElementById('project-tab-tasks').focus(); scrollTo(0, ${SCROLL_Y});
    document.getElementById('project-tab-files').click()`);
  await projectReady();
  let held = false;
  const lists = await session.interceptRequests("*/admin/api/call/task_list", () => {
    held = true;
    return "hold";
  });
  try {
    await evaluate("history.back()");
    await wait(() => held, "Back to Tasks is waiting for task_list");
    assert.equal((await stateOf()).focus, "project-tab:tasks");
    assert((await stateOf()).scroll > 0);
    await gesture("document.getElementById('project-tab-timeline').click(); scrollTo(0, 0)");
  } finally {
    await lists.remove();
  }
  await projectReady();
  await wait(() => exists("#project-panel .timeline-event"), "Timeline loaded");
  assert.equal(await evaluate("document.activeElement.id"), "project-tab-timeline", "Back cannot reclaim focus");
  assert.equal(await evaluate("scrollY"), 0, "Back cannot scroll the new tab");
}

/** HRB has no tasks: the start panel, Create the first task and Copy import command. */
async function empty(base, fixture) {
  const project = fixture.projects.HRB;
  await openProject(base, project, {});
  const panel = await evaluate(`(()=>{const v=document.querySelector('#view section[data-view=project]');
    return {title:v.querySelector('.project-empty h2').innerText,tabs:v.querySelectorAll('[role=tab]').length,
      tree:v.querySelectorAll('[role=tree]').length,sub:[...v.querySelector('.page-head .sub').children].map((e)=>e.innerText)};})()`);
  assert.equal(panel.title, "Start this project's ledger");
  assert.equal(panel.tabs, 0);
  assert.equal(panel.tree, 0);
  assert.equal(panel.sub.length, 3, js(panel.sub));
  assert.deepEqual(panel.sub.slice(0, 2), [project, "Key HRB"]);
  await checkScreen(fixture.known);
  await press("#view .project-empty .btn.primary");
  await wait(() => modalRoot("[data-form=new-task]"), "Create the first task opens the new-task form");
  await closeModal();
  await evaluate("navigator.clipboard.writeText('')");
  await press("#view .project-empty .project-actions .btn:not(.primary)");
  await toastShows("Copied: " + IMPORT_COMMAND);
  assert.equal(await evaluate("navigator.clipboard.readText()"), IMPORT_COMMAND);
  // Without the permission the copy fails visibly and shows the command to copy by hand.
  const origin = new URL(base).origin;
  await cdp("Browser.setPermission", { origin, permission: { name: "clipboard-write" }, setting: "denied" });
  await press("#view .project-empty .project-actions .btn:not(.primary)");
  await toastShows("Could not copy (");
  assert.equal(await evaluate("document.querySelector('#toasts .copy-by-hand').innerText"), IMPORT_COMMAND);
  await grantClipboard(origin);
}

async function grantClipboard(origin) {
  await cdp("Browser.grantPermissions", { origin, permissions: ["clipboardReadWrite", "clipboardSanitizedWrite"] });
}

async function noOverflow() {
  const wide = await evaluate("({scroll:document.documentElement.scrollWidth,view:innerWidth})");
  assert(wide.scroll <= wide.view, "Horizontal overflow: " + js(wide));
}

/** Data the fixture lacks: a project with more than one page of tasks. */
async function replaceDuringRestore(base, fixture) {
  const target = row(fixture.ids.BCN.root);
  const filter = "[data-focus=workspace-task-text]";
  await navigate(base + "?view=tasks");
  await wait(() => exists(target), "Beacon root on All tasks");
  await gesture(`document.querySelector(${js(target)}).focus();
    document.querySelector('#top a[data-focus="view:timeline"]').click()`);
  await wait(() => exists("#view .timeline-event"), "Timeline loaded");
  let held = false;
  const lists = await session.interceptRequests("*/admin/api/call/task_list*", () => {
    held = true;
    return "hold";
  });
  try {
    await evaluate("history.back()");
    await wait(() => held, "First All tasks refresh held");
    assert.equal((await stateOf()).focus, "tree:" + fixture.projects.BCN + "#" + fixture.ids.BCN.root);
    await gesture(`document.querySelector(${js(filter)}).focus()`);
    await cdp("Input.insertText", { text: "Release" });
    assert.equal((await query()).wq, "Release");
  } finally {
    await lists.remove();
  }
  await wait(() => exists(target), "Filtered root rendered");
  assert(await evaluate(`document.activeElement === document.querySelector(${js(filter)})`),
    "The replaced entry cannot restore focus to the row");
}

async function seedLoad(api) {
  const load = join(directory, "LOAD");
  await mkdir(load);
  await api("project_add", { project: load, key: "LOD" });
  const ids = [];
  for (let n = 1; n <= LOAD_TASKS; n += 1) {
    ids.push((await api("task_add", { project: load, type: "task", title: "Inspect mooring ring " + n, author: OWNER })).id);
  }
  const child = (await api("task_add", { project: load, type: "sub_task", title: "Grease mooring ring 1", parent: ids[0],
    author: OWNER })).id;
  return { path: load, parent: ids[0], child, total: LOAD_TASKS + 1 };
}

try {
  await session.start();
  started = await startFixture(ori, await realpath(await mkdtemp(join(directory, "fixture-"))), []);
  const { fixture } = started;
  const base = "http://127.0.0.1:" + fixture.port + "/";
  const api = adminApi(fixture.port);
  await grantClipboard(new URL(base).origin);
  await replaceDuringRestore(base, fixture);
  const load = await seedLoad(api);
  let round = 0;
  await forEachLayout(async ({ width }) => {
    round += 1;
    await openProject(base, fixture.projects.BCN, {});
    await geometry(width);
    await roles();
    await noOverflow();
    await checkScreen(fixture.known);
    const status = await header(fixture, api);
    await tags(fixture, width);
    await selectionGuides(fixture);
    await keyboard(fixture);
    await liveAnswer(fixture, api, round);
    await geometry(width);
    await textFilter(fixture);
    await views(fixture);
    await checkScreen(fixture.known);
    await openProject(base, fixture.projects.BCN, {});
    await waitingRail(fixture, status);
    await session.previewsActivate();
    await history(base, fixture);
    await storedState(base, fixture);
    await loadMore(base, load);
    await noOverflow();
    await empty(base, fixture);
    await noOverflow();
  }, { phone: true });
  assert.deepEqual(errors, []);
  console.log("Verified the project page and task tree: geometry, selection guides, live markers, roles, keyboard, filter, Open/All/Archived, Load more, stored and remembered state, Back/Forward, header, tab counts, rail, tags, Files tab and the empty project.");
} finally {
  try {
    await session.close();
  } finally {
    await started?.stop();
    await rm(directory, { recursive: true, force: true, maxRetries: 4 });
  }
}
