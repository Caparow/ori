// Run with Node 22+ and Chrome or Chromium: node tests/check-admin-layout.mjs ./result/bin/ori
// Project page and task tree (M3a): tree geometry and markers, selection guides, live marker removal, roles and
// keyboard, filter, Open/All/Archived, Load more, stored and remembered state, Back/Forward, project header and tab
// counts, the empty project, the Waiting for your answer rail, task tags and the Files tab.
import assert from "node:assert/strict";
import { mkdir, mkdtemp, realpath, rm } from "node:fs/promises";
import { tmpdir } from "node:os";
import { join, resolve } from "node:path";
import { adminApi, readRequest, clippedByAncestor, portalSession, startFixture } from "./support/portal.mjs";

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
  " ": ["Space", 32],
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
  const text = name === "Enter" ? "\r" : name === " " ? " " : undefined;
  await cdp("Input.dispatchKeyEvent", { type: "keyDown", key: name, code, windowsVirtualKeyCode: keyCode, text });
  await cdp("Input.dispatchKeyEvent", { type: "keyUp", key: name, code, windowsVirtualKeyCode: keyCode });
}

async function selectRow(id) {
  assert(await exists(row(id)), "Row exists to select: " + id);
  await evaluate(`document.querySelector(${js(row(id))}).focus({preventScroll:true})`);
  await key(" ");
  await wait(async () => await evaluate(`document.querySelector(${js(row(id))})?.getAttribute('aria-selected')`) === "true",
    id + " selected");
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
      return {left:r.left,right:r.right,top:r.top,bottom:r.bottom,width:r.width,height:r.height,centre:r.left+r.width/2};};
    const idEl=e.querySelector('.id'), chipEl=e.querySelector('.chip'), rr=e.getBoundingClientRect();
    return {id:e.dataset.taskId,level:Number(e.getAttribute('aria-level')),expanded:e.getAttribute('aria-expanded'),
      selected:e.getAttribute('aria-selected'),cell:box('.cell'),disc:box('.disc'),idBox:box('.id'),titleBox:box('.title'),
      dot:box('.flowdot'),chip:box('.chip'),need:box('.need'),main:box('.rowmain'),gut:box('.gut'),
      rowBox:{left:rr.left,right:rr.right},
      idClipped:(${clippedByAncestor})(idEl),
      chipClipped:(${clippedByAncestor})(chipEl),
      guides:[...e.querySelectorAll('.guide')].filter((g)=>g.checkVisibility()).map((g)=>{const r=g.getBoundingClientRect();
        return {level:Number(g.dataset.level),centre:r.left+r.width/2,right:r.right,colour:getComputedStyle(g).backgroundColor};})};})`);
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
  const controls = await evaluate(`[...document.querySelectorAll(${js(container + " > *")})].flatMap((node)=>{
    const target=node.tagName==='LABEL'?[node.querySelector('select,input,.input-wrap')]:node.matches('.subfilters-end')?[...node.children]:[node];
    return target.filter((e)=>e&&e.checkVisibility()).map((e)=>({tag:e.tagName,cls:e.className,h:e.getBoundingClientRect().height}));
  })`);
  assert(controls.length > 0, "Visible outer controls in " + container);
  for (const c of controls) near(c.h, 32, container + " control height " + c.tag + "." + c.cls, 1);
}

/** Guides drop from the ancestor disclosures; ID, title and status chip align in columns across layouts. */
async function geometry(width, fixture = null) {
  const panelWidth = await evaluate("document.querySelector('#view .tree-panel')?.getBoundingClientRect().width ?? 0");
  assert(panelWidth > 0, "Tree panel rendered");
  await toolbarHeights("#view .tree-tools");
  await toolbarHeights("#view .tree-subfilters");
  const rows = await measure();
  assert(rows.length > 0, "Rows shown");
  const wide = panelWidth > 680;
  const isPhone = width <= PHONE_WIDTH;
  const ancestors = [];
  for (const r of rows) {
    const depth = r.level - 1;
    const pd = isPhone ? Math.min(depth, 6) : depth;
    ancestors.length = depth;
    near(r.disc.centre, r.cell.left + pd * STEP + HALF_STEP, r.id + " disclosure centre");
    assert.equal(r.guides.length, pd, r.id + " visible guides");
    for (const guide of r.guides) {
      near(guide.centre, ancestors[guide.level].disc.centre, r.id + " guide " + guide.level);
      if (!wide) assert(guide.right <= r.chip.left + TOLERANCE, r.id + " guide " + guide.level + " strictly left of chip");
    }
    assert(r.titleBox && r.titleBox.width > 0, r.id + " positive visible title width");
    assert.equal(r.idClipped, false, r.id + " ID unclipped");
    assert.equal(r.chipClipped, false, r.id + " chip unclipped");
    if (!wide) {
      assert(r.chip.top >= r.main.bottom - TOLERANCE, r.id + " chip below row 1: " + js(r));
      near(r.chip.left, r.idBox.left, r.id + " narrow chip aligned to ID left", 1);
    }
    if (isPhone) {
      assert(r.disc.height >= 40 - TOLERANCE, r.id + " phone disc height >= 40: " + js(r.disc));
      assert(r.chip.top >= r.disc.bottom - TOLERANCE, r.id + " phone chip below 40px disc");
    }
    ancestors[depth] = r;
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
  same(rows.filter((r) => r.dot).map((r) => r.dot.centre), "Flow dot centre");
  if (wide) {
    same(rows.map((r) => r.chip.left), "Chip left", 1);
    const needs = rows.filter((r) => r.need);
    same(needs.map((r) => r.chip.left - r.need.right), "Needs input to chip distance", 1);
    const cols = await evaluate(`(()=>{
      const task=document.querySelector('#view .tree-cols .col-task');
      const status=document.querySelector('#view .tree-cols .col-status');
      if(!task||!status||!task.checkVisibility()||!status.checkVisibility())return null;
      const tr=task.getBoundingClientRect(), sr=status.getBoundingClientRect();
      return {taskLeft:tr.left+parseFloat(getComputedStyle(task).paddingLeft),statusLeft:sr.left};
    })()`);
    assert(cols, "Visible tree column headers above 680px");
    near(cols.taskLeft, level1[0].idBox.left, "R5 col-task text left === level-1 ID left", 1);
    near(cols.statusLeft, level1[0].chip.left, "R5 col-status left === chip left", 1);
  } else {
    assert.equal(await evaluate("Boolean(document.querySelector('#view .tree-cols')?.checkVisibility())"), false,
      "Tree column headers hidden at <= 680px container");
  }
  if (isPhone && fixture) {
    const deep = rows.find((r) => r.id === fixture.ids.BCN.chain[17]);
    assert.equal(deep.guides.length, 6, "Depth-17 phone row clamped to 6 visible guides");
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
    for (const type of ["mousePressed", "mouseReleased"]) {
      await cdp("Input.dispatchMouseEvent", { type, ...hit.leftPt, button: "left", clickCount: 1 });
    }
    await wait(async () => await evaluate(`document.querySelector(${js(row(rootId))})?.getAttribute('aria-expanded')`) === "false",
      "Pointer click left of root chevron collapses root");
    for (const type of ["mousePressed", "mouseReleased"]) {
      await cdp("Input.dispatchMouseEvent", { type, ...hit.leftPt, button: "left", clickCount: 1 });
    }
    await wait(async () => await evaluate(`document.querySelector(${js(row(rootId))})?.getAttribute('aria-expanded')`) === "true",
      "Pointer click left of root chevron re-expands root");
    for (const type of ["mousePressed", "mouseReleased"]) {
      await cdp("Input.dispatchMouseEvent", { type, ...hit.idPt, button: "left", clickCount: 1 });
    }
    await wait(() => modalRoot(`[data-dialog=task][data-task=${js(rootId)}]`), "First ID character opens the task");
    await closeModal();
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
  await selectRow(ids.milestone);
  const first = await marked();
  await selectRow(ids.spec);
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
  // Whole-row click on .gut or .chip selects and opens the task dialog.
  for (const part of [" .gut", " .chip"]) {
    await press(row(ids.root) + part);
    await wait(() => modalRoot(`[data-dialog=task][data-task=${js(ids.root)}]`), "Clicking" + part + " opens the task dialog");
    await closeModal();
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
  let rows = await shown();
  assert(!rows.has(ids.closed) && !rows.has(ids.answered) && !rows.has(ids.archived), "Open hides closed, answered and archived");
  await noDecisions("open");
  await gesture("document.querySelector(\'[data-focus=\"tree-filter:all\"]\').click()");
  await wait(async () => (await shown()).has(ids.closed), "All shows the closed task");
  rows = await shown();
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
    const expectedPrefix = decision.parent_title !== null
      ? decision.id + " for " + decision.parent_title + ", "
      : decision.id + " · Project decision, ";
    assert(shown.ctx.startsWith(expectedPrefix), shown.ctx);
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
  await wait(() => exists(row(branch) + " .need"), "The branch needs input");
  assert(!(await exists(row(decision))), "The new open decision stays out of the task tree");
  const before = await measure();
  await api("task_answer", { project, task: decision, answer: 1, author: OWNER });
  const started = Date.now();
  for (;;) {
    const gone = !(await exists(row(branch) + " .need"));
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
  await selectRow(target);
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
  const selectVal = async (focusKey, value) => {
    const sel = `[data-focus=${js("tree-subfilter:" + focusKey)}]`;
    assert(await exists(sel), "Subfilter exists: " + sel);
    await evaluate(`(()=>{const e=document.querySelector(${js(sel)});e.value=${js(value)};e.dispatchEvent(new Event('change',{bubbles:true}));})()`);
  };
  await selectVal("ptype", "sub_task");
  await wait(async () => (await query()).ptype === "sub_task" && await exists(row(ids.root) + ".context"),
    "Type subfilter shows context ancestors");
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
    while (!await exists(child) && await exists(more)) {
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
  const pair = load.pairs.find(({ parent, child }) => first.has(parent) && first.has(child));
  assert(pair, "A complete matching branch on page one");
  const match = row(pair.child);
  const collapse = async () => {
    const toggle = row(pair.parent) + " button.disc";
    assert(await exists(toggle));
    assert(await exists(match + ":not([hidden])"));
    await press(toggle);
    await wait(() => exists(match + "[hidden]"), "Filtered mooring branch collapsed");
  };
  await collapse();
  await press(more);
  await wait(async () => await count() === load.total, "Second filtered page loaded");
  await collapse();
  await api("task_note", { project: load.path, task: pair.child, text: "Check mooring", author: OWNER });
  await wait(() => exists(match + ":not([hidden])"), "Live refresh reveals the mooring match");
  const added = load.pairs.filter(({ parent }) => !first.has(parent));
  assert(added.length, "Page two adds parents");
  for (const { parent, child } of added) {
    assert(await exists(row(parent)));
    assert(await exists(row(child) + ":not([hidden])"));
  }
  await session.reload();
  await projectReady();
  await wait(async () => await count() === load.total, "Both filtered pages restored");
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
    assert(await evaluate(`(()=>{
      const input=document.querySelector('#view .tree-tools input');
      input.value='zzzz';
      input.dispatchEvent(new Event('input',{bubbles:true}));
      const clear=document.querySelector('#view .tree-tools .input-clear:not([hidden])');
      if(clear)clear.click();
      return Boolean(clear);
    })()`), "Clear button shown immediately on input");
    await new Promise((done) => setTimeout(done, 260));
    assert(!seen.slice(countBefore).includes("zzzz"), "Clearing before debounce cancels pending zzzz fetch: " + js(seen.slice(countBefore)));
  } finally {
    await lists.remove();
  }
}

async function pageTwoIdWidth(base, api, fixture) {
  const project = fixture.projects.BCN;
  const full = await api.wire("task_list", { project, view: "current", exclude_decisions: true, limit: 256 });
  const shortRows = full.items.filter((item) => item.id.length <= 7);
  const longRows = full.items.filter((item) => item.id.length > 7);
  assert(shortRows.length > 0 && longRows.length > 0, "BCN has both <=7 and >7 char IDs");
  const maxLong = Math.max(...full.items.map((item) => item.id.length));
  const paged = await session.interceptRequests("*/api/TaskService/taskList*", ({ postData }) => {
    const body = readRequest(postData);
    if (body.project !== project) return "continue";
    const items = body.cursor === "p2-long" ? longRows : shortRows;
    const next_cursor = body.cursor === "p2-long" ? null : "p2-long";
    return { fulfill: { status: 200, headers: { "content-type": "application/json" }, body: js({ items, nextCursor: next_cursor }) } };
  });
  try {
    await openProject(base, project, {});
    const readIdCol = () => evaluate("document.querySelector('#view .tree')?.style.getPropertyValue('--id-col') ?? ''");
    assert.equal(await readIdCol(), "7ch", "Page 1 sets --id-col to 7ch");
    const beforeTitle = (await measure()).find((r) => r.id === fixture.ids.BCN.root).titleBox.left;
    await press("#view .more-row button");
    await wait(async () => await readIdCol() === maxLong + "ch", "Page 2 widens --id-col to " + maxLong + "ch");
    const afterRows = await measure();
    const afterTitle = afterRows.find((r) => r.id === fixture.ids.BCN.root).titleBox.left;
    assert(afterTitle > beforeTitle, "Earlier row title shifts right when longer ID arrives on page 2: " + beforeTitle + " -> " + afterTitle);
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
  await mkdir(proj);
  await api("project_add", { project: proj, key: "PRJ" });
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
    return {text:e.innerText,status:e.dataset.status,colour:s.color,background:s.backgroundColor};})()`);
  const completed = await chip(closure.completed), rejected = await chip(closure.rejected);
  assert.deepEqual([completed.text, completed.status], ["Closed", "closed"], "Completed closure reads Closed");
  assert.deepEqual([rejected.text, rejected.status], ["Rejected", "rejected"], "Rejected closure reads Rejected");
  assert.notEqual(rejected.colour, completed.colour, "Rejected chip colour differs from Closed");
  assert.notEqual(rejected.background, completed.background, "Rejected chip background differs from Closed");
  assert.deepEqual((await shownIds()).slice(-2), [closure.completed, closure.rejected], "Rejected closure sorts after other closed tasks");
}

async function standaloneDecisionProject(base, api, fixture) {
  const solo = join(directory, "SOLO");
  await mkdir(solo);
  await api("project_add", { project: solo, key: "SOL" });
  const dec = (await api("task_add", { project: solo, type: "decision", title: "Should SOLO enable nightly checks?",
    options: ["Yes", "No"], author: OWNER })).id;
  await openProject(base, solo, {});
  assert.equal(await evaluate("document.querySelectorAll('#view [role=tab]').length"), 4, "Tabs retained on decision-only project");
  assert.equal(await evaluate("document.querySelector('#project-tab-decisions .tabcount')?.textContent"), "1");
  assert(await exists("#view .empty-tree"), "Task tree is empty");
  assert.equal(await evaluate("document.querySelectorAll('#view [role=treeitem]').length"), 0);
  const railCtx = await evaluate("document.querySelector('#view .project-waiting .qrow .ctx')?.innerText ?? ''");
  assert(railCtx.startsWith(dec + " · Project decision, "), "Rail shows Project decision without null: " + railCtx);
  await checkScreen(fixture.known);
  await press("#view .project-waiting .qrow");
  await wait(() => modalRoot(`[data-dialog=decision][data-decision=${js(dec)}]`), "Rail opens standalone decision dialog");
  const crumb = await evaluate("document.querySelector('dialog#modal .decision-breadcrumb')?.innerText.trim() ?? ''");
  assert.equal(crumb.replace(/\s+/g, " "), "SOLO / Project decisions", "Standalone decision breadcrumb");
  await closeModal();
  await press("#project-tab-timeline");
  await wait(() => exists("#project-panel .timeline-event"), "Standalone decision appears in Timeline");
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
  await mkdir(load);
  await api("project_add", { project: load, key: "LOD" });
  const pairs = [];
  for (let n = 1; n <= LOAD_TASKS / 2; n += 1) {
    const parent = (await api("task_add", { project: load, type: "task", title: "Inspect mooring ring " + n, author: OWNER })).id;
    const child = (await api("task_add", { project: load, type: "sub_task", title: "Grease mooring ring " + n,
      parent, author: OWNER })).id;
    pairs.push({ parent, child });
  }
  return { path: load, pairs, total: LOAD_TASKS, ...pairs[0] };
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
    await geometry(width, fixture);
    await roles();
    await noOverflow();
    await checkScreen(fixture.known);
    const status = await header(fixture, api);
    await tags(fixture);
    await selectionGuides(fixture);
    await keyboard(fixture);
    await projectSubfilters(base, fixture);
    await pageTwoIdWidth(base, api, fixture);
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
    await waitingRail(fixture, status);
    await session.previewsActivate();
    await history(base, fixture);
    await storedState(base, fixture);
    await loadMore(base, load, width);
    await noOverflow();
    await empty(base, fixture);
    await noOverflow();
  }, { phone: true });
  await decisionProjectionAndTopLevel(base, api);
  await standaloneDecisionProject(base, api, fixture);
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
