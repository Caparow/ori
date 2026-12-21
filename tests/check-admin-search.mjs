import assert from "node:assert/strict";
import { execFileSync, spawn } from "node:child_process";
import { once } from "node:events";
import { mkdir, mkdtemp, realpath, rename, rm, stat, writeFile } from "node:fs/promises";
import { tmpdir } from "node:os";
import { join, resolve } from "node:path";
import { createInterface } from "node:readline";
import { setTimeout as delay } from "node:timers/promises";
import { fileURLToPath } from "node:url";
import { adminApi, readRequest, ownerWrites, portalSession, startFixture } from "./support/portal.mjs";

const ori = resolve(process.argv[2] || "./result/bin/ori");
const OWNER = { kind: "owner" };
const MODAL = "dialog#modal[open]";
const SEARCH = MODAL + " [data-dialog=search]";
const INPUT = SEARCH + " input";
const RESULTS = SEARCH + " #search-results";
const FIX = SEARCH + " #search-semantic-fix";
const TRIGGER = '#top button[aria-label="Search all projects"]';
const PHRASE = "BeaconScopeMarker";
const INDEX_FILE = "portal-search-index.txt";
const INDEX_TEXT = "PartialCoverageMarker";
const PAGING = "Survey note [1-3][0-9]\\b";
const SETTINGS_PATH = "/api/StatusService/settings";
const QUERY_PATH = "/api/SearchService/searchQuery";
const SEMANTIC_TITLE = "Restore interrupted transfers when the laptop wakes up.";
const SEMANTIC_TEXT = "Restart downloads after notebook sleep";
const KEY_CODES = { "/": ["Slash", 191], Escape: ["Escape", 27], Enter: ["Enter", 13],
  ArrowUp: ["ArrowUp", 38], ArrowDown: ["ArrowDown", 40] };
const js = JSON.stringify;

const directory = await realpath(await mkdtemp(join(tmpdir(), "ori-admin-search-")));
const session = portalSession(directory);
const { navigate, wait, evaluate, cdp, captureRequests, forEachLayout, checkScreen, previewsActivate, errors } = session;
let lexical;
let vectors;
const release = join(directory, "release");

const node = (selector, property) => evaluate(`document.querySelector(${js(selector)})?.${property} ?? null`);
const text = (selector) => node(selector, "innerText");
const attr = (selector, name) => node(selector, `getAttribute(${js(name)})`);
const exists = (selector) => evaluate(`Boolean(document.querySelector(${js(selector)}))`);
const visible = (selector) => evaluate(`Boolean(document.querySelector(${js(selector)})?.checkVisibility())`);
const focused = (selector) => evaluate(`document.activeElement.matches(${js(selector)})`);
const ready = (selector) => wait(() => exists(selector), selector);
const gone = (selector) => wait(async () => !await exists(selector), selector + " disappears");
const count = (selector) => evaluate(`document.querySelectorAll(${js(selector)}).length`);
const contains = (selector, value) => wait(async () => (await text(selector))?.includes(value), selector + " contains " + value);
const idle = () => wait(async () => await attr(RESULTS, "aria-busy") === "false", "Search results loaded");
const project = (fixture) => fixture.projects.BCN;
const origin = (fixture) => "http://127.0.0.1:" + fixture.port;
const url = (fixture, params) => origin(fixture) + "/" + (params ? "?" + new URLSearchParams(params) : "");
const control = (key) => SEARCH + ' button[data-focus=' + js("search-" + key) + ']';
const group = (path, id) => RESULTS + ' [data-project=' + js(path) + '][data-task-id=' + js(id) + ']';
const file = (name) => 'a[data-artifact=' + js(name) + ']';
const settingRequests = (requests) => requests.filter(({ url }) => url.endsWith(SETTINGS_PATH));
const pressed = (selector) => attr(selector, "aria-pressed");

function startWithIndexingHold(path) {
  const darwin = process.platform === "darwin";
  const shim = join(directory, darwin ? "pause-search.dylib" : "pause-search.so");
  execFileSync("cc", ["-std=c11", "-O2", ...(darwin ? ["-dynamiclib"] : ["-shared", "-fPIC"]),
    fileURLToPath(new URL("./support/pause-search.c", import.meta.url)), "-o", shim, ...(darwin ? [] : ["-ldl"])]);
  const env = { [darwin ? "DYLD_INSERT_LIBRARIES" : "LD_PRELOAD"]: shim,
    ORI_TEST_RENAME_ARM: join(directory, "arm"), ORI_TEST_RENAME_ENTERED: join(directory, "entered"),
    ORI_TEST_RENAME_RELEASE: release, ORI_TEST_RENAME_NAME: INDEX_FILE };
  // Set the preload variable in Python so it is passed directly to Ori on Darwin as well as Linux.
  const bootstrap = "import json, os, runpy, sys; os.environ.update(json.loads(sys.argv.pop(1))); " +
    "sys.argv.pop(0); runpy.run_path(sys.argv[0], run_name='__main__')";
  const fixture = spawn("python3", ["-c", bootstrap, JSON.stringify(env),
    fileURLToPath(new URL("./support/portal_fixture.py", import.meta.url)), ori, path],
  { stdio: ["pipe", "pipe", "inherit"] });
  const exited = once(fixture, "exit");
  const lines = createInterface({ input: fixture.stdout });
  return {
    async read() {
      const first = await lines[Symbol.asyncIterator]().next();
      assert(!first.done, "Lexical fixture printed its JSON line");
      return JSON.parse(first.value);
    },
    async stop() {
      lines.close();
      fixture.stdin.end();
      const [status] = await exited;
      assert.equal(status, 0, "Lexical fixture exit status");
    },
  };
}

async function mouse(point) {
  for (const type of ["mousePressed", "mouseReleased"]) {
    await cdp("Input.dispatchMouseEvent", { type, ...point, button: "left", clickCount: 1 });
  }
}

async function click(selector) {
  const point = await wait(() => evaluate(`(()=>{
    const e=document.querySelector(${js(selector)});
    if(!e||e.disabled||!e.checkVisibility())return null;
    e.scrollIntoView({block:"center",inline:"nearest"});
    const r=e.getBoundingClientRect(),x=r.left+r.width/2,y=r.top+r.height/2;
    return e.contains(document.elementFromPoint(x,y))?{x,y}:null;
  })()`), "Clickable " + selector);
  await mouse(point);
}

async function key(name) {
  const [code, windowsVirtualKeyCode] = KEY_CODES[name];
  await cdp("Input.dispatchKeyEvent", { type: "keyDown", key: name, code, windowsVirtualKeyCode,
    text: name === "/" ? name : name === "Enter" ? "\r" : undefined });
  await cdp("Input.dispatchKeyEvent", { type: "keyUp", key: name, code, windowsVirtualKeyCode });
}

async function type(query) {
  await evaluate(`(()=>{const input=document.querySelector(${js(INPUT)});input.focus();input.select();})()`);
  await cdp("Input.insertText", { text: query });
  assert.equal(await node(INPUT, "value"), query);
}

async function querySent(action, where) {
  const requests = await captureRequests(async () => {
    await action();
    await idle();
  });
  const matches = requests.filter(({ url }) => url.endsWith(QUERY_PATH)).map(({ postData }) => readRequest(postData));
  assert.equal(matches.length, 1, JSON.stringify(matches));
  const [actual] = matches;
  for (const [field, value] of Object.entries(where)) assert.deepEqual(actual[field], value, "Search body " + field);
  return actual;
}

async function searchScreen(fixture) {
  await checkScreen(fixture.known);
  assert.equal(await count(SEARCH + " [data-preview]"), 0, "Search results are entry links");
  assert(await evaluate("document.documentElement.scrollWidth <= innerWidth"), "No horizontal overflow");
  assert(await evaluate(`(()=>{
    const e=document.querySelector(${js(RESULTS)});
    return e.scrollWidth<=e.clientWidth;
  })()`), "Search results fit horizontally");
}

async function waitIndex(api, args, predicate) {
  const deadline = Date.now() + 90_000;
  for (;;) {
    const page = await api("search_query", { verbose: true, ...args });
    if (predicate(page)) return page;
    assert(Date.now() < deadline, "Index condition timed out: " + JSON.stringify(page.coverage));
    await delay(150);
  }
}

async function seedFields(fixture, api) {
  const since = new Date().toISOString();
  const scope = { project: project(fixture), author: OWNER };
  const { id: task } = await api("task_add", {
    ...scope, type: "task", status: "planned",
    title: "Éléments " + PHRASE + " for the harbour beacon release", desc: "Résumé " + PHRASE,
  });
  await api("task_note", { ...scope, task, text: "前文 " + PHRASE });
  await api("task_log", { ...scope, task, text: "π " + PHRASE });
  await ownerWrites(api, scope.project, since);
  const page = await waitIndex(api, { project: scope.project, text: PHRASE, mode: "exact" },
    ({ items, partial }) => !partial && items.filter((hit) => hit.task_id === task).length === 4);
  assert.deepEqual(new Set(page.items.map(({ field }) => field)), new Set(["title", "description", "note", "log"]));
  return task;
}

async function searchContextChange(fixture) {
  const expanded = await evaluate(`(async()=>{
    const {openSearch}=await import("/admin/search.js");
    const vocabulary=await import("/admin/vocabulary.js");
    const ui={vocabulary,router:{route:()=>({project:null})},projects:{name:()=>"BCN"},
      api:{settings:async()=>({semantic_search:false,semantic_fix:"Restart."})}};
    let root;
    const search={search:""};
    const view=openSearch(ui,{show:node=>{root=node;}},search);
    await view.refresh({canApply:()=>true});
    const info=()=>root.querySelector('[data-focus=search-semantic-info]');
    info().click();
    const before=info().getAttribute("aria-expanded");
    view.update({project:${js(project(fixture))},search});
    return [before,info().getAttribute("aria-expanded")];
  })()`);
  assert.deepEqual(expanded, ["true", "false"], "A retained Search layer resets help when the project changes");
}

async function searchGeometry(width) {
  const options = SEARCH + " .search-options";
  const wrap = SEARCH + " .search-input-wrap";
  await ready(wrap);
  assert.equal(await evaluate(`getComputedStyle(document.querySelector(${js(wrap)})).outlineWidth`), "2px");
  await ready(control("scope-project"));
  const [queryBox] = await session.rects(wrap);
  const [scopeBox] = await session.rects(options + " > .seg");
  assert(scopeBox && Math.abs(queryBox.left - scopeBox.left) <= 1);
  for (const [selector, countExpected, height] of [[".seg", 2, 32], [".filter-chip", 4, 32],
    [".search-semantic-info", 1, width <= 760 ? 40 : 32]]) {
    const controls = options + " " + selector;
    assert.equal(await count(controls), countExpected);
    const boxes = await session.rects(controls);
    for (const box of boxes) assert(Math.abs(box.height - height) <= 1, selector + " " + box.height);
    if (width === 820 && selector === ".filter-chip") assert(boxes.every(box => Math.abs(box.top - boxes[0].top) <= 1));
  }
  if (width === 1440) {
    const groups = options + " > :not(.search-settings)";
    assert.equal(await count(groups), 3);
    const boxes = await session.rects(groups);
    assert(boxes.every(box => Math.abs(box.top - boxes[0].top) <= 1), JSON.stringify(boxes));
  }
}

async function debounce(fixture) {
  await navigate(url(fixture, { project: project(fixture), search: "" }));
  await ready(control("semantic-info"));
  const burst = () => evaluate(`(()=>{
    const input=document.querySelector(${js(INPUT)});
    for(const value of ["B","Be","Beacon"]){
      input.value=value;
      input.dispatchEvent(new Event("input",{bubbles:true}));
    }
    return document.querySelector(${js(RESULTS)}).getAttribute("aria-busy");
  })()`);
  await querySent(async () => assert.equal(await burst(), "true"), { text: "Beacon" });
  await ready(RESULTS + " .search-new-tab svg");
  const clear = SEARCH + " .input-clear";
  await click(clear);
  await idle();
  assert(await focused(INPUT));
  assert.equal(await count(RESULTS + " .search-hit"), 0);
  let held = false;
  let latest;
  const hold = await session.interceptRequests("*" + QUERY_PATH, ({ postData }) => {
    if (readRequest(postData).text !== "EarlierUnmatchedQuery") return "continue";
    held = true;
    return "hold";
  });
  try {
    await type("EarlierUnmatchedQuery");
    await wait(() => held, "Earlier query held");
    await type(PHRASE);
    await idle();
    await contains(RESULTS, PHRASE);
    latest = await text(RESULTS);
    await session.releaseResponse(hold, "text", QUERY_PATH);
  } finally {
    await hold.remove();
  }
  await idle();
  assert.equal(await text(RESULTS), latest);
  await click(clear);
  await idle();
  await key("Escape");
  await gone(MODAL);
}

async function scrollAfterSearch(fixture) {
  await navigate(url(fixture));
  await ready("#view [data-view=needs] .queue [data-group]");
  let held = false;
  const hold = await session.interceptRequests("*" + SETTINGS_PATH, () => {
    held = true;
    return "hold";
  });
  try {
    await key("/");
    await ready(INPUT);
    await wait(() => held, "Search settings held");
    await type(PHRASE);
    await key("Escape");
    await gone(MODAL);
    await evaluate('document.addEventListener("scrollend", () => window.scrolled = scrollY, { once: true })');
    await cdp("Input.dispatchMouseEvent", { type: "mouseWheel", x: 600, y: 400, deltaX: 0, deltaY: 1304 });
    const scrolled = await wait(() => evaluate("window.scrolled"), "Dashboard scrolled after closing search");
    await session.releaseResponse(hold, "text", SETTINGS_PATH);
    assert.equal(await evaluate("scrollY"), scrolled, "Late search settings preserve dashboard scrolling");
  } finally {
    await hold.remove();
  }
}

async function openingAndChips(fixture, task, width) {
  await navigate(url(fixture));
  await ready("#view [data-view=needs] h1");
  await checkScreen(fixture.known);
  await previewsActivate();
  await ready("#view [data-view=needs] h1");
  const onOpen = await captureRequests(async () => {
    await key("/");
    await ready(INPUT);
    await ready(control("semantic-info"));
  });
  assert(await focused(INPUT), "Slash focuses the search input");
  assert.equal(await text(SEARCH + " .search-scope-note"), "Searching all projects", "Workspace defaults to all projects");
  assert.equal(await exists(control("scope-project")), false, "The workspace has no current project");
  assert.equal(await exists(control("scope-all")), false, "The workspace shows a scope note without scope buttons");
  assert.equal(await pressed(control("ranked")), "true");
  assert.equal(await pressed(control("active")), "true");
  assert.equal(await attr(control("semantic"), "aria-disabled"), "true");
  assert.equal(await attr(control("semantic"), "aria-describedby"), "search-semantic-fix");
  assert.equal(await visible(control("semantic-info")), true);
  assert.equal(await attr(control("semantic-info"), "aria-label"), "Why Similar meaning is off");
  assert.equal(await attr(control("semantic-info"), "aria-expanded"), "false");
  assert.equal(await attr(control("semantic-info"), "aria-controls"), "search-semantic-fix");
  assert.equal(await count(FIX), 1, "The collapsed disclosure controls an existing notice");
  assert(await visible(control("semantic-info") + " svg"));
  const [modes] = await session.rects(SEARCH + " .search-modes");
  const [help] = await session.rects(control("semantic-info"));
  assert(help.left >= modes.right && help.top < modes.bottom && help.bottom > modes.top && help.right <= width,
    "The disclosure fits beside the mode chips");
  assert.equal(await visible(FIX), false, "Similar-meaning fix notice is hidden on initial open");
  await evaluate(`document.querySelector(${js(control("semantic-info"))}).focus()`);
  await key("Enter");
  await wait(() => visible(FIX), "Semantic info disclosure reveals the fix notice");
  assert(await focused(control("semantic-info")), "Focus stays on the semantic info disclosure");
  assert.equal(await attr(control("semantic-info"), "aria-expanded"), "true");
  assert.equal(await text(FIX), "Similar meaning is off. Restart the daemon with ori serve --search-vectors usearch.");
  assert.equal(await attr(control("semantic-info"), "aria-describedby"), "search-semantic-fix");
  await wait(async () => (await cdp("Accessibility.getFullAXTree")).nodes.some((n) =>
    !n.ignored && n.role.value === "StaticText" && n.name?.value === "ori serve --search-vectors usearch"),
  "The expanded notice exposes the command to assistive technology");
  assert.equal(await text(FIX + " code"), "ori serve --search-vectors usearch");
  await searchScreen(fixture);
  await key("Enter");
  await wait(async () => !await visible(FIX), "Semantic info disclosure hides the fix notice");
  assert(await focused(control("semantic-info")), "Focus stays on the semantic info disclosure after closing");
  assert.equal(await attr(control("semantic-info"), "aria-expanded"), "false");
  assert.equal(await count(FIX), 1);
  const [{ width: actualWidth }] = await session.rects(MODAL);
  assert.equal(actualWidth, width <= 760 ? width : Math.min(860, width - 40));
  await contains(SEARCH + " .search-footer", "Results open in a new tab");
  await searchScreen(fixture);
  await querySent(() => type(PHRASE), { all: true, text: PHRASE, mode: "ranked" });
  assert(await focused(INPUT), "The non-empty search input has focus");
  const refused = await captureRequests(async () => {
    await click(control("semantic"));
    await wait(() => visible(FIX), "Selecting the unavailable mode explains how to enable it");
    await idle();
  });
  assert.equal(refused.some(({ url }) => url.endsWith(QUERY_PATH)), false);
  assert.equal(await pressed(control("ranked")), "true");
  assert.equal(await pressed(control("semantic")), "false");
  assert.equal(await attr(control("semantic-info"), "aria-expanded"), "true");
  assert(await focused(control("semantic")), "Opening the notice keeps focus on the mode");
  await key("Escape");
  await gone(MODAL);
  assert.equal(await exists(SEARCH), false, "Escape closes Search");

  await navigate(url(fixture, { project: project(fixture), tab: "tasks" }));
  await click(TRIGGER);
  await ready(control("semantic-info"));
  assert.equal(await count(FIX), 1);
  assert.equal(await attr(control("semantic-info"), "aria-expanded"), "false");
  assert.equal(await visible(FIX), false, "Fix notice stays hidden on project Search open");
  assert(await focused(INPUT), "The trigger focuses the search input");
  await searchGeometry(width);
  assert.equal(await text(control("scope-project")), "In BCN");
  assert.equal(await text(control("scope-all")), "All projects");
  assert.equal(await exists(SEARCH + " .search-scope-note"), false, "Project search shows the scope buttons instead of the workspace note");
  assert.equal(await pressed(control("scope-project")), "true", "Project pages default to their project");
  await querySent(() => type(PHRASE), { project: project(fixture), all: undefined, mode: "ranked", active_only: true });
  await querySent(() => click(control("exact")), { mode: "exact" });
  await querySent(() => click(control("regex")), { mode: "regex" });
  await querySent(() => click(control("ranked")), { mode: "ranked" });
  await querySent(() => click(control("scope-all")), { project: undefined, all: true });
  await querySent(() => click(control("scope-project")), { project: project(fixture), all: undefined });
  await querySent(() => click(control("exact")), { mode: "exact" });

  const row = group(project(fixture), task);
  await ready(row);
  assert.equal(await count(row), 1, "One group for this task's four hits");
  assert.equal(await count(row + " .search-snippet"), 3, "Only the first three matched fields are shown");
  assert.equal(await text(row + " .search-more-matches"), "1 more match in this task");
  assert.equal(await text(row + " .search-where"), "BCN");
  assert.equal(await text(row + " .chip"), "Planned");
  if (width === 390) {
    assert(await evaluate(`(()=>{
      const title=document.querySelector(${js(row + " .search-hit-title")});
      const id=title.firstElementChild.getBoundingClientRect();
      const firstLetter=document.createRange();
      firstLetter.setStart(title.lastChild,0);
      firstLetter.setEnd(title.lastChild,1);
      const letter=firstLetter.getBoundingClientRect();
      return id.right<=letter.left && id.top<letter.bottom && letter.top<id.bottom;
    })()`), "At 390px the task ID sits beside the first line of the title");
  }
  assert.deepEqual(await evaluate(`[...document.querySelectorAll(${js(row + " mark")})].map((e)=>e.textContent)`),
    [PHRASE, PHRASE, PHRASE], "Highlight offsets include the UTF-8 prefix");
  await searchScreen(fixture);
  await querySent(() => click(control("active")), { active_only: false });
  for (const [facet, choice, label, field, values] of [
    ["stype", "task", "Type: Task", "type", ["task"]],
    ["sstatus", "planned", "Status: Planned", "status", ["planned"]],
    ["sfield", "title", "Field: Titles", "field", ["title"]],
  ]) {
    await click(control(facet));
    assert.equal(await attr(control(facet), "aria-expanded"), "true");
    await querySent(() => click(control(facet + "-" + choice)), { [field]: values });
    assert.equal(await pressed(control(facet + "-" + choice)), "true");
    assert.equal(await pressed(control(facet)), "true");
    assert.equal(await text(control(facet)), label);
  }
  assert.equal(await count(row + " .search-snippet"), 1, "Field filter reduces the visible matches");
  assert.equal(settingRequests(onOpen).length, 1, "The initial refresh fetches settings once on open");
  await searchScreen(fixture);

  const searchUrl = await evaluate("location.href");
  await navigate(url(fixture, { view: "decisions" }));
  await gone(MODAL);
  await session.backToDocument();
  await ready(row);
  assert.equal(await evaluate("location.href"), searchUrl, "Back restores the search URL");
  assert.equal(await node(INPUT, "value"), PHRASE);
  for (const chip of ["exact", "stype", "sstatus", "sfield"]) assert.equal(await pressed(control(chip)), "true");
  assert.equal(await pressed(control("active")), "false", "Back restores Hide closed");
  await searchScreen(fixture);
  const [box] = await session.rects(MODAL);
  if (box.left > 0) {
    await mouse({ x: box.left / 2, y: box.top + 5 });
    await gone(MODAL);
    assert.equal(await exists(SEARCH), false, "Backdrop closes Search");
  }

  const disabledRequests = await captureRequests(async () => {
    await navigate(url(fixture, { project: project(fixture), tab: "tasks", search: PHRASE, mode: "semantic" }));
    await wait(() => visible(FIX), "Semantic mode reveals the fix notice automatically");
    await idle();
  });
  assert.equal(await node(INPUT, "value"), PHRASE);
  assert.equal(await attr(control("semantic"), "aria-disabled"), "true");
  assert(await focused(INPUT), "The automatic notice keeps focus on the search input");
  assert.equal(await pressed(control("semantic")), "true");
  assert.equal(await attr(control("semantic-info"), "aria-expanded"), "true");
  assert.equal(await text(FIX), "Similar meaning is off. Restart the daemon with ori serve --search-vectors usearch.");
  assert.equal(disabledRequests.some(({ url }) => url.endsWith(QUERY_PATH)), false,
    "A semantic search URL sends no query when vectors are off");
}

async function checkLinks() {
  const links = await evaluate(`[...document.querySelectorAll(${js(RESULTS + " .search-hit")})]
    .map((e)=>[e.tagName,e.getAttribute('target'),e.getAttribute('rel')])`);
  assert(links.length > 0, "There are results to activate");
  for (const link of links) assert.deepEqual(link, ["A", "_blank", "noopener"]);
}

async function opensEntry(fixture, action, params, dialog) {
  const originalUrl = await evaluate("location.href");
  const entryUrl = url(fixture, params);
  const tab = await session.newTab(action);
  try {
    await wait(async () => await tab.url() === entryUrl, "The new tab has the complete entry URL");
    assert.equal(await tab.url(), entryUrl);
    await wait(() => tab.evaluate(`Boolean(document.querySelector(${js(MODAL + " " + dialog)}))`),
      "The new tab renders " + dialog);
    assert(await exists(SEARCH), "Search stays open in the original tab");
    assert.equal(await evaluate("location.href"), originalUrl);
    assert.deepEqual(tab.errors, [], "The entry tab has no errors");
  } finally {
    await tab.close();
  }
  await wait(async () => {
    const { targetInfos } = await cdp("Target.getTargets");
    return !targetInfos.some(({ type, url }) => type === "page" && url === entryUrl);
  }, "The entry tab was closed");
}

async function resultLinks(fixture, task) {
  const path = project(fixture);
  const selected = { project: path, tab: "tasks", search: PHRASE, mode: "exact" };
  await navigate(url(fixture, selected));
  const taskLink = group(path, task) + " > a";
  await ready(taskLink);
  await checkLinks();
  const taskParams = { project: path, tab: "tasks", tproject: path, task, dtab: "work" };
  const taskDialog = '[data-dialog=task][data-task=' + js(task) + ']';
  await opensEntry(fixture, () => click(taskLink), taskParams, taskDialog);
  await evaluate(`document.querySelector(${js(INPUT)}).focus()`);
  await key("ArrowDown");
  assert(await focused(taskLink), "Down moves from the input to the first result");
  await key("ArrowUp");
  assert(await focused(INPUT), "Up from the first result returns to the input");
  await key("ArrowDown");
  await opensEntry(fixture, () => key("Enter"), taskParams, taskDialog);
  await searchScreen(fixture);

  const deep = fixture.ids.BCN.chain.at(-1);
  await navigate(url(fixture, { ...selected, search: "Chain level 17" }));
  const deepWhere = group(path, deep) + " .search-where";
  await ready(deepWhere);
  const ancestors = Array.from({ length: 16 }, (_, index) => "Chain level " + (index + 1));
  assert.equal(await text(deepWhere), ["BCN", "… 1 level", ...ancestors].join(" / "));
  await searchScreen(fixture);

  await navigate(url(fixture, { project: path, tab: "tasks", mode: "regex", search: "Beacon report|Harbour plan",
    sfield: "file" }));
  const { stored, project: owned } = fixture.artifacts;
  const storedLink = group(path, stored.task) + " " + file(stored.name);
  const projectLink = RESULTS + ' [aria-label="Project files"] ' + file(owned.name);
  await ready(storedLink);
  await ready(projectLink);
  assert.equal(await pressed(control("active")), "true", "Hide closed is enabled by default");
  assert.equal(await text(RESULTS + " .search-project-files h3"), "Project files");
  assert.equal(await text(storedLink + " .search-where"), "File on " + stored.task);
  assert.equal(await text(projectLink + " .search-where"), "Project file in BCN");
  assert.equal(await text(storedLink + " mark"), "Beacon report");
  assert.equal(await text(projectLink + " mark"), "Harbour plan");
  await checkLinks();
  for (const [item, selector] of [[stored, storedLink], [owned, projectLink]]) {
    const params = { project: path, tab: "files", tproject: path, artifact: item.name,
      ...(item.task === null ? {} : { atask: item.task }) };
    await opensEntry(fixture, () => click(selector), params, '[data-dialog=artifact][data-artifact=' + js(item.name) + ']');
  }
  await searchScreen(fixture);

  await navigate(url(fixture, { project: path, mode: "regex", search: "Beacon report|beacon-report\\.txt" }));
  await ready(storedLink + " mark");
  assert(!(await exists(storedLink + ' [data-field="location"]')), "No empty Location label for managed storage");
  const urlArtifact = fixture.artifacts.url;
  const location = "https://example.test/charts/beacon";
  await navigate(url(fixture, { ...selected, search: location }));
  const locationSnippet = group(path, urlArtifact.task) + " " + file(urlArtifact.name) + ' [data-field="location"]';
  await ready(locationSnippet);
  assert.equal(await text(locationSnippet), "Location " + location);
  assert.equal(await text(locationSnippet + " mark"), location);
  await searchScreen(fixture);

  const decision = fixture.ids.BCN.decisions[0];
  await navigate(url(fixture, { project: path, tab: "tasks", mode: "exact", search: "Which lamp supplier for berth 1?" }));
  const decisionLink = group(path, decision) + " > a";
  await ready(decisionLink);
  assert.equal(await text(decisionLink + " .search-where"), "BCN / Release the harbour beacon");
  await checkLinks();
  await opensEntry(fixture, () => click(decisionLink), { project: path, tab: "decisions", tproject: path, decision },
    '[data-dialog=decision][data-decision=' + js(decision) + ']');
  await searchScreen(fixture);
}

async function paging(fixture, api) {
  const path = project(fixture);
  await navigate(url(fixture, { project: path, tab: "tasks", mode: "regex", search: PAGING, sfield: "note" }));
  await ready(control("more"));
  assert.equal(await text(control("more")), "Load more results");
  await searchScreen(fixture);
  const first = await querySent(() => click(control("more")), { mode: "regex", text: PAGING });
  assert.equal(typeof first.cursor, "string", "Load more sends the daemon cursor");
  await contains(RESULTS + " .search-end", "No more results.");
  assert.equal(await count(group(path, fixture.ids.BCN.spec)), 1, "The second page joins the existing task group");
  await searchScreen(fixture);

  const requests = await captureRequests(async () => {
    await session.reload();
    await ready(control("more"));
  });
  const initial = requests.find(({ url }) => url.endsWith(QUERY_PATH));
  assert(initial);
  const body = readRequest(initial.postData);
  const reply = await api("search_query", body);
  assert.equal(typeof reply.next_cursor, "string");
  const since = new Date().toISOString();
  await api("task_note", { project: path, task: fixture.ids.BCN.spec,
    text: "Survey note 31 added while paging " + Date.now(), author: OWNER });
  await ownerWrites(api, path, since);
  await waitIndex(api, body, ({ partial }) => !partial);
  const staleResponse = await fetch(origin(fixture) + QUERY_PATH, {
    method: "POST", headers: { Origin: origin(fixture), "Content-Type": "application/json" },
    body: JSON.stringify({ ...JSON.parse(initial.postData), cursor: reply.next_cursor }),
  });
  assert.equal(staleResponse.status, 409);
  assert.equal((await staleResponse.json()).code, "cursor_stale");
  const pageRequests = await captureRequests(async () => {
    await click(control("more"));
    await ready(control("restart"));
  });
  assert(pageRequests.some(({ url, postData }) => url.endsWith(QUERY_PATH) && readRequest(postData).cursor));
  assert.equal(await text(RESULTS + " .search-stale span"), "The results changed while you were paging.");
  assert.equal(await count(group(path, fixture.ids.BCN.spec)), 1, "Stale paging keeps the first page");
  await searchScreen(fixture);
  await querySent(() => click(control("restart")), { cursor: undefined, mode: "regex", text: PAGING });
  await gone(control("restart"));
  await ready(control("more"));
  await querySent(() => click(control("more")), { mode: "regex" });
  assert.equal(await text(RESULTS + " .search-end"), "No more results.");
  await searchScreen(fixture);
}

async function readError(fixture, api) {
  const path = fixture.projects.ATL;
  const hidden = path + "-unreadable";
  await rename(path, hidden);
  try {
    const page = await api("search_query", { all: true, mode: "exact", text: PHRASE, verbose: true });
    const row = page.coverage.find(({ project }) => project === path);
    assert.equal(row.state, "unavailable");
    assert(row.error.fix);
    await navigate(url(fixture, { mode: "exact", search: PHRASE }));
    const notice = SEARCH + ' .search-read-error[data-project=' + js(path) + ']';
    await ready(notice);
    assert.equal(await text(notice), "ATL could not be searched: " + row.error.message + " " + row.error.fix);
    assert.equal(await exists(SEARCH + ' .search-partial[data-project=' + js(path) + ']'), false);
    await searchScreen(fixture);
  } finally {
    await rename(hidden, path);
  }
}

async function partialCoverage(fixture, api) {
  await writeFile(join(directory, "arm"), "");
  const since = new Date().toISOString();
  const stored = await api("artifact_add", { project: fixture.projects.HRB, name: INDEX_FILE, filename: INDEX_FILE,
    bytes_base64: Buffer.from(INDEX_TEXT + "\n").toString("base64"), author: OWNER });
  await ownerWrites(api, fixture.projects.HRB, since);
  const known = { ...fixture.known, sha256: [...fixture.known.sha256, stored.sha256] };
  await wait(async () => Boolean(await stat(join(directory, "entered"), { throwIfNoEntry: false })), "Indexer entered the shim");
  const args = { all: true, text: INDEX_TEXT, mode: "exact", active_only: true };
  const rowIsPending = ({ coverage }) => coverage.some((row) => row.project === fixture.projects.HRB && row.partial && row.pending_files > 0);
  const paused = await api("search_query", { ...args, verbose: true });
  assert(rowIsPending(paused), "The selected file is still pending while the indexer is held");
  const page = url(fixture, { sscope: "all", search: INDEX_TEXT, mode: "exact" });
  const notice = SEARCH + ' .search-partial[data-project=' + js(fixture.projects.HRB) + ']';
  await forEachLayout(async () => {
    await navigate(page);
    await contains(notice, "HRB is still indexing; results may be incomplete.");
    assert.equal(await exists(RESULTS + " " + file(INDEX_FILE)), false, "File contents have not been indexed");
    await searchScreen({ known });
  }, { phone: true });
  await writeFile(release, "");
  await waitIndex(api, args, ({ partial, items }) => !partial && items.some(({ artifact }) => artifact === INDEX_FILE));
  await forEachLayout(async () => {
    await navigate(page);
    await ready(RESULTS + " " + file(INDEX_FILE));
    assert.equal(await exists(notice), false, "Indexing notice disappears after the indexer is released");
    await searchScreen({ known });
  }, { phone: true });
}

async function semanticResults(fixture) {
  const path = project(fixture);
  const api = adminApi(fixture.port);
  const since = new Date().toISOString();
  const { id: task } = await api("task_add", { project: path, type: "task", status: "planned",
    title: SEMANTIC_TITLE, author: OWNER });
  await ownerWrites(api, path, since);
  const args = { project: path, text: SEMANTIC_TEXT, mode: "semantic", type: ["task"], field: ["title"],
    active_only: true, limit: 20 };
  const { items } = await waitIndex(api, args, ({ partial }) => !partial);
  const hit = items.find(({ task_id }) => task_id === task);
  assert(hit, "The first semantic results page includes the seeded title");
  assert.equal(hit.semantic_only, true, "The seeded title has no lexical match");
  const titleSnippet = group(path, task) + ' [data-field="title"]';
  await forEachLayout(async () => {
    await navigate(url(fixture, { project: path, tab: "tasks", search: SEMANTIC_TEXT, stype: "task", sfield: "title" }));
    await wait(async () => await attr(control("semantic"), "disabled") === null && await exists(control("semantic")),
      "Similar meaning is enabled");
    await idle();
    assert.equal(await attr(control("semantic"), "aria-disabled"), null);
    assert.equal(await exists(FIX), false, "No disabled-settings notice when vectors are enabled");
    assert.equal(await exists(control("semantic-info")), false, "No semantic-off disclosure when vectors are enabled");
    await querySent(() => click(control("semantic")), args);
    await ready(titleSnippet);
    assert.equal(await text(titleSnippet), "Title " + hit.snippet);
    assert.equal(await count(titleSnippet + " mark"), 0, "The semantic-only hit has no lexical highlights");
    assert.equal(await pressed(control("semantic")), "true");
    await checkLinks();
    await searchScreen(fixture);
  }, { phone: true });
}

try {
  lexical = startWithIndexingHold(await mkdir(join(directory, "lexical"), { recursive: true }));
  const fixture = await lexical.read();
  const api = adminApi(fixture.port);
  const task = await seedFields(fixture, api);
  await session.start();
  await scrollAfterSearch(fixture);
  await forEachLayout(async ({ width }) => {
    await openingAndChips(fixture, task, width);
    await resultLinks(fixture, task);
    await paging(fixture, api);
    await readError(fixture, api);
  }, { phone: true });
  await debounce(fixture);
  await searchContextChange(fixture);
  await partialCoverage(fixture, api);
  vectors = await startFixture(ori, await mkdir(join(directory, "vectors"), { recursive: true }), ["--search-vectors", "usearch"]);
  await semanticResults(vectors.fixture);
  assert.deepEqual(errors, [], "The original page has no errors");
  console.log("Verified portal search, facets, paging, coverage notices and entry links with vectors off and on.");
} finally {
  await writeFile(release, "");
  try {
    await session.close();
  } finally {
    try {
      await vectors?.stop();
    } finally {
      try {
        await lexical?.stop();
      } finally {
        await rm(directory, { recursive: true, force: true, maxRetries: 4 });
      }
    }
  }
}
