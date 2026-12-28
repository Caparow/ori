// One task query, two representations. Drive both served views and the real continuation through Chrome.
import assert from "node:assert/strict";
import { mkdtemp, realpath, rm } from "node:fs/promises";
import { tmpdir } from "node:os";
import { join, resolve } from "node:path";
import { mousePress, pressKey } from "./support/input.mjs";
import { OWNER, pageProbes } from "./support/page.mjs";
import { adminApi, calls, finishSuite, portalSession, registerProject, startFixture, withParkedProjects } from "./support/portal.mjs";

const binary = resolve(process.argv[2] || "./result/bin/ori");
const directory = await realpath(await mkdtemp(join(tmpdir(), "ori-swimlanes-")));
const session = portalSession(directory);
const { cdp, evaluate, wait, viewport, navigate, captureRequests } = session;
const { attr, exists, text, shown, gone, node, visible } = pageProbes(evaluate, wait);
const js = JSON.stringify;
const press = key => pressKey(cdp, key);
const click = selector => mousePress(cdp, evaluate, wait, selector);
const focus = selector => node(selector, "focus()");
const count = selector => evaluate("document.querySelectorAll(" + js(selector) + ").length");
const active = selector => evaluate("document.activeElement.matches(" + js(selector) + ")");
const title = id => '[data-task-id="' + id + '"] .swim-card-open';
const card = id => '.swim-card[data-task-id="' + id + '"]';
const row = id => '[role=treeitem][data-task-id="' + id + '"]';
const TREE = "[data-task-view=tree]";
const BOARD = "[data-task-view=swimlanes]";
const OPEN = ".swim-card-open";
const STOP = OPEN + '[tabindex="0"]';
const LOAD = ".swim-load";
const BAR = ".swim-narrow-bar";
const HINT = ".flow-hint:popover-open";
const DIALOG = "#modal[open]";
const ALERT = ".workspace-read-error";
const route = (base, project) => base + "?" + new URLSearchParams(project ? { view: "project", project, tab: "tasks" } : { view: "tasks" });
const frame = () => evaluate("new Promise(resolve => requestAnimationFrame(() => requestAnimationFrame(() => resolve(true))))");

async function switchTo(picker) {
  const url = await evaluate("location.href");
  const requests = await captureRequests(() => click(picker));
  assert.deepEqual(requests.filter(request => new URL(request.url).pathname !== "/favicon.svg").map(request => request.url), [], "Changing task representation uses the loaded page");
  assert.equal(await evaluate("location.href"), url);
  assert.equal(await attr(picker, "aria-pressed"), "true");
  assert.equal(await count(picker === BOARD ? "[role=treeitem]" : ".swim-panel"), 0);
}

async function oneStop() {
  assert.equal(await count(STOP), 1);
  assert(await visible(STOP));
}

async function assertHit() {
  await frame();
  const result = await evaluate(`(() => {
    const active = document.activeElement, card = active.closest(".swim-card");
    if (!card) return active.outerHTML.slice(0, 150);
    const rect = active.getBoundingClientRect(), box = card.getBoundingClientRect();
    const hit = document.elementFromPoint(rect.left + rect.width / 2, rect.top + rect.height / 2);
    const sc = card.closest(".swim-scroll"), port = sc.getBoundingClientRect();
    const top = Math.max(document.querySelector(".top").getBoundingClientRect().bottom,
      ...[...document.querySelectorAll(".swim-col-heads,.swim-narrow-bar")].map(x=>x.getBoundingClientRect().bottom),
      card.closest(".swim-lane").querySelector(".swim-lane-head").getBoundingClientRect().bottom);
    const bottom = Math.min(innerHeight, port.top + sc.clientHeight);
    const whole = box.height <= bottom - top + 0.5 ? box : rect;
    if (active.contains(hit) && whole.top >= top - 1 && whole.bottom <= bottom + 1 &&
      box.left >= port.left - 1 && box.right <= port.left + sc.clientWidth + 1) return true;
    return { active:active.textContent, hit:hit?.className, top,bottom, box:box.toJSON(),port:port.toJSON() };
  })()`);
  assert.equal(result, true, "Card clears sticky headers and remains clickable: " + js(result));
}

async function openAndReturn(trigger, id) {
  await shown(DIALOG);
  await shown(DIALOG + " [data-dialog=task][data-task=" + js(id) + "]");
  await press("Escape");
  await gone(DIALOG);
  await wait(() => active(trigger), "Return to " + trigger);
  await oneStop();
}

async function resizeFocusedCard(base, archived) {
  await viewport(834, 470);
  await navigate(route(base, null) + "&wfilter=archived");
  await shown(row(archived));
  await switchTo(BOARD);
  await shown(BAR);
  await focus(".swim-lane .workspace-open-project");
  await press("Tab");
  assert(await active(title(archived) + ":focus-visible"));
  await assertHit();
  await viewport(835, 470);
  await frame();
  assert(!await visible(BAR));
  assert(await active(title(archived) + ":focus-visible"));
  await assertHit();
}

async function returnToAncestor(ancestor, child) {
  await switchTo(TREE);
  assert.equal(await attr(row(ancestor), "aria-expanded"), "false", "Board leaves expansion intact");
  assert(await active(row(ancestor)), "A hidden child returns to its nearest visible ancestor");
  assert.equal(await attr(row(ancestor), "aria-selected"), "true");
  assert.equal(await attr(row(ancestor), "tabindex"), "0");
  assert.equal(await attr(row(child), "aria-selected"), "false");
  assert(!await visible(row(child)));
  await switchTo(BOARD);
  assert.equal(await attr(title(ancestor), "aria-current"), "true");
  await oneStop();
}

async function scope(base, project, ids) {
  await viewport(1440, 900);
  await navigate(route(base, project));
  await shown(row(ids.root));
  assert.equal(await attr(TREE, "aria-pressed"), "true");
  const before = await evaluate(`[...document.querySelectorAll('[role=treeitem]')].map(e=>e.dataset.focus).sort()`);
  if (await attr(row(ids.root), "aria-expanded") === "true") await click(row(ids.root) + " .disc");
  assert(!await visible(row(ids.pass_child)));
  await switchTo(BOARD);
  await oneStop();
  const after = await evaluate(`[...document.querySelectorAll('.swim-card-open')].map(e=>e.dataset.focus.replace(/^swim:/,'tree:')).sort()`);
  assert.deepEqual(after, before, "Every task appears once with its project, including descendants of folded rows");
  assert.equal(await count(".swim-col-head"), 4);
  const lane = ".swim-lane:has(" + card(ids.root) + ")";
  assert.equal(await attr(lane, "aria-label"), project ? ids.root + " Release the harbour beacon" : "BCN");
  const collapse = lane + " .disc";
  const heads = await text(".swim-col-heads");
  await click(collapse);
  assert(!await visible(title(ids.root)));
  assert.equal(await text(".swim-col-heads"), heads, "Collapsed lanes still count toward loaded totals");
  await oneStop();
  await click(collapse);
  assert(await visible(title(ids.root)));
  assert.equal(await count(".swim-card button button"), 0);
  assert.equal(await count(".swim-card[data-task-id='ATL-T-1']"), project ? 0 : 2);
  assert.equal(await count(card(ids.pass_child) + " button.task-tag"), 2);
  assert.equal(await text(card(ids.pass_child) + " .task-tag-more"), "+1");
  assert(await exists(card(ids.defect) + " .sev .sr"));
  const head = project ? ".swim-root-link" : ".workspace-group-head";
  await shown(head);
  const link = card(ids.pass_child) + " .swim-parent-btn";
  await focus(title(ids.pass_child));
  await press(" ");
  await shown(HINT);
  assert(!await exists(DIALOG));
  await assertHit();
  await press("Tab");
  assert(await active(link));
  await press("Enter");
  await openAndReturn(link, ids.milestone);
  assert.equal(await attr(title(ids.milestone), "aria-current"), "true");
  await click(card(ids.pass_child) + " .flow-info");
  await shown(HINT);
  assert(!await exists(DIALOG));
  await press("Escape");
  await gone(HINT);
  await click(title(ids.pass_child));
  await openAndReturn(title(ids.pass_child), ids.pass_child);
  await returnToAncestor(ids.root, ids.pass_child);
  await switchTo(TREE);
  await click(row(ids.root) + " .disc");
  if (await attr(row(ids.milestone), "aria-expanded") === "true") await click(row(ids.milestone) + " .disc");
  await switchTo(BOARD);
  await focus(title(ids.pass_child));
  await press(" ");
  await shown(HINT);
  assert.equal(await attr(title(ids.pass_child), "aria-current"), "true");
  await press("Escape");
  await gone(HINT);
  await returnToAncestor(ids.milestone, ids.pass_child);
  if (project) {
    const root = '.swim-root-link[data-focus$="#' + ids.root + ':root"]';
    await click(root);
    await openAndReturn(root, ids.root);
    await focus(title(ids.root));
    await press("ArrowRight");
    assert(await active(title(ids.defect)));
    await press("ArrowRight");
    assert(await active(title(ids.defect)), "Right never crosses a lane");
    await press("ArrowLeft");
    await press("ArrowDown");
    assert(await active(title(ids.milestone)));
  }
  for (const [width, height] of [[1440, 900], [project ? 1240 : 1040, 550], [390, 680]]) {
    await viewport(width, height);
    await frame();
    assert.equal(await evaluate("document.documentElement.scrollWidth"), width);
    assert.equal(await visible(BAR), width === 390);
    await focus(title(ids.root));
    for (const key of ["End", "ArrowUp", "Home", "ArrowDown"]) {
      await press(key);
      await assertHit();
    }
  }
  assert.equal(await count(card(ids.pass_child) + " button.task-tag"), 0);
  await shown('.swim-cell[data-status=blocked][role=group][aria-label^="Blocked,"] .swim-cell-subhead .swim-col-label');
  for (const control of [title(ids.pass_child), link, card(ids.pass_child) + " .flow-info"]) {
    assert(await node(control, "getBoundingClientRect().height") >= 40, "Touch height for " + control);
  }
  const blocked = '.swim-narrow-btn[data-status=blocked]';
  await click(blocked);
  assert.equal(await attr(blocked, "aria-pressed"), "true");
  assert(!await visible(title(ids.root)));
  assert(await visible(title(ids.defect)));
  assert.equal(await node(".tree-tools select", "value"), "");
  await oneStop();
  await viewport(1440, 900);
  await shown(title(ids.root));
  await shown(card(ids.pass_child) + " button.task-tag");
  await wait(async () => await attr(blocked, "aria-pressed") === "false", "Widening clears only the local status focus");
  await click(card(ids.pass_child) + ' button[data-task-tag="lens"]');
  await wait(async () => await count(OPEN) === 1, "Filter matches one card");
  assert(await visible(title(ids.pass_child)));
  assert(!await exists(DIALOG));
  if (project) {
    await shown(".swim-context-pill");
    assert.equal(await text(".swim-root-link .id"), ids.root);
    assert.equal(await count(".swim-parent-btn"), 1);
  }
  await switchTo(TREE);
  await shown(row(ids.pass_child));
  assert(await exists(row(ids.root) + ".context"));
  await switchTo(BOARD);
  assert.equal(await count(OPEN), 1);
  await click(".tree-tools .tag-filter");
  await shown(".tag-popover:popover-open");
  await press("Escape");
  await gone(".tag-popover:popover-open");
  assert.deepEqual(session.errors, []);
}

async function liveReturn(base, api, project) {
  const add = async (title, fields) => (await api("task_add", { project, type: "task", title, author: OWNER, ...fields })).id;
  const root = await add("Inspect mooring ropes", { status: "in-progress" });
  const first = await add("Inspect the fore line", { parent: root });
  const second = await add("Inspect the aft line", { parent: root });
  await viewport(1440, 900);
  await navigate(route(base, project));
  await shown(row(first));
  await switchTo(BOARD);
  await focus(title(first));
  await press("Enter");
  await shown(DIALOG + " [data-dialog=task][data-task=" + js(first) + "]");
  await api("task_update", { project, task: first, status: "closed", disposition: "completed", reason: "Inspected", author: OWNER });
  await gone(title(first));
  assert(await exists(DIALOG));
  await press("Escape");
  await gone(DIALOG);
  await frame();
  assert(await active(title(second)), "Removed card returns to its next sibling. Focus reached " + await evaluate("document.activeElement.outerHTML.slice(0,140)"));
  await oneStop();
  await click(title(second));
  await shown(DIALOG + " [data-dialog=task][data-task=" + js(second) + "]");
  await api("task_update", { project, task: second, status: "paused", author: OWNER });
  await shown(title(second) + '[data-status="paused"]');
  await press("Escape");
  await gone(DIALOG);
  await frame();
  assert(await active(title(second)), "A moved task keeps its opener");
  await oneStop();
}

async function unreadable(base, projects, ids) {
  await viewport(1040, 650);
  await withParkedProjects([projects.ATL2], async () => {
    await navigate(route(base, null));
    await shown(row(ids.root));
    await switchTo(BOARD);
    await shown(ALERT + " button");
    assert.match(await text(".swim-lane:has(.workspace-read-error)"), /Unreadable/);
    await node(".swim-scroll", "scrollTo(300,0)");
    assert.equal(await count(ALERT), 1);
  });
  await click(ALERT + " button");
  await gone(ALERT);
  await withParkedProjects([projects.ATL, projects.ATL2], async () => {
    await navigate(route(base, null));
    await shown(row(ids.root));
    await switchTo(BOARD);
    await shown(".tree-read-errors .readerr-toggle");
    assert.match(await text(".tree-read-errors"), /Unavailable projects: 2/);
    assert.equal(await count(ALERT), 0);
  });
}

async function paged(base, api, project) {

  await registerProject(api, project, "BAY");
  const add = async (title, fields) => (await api("task_add", { project, type: "task", title, author: OWNER, ...fields })).id;
  for (let n = 1; n <= 257; n += 1) await add("Inspect berth " + n, n <= 51 ? { tags: ["dock"] } : {});
  const scope = { project, view: "current", limit: 256, exclude_decisions: true };
  const leading = await api("task_list", scope);
  const size = leading.items.length;
  // The byte limit can end a page before the row limit. Place the child across the observed boundary.
  const root = leading.items.at(-1).id;
  const child = await add("First matching child", { parent: root });
  const firstPage = await api("task_list", scope);
  assert.equal(firstPage.items.at(-1).id, root);
  const next = await api("task_list", { ...scope, cursor: firstPage.next_cursor });
  assert.equal(next.items[0].id, child);
  assert.equal(next.next_cursor, null);
  await viewport(1280, 800);
  const request = await captureRequests(async () => {
    await navigate(route(base, project));
    await shown(row(root));
  });
  assert(calls(request, "task_list").some(call => call.limit === 256 && call.exclude_decisions));
  await switchTo(BOARD);
  assert.equal(await count(OPEN), size);
  assert.equal(await count(".swim-lane"), 1);
  assert.equal(await count(".swim-root-link"), 0);
  assert.equal(await node(card(root), 'closest(".swim-lane").querySelector("b").textContent'), "Standalone tasks");
  assert.equal(await attr(".swim-lane", "aria-label"), "Standalone tasks");
  assert(await exists('.swim-col-head[data-status=blocked] .swim-col-count[title^="0 loaded"]'));
  assert.equal(await node(".swim-col-head[data-status=blocked] .swim-col-count", "firstChild.data"), "0+");
  assert.equal(await node(".swim-root-count", "textContent"), size + "+ shown");
  assert(!await exists(".swim-scroll " + LOAD));
  const select = title(root);
  await click(card(root) + " .flow-info");
  assert.equal(await attr(select, "aria-current"), "true");
  await click(LOAD);
  await shown(title(child));
  assert.equal(await count(OPEN), 258);
  assert.equal(await count(".swim-root-link"), 1);
  assert.equal(await node(card(root), 'closest(".swim-lane").querySelector(".swim-root-link .id").textContent'), root);
  assert.equal(await attr(select, "aria-current"), "true");
  assert(await active(title(child)), "The disappearing continuation focuses the new card");
  await assertHit();
  assert(!await exists(LOAD));
  assert.equal(await node(".swim-col-head[data-status=blocked] .swim-col-count", "firstChild.data"), "0");
  const beforeMove = await node(card(child), "getBoundingClientRect().top");
  const update = (task, changes) => api("task_update", { project, task, author: OWNER, ...changes });
  await update(child, { status: "blocked", reason: "Waiting for a berth" });
  await shown(title(child) + '[data-status="blocked"]');
  assert(await active(title(child)));
  await assertHit();
  assert(Math.abs(await node(card(child), "getBoundingClientRect().top") - beforeMove) <= 1, "The promoted card stays below the headings");
  await node(".swim-scroll", "scrollTo(55,1250)");
  await focus(".tree-tools input");
  await update(child, { title: "Second inspection" });
  await wait(async () => await text(title(child)) === "Second inspection", "Live title update");
  assert(await active(".tree-tools input"), "A live update leaves the input focused");
  assert.equal(await node(".swim-scroll", "scrollTop"), 1250);
  assert.equal(await node(".swim-scroll", "scrollLeft"), 55);
  await switchTo(TREE);
  assert.equal(await count("[role=treeitem]"), 258);
  await switchTo(BOARD);
  await click('[data-focus="tree-filter:all"]');
  await shown(".swim-col-head[data-status=closed]");
  if (await exists(LOAD)) await click(LOAD);
  await shown(title(child));
  await update(root, { status: "closed", disposition: "rejected", reason: "Superseded" });
  await shown(card(root) + " .chip[data-status=rejected]");
  assert.equal(await attr(title(root), "data-status"), "closed");
  await click('[data-focus="tree-filter:open"]');
  await gone(".swim-col-head[data-status=closed]");
  await click('[data-focus="tree-subfilter:proot"]');
  await shown(".swim-root-head b");
  assert.equal(await text(".swim-root-head b"), "Top-level tasks");
  assert.equal(await attr(".swim-lane", "aria-label"), "Top-level tasks");
  assert.equal(await count(".swim-root-link"), 0);

  const workspace = await captureRequests(async () => {
    await navigate(route(base, null));
    await shown("[role=treeitem]");
  });
  assert(calls(workspace, "task_list").some(call => call.limit === 50 && call.exclude_decisions));
  await switchTo(BOARD);
  assert.equal(await count(OPEN), 50);
  assert.equal(await count(".swim-col-count[title]"), 4);
  await viewport(390, 720);
  await shown(BAR);
  assert.equal(await node(BAR + " .swim-pill-count", "firstChild.data"), "50+");
  const first = await node(OPEN, "dataset.focus");
  await focus(LOAD);
  await press("Enter");
  await wait(async () => await count(OPEN) === 100, "Second workspace page");
  assert(await active(LOAD));
  assert.equal(await node(OPEN, "dataset.focus"), first);
  await switchTo(TREE);
  assert.equal(await count("[role=treeitem]"), 100);
  await switchTo(BOARD);
  assert.equal(await count(OPEN), 100);

  await navigate(route(base, null) + "&wtag=dock");
  await shown("[role=treeitem]");
  await switchTo(BOARD);
  const paused = BAR + ' [data-status="paused"]';
  await click(paused);
  assert.equal(await node(paused + " .swim-pill-count", "firstChild.data"), "0+");
  const status = ".swim-panel [role=status]";
  const before = await node(status, "textContent");
  await focus(LOAD);
  await press("Enter");
  await gone(LOAD);
  assert(await active(BOARD));
  assert.equal(await count(STOP), 0);
  assert.equal(await count(OPEN), 51);
  assert.equal(await node(paused + " .swim-pill-count", "firstChild.data"), "0");
  await shown(".swim-narrow-empty");
  assert.match(await text(".swim-narrow-empty"), /No paused tasks/);
  assert.equal(before, "", "An empty status is mounted before loading");
  assert.match(await text(status), /All 51 tasks loaded\. 0 paused tasks visible\./);
  assert.deepEqual(session.errors, []);
}

let seeded;
let failure;
try {
  seeded = await startFixture(binary, await realpath(await mkdtemp(join(directory, "fixture-"))), []);
  const { projects, ids, port } = seeded.fixture;
  const base = "http://127.0.0.1:" + port + "/";
  const api = adminApi(port);
  await api("task_update", { project: projects.BCN, task: ids.BCN.pass_child, tags: ["safety", "lens", "review"], author: OWNER });
  await session.start();
  await resizeFocusedCard(base, ids.BCN.archived);
  await scope(base, projects.BCN, ids.BCN);
  await scope(base, null, ids.BCN);
  await unreadable(base, projects, ids.BCN);
  await liveReturn(base, api, projects.BCN);
  await paged(base, api, join(directory, "BAY"));
  assert.deepEqual(session.errors, []);
  console.log("Swimlanes and Tree verified across both Tasks views.");
} catch (error) {
  failure = error;
  throw error;
} finally {
  await finishSuite(session, failure, [() => seeded?.stop(), () => rm(directory, { recursive: true, force: true })]);
}
