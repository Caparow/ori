// Run with Node 22+ and Chrome or Chromium: node tests/check-admin-layout.mjs ./result/bin/ori
// Project page and task tree (M3a): tree geometry and markers, row selection, live marker removal, roles and
// keyboard, filter, Open/All/Archived, Load more, stored and remembered state, Back/Forward, project header and tab
// counts, the empty project, access to pending decisions, task tags and the Files tab.
import { TREE_PROBLEMS_SOURCE } from "./support/browse.mjs";
import { clearPendingFilter, dotColours, queryCollapse, returnsToRow, rovingStop } from "./support/tree-scenarios.mjs";
import assert from "node:assert/strict";
import { mkdtemp, realpath, rename, rm } from "node:fs/promises";
import { tmpdir } from "node:os";
import { join, resolve } from "node:path";
import { PHONE_VIEWPORT_WIDTH, RAIL_GAP, RAIL_NARROW_COLUMN, RAIL_NARROW_GAP, RAIL_NARROW_WIDTH, RAIL_STACK_WIDTH, STAGE_MAX_WIDTH,
  STAGE_WIDE_VIEWPORT, TOUCH_VIEWPORT_WIDTH } from "./support/design.mjs";
import { mouseClick, mousePress, pressKey } from "./support/input.mjs";
import { OWNER } from "./support/page.mjs";
import { adminApi, finishSuite, pageProgress, readRequest, clippedByAncestor, PHONE, portalSession, startFixture, registerProject, startWaitingFlow, withParkedProjects, TOUCH_HEIGHT } from "./support/portal.mjs";

const ori = resolve(process.argv[2] || "./result/bin/ori");
const STEP = 16;
const TOLERANCE = 0.5;
const PHONE_WIDTH = PHONE_VIEWPORT_WIDTH;
const TOUCH_WIDTH = TOUCH_VIEWPORT_WIDTH;
const LIVE_MS = 2000;
const POLL_MS = 50;
const SCROLL_Y = 600;
const LOAD_TASKS = 300;
const HOLD_MS = 700;
const ROW_HEIGHT = 36;
const MIN_TITLE = 120;
const TAG_LENGTH = 48;
const SHORT_HEIGHT = 420;
const MODIFIERS = Object.freeze(["altKey", "metaKey", "ctrlKey"]);
const IMPORT_COMMAND = "ori project import SNAPSHOT";
const LAYOUT_AGENT = Object.freeze({ kind: "agent", agent: "Layout surveyor", session: "layout-suite" });
const js = JSON.stringify;

const directory = await realpath(await mkdtemp(join(tmpdir(), "ori-admin-layout-")));
const session = portalSession(directory);
const { wait, evaluate, cdp, errors, forEachLayout, checkScreen, navigate, viewport } = session;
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

const key = (name) => pressKey(cdp, name, 0);
const TASK_FILTERS = "#view button[data-task-filters]";

async function selectRow(id) {
  assert(await exists(row(id)), "Row exists to select: " + id);
  await evaluate(`document.querySelector(${js(row(id))}).focus({preventScroll:true})`);
  await key(" ");
  await wait(async () => await evaluate(`document.querySelector(${js(row(id))})?.getAttribute('aria-selected')`) === "true",
    id + " selected");
}

const press = (selector) => mousePress(cdp, evaluate, wait, selector);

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
      &&v.querySelector('.project-tabs .tabcount,.project-empty'));})()`), "Project page refreshed");
  await evaluate("document.fonts.ready.then(()=>new Promise(r=>requestAnimationFrame(()=>requestAnimationFrame(()=>r(true)))))");
}

/** Geometry of the shown rows. */
function measure() {
  return evaluate(`[...document.querySelectorAll('#view [role=treeitem]')].filter((e)=>!e.hidden).map((e)=>{
    const box=(s)=>{const n=e.querySelector(s);if(!n||!n.checkVisibility())return null;const r=n.getBoundingClientRect();
      return {left:r.left,right:r.right,top:r.top,bottom:r.bottom,width:r.width,height:r.height,centre:r.left+r.width/2};};
    const idEl=e.querySelector('.id'), chipEl=e.querySelector('.chip'), rr=e.getBoundingClientRect();
    return {id:e.dataset.taskId,level:Number(e.getAttribute('aria-level')),expanded:e.getAttribute('aria-expanded'),
      selected:e.getAttribute('aria-selected'),cell:box('.cell'),disc:box('.disc'),idBox:box('.id'),titleBox:box('.title'),
      marker:box('.flow-dot'),chip:box('.chip'),need:box('.need'),main:box('.rowmain'),
      rowBox:{left:rr.left,right:rr.right},
      idClipped:(${clippedByAncestor})(idEl),
      chipClipped:(${clippedByAncestor})(chipEl),
      glyph:e.querySelector('.disc').textContent,
      colour:getComputedStyle(e).backgroundColor};})`);
}

function near(a, b, what, tol = TOLERANCE) {
  assert(Math.abs(a - b) <= tol, what + ": " + a + " vs " + b);
}

function same(values, what, tol = TOLERANCE) {
  assert(values.length > 0, what + ": no values");
  near(Math.min(...values), Math.max(...values), what, tol);
}

async function toolbarHeights(container) {
  assert(await exists(container), "Toolbar container exists: " + container);
  const controls = await evaluate(`[...document.querySelector(${js(container)})
    .querySelectorAll(".input-wrap,.seg,select,button:not(.seg button,.input-clear)")]
    .filter(e=>e.checkVisibility()).map(e=>({tag:e.tagName,cls:e.className,h:e.getBoundingClientRect().height}))`);
  assert(controls.length > 0, "Visible outer controls in " + container);
  const touch = await evaluate("innerWidth <= " + TOUCH_WIDTH);
  for (const c of controls) {
    if (touch) assert(c.h >= TOUCH_HEIGHT, container + " touch target " + c.tag + "." + c.cls + ": " + c.h);
    else near(c.h, 32, container + " control height " + c.tag + "." + c.cls, 1);
  }
}

/** Branch glyphs and leaf markers use indentation, ID, title and status align in columns. */
async function geometry(width, fixture = null) {
  const panelWidth = await evaluate("document.querySelector('#view .tree-panel')?.getBoundingClientRect().width ?? 0");
  assert(panelWidth > 0, "Tree panel rendered");
  await toolbarHeights("#view .tree-tools");
  await press(TASK_FILTERS);
  await toolbarHeights("#view .tree-subfilters");
  await press(TASK_FILTERS);
  const rows = await measure();
  assert(rows.length > 0, "Rows shown");
  assert.deepEqual(await evaluate(TREE_PROBLEMS_SOURCE), []);
  const wide = panelWidth > 480;
  const isPhone = width <= PHONE_WIDTH;
  for (const r of rows) {
    const depth = r.level - 1;
    const pd = panelWidth <= PHONE_WIDTH ? Math.min(depth, 6) : depth;
    near(r.disc.left - r.rowBox.left, 12 + pd * STEP, r.id + " indentation");
    near(r.disc.width, 16, r.id + " disclosure width");
    near(r.idBox.left - r.disc.right, wide ? 4 : 12, r.id + " ID gap");
    assert.equal(r.glyph, r.expanded === null ? "·" : r.expanded === "true" ? "▾" : "▸", r.id + " disclosure");
    assert(r.titleBox && r.titleBox.width > 0, r.id + " positive visible title width");
    assert.equal(r.idClipped, false, r.id + " ID unclipped");
    assert.equal(r.chipClipped, false, r.id + " chip unclipped");
    if (!wide) {
      assert(r.chip.top >= r.main.bottom - TOLERANCE, r.id + " chip below row 1: " + js(r));
      near(r.chip.left, r.idBox.left, r.id + " narrow chip aligned to ID left", 1);
    }
    if (isPhone && r.expanded !== null) {
      assert(r.disc.height >= 40 - TOLERANCE, r.id + " phone disc height >= 40: " + js(r.disc));
      assert(r.chip.top >= r.disc.bottom - TOLERANCE, r.id + " phone chip below 40px disc");
    }
  }
  const level1 = rows.filter((r) => r.level === 1);
  if (fixture) {
    assert(new Set(level1.map((r) => r.id.length)).size >= 2, "At least two ID lengths at level 1: " + js(level1.map((r) => r.id)));
    assert(rows.some((r) => r.id === fixture.ids.BCN.blocks_many), "blocks_many row present");
    assert(rows.some((r) => r.id === fixture.ids.BCN.chain[17]), "deep branch depth-17 row present");
  }
  for (const level of new Set(rows.map((r) => r.level))) {
    const atLevel = rows.filter((r) => r.level === level);
    same(atLevel.map((r) => r.idBox.left), "ID left at level " + level, 1);
    same(atLevel.map((r) => r.titleBox.left), "Title left at level " + level, 1);
    same(atLevel.map((r) => r.chip.left), "Chip left at level " + level, 1);
  }
  assert(rows.every((row) => row.marker), "Flow states visible in the tree");
  if (wide) same(rows.map((row) => row.chip.left), "Chip left", 1);
  if (isPhone && fixture) {
    const deep = rows.find((r) => r.id === fixture.ids.BCN.chain[17]);
    near(deep.disc.left - deep.rowBox.left, 12 + 6 * STEP, "Phone depth clamp");
    assert(deep.rowBox.right <= width + TOLERANCE, "Depth-17 phone row has zero overflow");
    const blocksTag = await evaluate(`(()=>{
      const r=document.querySelector(${js(row(fixture.ids.BCN.blocks_many))});
      const t=r?.querySelector('.tag[data-tag=blocks]');
      if(!t||!t.checkVisibility())return null;
      return {tagRight:t.getBoundingClientRect().right,rowRight:r.getBoundingClientRect().right};
    })()`);
    assert(blocksTag && blocksTag.tagRight <= blocksTag.rowRight + 1, "Long Blocks tag wraps inside phone row: " + js(blocksTag));
    const rootId = fixture.ids.BCN.root;
    const hit = await evaluate(`(()=>{
      const btn=document.querySelector(${js(row(rootId) + " button.disc")});
      if(!btn||!btn.checkVisibility())return null;
      btn.scrollIntoView({block:'center',inline:'nearest'});
      const r=btn.getBoundingClientRect();
      const leftPt={x:r.left+r.width/2-19,y:r.top+r.height/2};
      const rightPt={x:r.left+r.width/2+19,y:r.top+r.height/2};
      const id=btn.closest('[role=treeitem]').querySelector('.id').getBoundingClientRect();
      const idPt={x:id.left+2,y:id.top+id.height/2};
      return {leftHit:btn.contains(document.elementFromPoint(leftPt.x,leftPt.y)),
        rightHit:btn.contains(document.elementFromPoint(rightPt.x,rightPt.y)),leftPt,idPt};
    })()`);
    assert(hit && hit.leftHit && hit.rightHit, "Phone 40x40 button.disc hit target: " + js(hit));
    await mouseClick(cdp, hit.leftPt);
    await wait(async () => await evaluate(`document.querySelector(${js(row(rootId))})?.getAttribute('aria-expanded')`) === "false",
      "Pointer click left of root chevron collapses root");
    await mouseClick(cdp, hit.leftPt);
    await wait(async () => await evaluate(`document.querySelector(${js(row(rootId))})?.getAttribute('aria-expanded')`) === "true",
      "Pointer click left of root chevron re-expands root");
    await mouseClick(cdp, hit.idPt);
    await wait(() => modalRoot(`[data-dialog=task][data-task=${js(rootId)}]`), "First ID character opens the task");
    await closeModal();
  }
}

async function rowSelection(fixture) {
  for (const id of [fixture.ids.BCN.milestone, fixture.ids.BCN.spec]) {
    await selectRow(id);
    await evaluate("Promise.all([...document.querySelectorAll('#view .row')].flatMap(r=>r.getAnimations()).map(a=>a.finished))");
    const rows = await measure();
    const selected = rows.filter((r) => r.selected === "true");
    assert.deepEqual(selected.map((r) => r.id), [id]);
    assert.deepEqual(await evaluate(TREE_PROBLEMS_SOURCE), []);
    assert(rows.every((r) => r.id === id || r.colour !== selected[0].colour), "Highlight follows selection");
  }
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
      stops:[...tree.querySelectorAll('*')].filter((e)=>e.tabIndex>=0).map((e)=>e.outerHTML.slice(0,60)),
      visibleStops:[...tree.querySelectorAll('[role=treeitem][tabindex="0"]:not([hidden])')].length};})()`);
  assert(found.items > 0 && found.levels && found.parents && found.leaves && found.selected, js(found));
  assert.equal(found.stops.length, 1, "One tab stop in the tree: " + js(found.stops));
  assert.equal(found.visibleStops, 1, "One visible tabindex=0 row in the tree");
}

/** ↑ ↓ ← → move and expand; Space selects; Enter and whole-row click open the task dialog. */
async function keyboard(fixture) {
  const ids = fixture.ids.BCN;
  await selectRow(ids.root);
  await wait(async () => await focusedId() === ids.root, "Root focused");
  await key("ArrowDown");
  assert.equal(await focusedId(), ids.milestone);
  assert.equal(await evaluate(`document.querySelector(${js(row(ids.milestone))}).getAttribute('aria-selected')`), "true");
  await key("ArrowLeft");
  assert.equal(await evaluate(`document.querySelector(${js(row(ids.milestone))}).getAttribute('aria-expanded')`), "false");
  assert(!(await shownIds()).includes(ids.pass_child), "Collapsed children are hidden");
  assert.deepEqual(await evaluate(TREE_PROBLEMS_SOURCE), []);
  await key("ArrowRight");
  assert.equal(await evaluate(`document.querySelector(${js(row(ids.milestone))}).getAttribute('aria-expanded')`), "true");
  assert.equal(await focusedId(), ids.milestone);
  await key("ArrowRight");
  assert.equal(await focusedId(), ids.pass_child, "Right on an expanded row moves to its first child");
  // Collapsing an ancestor of the selected row keeps a visible tabindex=0 row.
  await press(row(ids.milestone) + " button.disc");
  await wait(async () => !(await shownIds()).includes(ids.pass_child), "Milestone collapsed while child selected");
  assert.equal(await evaluate("document.querySelectorAll('#view [role=tree] [role=treeitem][tabindex=\"0\"]:not([hidden])').length"), 1,
    "Visible tabindex=0 row exists after collapsing selected row's ancestor");
  await press(row(ids.milestone) + " button.disc");
  await wait(async () => (await shownIds()).includes(ids.pass_child), "Milestone re-expanded");
  await selectRow(ids.pass_child);
  await key("ArrowLeft");
  assert.equal(await focusedId(), ids.milestone, "Left on a leaf moves to its parent");
  await key("ArrowUp");
  assert.equal(await focusedId(), ids.root);
  await key("Enter");
  await wait(() => modalRoot(`[data-dialog=task][data-task=${js(ids.root)}]`), "Enter opens the task dialog");
  await closeModal();
  // Whole-row click on .title or .chip selects and opens the task dialog.
  for (const part of [" .title", " .chip"]) {
    await selectRow(ids.milestone);
    assert.equal(await focusedId(), ids.milestone);
    await press(row(ids.root) + part);
    await wait(() => modalRoot(`[data-dialog=task][data-task=${js(ids.root)}]`), "Clicking" + part + " opens the task dialog");
    const selected = row(ids.root) + '[aria-selected="true"]';
    assert(await exists(selected));
    await closeModal();
    await wait(async () => await focusedId() === ids.root && await exists(selected), "The opener remains selected");
  }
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
  const lists = await session.interceptRequests("*/api/TaskService/taskList*", ({ postData }) => {
    texts.push(readRequest(postData).text ?? null);
    return state.hold ? "hold" : "continue";
  });
  try {
    await evaluate("document.querySelector('#view .tree-tools input').focus()");
    await cdp("Input.insertText", { text: "l" });
    await wait(() => lists.held() === 1, "The initial task_list is held");
    assert.deepEqual(texts, ["l"]);
    for (const letter of "ens") await cdp("Input.insertText", { text: letter });
    await wait(async () => (await query()).q === "lens", "All four typed letters applied");
    await new Promise((done) => setTimeout(done, HOLD_MS));
    assert.equal(texts.length, 1, "One task_list in flight while typing: " + js(texts));
    state.hold = false;
    await lists.release();
    await wait(async () => js(await shownIds()) === js([ids.root, ids.milestone, ids.pass_child]), "Filter shows the match and its ancestors");
    await new Promise((done) => setTimeout(done, HOLD_MS));
    assert(texts.length <= 2 && texts.at(-1) === "lens", "At most one coalesced follow-up: " + js(texts));
    assert.deepEqual(texts, ["l", "lens"]);
  } finally {
    await lists.remove();
  }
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

/** Open, All and Archived change the rows; decisions stay absent; Back and Forward restore them. */
async function views(fixture) {
  const ids = fixture.ids.BCN;
  const allDecisions = [...ids.decisions, ids.many_options, ids.written_open, ids.duplicate_labels, ids.answered, ids.written];
  const allIds = () => evaluate("[...document.querySelectorAll('#view [role=treeitem]')].map((e)=>e.dataset.taskId)");
  const noDecisions = async (label) => {
    const present = new Set(await allIds());
    assert.deepEqual(allDecisions.filter((id) => present.has(id)), [], "Zero decisions in tree (" + label + ")");
  };
  const shown = async () => new Set(await shownIds());
  const rows = await shown();
  assert(!rows.has(ids.closed) && !rows.has(ids.answered) && !rows.has(ids.archived), "Open hides closed, answered and archived");
  await noDecisions("open");
  await gesture("document.querySelector(\'[data-focus=\"tree-filter:all\"]\').click()");
  await wait(async () => (await shown()).has(ids.closed), "All shows the closed task");
  await noDecisions("all");
  assert.equal((await query()).filter, "all");
  assert(await evaluate(`document.querySelector(${js(row(ids.closed))}).classList.contains('closed')`));
  assert.equal(await evaluate("document.activeElement.dataset.focus"), "tree-filter:all", "Focus follows the pressed filter");
  await gesture("document.querySelector(\'[data-focus=\"tree-filter:archived\"]\').click()");
  await wait(async () => js(await shownIds()) === js([ids.archived]), "Archived shows the archived task only");
  await noDecisions("archived");
  await evaluate("history.back()");
  await wait(async () => (await shown()).has(ids.closed) && (await query()).filter === "all", "Back to All");
  await evaluate("history.back()");
  await wait(async () => !(await shown()).has(ids.closed) && (await query()).filter === undefined, "Back to Open");
  await evaluate("history.forward()");
  await wait(async () => (await shown()).has(ids.closed) && (await query()).filter === "all", "Forward to All");
}

/** Tags, Needs input, leaf spacers and chips on tree rows (P38). */
async function tags(fixture) {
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
  assert.equal(tagsShown, true, "Blocks tags stay visible at every width including phone");
  for (const id of [...ids.decisions, ids.written_open, ids.many_options]) {
    assert(!(await exists(row(id))), id + " decision is excluded from the task tree");
  }
  const waitLeaf = await evaluate(`(()=>{const e=document.querySelector(${js(row(ids.wait_child))});
    return {leaf:Boolean(e?.querySelector('span.disc.leaf')),btn:Boolean(e?.querySelector('button.disc')),
      expanded:e?.hasAttribute('aria-expanded')??true};})()`);
  assert.deepEqual(waitLeaf, { leaf: true, btn: false, expanded: false },
    "wait_child keeps .disc.leaf spacer with no button.disc and no aria-expanded");
  assert.equal((await read(ids.closed_flow)).need, 0);
}

/** Project header and tab counts follow project_status {project}. */
async function header(fixture, api) {
  const project = fixture.projects.BCN;
  const status = await api("project_status", { project });
  const head = await evaluate(`(()=>{const v=document.querySelector('#view section[data-view=project]');
    const sub=v.querySelector('.page-head .sub');
    return {crumbs:v.querySelector('.crumbs').innerText,crumbHref:v.querySelector('.crumbs a').getAttribute('href'),
      h1:v.querySelector('h1').innerText,parts:[...sub.children].map((e)=>e.innerText),
      key:v.querySelector('h1').dataset.key, zone:sub.querySelector('[data-zone]').title,
      tabs:[...v.querySelectorAll('[role=tab]')].map((t)=>({tab:t.dataset.tab,count:t.querySelector('.tabcount')?.innerText??null,
        selected:t.getAttribute('aria-selected')}))};})()`);
  assert.equal(head.h1, "BCN");
  assert.equal(head.crumbs, "All projects / BCN");
  assert.equal(head.crumbHref, "/?view=projects");
  assert.equal(head.parts[0], project);
  assert.equal(head.key, "BCN");
  assert.equal(head.parts.length, 2);
  assert(head.zone.startsWith("Times in "), head.zone);
  assert.equal(head.zone, "Times in " + await evaluate("Intl.DateTimeFormat().resolvedOptions().timeZone"));
  assert.deepEqual(head.tabs, [
    { tab: "tasks", count: String(status.counts.open_tasks), selected: "true" },
    { tab: "decisions", count: String(status.counts.open_decisions), selected: "false" },
    { tab: "timeline", count: null, selected: "false" },
    { tab: "files", count: String(status.counts.artifacts), selected: "false" },
  ]);
  return status;
}

async function checkDecisionsTab(status) {
  await press("#project-tab-decisions");
  const first = status.decisions_open[0];
  const card = "#project-panel .dcard[data-task-id=" + js(first.id) + "]";
  await wait(() => exists(card), "Pending project decisions open directly from the tab");
  await press(card + " .decision-open");
  await wait(() => modalRoot(`[data-dialog=decision][data-decision=${js(first.id)}]`), "Inspect a project decision");
  await session.singleDialog();
  await closeModal();
  await press("#project-tab-tasks");
  await projectReady();
}

/** Answering a branch's only open decision removes its markers within 2 s; IDs and disclosure markers stay in place. */
async function liveAnswer(fixture, api, index) {
  const project = fixture.projects.BCN;
  const branch = (await api("task_add", { project, type: "task", title: "Check the beacon housing " + index,
    status: "in-progress", author: OWNER })).id;
  const decision = (await api("task_add", { project, type: "decision", title: "Which housing seal " + index + "?",
    parent: branch, options: ["Rubber", "Silicone"], author: OWNER })).id;
  await wait(() => exists(row(branch) + " .need"), "The branch needs input");
  assert(!(await exists(row(decision))), "The new open decision stays out of the task tree");
  const before = await measure();
  await api("task_answer", { project, task: decision, answer: 1, author: OWNER });
  const started = Date.now();
  for (;;) {
    const gone = !(await exists(row(branch) + " .need"));
    assert(Date.now() - started <= LIVE_MS, "Markers removed within 2 s");
    if (gone) break;
    await new Promise((done) => setTimeout(done, POLL_MS));
  }
  assert(await exists(row(branch)), "The answered branch remains in the tree");
  const after = await measure();
  for (const r of after) {
    const old = before.find((b) => b.id === r.id);
    assert(old, r.id + " was shown before");
    near(r.idBox.left, old.idBox.left, r.id + " ID x after the answer");
    near(r.disc.centre, old.disc.centre, r.id + " marker after the answer");
  }
}

/** Load more appends a page; the loaded pages survive a reload (history memory). */
async function loadMore(base, load, width) {
  await openProject(base, load.path, {});
  const foot = () => evaluate("document.querySelector('#view .more-row').innerText");
  const first = (await shownIds()).length;
  assert(first > 0 && first < load.total, "First page " + first);
  assert.match(await foot(), width > PHONE_WIDTH
    ? new RegExp("^Load more\\s+" + first + " shown\\. Use")
    : new RegExp("^Load more\\s+" + first + " shown\\.$"));
  await press("#view .more-row button");
  await wait(async () => (await shownIds()).length > first, "Load more appends rows");
  await wait(async () => {
    const shown = (await shownIds()).length;
    const footer = await foot();
    return new RegExp("^(Load more\\s+)?" + shown + " shown").test(footer) &&
      (shown === load.total ? footer.includes("all loaded") : footer.includes("Load more"));
  }, "Footer reflects the appended records and continuation");
  assert.deepEqual(await evaluate(TREE_PROBLEMS_SOURCE), []);
  const pages = (await stateOf()).pages;
  assert.equal(pages, 2);
  const loaded = (await shownIds()).length;
  await session.reload();
  await projectReady();
  await wait(async () => (await shownIds()).length === loaded, "The reload loads the remembered pages");
  assert.match(await foot(), new RegExp("^(Load more\\s+)?" + loaded + " shown"));
  if (loaded === load.total) assert.match(await foot(), /all loaded/);

  // Check 5: Back over a segment change lands on the remembered pages, selection and expansion.
  const onPage = new Set(await shownIds());
  const pair = load.pairs.find(({parent, child}) => onPage.has(parent) && onPage.has(child));
  assert(pair);
  await press(row(pair.parent) + " .disc");
  await wait(async () => !(await shownIds()).includes(pair.child), "Parent collapsed");
  const target = (await shownIds()).at(-1);
  await selectRow(target);
  await wait(async () => await focusedId() === target, "Second-page row selected");
  const rows = (await shownIds()).length;
  await gesture("document.querySelector('[data-focus=\"tree-filter:all\"]').click()");
  await wait(async () => (await query()).filter === "all" && (await shownIds()).length < rows, "All loads its first page");
  await evaluate("history.back()");
  await wait(async () => (await query()).filter === undefined && (await shownIds()).length === rows, "Back loads the remembered pages");
  assert.equal((await stateOf()).pages, 2);
  assert.equal(await evaluate(`document.querySelector(${js(row(target))}).getAttribute('aria-selected')`), "true");
  assert.equal(await evaluate(`document.querySelector(${js(row(pair.parent))}).getAttribute('aria-expanded')`), "false");
  assert(!(await shownIds()).includes(pair.child), "The collapsed branch stays collapsed");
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
  await selectRow(ids.blocks_many);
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
  await selectRow(target);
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
  await evaluate("new Promise(resolve=>requestAnimationFrame(()=>requestAnimationFrame(()=>resolve(true))))");
  near(await evaluate("scrollY"), scroll, "Back restores the scroll position after the timezone label settles");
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
  const lists = await session.interceptRequests("*/api/TaskService/taskList", () => {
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
  assert.equal(panel.sub.length, 2, js(panel.sub));
  assert.equal(panel.sub[0], project);
  assert.equal(await evaluate("document.querySelector('#view h1').dataset.key"), "HRB");
  await checkScreen(fixture.known);
  await press("#view .project-empty .btn.you");
  await wait(() => modalRoot("[data-form=new-task]"), "Create the first task opens the new-task form");
  await closeModal();
  await evaluate("navigator.clipboard.writeText('')");
  const copy = "#view .project-empty .project-actions button.btn:not(.you)";
  await press(copy);
  await toastShows("Copied: " + IMPORT_COMMAND);
  assert.equal(await evaluate("navigator.clipboard.readText()"), IMPORT_COMMAND);
  // Without the permission the copy fails visibly and shows the command to copy by hand.
  const origin = new URL(base).origin;
  await cdp("Browser.setPermission", { origin, permission: { name: "clipboard-write" }, setting: "denied" });
  await press(copy);
  await toastShows("Could not copy (");
  assert.equal(await evaluate("document.querySelector('#toasts .copy-by-hand').innerText"), IMPORT_COMMAND);
  await grantClipboard(origin);
}

async function fileOnlyProject(base, api, project) {
  const name = "Project handbook";
  await api("artifact_link", { project, name, location: "https://example.test/handbook", author: OWNER });
  await openProject(base, project, {});
  assert(await exists("#project-tab-files"), "A file-only project keeps the Files tab");
  await gesture("document.getElementById('project-tab-files').click()");
  await wait(() => exists(`#project-panel[data-tab=files] .file-row[data-file=${js(name)}]`), "Project file listed");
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
    document.querySelector('#sidebar a[data-focus="view:timeline"]').click()`);
  await wait(() => exists("#view .timeline-event"), "Timeline loaded");
  let held = false;
  const lists = await session.interceptRequests("*/api/TaskService/taskList*", () => {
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

async function projectSubfilters(base, fixture) {
  const ids = fixture.ids.BCN;
  await openProject(base, fixture.projects.BCN, {});
  await press(TASK_FILTERS);
  const selectVal = async (focusKey, value) => {
    const sel = `[data-focus=${js("tree-subfilter:" + focusKey)}]`;
    assert(await exists(sel), "Subfilter exists: " + sel);
    await evaluate(`(()=>{const e=document.querySelector(${js(sel)});e.value=${js(value)};e.dispatchEvent(new Event('change',{bubbles:true}));})()`);
  };
  await selectVal("ptype", "sub_task");
  await wait(async () => (await query()).ptype === "sub_task" && await exists(row(ids.root) + ".context"),
    "Type subfilter shows context ancestors");
  assert(await exists('[data-focus="tree-subfilter:ptype"]:focus'), "Focus follows the active subfilter");
  assert(await exists(TASK_FILTERS + '[aria-expanded=true]'), "Type changes keep Filters expanded");
  assert(await exists(row(ids.pass_child)), "Matching sub_task visible");
  const visibleWithContext = (await shownIds()).length;
  const footText = () => evaluate("document.querySelector('#view .more-row')?.innerText ?? ''");
  assert(await footText().then((t) => t.startsWith(visibleWithContext + " shown")),
    "Project tree footer counts visible rows including context rows: " + await footText());
  await press(row(ids.root) + " button.disc");
  await wait(async () => (await shownIds()).length < visibleWithContext, "Collapsing context root hides descendants");
  const collapsedCount = (await shownIds()).length;
  assert(await footText().then((t) => t.startsWith(collapsedCount + " shown")),
    "Footer count updates on collapse");
  const expandAll = '[data-focus="tree-subfilter:expand-all"]';
  assert.equal(await evaluate(`document.querySelector(${js(expandAll)})?.textContent`), "Expand all");
  await press(expandAll);
  await wait(async () => (await shownIds()).length === visibleWithContext, "Expand all restores visible rows");
  assert.equal(await evaluate(`document.querySelector(${js(expandAll)})?.textContent`), "Collapse all");
  await selectRow(ids.pass_child);
  await press(expandAll);
  await wait(async () => !(await shownIds()).includes(ids.pass_child), "Collapse all hides descendants");
  assert.equal(await evaluate("document.querySelectorAll('#view [role=tree] [role=treeitem][tabindex=\"0\"]:not([hidden])').length"), 1,
    "Visible tabindex=0 row exists after Collapse all");
  await press(expandAll);
  await wait(async () => (await shownIds()).includes(ids.pass_child), "Expand all re-expands");
  await press('[data-focus="tree-subfilter:clear"]');
  await wait(async () => (await query()).ptype === undefined && !(await exists(row(ids.root) + ".context")),
    "Clear resets project subfilters");
  await evaluate("history.back()");
  await wait(async () => (await query()).ptype === "sub_task" && await exists(row(ids.root) + ".context"),
    "Back restores project subfilter");
}

async function filteredReload(base, fixture, load, api) {
  const ids = fixture.ids.BCN;
  const disc = row(ids.root) + " button.disc";
  const child = row(ids.pass_child);
  const more = "#view .more-row button";
  const count = () => evaluate("document.querySelectorAll('#view [role=treeitem]').length");
  const loadBranch = async () => {
    const progress = pageProgress();
    while (!await exists(child) && await exists(more)) {
      progress(await evaluate(`[...document.querySelectorAll("#view [role=treeitem]")].map(row=>row.dataset.taskId)`));
      const before = await count();
      await press(more);
      await wait(async () => await count() > before, "Another project page rendered");
    }
    assert(await exists(child), "Lens task loaded");
    assert(await exists(disc), "Root disclosure loaded");
  };
  const search = async (text) => {
    await evaluate("document.querySelector('#view .tree-tools input').select()");
    await cdp("Input.insertText", { text });
  };
  const visible = () => wait(async () => (await query()).q === "lens" &&
    await exists(child + ":not([hidden])"), "Lens match visible");
  const clear = async (button) => {
    const filtered = await count();
    await press(button);
    await wait(async () => (await query()).q === undefined && await count() > filtered, "Unfiltered project rendered");
    await loadBranch();
    assert(await exists(child + "[hidden]"), "Clearing restores the pre-search collapse");
    assert(await exists(row(ids.root) + '[aria-expanded="false"]'));
  };

  await openProject(base, fixture.projects.BCN, {});
  await loadBranch();
  assert(await exists(child + ":not([hidden])"));
  await press(disc);
  await wait(() => exists(child + "[hidden]"), "Root collapsed before search");
  const snapshot = (await stateOf()).expanded;
  assert(Array.isArray(snapshot));
  await search("lens");
  await visible();
  await session.reload();
  await projectReady();
  await visible();
  await press(row(ids.milestone) + " button.disc");
  await wait(() => exists(child + "[hidden]"), "Filtered collapse hides the match");
  assert.deepEqual((await stateOf()).expanded, snapshot, "Filtered toggle preserves unfiltered history");
  await session.reload();
  await projectReady();
  await visible();
  await press(disc);
  await wait(() => exists(child + "[hidden]"), "Filtered root collapsed before Clear");
  await clear('[data-focus="tree-subfilter:clear"]');
  await evaluate("history.back()");
  await visible();
  assert.deepEqual((await stateOf()).expanded, snapshot, "Back preserves unfiltered history");
  await clear("#view .tree-tools .input-clear");
  await press(disc);
  await wait(() => exists(child + ":not([hidden])"), "Root reopened");

  await openProject(base, load.path, { q: "mooring ring 12" });
  assert(!await exists(more));
  await search("mooring");
  await wait(() => exists(more), "Filtered first page ready");
  const first = new Set(await shownIds());
  const [pair, other] = load.pairs.filter(({ parent, child }) => first.has(parent) && first.has(child));
  assert(pair && other, "Two complete matching branches on page one");
  const loadAll = async () => {
    // The reply byte limit can split the fixture across more than two pages.
    const progress = pageProgress();
    while (await exists(more)) {
      progress(await evaluate(`[...document.querySelectorAll("#view [role=treeitem]")].map(row=>row.dataset.taskId)`));
      const before = await count();
      await press(more);
      await wait(async () => await count() > before, "More filtered matches loaded");
    }
  };
  await queryCollapse({
    session, evaluate, wait, rows: "#view [role=treeitem]", row, exists, click: press,
    text: "mooring", editedText: "moorin", setText: search,
    branch: pair.parent, child: pair.child, other: other.parent, otherChild: other.child,
    write: () => api("task_note", { project: load.path, task: pair.child, text: "Check mooring", author: OWNER }),
    loadMore: loadAll,
  });
  await search("mooring");
  await wait(() => exists(more), "Filtered first page ready again");
  await loadAll();
  assert.equal(await count(), load.total);
  const added = load.pairs.filter(({ parent }) => !first.has(parent));
  assert(added.length, "Page two adds parents");
  for (const { parent, child } of added) {
    assert(await exists(row(parent)));
    assert(await exists(row(child) + ":not([hidden])"));
  }
  await session.reload();
  await projectReady();
  await wait(async () => await count() === load.total, "All filtered pages restored");
  const shown = new Set(await shownIds());
  for (const { parent, child } of added) {
    assert(shown.has(parent) && shown.has(child), "Restored match under " + parent);
  }
  await press('[data-focus="tree-subfilter:clear"]');
  await wait(async () => (await query()).q === undefined && await exists(more) && await count() === first.size,
    "Unfiltered first page restored");
}

async function debounceRace(base, fixture) {
  const ids = fixture.ids.BCN;
  await openProject(base, fixture.projects.BCN, {});
  const seen = [];
  const state = { holdFirst: true };
  const lists = await session.interceptRequests("*/api/TaskService/taskList*", ({ postData }) => {
    const text = readRequest(postData).text ?? null;
    seen.push(text);
    if (state.holdFirst && text === "beacon") return "hold";
    return "continue";
  });
  try {
    await evaluate("document.querySelector('#view .tree-tools input').focus()");
    await cdp("Input.insertText", { text: "beacon" });
    await wait(() => seen.includes("beacon"), "Held beacon fetch started");
    await evaluate("document.querySelector('#view .tree-tools input').select()");
    await cdp("Input.insertText", { text: "lens" });
    state.holdFirst = false;
    await lists.release();
    await wait(async () => js(await shownIds()) === js([ids.root, ids.milestone, ids.pass_child]),
      "Final lens query paints over held earlier fetch");
    await press("#view .tree-tools .input-clear");
    await wait(async () => (await query()).q === undefined && (await shownIds()).includes(ids.closed_flow),
      "Clear button resets q and restores tree");
    const countBefore = seen.length;
    await clearPendingFilter(evaluate, "#view .tree-tools input", "zzzz");
    assert(!seen.slice(countBefore).includes("zzzz"), "Clearing before debounce cancels pending zzzz fetch: " + js(seen.slice(countBefore)));
  } finally {
    await lists.remove();
  }
}

async function pageTwoIdWidth(base, api, fixture) {
  const project = fixture.projects.BCN;
  const full = await api.wire("task_list", {
    project, view: "current", exclude_decisions: true, include_status_history: true, limit: 256,
  });
  const shortRows = full.items.filter((item) => item.id.length <= 7);
  const longRows = full.items.filter((item) => item.id.length > 7);
  assert(shortRows.length > 0 && longRows.length > 0, "BCN has both <=7 and >7 char IDs");
  const maxLong = Math.max(...full.items.map((item) => item.id.length));
  const paged = await session.interceptRequests("*/api/TaskService/taskList*", ({ postData }) => {
    const body = readRequest(postData);
    if (body.project !== project) return "continue";
    const items = body.cursor === "p2-long" ? longRows : shortRows;
    const next_cursor = body.cursor === "p2-long" ? null : "p2-long";
    return { fulfill: { status: 200, headers: { "content-type": "application/json" }, body: js({ items, nextCursor: next_cursor, unavailable: [] }) } };
  });
  try {
    await openProject(base, project, {});
    const readIdCol = () => evaluate("document.querySelector('#view .tree')?.style.getPropertyValue('--id-col') ?? ''");
    assert.equal(await readIdCol(), "7ch", "Page 1 sets --id-col to 7ch");
    const idFits = id => evaluate(`(()=>{const el=document.querySelector(${js(row(id) + " .id")});
      return el.getBoundingClientRect().width>=66&&el.scrollWidth<=el.clientWidth;})()`);
    assert(await idFits(fixture.ids.BCN.root), "The short ID column is at least 66px");
    const beforeTitle = (await measure()).find((r) => r.id === fixture.ids.BCN.root).titleBox.left;
    await press("#view .more-row button");
    await wait(async () => await readIdCol() === maxLong + "ch", "Page 2 widens --id-col to " + maxLong + "ch");
    const afterRows = await measure();
    assert(await idFits(longRows.find(item => item.id.length === maxLong).id), "The longest ID is not clipped");
    const afterTitle = afterRows.find((r) => r.id === fixture.ids.BCN.root).titleBox.left;
    assert(afterTitle >= beforeTitle, "Earlier row title keeps its 66px minimum or shifts right when longer ID arrives on page 2: " + beforeTitle + " -> " + afterTitle);
    const l1 = afterRows.filter((r) => r.level === 1);
    same(l1.map((r) => r.idBox.left), "Page 1+2 ID left aligned", 1);
    same(l1.map((r) => r.titleBox.left), "Page 1+2 title left aligned", 1);
    same(l1.map((r) => r.chip.left), "Page 1+2 chip left aligned", 1);
    await session.reload();
    await projectReady();
    await wait(async () => await readIdCol() === maxLong + "ch", "Reload reproduces widened --id-col");
    const restoredTitle = (await measure()).find((r) => r.id === fixture.ids.BCN.root).titleBox.left;
    near(restoredTitle, afterTitle, "Reload reproduces earlier row title left", 1);
  } finally {
    await paged.remove();
  }
}

async function decisionProjectionAndTopLevel(base, api) {
  const proj = join(directory, "PROJ");
  await registerProject(api, proj, "PRJ");
  const root = (await api("task_add", { project: proj, type: "task", title: "Projected root task", author: OWNER })).id;
  const dec = (await api("task_add", { project: proj, type: "decision", title: "Intermediate decision?", parent: root,
    options: ["Alpha", "Beta"], author: OWNER })).id;
  const child = (await api("task_add", { project: proj, type: "sub_task", title: "Promoted child under decision", parent: dec,
    author: OWNER })).id;

  await openProject(base, proj, {});
  assert(!(await exists(row(dec))), "Decision absent from projected project tree");
  assert(await exists(row(child)), "Task under decision shown under retained ancestor");
  assert.equal(await evaluate(`document.querySelector(${js(row(child))})?.getAttribute('aria-level')`), "2",
    "Promoted child sits directly under retained root");
  assert.equal(await evaluate(`Boolean(document.querySelector(${js(row(root) + " button.disc")}))`), true,
    "Projected root has disclosure button");
  await press(row(root) + " button.disc");
  await wait(async () => !(await shownIds()).includes(child), "Collapsing projected root hides promoted child");
  await press(row(root) + " button.disc");
  await wait(async () => (await shownIds()).includes(child), "Re-expanding projected root shows promoted child");

  // Amendment 7: Top-level only suppresses disclosure buttons and aria-expanded on projected root.
  await press(TASK_FILTERS);
  await press('[data-focus="tree-subfilter:proot"]');
  await wait(async () => (await query()).proot === "1" && await exists(row(root)) && !(await exists(row(child))),
    "Top-level only shows the projected root without its child");
  const rootState = await evaluate(`(()=>{const e=document.querySelector(${js(row(root))});
    return {btn:Boolean(e?.querySelector('button.disc')),leaf:Boolean(e?.querySelector('span.disc.leaf')),
      expanded:e?.hasAttribute('aria-expanded')??true,level:e?.getAttribute('aria-level')};})()`);
  assert.deepEqual(rootState, { btn: false, leaf: true, expanded: false, level: "1" },
    "Top-level only suppresses disclosure button and aria-expanded");
  await press('[data-focus="tree-subfilter:clear"]');
  await wait(async () => (await query()).proot === undefined && await exists(row(child)),
    "Clearing Top-level only restores expansion and promoted child");
  assert.equal(await evaluate(`document.querySelector(${js(row(root))})?.getAttribute('aria-expanded')`), "true");

  // Match all three fixture IDs regardless of other projects' page counts.
  await navigate(base + "?view=tasks&wq=PRJ-");
  const group = `.workspace-task-group[data-project=${js(proj)}]`;
  await wait(() => exists(`${group} [role=treeitem][data-task-id=${js(child)}]:not([hidden])`),
    "Promoted child shown in All tasks");
  assert.deepEqual(await evaluate(`[...document.querySelectorAll(${js(group + " [role=treeitem]")})]
    .map(e=>[e.dataset.taskId,e.getAttribute('aria-level')])`), [[root, "1"], [child, "2"]],
  "All tasks promotes the child under the retained root and omits the decision");

  const closure = {};
  for (const disposition of ["completed", "rejected"]) {
    closure[disposition] = (await api("task_add", { project: proj, type: "task", title: "Closed as " + disposition, author: OWNER })).id;
    await api("task_update", { project: proj, task: closure[disposition], status: "closed", disposition, author: OWNER });
  }
  await openProject(base, proj, { filter: "all" });
  const chip = (id) => evaluate(`(()=>{const e=document.querySelector(${js(row(id) + " .chip")});const s=getComputedStyle(e);
    return {text:e.querySelector(".chip-label").innerText,status:e.dataset.status,colour:s.color,background:s.backgroundColor,glyph:e.querySelector(".chip-glyph").textContent};})()`);
  const completed = await chip(closure.completed), rejected = await chip(closure.rejected);
  assert.deepEqual([completed.text, completed.status], ["Closed", "closed"], "Completed closure reads Closed");
  assert.deepEqual([rejected.text, rejected.status], ["Rejected", "rejected"], "Rejected closure reads Rejected");
  assert.equal(rejected.glyph, "\u2715", "Rejected carries the ✕ glyph");
  assert.notEqual(rejected.colour, completed.colour, "Rejected chip colour differs from Closed");
  assert.notEqual(rejected.background, completed.background, "Rejected chip background differs from Closed");
  assert.deepEqual((await shownIds()).slice(-2), [closure.completed, closure.rejected], "Rejected closure sorts after other closed tasks");
}

async function standaloneDecisionProject(base, api, fixture) {
  const solo = join(directory, "SOLO");
  await registerProject(api, solo, "SOL");
  const dec = (await api("task_add", { project: solo, type: "decision", title: "Should SOLO enable nightly checks?",
    options: ["Yes", "No"], author: OWNER })).id;
  await openProject(base, solo, {});
  assert.equal(await evaluate("document.querySelectorAll('#view [role=tab]').length"), 4, "Tabs retained on decision-only project");
  assert.equal(await evaluate("document.querySelector('#project-tab-decisions .tabcount')?.textContent"), "1");
  assert(await exists("#view .empty-tree"), "Task tree is empty");
  assert.equal(await evaluate("document.querySelectorAll('#view [role=treeitem]').length"), 0);
  await checkScreen(fixture.known);
  await press("#project-tab-decisions");
  await wait(() => exists("#view .dcard .decision-open"), "Standalone decision appears");
  await press("#view .dcard .decision-open");
  await wait(() => modalRoot(`[data-dialog=decision][data-decision=${js(dec)}]`), "Rail opens standalone decision dialog");
  const crumb = await evaluate("document.querySelector('dialog#modal .decision-breadcrumb')?.innerText.trim() ?? ''");
  assert.equal(crumb.replace(/\s+/g, " "), "SOLO / Project decisions", "Standalone decision breadcrumb");
  await closeModal();
  await press("#project-tab-timeline");
  await wait(() => exists("#project-panel .timeline-event"), "Standalone decision appears in Timeline");
  await wait(() => exists(`#project-panel .timeline-event[data-project=${js(solo)}][data-task-id=${js(dec)}]`), "Standalone decision identity in Timeline");
  await navigate(base + "?" + new URLSearchParams({ project: solo, search: "nightly" }));
  await wait(() => modalRoot(`[data-dialog=search] [data-task-id=${js(dec)}]`), "Standalone decision appears in Search");
  await closeModal();
  await navigate(base + "?" + new URLSearchParams({ project: solo, tab: "decisions" }));
  await wait(() => exists(`#view .dcard[data-task-id=${js(dec)}]`), "Standalone decision appears in Decisions tab");
  await press(`#view .dcard[data-task-id=${js(dec)}] [data-option="1"]`);
  await press(`#view .dcard[data-task-id=${js(dec)}] button[type=submit]`);
  await toastShows('Recorded "Yes" for ' + dec + ".");
}

async function seedLoad(api) {
  const load = join(directory, "LOAD");
  await registerProject(api, load, "LOD");
  const pairs = [];
  for (let n = 1; n <= LOAD_TASKS / 2; n += 1) {
    const parent = (await api("task_add", { project: load, type: "task", title: "Inspect mooring ring " + n, author: OWNER })).id;
    const child = (await api("task_add", { project: load, type: "sub_task", title: "Grease mooring ring " + n,
      parent, author: OWNER })).id;
    pairs.push({ parent, child });
  }
  return { path: load, pairs, total: LOAD_TASKS, ...pairs[0] };
}

async function checkTabOrder(params, width, height) {
  await viewport(width, height);
  const order = `[...document.querySelectorAll("#view :is(a[href],button,input,select,textarea,summary,[role=treeitem])")]
    .filter(node=>node.tabIndex>=0&&!node.disabled&&node.checkVisibility())`;
  const count = await evaluate(`(async()=>{
    await new Promise(resolve=>requestAnimationFrame(()=>requestAnimationFrame(resolve)));
    const controls=${order};
    controls[0].focus();
    return controls.length;
  })()`);
  const context = js({params, width, height});
  for (const modifiers of [0, 8]) {
    for (let index = 0; index < count; index++) {
      const miss = await evaluate(`(()=>{
        const active=document.activeElement, box=active.getBoundingClientRect();
        const visibleTop=Math.max(box.top,0), visibleBottom=Math.min(box.bottom,innerHeight);
        const hit=visibleBottom>visibleTop?document.elementFromPoint(box.x+box.width/2,(visibleTop+visibleBottom)/2):null;
        if(active===${order}[${modifiers ? count - 1 - index : index}] && active.contains(hit)) return null;
        return [active.tagName,active.className,active.innerText.slice(0,32),box.top,box.bottom,hit?.className];
      })()`);
      assert.equal(miss, null, context + " Tab " + js({modifiers,index,count,miss}));
      if (index === count - 1) break;
      await pressKey(cdp, "Tab", modifiers);
    }
  }
}

async function responsiveBrowse(base, fixture) {
  const project = fixture.projects.BCN;
  for (const [params, selector] of [
    [{}, ".metric"], [{ view: "decisions" }, ".dcard"], [{ view: "timeline" }, ".timeline-event"],
    [{ view: "tasks" }, ".row"], [{ view: "flows" }, ".qrow"], [{ view: "projects" }, ".workspace-project-row"],
    [{ project }, ".row"], [{ project, tab: "files" }, ".file-row"],
    [{ project, tab: "decisions" }, ".dcard"], [{ project, tab: "timeline" }, ".timeline-event"],
  ]) {
    await navigate(base + "?" + new URLSearchParams(params));
    await wait(() => exists("#view " + selector), "Ready " + selector);
    for (const width of [1440, 961, 820, 390, 320]) await checkTabOrder(params, width, width === 961 ? 820 : 650);
    for (const width of [320, 479, 480, 481, 759, 760, 761, 959, 960, 961, 1024, 1159, 1160, 1161, 1600]) {
      await viewport(width, 520);
      const result = await evaluate(`(async()=>{
        await new Promise(resolve=>requestAnimationFrame(resolve));
        const rect=selector=>document.querySelector(selector)?.getBoundingClientRect();
        const rail=rect("aside.rail"),main=rect(".cols>:first-child"),stage=rect("#view .page-head");
        const problems=[];
        if (document.documentElement.scrollWidth>innerWidth) problems.push("page overflow");
        for (const row of document.querySelectorAll("#view :is(.row,.qrow,.dcard,.file-row,.workspace-project-row,.timeline-event,.metric)")) {
          if (!row.checkVisibility()) continue;
          const label=row.querySelector('.title,.t');
          if (row.scrollWidth>row.clientWidth+1 || (label && label.getBoundingClientRect().width<32)) problems.push(row.innerText.slice(0,60));
        }
        const wide=innerWidth>${RAIL_NARROW_WIDTH};
        const railWidth=wide?parseFloat(getComputedStyle(document.documentElement).getPropertyValue("--rail")):${RAIL_NARROW_COLUMN};
        if (rail && innerWidth<=${RAIL_STACK_WIDTH} && rail.top<main.bottom) problems.push("stack");
        if (rail && innerWidth>${RAIL_STACK_WIDTH} && (rail.width!==railWidth||rail.left-main.right!==(wide?${RAIL_GAP}:${RAIL_NARROW_GAP}))) problems.push("rail");
        const create=rect('#project-new-task');
        if (create && Math.abs(create.right-stage.right)>1) problems.push("New task");
        if (innerWidth===${STAGE_WIDE_VIEWPORT} && stage.width!==${STAGE_MAX_WIDTH}) problems.push("stage");
        return problems;
      })()`);
      assert.deepEqual(result, [], js({ width, params, result: result.slice(0, 5) }));
    }
  }
}

/** Navigation, resize, focus and live-refresh helpers shared by the browse regression scenarios. */
function browseHelpers(base, api, project) {
  const resize = async (width) => {
    await viewport(width, 650);
    await evaluate("new Promise(resolve=>requestAnimationFrame(()=>requestAnimationFrame(()=>resolve(true))))");
  };
  const show = async (params, selector) => {
    await navigate(base + "?" + new URLSearchParams(params));
    await wait(() => exists(selector), selector);
  };
  const focusIs = selector => wait(() => evaluate("document.activeElement.matches(" + js(selector) + ")"), selector + " focused");
  const refresh = async (selector, match = "") => {
    const identity = `(e=>[e.dataset.focus,e.closest("[data-project]")?.dataset.project,e.closest("[data-task-id]")?.dataset.taskId])`;
    const before = await evaluate(`(()=>{const e=document.querySelector(${js(selector)});e.focus();return ${identity}(e)})()`);
    const previous = await evaluate("document.querySelector('#sidebar [data-focus=\"view:tasks\"]').textContent");
    const added = await api("task_add", { project, type: "task", author: OWNER, title: match + " Refresh " + selector });
    await wait(() => evaluate("document.querySelector('#sidebar [data-focus=\"view:tasks\"]').textContent !== " + js(previous)), "Live counts");
    if (match) await wait(() => exists(row(added.id)), "Tree refreshed");
    else if (await exists(".timeline-mini")) {
      await wait(() => exists(".timeline-mini[data-task-id=" + js(added.id) + "]"), "Rail refreshed");
    }
    await focusIs(selector);
    assert.deepEqual(await evaluate(identity + "(document.activeElement)"), before, selector + " retains owner, item and action");
  };
  const visibleTab = () => wait(() => evaluate(`(()=>{
    const tab=document.querySelector('.project-tabs [aria-selected=true]');
    const r=tab.getBoundingClientRect(), box=tab.parentElement.getBoundingClientRect(), bar=tab.closest(".project-tabs"), fade=parseFloat(getComputedStyle(tab.parentElement).getPropertyValue("--tab-fade"));
    return r.left>=box.left+(bar.hasAttribute("data-earlier")?fade:0)-1 && r.right<=box.right-(bar.hasAttribute("data-later")?fade:0)+1 && tab.contains(document.elementFromPoint(r.x+r.width/2,r.y+r.height/2));
  })()`), "Complete active tab in view");
  return { resize, show, focusIs, refresh, visibleTab };
}

/** The Files tab: the active tab stays in view, arrows move between tabs, focus survives live revision refreshes. */
async function browseFilesTab({ resize, show, focusIs, refresh, visibleTab }, api, fixture, project) {
  await resize(390);
  await show({project, tab: "files"}, ".file-row");
  await visibleTab();
  for (const width of [1440, 320]) {
    await resize(width);
    await visibleTab();
  }
  await evaluate("document.querySelector('#project-tab-files').focus()");
  for (const direction of ["ArrowLeft", "ArrowRight"]) {
    await key(direction);
    await focusIs(direction === "ArrowLeft" ? "#project-tab-timeline" : "#project-tab-files");
    await visibleTab();
  }
  const revision = ".file-row:has(details) [data-revision]";
  await wait(() => exists(revision), "Revision history");
  await evaluate("document.querySelector(" + js(revision) + ").click()");
  await press(".file-row .file-actions:not([hidden]) summary");
  await wait(() => exists(".file-revision"), "Revisions loaded");
  await refresh(revision);
  const stored = fixture.artifacts.stored;
  const file = ".file-row[data-file=" + js(stored.name) + "]";
  for (const role of ["summary", ".file-name", ".file-owner button", ".file-actions > a", ".file-revision a"]) {
    const selector = file + " " + role;
    const name = await evaluate(`(()=>{const a=document.querySelector(${js(selector)});a.focus();return a.innerText})()`);
    const metadata = { project, task:stored.task, name:stored.name };
    const before = await api("artifact_show", { ...metadata, versions:true });
    const next = await api("artifact_add", { ...metadata, filename:stored.name, author:OWNER,
      if_revision:before.revision, bytes_base64:Buffer.from(role).toString("base64") });
    await wait(() => exists(file + " [data-revision=" + js(String(next.revision)) + "]"), "Latest revision");
    await wait(() => exists(file + " details[open] .file-revision"), "Revision history refreshed");
    const history = await evaluate(`[...document.querySelectorAll(${js(file + " details[open] .file-revision a")})].map(a=>a.textContent)`);
    assert.deepEqual(history, ["Download r" + next.revision, ...before.versions.map(v => "Download r" + v.revision)]);
    await focusIs(selector);
    if (role !== "summary") assert.equal(await evaluate("document.activeElement.innerText"), name);
  }

  await evaluate("window.scrollTo(0,0)");
  await visibleTab();
  assert(await exists(".file-row:has([aria-expanded=true]) details[open] .file-revision"));
  await press(".browse");
  await refresh("#sidebar .proj");
  await key("Escape");
}

/** The same task under two projects: budget owners, focus after live refresh, rail links and metric links. */
async function browseSharedTask({ resize, show, focusIs, refresh }, api, fixture) {
  const { BCN: project, ATL, ATL2 } = fixture.projects;
  const task = fixture.ids.ATL.root;
  const { title } = await api("task_show", { project: ATL, task });
  await api("task_update", { project: ATL2, task, title, author: OWNER });
  await api("flow_start", { project: ATL2, task, author: OWNER });
  await api("flow_pause", { project: ATL2, task, checkpoint: "same", author: OWNER });
  for (const width of [1440, 390]) {
    await resize(width);
    await show({ view: "needs" }, ".rail-budget");
    const labels = await evaluate(`[...document.querySelectorAll('.rail-budget[data-task-id="${task}"]')].map(row=>row.innerText)`);
    assert.equal(new Set(labels).size, 2);
    for (const path of [ATL, ATL2]) {
      const selector = '.rail-budget[data-project=' + js(path) + '][data-task-id=' + js(task) + ']';
      await press(selector);
      await wait(() => modalRoot("[data-dialog=task]"), "Budget owner");
      assert.equal((await query()).tproject, path);
      await key("Escape");
      await focusIs(selector);
    }
    await refresh(".rail-budget");
    for (const group of ["blocked", "waiting", "in-progress"]) await refresh(".queue [data-group=" + group + "] .qrow");
    await refresh(".decision-state button");
    await show({view:"tasks", wq:title}, ".workspace-open-project");
    for (const path of [ATL, ATL2]) {
      const group = '.workspace-task-group[data-project=' + js(path) + '] ';
      await refresh(group + '.row[data-task-id=' + js(task) + ']', title);
      await refresh(group + '.workspace-open-project', title);
    }
    await show({view:"decisions",scope:"answered"}, ".decision-answer + button");
    const reopen = ".decision-answer + button";
    const owner = await evaluate(`(()=>{const button=document.querySelector(${js(reopen)});button.focus();return button.closest(".dcard").dataset.taskId})()`);
    const question = await api("task_add", { project, type:"decision", author:OWNER, title:"Refresh answered cards", options:["Yes","No"] });
    await api("task_answer", {project, task:question.id, answer:1, author:OWNER});
    await wait(() => exists('.dcard[data-task-id=' + js(question.id) + '] .decision-answer'), "Newly answered card");
    await focusIs('.dcard[data-task-id=' + js(owner) + '] ' + reopen);

    for (const from of [{ view: "needs" }, { project, tab: "tasks" }]) {
      for (const destination of ["timeline", "flows"]) {
        const link = '[data-focus="rail:' + destination + '"]';
        await show(from, link);
        if (from.project) await projectReady();
        await press(link);
        await focusIs(from.project && destination === "timeline" ? "#project-tab-timeline" : "#view h1");
        assert.equal(await evaluate("scrollY"), 0);
      }
    }
    for (const tone of ["blocked","you","waiting","active"]) {
      const link = ".metric[data-tone=" + tone + "] a";
      await show({ view:"needs" }, link);
      await press(link);
      await focusIs("#view h1");
      await evaluate("history.back()");
      await focusIs(link);
    }
  }
}

/** Deep rows that carry long wait keys keep their title, chip and marker readable at every width. */
async function browseDenseRows({ resize, show }, api, fixture, project) {
  const dense = [];
  for (const depth of [5, 6, 7]) {
    const finding = (await api("task_add", { project, parent:fixture.ids.BCN.chain[depth - 1], type:"defect", author:OWNER,
      title:"Dense level " + depth, severity:"critical", blocking:true, assignee:"Maintainer", evidence:"Review required" })).id;
    await api("task_add", { project, parent:finding, type:"task", title:"Child", author:OWNER });
    await startWaitingFlow(api, { project, task: finding, author: OWNER }, { reason: "Await proof", wait_key: "long-owner-wait-key".repeat(3) + depth });
    dense.push(finding);
  }
  for (const params of [{view:"tasks", wtype:"defect"}, {project}]) {
    await show(params, row(dense.at(-1)));
    await evaluate("for(const d of document.querySelectorAll('.row[aria-expanded=false] .disc'))d.click()");
    for (const width of [1055, 1056, 1070, 1390, 1391, 1440, 961, 820, 390, 320]) {
      await resize(width);
      assert.deepEqual(await evaluate(TREE_PROBLEMS_SOURCE), []);
      for (const [index,id] of dense.entries()) {
        const result = await evaluate(`(()=>{const r=document.querySelector(${js(row(id))});
          const title=r.querySelector(".title");
          return [r.ariaLevel,title.clientWidth,title.scrollWidth,r.scrollWidth-r.clientWidth,!!r.querySelector(".flow-dot[data-state=waiting]") && r.ariaDescription.includes("long-owner-wait-key".repeat(3))];
        })()`);
        assert(+result[0] === index+6 && result[1] > 0 && result[1] >= result[2]-1 && result[3] <= 1 && result[4],
          js({params,width,id,result}));
      }
    }
  }
}

/** A 34-level branch and a long registered project name stay readable without overflow. */
async function browseDeepBranchAndLongNames({ resize, show }, api, fixture, project) {
  let parent = fixture.ids.BCN.chain.at(-1);
  for (let i = 18; i <= 34; i++) {
    parent = (await api("task_add", { project, parent, type:"task", title:"Deep branch " + i, author:OWNER })).id;
  }
  await startWaitingFlow(api, { project, task: parent, author: OWNER }, { reason: "Waiting for review", wait_key: "LongStatus".repeat(6) });
  const long = join(directory, "unicodetest".repeat(12));
  await registerProject(api, long, "BCN");
  await api("task_add", { project:long, type:"task", title:"Long registered name", author:OWNER });
  await show({ project }, row(parent));
  await evaluate("for(const d of document.querySelectorAll('.row[aria-expanded=false] .disc'))d.click()");
  for (const width of [1440, 1160, 961, 820, 390, 320]) {
    await resize(width);
    assert.deepEqual(await evaluate(TREE_PROBLEMS_SOURCE), []);
    const deepest = await evaluate(`(()=>{const r=document.querySelector(${js(row(parent))});
      const box=s=>r.querySelector(s).getBoundingClientRect(), t=box('.title'), c=box('.chip'), f=box('.flow-dot');
      return [r.ariaLevel,t.width,r.scrollWidth-r.clientWidth,(t.right<=c.left||t.bottom<=c.top) && (f.right<=t.left||f.bottom<=t.top) && r.ariaDescription.endsWith("LongStatus".repeat(6))]})()`);
    assert(+deepest[0]>=34 && deepest[1]>0 && deepest[2]<=1 && deepest[3], js({width,deepest}));
  }
  for (const [params, target] of [[{view:"projects"}, ".workspace-project-name .id"], [{project:long}, ".project-path"], [{view:"tasks", wq:"Long registered name"}, ".workspace-group-head b"]]) {
    await show(params, target);
    for (const width of [1440, 961, 820, 390, 320]) {
      await resize(width);
      await noOverflow();
      if (params.view === "tasks") {
        assert(await evaluate(`[...document.querySelectorAll(${js(target)})].some(b=>b.innerText.includes("unicodetest")&&
          b.scrollWidth<=b.clientWidth+1&&b.closest(".workspace-group-head").scrollWidth<=b.closest(".workspace-group-head").clientWidth+1)`),
        "The long project name wraps in its header at " + width);
        assert.deepEqual(await evaluate(TREE_PROBLEMS_SOURCE), []);
      } else assert(await evaluate(`[...document.querySelectorAll(${js(target)})].some(el=>
        el.innerText===${js(long)} && el.scrollWidth<=el.clientWidth+1)`), target + " path readable at " + width);
    }
  }
}

async function browseRegressions(base, api, fixture) {
  const project = fixture.projects.BCN;
  const helpers = browseHelpers(base, api, project);
  await browseFilesTab(helpers, api, fixture, project);
  await browseSharedTask(helpers, api, fixture);
  await browseDenseRows(helpers, api, fixture, project);
  await browseDeepBranchAndLongNames(helpers, api, fixture, project);
}

/**
 * Two 48-character tags: a tree row keeps one line and the title floor, and a chip too long for its box shortens
 * the name while the remove mark and the count stay inside it.
 */
async function longTags(base, api, fixture) {
  const project = fixture.projects.BCN;
  const long = ["0", "1"].map((head) => head + "-long-tag".repeat(6).slice(0, TAG_LENGTH - 1));
  const tags = [...long, "a", ...Array.from({ length: 13 }, (_, i) => "t" + String(i).padStart(2, "0"))];
  const { id } = await api("task_add", { project, type: "task", author: OWNER, tags,
    title: "Tagged task whose title has to share its line with the trailing badges" });
  const chip = (scope) => scope + ` [data-task-tag=${js(long[0])}]`;
  /** The mark after the tag name, measured on its text, so that a clipped mark reads as outside the chip. */
  const suffixShown = async (selector, mark, shortened, where) => {
    const m = await wait(() => evaluate(`(()=>{const e=document.querySelector(${js(selector)});if(!e||!e.checkVisibility())return null;
      const walk=document.createTreeWalker(e,NodeFilter.SHOW_TEXT);let node,last;while((node=walk.nextNode()))last=node;
      const range=document.createRange();range.selectNodeContents(last);
      const name=e.querySelector('.task-tag-name')??e;
      const font=(n)=>{const s=getComputedStyle(n);return [s.fontWeight,s.fontSize,s.fontFamily].join();};
      return {inherits:[...e.querySelectorAll('span')].every((n)=>font(n)===font(e)),text:last.textContent,mark:range.getBoundingClientRect().right,right:e.getBoundingClientRect().right,
        height:e.getBoundingClientRect().height,cut:name.scrollWidth>name.clientWidth};})()`), selector);
    assert(m.text.includes(mark), where + " mark: " + js(m));
    assert(m.inherits, where + " chip parts keep the chip font: " + js(m));
    assert(m.mark <= m.right, where + " mark inside the chip: " + js(m));
    if (shortened) assert(m.cut, where + " name is shortened: " + js(m));
    return m;
  };
  for (const [width, height] of [[1280, 800], PHONE]) {
    await viewport(width, height);
    for (const params of [{ project, tab: "tasks" }, { view: "tasks", wq: "Tagged task whose title" }]) {
      await navigate(base + "?" + new URLSearchParams(params));
      const selector = row(id);
      await wait(() => exists(selector), "Long-tag row");
      const m = await evaluate(`(()=>{const r=document.querySelector(${js(selector)});const more=r.querySelector('.task-tag-more');
        return {height:r.getBoundingClientRect().height,overflow:r.scrollWidth-r.clientWidth,
          page:document.documentElement.scrollWidth-document.documentElement.clientWidth,
          title:r.querySelector('.title').getBoundingClientRect().width,more:more.innerText,shown:more.checkVisibility()};})()`);
      const where = width + " " + js(params) + " " + js(m);
      assert.deepEqual([m.more, m.shown], ["+14", true], "Remaining tag count " + where);
      assert(m.title >= MIN_TITLE - TOLERANCE, "Title floor " + where);
      assert(m.overflow <= 0 && m.page <= 0, "No horizontal overflow " + where);
      if (width !== PHONE[0]) near(m.height, ROW_HEIGHT, "One-line row " + where);
    }
    await navigate(base + "?" + new URLSearchParams({ project, tab: "tasks" }));
    await press(TASK_FILTERS);
    await press("#view .tag-filter");
    await suffixShown(chip(".tag-popover"), "(1)", true, width + " popover");
    await navigate(base + "?" + new URLSearchParams({ project, search: "" }));
    await press('dialog#modal [data-focus="search-stag"]');
    await suffixShown(chip("dialog#modal .search-facet"), "(1)", width === PHONE[0], width + " search facet");
    await navigate(base + "?" + new URLSearchParams({ project, tab: "tasks", tproject: project, task: id, dtab: "work" }));
    await press('dialog#modal [data-action="e"]');
    const editor = "dialog#modal [data-form=edit] .tag-input";
    const m = await suffixShown(chip(editor), "×", width === PHONE[0], width + " edit form");
    if (width === PHONE[0]) {
      const fit = await evaluate(`(()=>{const box=document.querySelector(${js(editor)});
        const size=(tag)=>{const r=box.querySelector('[data-task-tag='+JSON.stringify(tag)+']').getBoundingClientRect();return [r.width,r.height,r.right];};
        return {short:size("a"),long:size(${js(long[0])}),right:box.getBoundingClientRect().right};})()`);
      assert(m.height >= TOUCH_HEIGHT && fit.short[0] >= TOUCH_HEIGHT && fit.short[1] >= TOUCH_HEIGHT, "Remove targets " + js(fit));
      assert(fit.long[2] <= fit.right, "Long chip inside the tag input " + js(fit));
    }
  }
}

/**
 * With more tags than fit, the Tag popover stays beside its chip, inside the viewport, and scrolls its list; the chip
 * still closes it (W19), and on a phone its controls keep the touch height (W13).
 */
async function tagPopoverPlacement(base, api, fixture) {
  const project = fixture.projects.BCN;
  const two = (i) => String(i).padStart(2, "0");
  const longName = (i) => ("p" + two(i) + "-long-tag".repeat(6)).slice(0, TAG_LENGTH);
  const tags = Array.from({ length: 20 }, (_, i) => longName(i)).concat(Array.from({ length: 12 }, (_, i) => "q" + two(i)));
  const tagged = [];
  for (const half of [tags.slice(0, 16), tags.slice(16)]) {
    tagged.push((await api("task_add", { project, type: "task", author: OWNER, tags: half, title: "Carries many tags" })).id);
  }
  const POPOVER = "#view .tag-popover";
  const CHIP = "#view .tag-filter";
  const open = () => evaluate(`document.querySelector(${js(POPOVER)}).matches(":popover-open")`);
  // The selection reloads the page behind the popover, which can move the chip.
  const measure = () => evaluate(`(async()=>{await new Promise(requestAnimationFrame);
    const box=(e)=>{const r=e.getBoundingClientRect();return {left:r.left,right:r.right,top:r.top,bottom:r.bottom,height:r.height};};
    const p=document.querySelector(${js(POPOVER)});
    return {popover:box(p),chip:box(document.querySelector(${js(CHIP)})),width:document.documentElement.clientWidth,
      height:innerHeight,scroll:p.scrollHeight,client:p.clientHeight,overflow:getComputedStyle(p).overflowY,
      sideways:p.scrollWidth-p.clientWidth,
      controls:[...p.querySelectorAll("button,input")].filter((e)=>e.checkVisibility()).map((e)=>[e.textContent||e.type,box(e).height])};})()`);
  for (const [width, height] of [PHONE, [1280, 800]]) {
    await viewport(width, height);
    for (const params of [{ project, tab: "tasks" }, { view: "tasks" }]) {
      await navigate(base + "?" + new URLSearchParams(params));
      await wait(() => exists(CHIP), "Tag chip");
      await press(TASK_FILTERS);
      await press(CHIP);
      await wait(() => exists(POPOVER + " .task-tag"), "Tag list");
      const placed = async (what) => {
        const m = await measure();
        const where = width + " " + what + " " + js(params) + " " + js({ ...m, controls: m.controls.length });
        assert(m.popover.top >= m.chip.bottom || m.popover.bottom <= m.chip.top, "Popover clear of the Tag chip " + where);
        assert(m.popover.left >= 0 && m.popover.right <= m.width, "Popover inside the viewport " + where);
        assert(m.popover.top >= 0 && m.popover.bottom <= m.height, "Popover inside the viewport height " + where);
        assert(m.scroll > m.client && m.overflow === "auto" && m.sideways <= 0, "Popover scrolls its list " + where);
        if (width === PHONE[0]) {
          assert(m.controls.every(([, h]) => h >= TOUCH_HEIGHT - TOLERANCE), "Popover touch targets " + js(m.controls));
        }
        return where;
      };
      await placed("opened");
      // Choosing a tag shows Clear.
      await press(POPOVER + " [data-task-tag=q00]");
      await wait(() => evaluate(`!document.querySelector(${js(POPOVER + " .link-btn")}).hidden`), "Clear");
      await wait(() => evaluate(`(()=>{
        const ids=[...document.querySelectorAll("#view [role=treeitem]")].map(e=>e.dataset.taskId);
        return ids.includes(${js(tagged[1])}) && !ids.includes(${js(tagged[0])});
      })()`), "Only the task carrying q00 remains");
      const where = await placed("after a selection");
      assert(await evaluate(`(()=>{const p=document.querySelector(${js(POPOVER)});p.scrollTop=p.scrollHeight;
        const last=[...p.querySelectorAll(".task-tag")].at(-1).getBoundingClientRect(),r=p.getBoundingClientRect();
        return last.top>=r.top&&last.bottom<=r.bottom})()`), "The last tag scrolls into the popover " + where);
      assert(await open(), "Popover open before the chip click " + where);
      await press(CHIP);
      await wait(async () => !await open(), "The Tag chip closes the popover " + where);
    }
  }
  // A chip with little room below it: the popover takes the taller side. A click from script leaves the page unscrolled.
  await viewport(PHONE[0], SHORT_HEIGHT);
  await navigate(base + "?" + new URLSearchParams({ project, tab: "tasks" }));
  await wait(() => exists(CHIP), "Tag chip");
  await press(TASK_FILTERS);
  await evaluate(`document.querySelector(${js(CHIP)}).click()`);
  await wait(() => exists(POPOVER + " .task-tag"), "Tag list");
  const low = await measure();
  assert(SHORT_HEIGHT - low.chip.bottom < low.chip.top, "The chip sits low " + js(low.chip));
  assert(low.popover.bottom <= low.chip.top && low.popover.top >= 0, "Popover above a low chip " + js(low.popover));
  assert(low.client >= 3 * TOUCH_HEIGHT, "Popover tall enough to use " + js(low.popover));
}

const PANEL_TARGETS = Object.freeze([479, 480, 481, 759, 760, 761]);
const SCAN_FROM = 300;
const SCAN_TO = 1500;

/** The tree panel at each width around its two container breakpoints, in both scopes. */
async function panelBreakpoints(base, fixture) {
  for (const [params, panel] of [[{ project: fixture.projects.BCN, tab: "tasks" }, ".tree-panel"],
    [{ view: "tasks" }, ".workspace-tasks-panel"]]) {
    await navigate(base + "?" + new URLSearchParams(params));
    await wait(() => exists("#view [role=treeitem]"), "Tree rows");
    const missing = new Set(PANEL_TARGETS);
    for (let width = SCAN_FROM; width <= SCAN_TO && missing.size; width += 1) {
      await viewport(width, 900);
      const panelWidth = await evaluate(`Math.round(document.querySelector(${js(panel)}).clientWidth)`);
      if (!missing.has(panelWidth)) continue;
      missing.delete(panelWidth);
      assert.deepEqual(await evaluate(TREE_PROBLEMS_SOURCE), [], panel + " " + panelWidth + " at viewport " + width);
    }
    assert.equal(missing.size, 0, "Panel widths not reached: " + [...missing]);
  }
}

const WORKSPACE_ROW_WIDTHS = Object.freeze([320, 390, 519, 520, 521, 639, 640, 641, 759, 760, 761, 959, 960, 1019, 1020, 1021, 1440]);
const LONG_WAIT_KEY = "approval-key-".repeat(5);

/** Flow rows (long key, multi-line reason) and project rows at the widths around every breakpoint of both lists. */
async function workspaceRows(base, api, fixture) {
  const project = fixture.projects.BCN;
  const task = (await api("task_add", { project, type: "task", title: "Flow row with a long wait key", author: OWNER })).id;
  const reason = "First line of a long reason\nSecond line with more words. ".repeat(6);
  await startWaitingFlow(api, { project, task, author: LAYOUT_AGENT }, { reason, wait_key: LONG_WAIT_KEY });
  const near = (a, b, what, width) => assert(Math.abs(a - b) <= 1, what + " at " + width + ": " + a + " vs " + b);
  await navigate(base + "?" + new URLSearchParams({ view: "flows", fstate: "all" }));
  const row = '.qrow[data-task-id="' + task + '"]';
  await wait(() => exists(row), "Flow row");
  for (const width of WORKSPACE_ROW_WIDTHS) {
    await viewport(width, 900);
    const m = await evaluate(`(()=>{const q=document.querySelector(${js(row)}),box=(e)=>{const b=e.getBoundingClientRect();return {left:b.left,right:b.right,top:b.top,bottom:b.bottom,width:b.width,height:b.height}};
      const pill=q.querySelector(".fstate"),text=pill.querySelector(":scope>span"),detail=q.querySelector(".workspace-flow-detail"),project=q.querySelector(".workspace-flow-project");
      const style=getComputedStyle(q),budget=q.querySelector(".workspace-flow-budget"),ctx=q.querySelector(".ctx");
      return {row:box(q),pad:{left:parseFloat(style.paddingLeft),right:parseFloat(style.paddingRight)},pill:box(pill),text:{overflows:text.scrollWidth>text.clientWidth,
        ellipsis:getComputedStyle(text).textOverflow,full:text.textContent,title:pill.title,height:text.getBoundingClientRect().height},
        detail:box(detail),project:box(project),detailTitle:detail.title,detailText:detail.textContent,detailDisplay:getComputedStyle(detail).display,
        budget:box(budget),ctx:ctx.textContent,name:project.textContent,rowOverflow:q.scrollWidth-q.clientWidth,page:document.documentElement.scrollWidth-innerWidth,
        title:box(q.querySelector(".t"))}})()`);
    const where = js({ width, m });
    assert(m.pill.height <= 23 && m.text.height <= 18, "Pill is one line at " + width + where);
    assert(m.text.overflows && m.text.ellipsis === "ellipsis", "Pill label ends in an ellipsis at " + width);
    assert.equal(m.text.title, "await: " + LONG_WAIT_KEY, "Pill title holds the full key at " + width);
    assert(m.text.full.includes(LONG_WAIT_KEY), "Accessible name holds the full key at " + width);
    assert(m.detail.height <= 19, "Summary is one line at " + width + where);
    assert.equal(m.detailTitle, m.detailText, "Summary title is the full text at " + width);
    assert.equal(m.detailText, "Waiting for " + LONG_WAIT_KEY + ": " + reason);
    assert(m.ctx.startsWith(m.name + " "), "A space separates project and detail at " + width + js(m.ctx.slice(0, 40)));
    assert(m.rowOverflow <= 0 && m.page <= 0, "No overflow at " + width + where);
    if (width <= 1019) {
      assert(m.detail.top >= m.project.bottom - 1, "Detail below project at " + width);
      near(m.pill.left, m.row.left + m.pad.left, "Pill at the row content left", width);
      near(m.budget.right, m.row.right - m.pad.right, "Budget at the row content right", width);
      assert(Math.abs((m.pill.top + m.pill.bottom) / 2 - (m.budget.top + m.budget.bottom) / 2) <= 2, "Pill and budget share a line at " + width + where);
      assert(m.pill.right + 14 <= m.budget.left + 1, "Pill and budget do not overlap at " + width + where);
    } else {
      assert(m.detail.top < m.project.bottom, "Detail follows the project on the same line at " + width);
    }
    assert(m.title.width > 120, "Title keeps room at " + width);
  }
  await navigate(base + "?" + new URLSearchParams({ view: "projects", pfilter: "all" }));
  await wait(() => exists(".workspace-project-row"), "Project rows");
  for (const width of WORKSPACE_ROW_WIDTHS) {
    await viewport(width, 900);
    const rows = await evaluate(`[...document.querySelectorAll(".workspace-project-link")].map((link)=>{
      const box=(e)=>{const b=e.getBoundingClientRect();return {left:b.left,right:b.right,top:b.top,bottom:b.bottom}};
      const style=getComputedStyle(link),name=link.querySelector(".workspace-project-name"),counts=link.querySelector(".workspace-project-counts"),
        side=link.querySelector(".workspace-project-side");
      return {link:box(link),right:parseFloat(style.paddingRight),name:box(name),counts:counts&&box(counts),side:side&&box(side),
        nameOverflow:name.scrollWidth-name.clientWidth,over:link.scrollWidth-link.clientWidth}})`);
    assert(rows.length > 0);
    for (const r of rows) {
      assert(r.over <= 0 && r.nameOverflow <= 0, "Project row has no overflow at " + width + js(r));
      if (width <= 959 && r.counts) {
        near(r.counts.left, r.name.left, "Counts left at the name left", width);
        near(r.side.right, r.link.right - r.right, "Time at the link content right", width);
        if (r.counts.right + 14 <= r.side.left) near((r.counts.top + r.counts.bottom) / 2, (r.side.top + r.side.bottom) / 2, "Counts and time share a line", width);
      }
    }
  }
}

const TAB_WIDTHS = Object.freeze([320, 390, 759, 760, 761, 820, 1440]);
const TOP_BAR_WIDTHS = Object.freeze([320, 360]);

/** The project tab strip at the widths around its phone rules, and the New task button beside it. */
async function projectTabs(base, fixture) {
  const project = fixture.projects.BCN;
  const measure = () => evaluate(`(()=>{const bar=document.querySelector(".project-tabs"),strip=bar.querySelector(".tabs"),edge=strip.getBoundingClientRect(),
      create=document.querySelector("#project-new-task"),box=create.getBoundingClientRect(),barBox=bar.getBoundingClientRect(),style=getComputedStyle(bar),
      selected=strip.querySelector("[aria-selected=true]").getBoundingClientRect(),fade=parseFloat(getComputedStyle(strip).getPropertyValue("--tab-fade")),earlier=bar.hasAttribute("data-earlier"),later=bar.hasAttribute("data-later");
      return {tabHeight:strip.querySelector("[role=tab]").getBoundingClientRect().height,scrollbar:getComputedStyle(strip).scrollbarWidth,gap:strip.offsetHeight-strip.clientHeight,
        earlier,later,earlierExpected:strip.scrollLeft>1,laterExpected:strip.scrollWidth-strip.clientWidth-strip.scrollLeft>1,
        mask:getComputedStyle(strip).maskImage!=="none",free:selected.left>=edge.left+(earlier?fade:0)-1&&selected.right<=edge.right-(later?fade:0)+1,
        createInside:Boolean(create.closest("[role=tablist]")),createHeight:box.height,createRight:box.right,barRight:barBox.right-parseFloat(style.paddingRight),
        hit:create.contains(document.elementFromPoint(box.left+box.width/2,box.top+box.height/2))}})()`);
  const check = (m, width, what) => {
    const where = what + " at " + width + js(m);
    assert(width <= PHONE_WIDTH ? Math.abs(m.tabHeight - TOUCH_HEIGHT) <= 1 : m.tabHeight < TOUCH_HEIGHT, "Tab height " + where);
    assert.equal(m.scrollbar, "none", "Scrollbar hidden " + where);
    assert.equal(m.gap, 0, "No scrollbar height " + where);
    assert.equal(m.earlier, m.earlierExpected, "data-earlier " + where);
    assert.equal(m.later, m.laterExpected, "data-later " + where);
    assert.equal(m.mask, m.earlierExpected || m.laterExpected, "Mask exactly when cut " + where);
    assert(m.free, "Selected tab in the area free of fade " + where);
    assert(!m.createInside && m.hit, "New task outside the tablist and hit-tested " + where);
    assert(Math.abs(m.createRight - m.barRight) <= 1, "New task at the stage right " + where);
    if (width <= PHONE_WIDTH) assert(m.createHeight >= TOUCH_HEIGHT, "New task is 40px high " + where);
  };
  await navigate(base + "?" + new URLSearchParams({ project, tab: "files" }));
  await wait(() => exists("#project-new-task"), "Project page");
  await wait(async () => await exists('#project-tab-files[aria-selected=true]') && await exists('#project-panel[data-tab=files]'), "Selected Files tab and panel");
  for (const width of TAB_WIDTHS) {
    await viewport(width, 900);
    await wait(async () => { const m = await measure(); return m.free && m.earlier === m.earlierExpected && m.later === m.laterExpected; },
      "Fade state settles after the resize to " + width);
    check(await measure(), width, "Files tab selected");
  }
  for (const width of [390, 1440, 390]) {
    await viewport(width, 900);
    await wait(async () => { const m = await measure(); return m.free && m.earlier === m.earlierExpected && m.later === m.laterExpected; },
      "Fade state settles after the resize to " + width);
    check(await measure(), width, "After resize");
  }
}

const TOOLBAR_TOUCH_WIDTHS = Object.freeze([TOUCH_WIDTH, 390, 320]);
const TASK_PANEL_WIDTH = 888;

async function desktopToolbar(name) {
  const measure = async (state, clear, selecting) => {
    const m = await evaluate(`(()=>{
      const toolbar=document.querySelector(".tree-tools"),box=toolbar.getBoundingClientRect();
      const position=selector=>{
        const e=toolbar.querySelector(selector);
        if(!e.checkVisibility())return null;
        const r=e.getBoundingClientRect();return [r.x,r.y];
      };
      return {width:box.width,height:box.height,search:toolbar.querySelector("input").getBoundingClientRect().width,
        filters:position("[data-task-filters]"),select:position(".bulk-select"),picker:position(".task-view"),
        clear:position("[data-clear-filters]"),bulk:document.querySelector(".bulk-bar").checkVisibility()};
    })()`);
    const where = name + " " + state + " " + js(m);
    assert.equal(m.width, TASK_PANEL_WIDTH, where);
    assert.equal(m.height, 32, where);
    assert(m.search >= 140 && m.filters && m.picker, where);
    assert.equal(Boolean(m.clear), clear, where);
    assert.equal(Boolean(m.select), !selecting, where);
    assert.equal(m.bulk, selecting, where);
    return m;
  };
  const open = await measure("Open", false, false);
  const stable = (m) => {
    for (const control of ["filters", "select", "picker"]) {
      if (m[control]) assert.deepEqual(m[control], open[control], name + " " + control + " stays in place " + js(m));
    }
  };
  await press(".tree-tools .bulk-select");
  stable(await measure("Open with selection", false, true));
  await key("Escape");
  await press('.tree-tools [aria-label="Show"] button:nth-child(2)');
  await wait(() => exists('.tree-tools [data-clear-filters]:not([hidden])'), name + " All");
  await wait(() => exists("#view [role=treeitem]"), name + " All tasks loaded");
  stable(await measure("All", true, false));
  await press(".tree-tools .bulk-select");
  stable(await measure("All with selection", true, true));
  await key("Escape");
  await press(".tree-tools [data-clear-filters]");
  await wait(() => exists('.tree-tools [aria-label="Show"] button:first-child[aria-pressed=true]'), name + " Clear");
  await wait(() => exists("#view [role=treeitem]"), name + " Open tasks restored");
  stable(await measure("Cleared", false, false));
}

function toolbarRows(controls, panel, where) {
  const rows = panel.width >= 800 ? [controls] : panel.width > 520 ? [controls.slice(0, 4), controls.slice(4)] :
    [controls.slice(0, 1), controls.slice(1, 4), controls.slice(4, 8), controls.slice(8)];
  let bottom = panel.top;
  for (const row of rows) {
    same(row.map(c => c.y), where + " aligned toolbar row");
    let left = panel.left;
    for (const c of row) {
      assert(c.top >= bottom && c.left >= left && c.right <= panel.right, where + " visual order " + js(c));
      left = c.right;
    }
    bottom = Math.max(...row.map(c => c.top + c.height));
  }
  const [picker, clear, filter, select] = controls.slice(-4);
  near(select.right, panel.right, where + " actions right-aligned");
  near(filter.left - clear.right, select.left - filter.right, where + " Clear beside Filters");
  const search = controls[0].right - controls[0].left;
  assert(search >= 140 && (panel.width < 800 || search <= 220), where + " search width " + search);
  if (panel.width === TASK_PANEL_WIDTH) assert(clear.left - picker.right > filter.left - clear.right, where + " gap after picker");
}

async function taskToolbar(base, fixture) {
  const pages = [
    ["All tasks", 1180, { view: "tasks" }, { wq: "a", wstatus: "closed" }],
    ["Project Tasks tab", 1512, { project: fixture.projects.BCN, tab: "tasks" }, { q: "a", pstatus: "closed" }],
  ];
  for (const [name, desktop, scope, filters] of pages) {
    await viewport(desktop, 900);
    await navigate(base + "?" + new URLSearchParams(scope));
    await wait(() => exists("#view [role=treeitem]"), name + " populated");
    if (scope.project) await projectReady();
    await desktopToolbar(name);
    await navigate(base + "?" + new URLSearchParams({ ...scope, ...filters }));
    await wait(() => exists(".tree-tools [data-clear-filters]:not([hidden])"), name + " Clear control");
    const primary = [scope.project ? "Filter tasks" : "Filter tasks in all projects", "Open", "All", "Archived",
      "Tree", "Table", "Kanban", "Swimlanes", scope.project ? "Clear" : "Clear filters", "Filters (1)", "Select"];
    const secondary = ["All statusesPlannedIn progressBlockedPausedClosed",
      "All typesBacklog itemDefectMilestonePull requestSubtaskTask", "Any flowClosedPausedRunningWaiting", "Tag", "Top-level only"];
    const panelWidths = new Map([[desktop, TASK_PANEL_WIDTH], [desktop - TASK_PANEL_WIDTH + 800, 800],
      [desktop - TASK_PANEL_WIDTH + 799, 799], [549, 521], [548, 520]]);
    for (const width of [...panelWidths.keys(), 1024, 521, ...TOOLBAR_TOUCH_WIDTHS]) {
      await viewport(width, 900);
      for (const expanded of [false, true]) {
        const where = name + " at " + width + (expanded ? " expanded" : " collapsed");
        const inventory = await evaluate(`(()=>{
          const trigger=document.querySelector(${js(TASK_FILTERS)}),secondary=document.querySelector(".tree-subfilters");
          const panel=document.querySelector(".tree-tools").getBoundingClientRect();
          const controls=[...document.querySelectorAll(":is(.tree-tools,.tree-subfilters) :is(input,button,select)")]
            .filter(e=>e.checkVisibility()).map(e=>{
              const r=e.getBoundingClientRect();
              return {kind:e.localName,label:e.getAttribute("aria-label")||e.textContent.trim(),height:r.height,
                inputClear:e.matches(".input-clear"),top:r.top,y:r.top+r.height/2,left:r.left,right:r.right,segment:e.closest(".seg")?.ariaLabel,
                fits:r.left>=0&&r.right<=innerWidth&&(!e.matches("button")||e.scrollWidth<=e.clientWidth)};
            });
          return {controls,panel:panel.toJSON(),expanded:trigger.ariaExpanded,linked:document.getElementById(trigger.getAttribute("aria-controls"))===secondary,
            visible:secondary.checkVisibility(),overflow:document.documentElement.scrollWidth>innerWidth};
        })()`);
        assert.equal(inventory.expanded, String(expanded), where);
        assert(inventory.linked && !inventory.overflow, where);
        assert.equal(inventory.visible, expanded, where);
        const controls = inventory.controls.filter(c => !c.inputClear);
        assert.deepEqual(controls.map(c => c.label), expanded ? [...primary, ...secondary] : primary, where);
        assert.deepEqual(controls.map(c => c.kind), ["input", ...primary.slice(1).map(() => "button"),
          ...expanded ? ["select", "select", "select", "button", "button"] : []], where);
        for (const c of inventory.controls) {
          assert(c.fits, where + " " + js(c));
          if (width <= TOUCH_WIDTH) assert(c.height >= TOUCH_HEIGHT, where + " " + js(c));
        }
        for (const group of ["Show", "Task view"]) {
          same(controls.filter(c => c.segment === group).map(c => c.top), where + " " + group + " stays on one line");
        }
        if (panelWidths.has(width)) assert.equal(inventory.panel.width, panelWidths.get(width), where);
        toolbarRows(controls.slice(0, primary.length), inventory.panel, where);
        if (!expanded && (width === desktop || width === 320)) {
          await evaluate('document.querySelector(".tree-tools input").focus()');
          for (const c of inventory.controls.slice(1)) {
            await key("Tab");
            const active = await evaluate(`(() => {
              const e=document.querySelector(".tree-tools :focus-visible");
              return e && (e.ariaLabel || e.textContent.trim());
            })()`);
            assert.equal(active, c.label, where + " Tab order");
          }
        }
        if (expanded) await key(" ");
        else await press(TASK_FILTERS);
        assert(await exists(TASK_FILTERS + ":focus"), where + " disclosure keeps focus");
      }
    }
  }
}

const PHONE_TARGET_WIDTH = 390;
const PHONE_TARGET_HEIGHT = 844;
const DESKTOP_WIDTH = 1440;
const DESKTOP_HEIGHT = 900;
const PHONE_CONTROLS = "button,a[href],select,input,textarea,summary,[role=tab]";
const PHONE_SQUARE_CONTROLS = ".needs-jump,.search-semantic-info";
const PHONE_CONTROL_EXEMPT = ".sr,.md-prose a,input[type=hidden],input[type=checkbox],input[type=radio]";

/** At 390px every interactive control on each page and in the task dialog is at least 40px high (book W13). */
async function phoneTargets(base, fixture) {
  const project = fixture.projects.BCN;
  const pages = [
    ["Needs you", {}, ".metric"], ["Decisions", { view: "decisions" }, ".dcard"],
    ["Timeline", { view: "timeline" }, ".timeline-event"], ["All tasks", { view: "tasks" }, ".row"],
    ["Search dialog", { search: "beacon" }, "dialog#modal[open] .search-semantic-info"], ["All flows", { view: "flows" }, ".qrow"], ["All projects", { view: "projects" }, ".workspace-project-row"],
    ["Project tasks", { project }, ".row"], ["Project files", { project, tab: "files" }, ".file-row"],
    ["Project decisions", { project, tab: "decisions" }, ".dcard"],
    ["Task dialog", { project, tab: "tasks", tproject: project, task: fixture.ids.BCN.root, dtab: "work" }, "dialog#modal[open] .task-dialog"],
  ];
  const undersized = {};
  await viewport(PHONE_TARGET_WIDTH, PHONE_TARGET_HEIGHT);
  for (const [name, params, ready] of pages) {
    await navigate(base + "?" + new URLSearchParams(params));
    await wait(() => exists(ready.startsWith("dialog") ? ready : "#view " + ready), name + " ready");
    await evaluate("document.fonts.ready.then(()=>new Promise(r=>requestAnimationFrame(()=>requestAnimationFrame(()=>r(true)))))");
    const small = await evaluate(`[...new Set([...(document.querySelector("dialog#modal[open]")||document).querySelectorAll(${js(PHONE_CONTROLS)})]
      .filter((e)=>e.checkVisibility()&&!e.matches(${js(PHONE_CONTROL_EXEMPT)})).map((e)=>({e,r:e.getBoundingClientRect()}))
      .filter(({e,r})=>r.width>0&&r.height>0&&(r.height<${TOUCH_HEIGHT}||(e.matches(${js(PHONE_SQUARE_CONTROLS)})&&r.width<${TOUCH_HEIGHT})))
      .map(({e,r})=>Math.round(r.height)+"px "+e.tagName.toLowerCase()+"."+e.className.replace(/ /g,".")+" "+(e.getAttribute("aria-label")||e.textContent).trim().replace(/\\s+/g," ").slice(0,16)))]`);
    if (small.length) undersized[name] = small;
  }
  assert.deepEqual(undersized, {}, "Controls under 40px at " + PHONE_TARGET_WIDTH);
}

const LONG_PATH_REPEAT = 12;

/** A read error that carries an unbroken project path wraps inside the page at phone width. */
async function readErrorWraps(base) {
  await viewport(PHONE_TARGET_WIDTH, PHONE_TARGET_HEIGHT);
  await navigate(base);
  await wait(() => exists("#view .metric"), "Needs you ready");
  const path = "/private/tmp/" + "unbrokenprojectfolder".repeat(LONG_PATH_REPEAT);
  const m = await evaluate(`(()=>{const e=document.createElement("div");e.className="readerr";
    e.innerHTML="<span>Cannot read the project at "+${js(path)}+"</span><button class='btn small'>Retry</button>";
    document.querySelector("#view").prepend(e);
    const r=e.getBoundingClientRect(),s=e.firstChild.getBoundingClientRect();
    const result={page:document.documentElement.scrollWidth-innerWidth,box:r.width,span:s.width,inside:s.right<=r.right+1};e.remove();return result})()`);
  assert(m.page <= 0 && m.inside, "Read error wraps its path at " + PHONE_TARGET_WIDTH + js(m));
  const callout = await evaluate(`(()=>{const e=document.createElement("div");e.className="panel project-callout";
    e.innerHTML="<h2>This project could not be read</h2><p class='muted'>Cannot read the project: "+${js(path)}+"</p>";
    document.querySelector("#view").prepend(e);
    const r=e.getBoundingClientRect(),p=e.querySelector("p").getBoundingClientRect();
    const result={page:document.documentElement.scrollWidth-innerWidth,inside:p.right<=r.right+1};e.remove();return result})()`);
  assert(callout.page <= 0 && callout.inside, "Project read error callout wraps its path at " + PHONE_TARGET_WIDTH + js(callout));
}

const DECISION_HEAD_LINE_MAX = 26;
const NARROW_WIDTH = 320;
const WRAPPED_PARENT_TITLE = " with a deliberately long parent title that wraps onto several lines of a phone";
const HIT_GRID_STEP = 2;

/**
 * At phone width a decision card's ID and context line keep their text lines while their controls are 40px targets.
 * A who-line of n rows is at most (n - 1) * TOUCH_HEIGHT + DECISION_HEAD_LINE_MAX tall: rows sit one touch target apart,
 * so every interactive element in it receives pointer events over its whole box (sampled on a 2px grid).
 */
async function decisionHeadAt(base, width, lengthenParent) {
  await viewport(width, PHONE_TARGET_HEIGHT);
  await navigate(base + "?view=decisions");
  await wait(() => exists("#view .dcard .who-line"), "Decision card head");
  if (lengthenParent) await evaluate(`document.querySelectorAll("#view .dcard .ctx button").forEach((b)=>{b.textContent+=${js(WRAPPED_PARENT_TITLE)}})`);
  const where = " at " + width + (lengthenParent ? " with a long parent title" : "");
  const lines = await evaluate(`[...document.querySelectorAll('#view .dcard .who-line')].map((line)=>({
    height:line.getBoundingClientRect().height,rows:new Set([...line.children].map((c)=>Math.round(c.getBoundingClientRect().top))).size}))`);
  assert(lines.length > 0, "Decision cards are present" + where);
  for (const { height, rows } of lines) assert(height <= (rows - 1) * TOUCH_HEIGHT + DECISION_HEAD_LINE_MAX, "Decision card head height" + where + js({ height, rows }));
  // The 40px control takes exactly one text line of room: its margins bring its outer height to the line height.
  const outer = await evaluate(`[...document.querySelectorAll('#view .dcard .who-line')].flatMap((line)=>{
    const lineHeight=parseFloat(getComputedStyle(line).lineHeight);
    return [...line.children].map((child)=>{const s=getComputedStyle(child);
      return {lineHeight,outer:child.getBoundingClientRect().height+parseFloat(s.marginTop)+parseFloat(s.marginBottom)}})})`);
  for (const { lineHeight, outer: height } of outer) assert(Math.abs(height - lineHeight) <= 0.3, "A who-line control takes one text line" + where + js({ lineHeight, height }));
  const hits = await evaluate(`[...document.querySelectorAll('#view .dcard .who-line')].flatMap((line)=>{
    line.scrollIntoView({block:"center"});
    return [...line.querySelectorAll("button,a,[tabindex],input")].map((e)=>{
      const box=e.getBoundingClientRect();let hit=0,total=0;
      for(let y=Math.ceil(box.top);y<Math.floor(box.bottom);y+=${HIT_GRID_STEP})for(let x=Math.ceil(box.left);x<Math.floor(box.right);x+=${HIT_GRID_STEP}){
        total++;const top=document.elementFromPoint(x,y);if(top&&e.contains(top))hit++}
      return {element:e.tagName.toLowerCase()+"."+e.className,total,hit}})})`);
  assert(hits.length > 0, "Interactive elements in the decision head are present" + where);
  for (const { element, total, hit } of hits) assert.equal(hit, total, "Every who-line control receives pointer events over its whole box" + where + js({ element, total, hit }));
  return lines;
}

async function decisionHead(base) {
  const wide = await decisionHeadAt(base, PHONE_TARGET_WIDTH, false);
  assert(wide.every(({ rows }) => rows === 1), "No decision card head wraps at " + PHONE_TARGET_WIDTH + js(wide));
  await decisionHeadAt(base, PHONE_TARGET_WIDTH, true);
  const narrow = await decisionHeadAt(base, NARROW_WIDTH, false);
  assert(narrow.every(({ rows }) => rows === 2), "Every decision card head wraps at " + NARROW_WIDTH + js(narrow));
}

const NEEDS_SIDE_LINES = 2;

/** On Needs you each row's trailing facts take at most two lines: owner and chip, not one line per fact. */
async function queueSideMeta(base) {
  await viewport(DESKTOP_WIDTH, DESKTOP_HEIGHT);
  await navigate(base);
  await wait(() => exists("#view .queue .qrow .side-meta"), "Needs you rows");
  const rows = await evaluate(`[...document.querySelectorAll("#view .queue .qrow")].map((row)=>{
    const boxes=[...row.querySelector(".side-meta").children].map((c)=>c.getBoundingClientRect()).sort((a,b)=>a.top-b.top);
    let lines=0,bottom=-Infinity;
    for(const box of boxes){if(box.top>=bottom){lines+=1;bottom=box.bottom;}}
    return {id:row.dataset.taskId,lines,facts:boxes.length};})`);
  assert(rows.some(({ facts }) => facts >= 3), "A row carries three trailing facts" + js(rows));
  for (const row of rows) assert(row.lines <= NEEDS_SIDE_LINES, "Trailing facts take at most two lines" + js(row));
  for (const row of rows.filter(({ facts }) => facts === 2)) assert.equal(row.lines, 1, "Two trailing facts share one line" + js(row));
}

/** Each Needs you card shows the number of rows in its section. */
async function needsCards(base, api, fixture) {
  const project = fixture.projects.ATL2;
  const { id: task } = await api("task_add", { project, type: "task", title: "Blocked with a waiting flow", author: OWNER });
  await api("task_update", { project, task, status: "blocked", reason: "Waiting on a reply", author: OWNER });
  await startWaitingFlow(api, { project, task, author: OWNER }, { reason: "Await a reply", wait_key: "card-count-wait" });
  await viewport(DESKTOP_WIDTH, DESKTOP_HEIGHT);
  await navigate(base);
  await wait(() => exists("#view .queue .qrow"), "Needs you rows");
  const cards = await evaluate(`["blocked","waiting"].map((tone)=>({tone,
    card:Number(document.querySelector('.metric[data-tone="'+tone+'"] strong').textContent),
    rows:document.querySelectorAll('.queue [data-group="'+tone+'"] .qrow').length}))`);
  for (const { tone, card, rows } of cards) assert.equal(card, rows, "The " + tone + " card equals the rows of its section" + js(cards));
}

const PARKED = "-parked";
const MARK_GAP_ABOVE = 14;
const MARK_GAP_ABOVE_BANNER = 16;
const MARK_GAP_BELOW = 10;
const CARD_BORDER = 1;
const UNAVAILABLE_LINE_HEIGHT = 31;

/** One unreadable project keeps its banner; several collapse into one line that expands in place, and the queue stays on screen. */
async function unavailableBanners(base, fixture) {
  const { HRB, ATL, ATL2 } = fixture.projects;
  const parked = [];
  const park = async (project) => {
    await rename(project, project + PARKED);
    parked.push(project);
  };
  const view = async (width, height) => {
    await viewport(width, height);
    await navigate(base);
    await wait(() => exists("#view .needs-read-errors > *"), "Unreadable projects shown");
  };
  try {
    await park(HRB);
    await view(DESKTOP_WIDTH, DESKTOP_HEIGHT);
    assert.equal(await evaluate("document.querySelectorAll('#view .needs-read-errors .readerr').length"), 1, "One unreadable project keeps its banner");
    assert.equal(await exists("#view .readerr-toggle"), false, "One unreadable project has no collapsed line");
    await park(ATL);
    await park(ATL2);
    await view(PHONE_TARGET_WIDTH, PHONE_TARGET_HEIGHT);
    const collapsed = await evaluate(`(()=>{const t=document.querySelector("#view .readerr-toggle");
      const row=document.querySelector("#view .queue h2");
      return t&&{text:t.textContent,expanded:t.getAttribute("aria-expanded"),banners:[...document.querySelectorAll("#view .readerr:not(.readerr-toggle)")].filter(e=>e.checkVisibility()).length,list:!!document.querySelector("#readerr-list"),lineHeight:t.getBoundingClientRect().height,
        rowBottom:row&&row.getBoundingClientRect().bottom,height:innerHeight}})()`);
    assert(collapsed, "Several unreadable projects collapse into one line");
    assert.match(collapsed.text, /^▸Unavailable projects: 3 · /);
    assert.equal(collapsed.list, false, "The list exists only while expanded");
    assert(Math.abs(collapsed.lineHeight - TOUCH_HEIGHT) <= 1, "The line is a 40px target at phone width" + js(collapsed));
    assert(collapsed.text.includes("HRB") && collapsed.text.includes("ATL2"), "The collapsed line names the projects: " + collapsed.text);
    assert.equal(collapsed.expanded, "false");
    assert.equal(collapsed.banners, 0, "No banner is visible while collapsed");
    assert.equal(await evaluate(`(()=>{const g=document.querySelector("#view .readerr-group");
      return g.childNodes.length===1&&g.textContent===g.querySelector(".readerr-toggle").textContent})()`), true,
    "The collapsed group holds the line alone, with no stray text");
    assert(collapsed.rowBottom !== null && collapsed.rowBottom <= collapsed.height, "The first queue heading is on the first screen" + js(collapsed));
    await evaluate("document.querySelector('#view .readerr-toggle').click()");
    const expanded = await evaluate(`({expanded:document.querySelector("#view .readerr-toggle").getAttribute("aria-expanded"),
      banners:[...document.querySelectorAll("#view .readerr:not(.readerr-toggle)")].filter(e=>e.checkVisibility()).map(e=>[e.textContent.includes("could not be read"),!!e.querySelector("button")])})`);
    assert.equal(expanded.expanded, "true");
    assert.deepEqual(expanded.banners, [[true, true], [true, true], [true, true]], "Each project shows cause, fix and Retry once expanded");
    const retry = (name) => `document.querySelector('#view .needs-read-errors button[aria-label="Retry reading ${name}"]')`;
    const status = await adminApi(fixture.port)("project_status", { all:true, limit:100 });
    for (const project of parked) {
      const { default_key: name, error } = status.projects.find(row => row.project === project);
      const banner = await evaluate(`(()=>{const b=${retry(name)};
        return [b.dataset.focus,b.innerText,b.closest(".readerr").querySelector("span").innerText]})()`);
      assert.deepEqual(banner, ["retry-read:" + project, "Retry",
        name + " could not be read: " + error.cause + ". " + error.fix + " Its tasks and decisions are missing here."]);
    }
    const focusAfterRetry = async (name, recovers) => {
      await evaluate(`${retry(name)}.dataset.beforeRetry="yes"; ${retry(name)}.focus()`);
      await evaluate(`${retry(name)}.click()`);
      if (recovers) await toastShows(name + " is readable again.");
      else await wait(() => evaluate(`!${retry(name)}.hasAttribute("data-before-retry")`), "Retry replaced the unreadable banner");
      return evaluate(`(()=>{const a=document.activeElement;
        return {inErrors:Boolean(a.closest("#view .needs-read-errors")),label:a.getAttribute("aria-label")}})()`);
    };
    assert.deepEqual(await focusAfterRetry("HRB", false), { inErrors: true, label: "Retry reading HRB" },
      "Retry on a project that stays unreadable keeps focus on its banner");
    await rename(ATL2 + PARKED, ATL2);
    parked.splice(parked.indexOf(ATL2), 1);
    const recovered = await focusAfterRetry("ATL2", true);
    assert.equal(recovered.inErrors, true, "Retry that recovers the project keeps focus in the banner area: " + js(recovered));
    await rename(ATL + PARKED, ATL);
    parked.splice(parked.indexOf(ATL), 1);
    const single = await focusAfterRetry("ATL", true);
    assert.equal(await exists("#view .readerr-toggle"), false, "One unreadable project is left with its banner");
    assert.equal(single.inErrors, true, "Retry that leaves a single banner keeps focus on that banner: " + js(single));
    await park(ATL);
    await park(ATL2);
    await evaluate("sessionStorage.clear()");
    for (const [name, container] of [["flows", ".flow-read-errors"], ["tasks", ".tree-read-errors"], ["timeline", ".timeline-read-errors"]]) {
      await navigate(base + "?view=" + name);
      await wait(() => exists("#view " + container + " .readerr-toggle"), name + " shows the collapsed line");
      if (name === "tasks") assert.equal(await exists('#view .workspace-task-group[data-project=' + js(HRB) + ']'), false, "Unreadable projects have no group row beside the line");
      assert.equal(await evaluate("document.querySelector('#view .flow-unavailable')?.textContent ?? ''"), "", name + " states the count once");
    }
    assert.equal(await exists('#view .workspace-task-group[data-project=' + js(HRB) + ']'), false, "Unreadable projects have no group row beside the line");
    await view(DESKTOP_WIDTH, DESKTOP_HEIGHT);
    const line = await evaluate("Math.round(document.querySelector('#view .readerr-toggle').getBoundingClientRect().height)");
    assert.equal(line, UNAVAILABLE_LINE_HEIGHT, "The line is one text line high at desktop width: " + line);
  } finally {
    for (const project of parked) await rename(project + PARKED, project);
  }
}

const COLLAPSED_LINE_WIDTHS = Object.freeze([NARROW_WIDTH, PHONE_TARGET_WIDTH]);
const COLLAPSED_LINE_VIEWS = Object.freeze(["", "?view=decisions", "?view=flows", "?view=tasks", "?view=timeline"]);
const LONG_UNAVAILABLE_NAMES = ", garbage-collector-archive, locked-customer-ledger, moved-harbour-survey, vault-of-the-old-depot";

/** The collapsed unavailable-projects line is cut with an ellipsis inside its container: no view scrolls sideways. */
async function collapsedLineFits(base, fixture) {
  const parked = Object.values(fixture.projects);
  await withParkedProjects(parked, async () => {
    await evaluate("sessionStorage.clear()");
    for (const width of COLLAPSED_LINE_WIDTHS) {
      await viewport(width, PHONE_TARGET_HEIGHT);
      for (const view of COLLAPSED_LINE_VIEWS) {
        await navigate(base + view);
        await wait(() => exists("#view .readerr-toggle"), "Collapsed line on " + (view || "Needs you") + " at " + width);
        await evaluate(`document.querySelector("#view .readerr-line").append(${js(LONG_UNAVAILABLE_NAMES)})`);
        const fit = await evaluate(`(()=>{const line=document.querySelector("#view .readerr-line"),toggle=document.querySelector("#view .readerr-toggle");
          const s=getComputedStyle(line);
          return {clip:[s.overflowX,s.textOverflow,s.whiteSpace],overflowing:line.scrollWidth>line.clientWidth,lineRight:line.getBoundingClientRect().right,toggleRight:toggle.getBoundingClientRect().right,
            scrollWidth:document.documentElement.scrollWidth,clientWidth:document.documentElement.clientWidth}})()`);
        const where = (view || "Needs you") + " at " + width + js(fit);
        assert.equal(fit.scrollWidth, fit.clientWidth, "The page does not scroll sideways on " + where);
        assert(fit.lineRight <= fit.toggleRight + 0.5, "The line ends inside its container on " + where);
        assert.deepEqual(fit.clip, ["hidden","ellipsis","nowrap"], where);
        assert(fit.overflowing, "The names are cut by the line, not by the page, on " + where);
      }
    }
  });
}

/** The single unreadable-project banner leaves the same gap before the content on Decisions and Timeline. */
async function readErrorGaps(base, fixture) {
  const parked = fixture.projects.ATL2;
  await withParkedProjects([parked], async () => {
    await viewport(DESKTOP_WIDTH, DESKTOP_HEIGHT);
    const gaps = {};
    for (const [view, after] of [["decisions", ".decision-tools"], ["timeline", ".timeline-filters"]]) {
      await navigate(base + "?view=" + view);
      await wait(() => exists("#view .readerr"), view + " banner");
      gaps[view] = await evaluate(`Math.round(document.querySelector("#view ${after}").getBoundingClientRect().top-document.querySelector("#view .readerr").getBoundingClientRect().bottom)`);
    }
    assert.equal(gaps.timeline, gaps.decisions, "The banner gap is the same on both views" + js(gaps));
    const between = (upper, lower) => evaluate(`Math.round(document.querySelector("#view ${lower}").getBoundingClientRect().top-document.querySelector("#view ${upper}").getBoundingClientRect().bottom)`);
    const marks = {};
    for (const [view, upper, mark, lower] of [["needs", ".needs-read-errors", ".needs-unavailable", ".metrics"],
      ["decisions", ".decision-tools", ".decision-unavailable", ".dcard"], ["flows", ".seg", ".flow-unavailable", ".panel"]]) {
      await navigate(base + "?view=" + view);
      await wait(() => exists("#view " + mark + " .unavailable-projects"), view + " mark");
      marks[view] = [await between(upper, mark), await between(mark, lower)];
    }
    assert.deepEqual(marks, { needs: [MARK_GAP_ABOVE_BANNER, MARK_GAP_BELOW], decisions: [MARK_GAP_ABOVE, MARK_GAP_BELOW + CARD_BORDER],
      flows: [MARK_GAP_ABOVE, MARK_GAP_BELOW] }, "The unavailable-projects mark keeps its gaps" + js(marks));
  });
}

/** Top bar controls at the narrowest widths, both themes: inside the bar and the viewport, no overflow, hit-tested. */
async function topBar(base) {
  await navigate(base);
  for (const scheme of ["light", "dark"]) {
    await cdp("Emulation.setEmulatedMedia", { features: [{ name: "prefers-color-scheme", value: scheme }] });
    for (const width of TOP_BAR_WIDTHS) {
      await viewport(width, 700);
      const m = await evaluate(`(()=>{const bar=document.querySelector("#top"),b=bar.getBoundingClientRect();
        return {overflow:bar.scrollWidth-bar.clientWidth,page:document.documentElement.scrollWidth-innerWidth,bar:{left:b.left,right:b.right,top:b.top,bottom:b.bottom},height:innerHeight,
          controls:[...bar.querySelectorAll("button,a,input,select")].filter((e)=>e.checkVisibility()).map((e)=>{const r=e.getBoundingClientRect();
            return {label:e.getAttribute("aria-label")||e.textContent,left:r.left,right:r.right,top:r.top,bottom:r.bottom,
              hit:e.contains(document.elementFromPoint(r.left+r.width/2,r.top+r.height/2))}})}})()`);
      assert(m.overflow <= 0 && m.page <= 0, "Top bar has no overflow at " + width + " in " + scheme + js(m));
      assert.deepEqual(m.controls.map(c => c.label.replace(/^Browse\d+$/, "Browse").replace(/^Switch theme, currently .+$/, "Switch theme")),
        ["Browse", "Search all projects", "Commands", "Switch theme", "Keyboard shortcuts"]);
      for (const control of m.controls) {
        assert(control.left >= m.bar.left - 1 && control.right <= Math.min(m.bar.right, width) + 1 &&
          control.top >= Math.max(m.bar.top, 0) - 1 && control.bottom <= Math.min(m.bar.bottom, m.height) + 1 && control.hit,
          "Top bar control inside the bar and hit-tested at " + width + " in " + scheme + js(control));
      }
    }
  }
}

async function treeBehaviour(base, fixture) {
  const ids = fixture.ids.BCN;
  const scope = { session, evaluate, wait, rows: "#view [role=treeitem]", row };
  await openProject(base, fixture.projects.BCN, { filter: "all" });
  await dotColours(scope);
  await rovingStop(scope, ids.root, ids.milestone);
  await openProject(base, fixture.projects.ATL2, {});
  await returnsToRow(scope, "ATL-T-1");
}

let failure;
try {
  await session.start();
  started = await startFixture(ori, await realpath(await mkdtemp(join(directory, "fixture-"))), []);
  const { fixture } = started;
  const base = "http://127.0.0.1:" + fixture.port + "/";
  const api = adminApi(fixture.port);
  await grantClipboard(new URL(base).origin);
  await responsiveBrowse(base, fixture);
  await replaceDuringRestore(base, fixture);
  await panelBreakpoints(base, fixture);
  await workspaceRows(base, api, fixture);
  await projectTabs(base, fixture);
  await taskToolbar(base, fixture);
  await phoneTargets(base, fixture);
  await queueSideMeta(base);
  await needsCards(base, api, fixture);
  await unavailableBanners(base, fixture);
  await collapsedLineFits(base, fixture);
  await readErrorGaps(base, fixture);
  await readErrorWraps(base);
  await decisionHead(base);
  await topBar(base);
  const load = await seedLoad(api);
  let round = 0;
  await forEachLayout(async ({ width }) => {
    round += 1;
    await openProject(base, fixture.projects.BCN, {});
    await geometry(width, fixture);
    await roles();
    await noOverflow();
    await checkScreen(fixture.known);
    const status = await header(fixture, api);
    await tags(fixture);
    await rowSelection(fixture);
    await keyboard(fixture);
    await projectSubfilters(base, fixture);
    await pageTwoIdWidth(base, api, fixture);
    await treeBehaviour(base, fixture);
    await openProject(base, fixture.projects.BCN, {});
    await liveAnswer(fixture, api, round);
    await geometry(width, fixture);
    await textFilter(fixture);
    await filteredReload(base, fixture, load, api);
    await debounceRace(base, fixture);
    await openProject(base, fixture.projects.BCN, {});
    await views(fixture);
    await checkScreen(fixture.known);
    await openProject(base, fixture.projects.BCN, {});
    await checkDecisionsTab(status);
    await session.previewsActivate(["task", "event"]);
    await history(base, fixture);
    await storedState(base, fixture);
    await loadMore(base, load, width);
    await noOverflow();
    await empty(base, fixture);
    await noOverflow();
  }, { phone: true });
  await fileOnlyProject(base, api, fixture.projects.HRB);
  await decisionProjectionAndTopLevel(base, api);
  await standaloneDecisionProject(base, api, fixture);
  await browseRegressions(base, api, fixture);
  await longTags(base, api, fixture);
  await tagPopoverPlacement(base, api, fixture);
  assert.deepEqual(errors, []);
  console.log("Verified the project page and task tree: geometry, row selection, live markers, roles, keyboard, filter, Open/All/Archived, Load more, stored and remembered state, Back/Forward, header, tab counts, rail, tags, Files tab and the empty project.");
} catch (error) {
  failure = error;
  throw error;
} finally {
  await finishSuite(session, failure, [() => started?.stop(), () => rm(directory, { recursive: true, force: true, maxRetries: 4 })]);
}
