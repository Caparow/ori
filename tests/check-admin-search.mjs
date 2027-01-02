import assert from "node:assert/strict";
import { httpFetch } from "./support/browser.mjs";
import { execFileSync } from "node:child_process";
import { mkdir, mkdtemp, realpath, rename, rm, stat, writeFile } from "node:fs/promises";
import { tmpdir } from "node:os";
import { join, resolve } from "node:path";
import { setTimeout as delay } from "node:timers/promises";
import { fileURLToPath } from "node:url";
import { DESKTOP_VIEWPORT_WIDTH, PHONE_DEVICE_WIDTH, PHONE_VIEWPORT_WIDTH, TOUCH_VIEWPORT_WIDTH } from "./support/design.mjs";
import { mouseClick, mousePress, pressKey } from "./support/input.mjs";
import { OWNER, pageProbes } from "./support/page.mjs";
import { LAYOUTS, adminApi, finishSuite, readRequest, ownerWrites, portalSession, startFixture, TOUCH_HEIGHT } from "./support/portal.mjs";

const ori = resolve(process.argv[2] || "./result/bin/ori");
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
const js = JSON.stringify;

const directory = await realpath(await mkdtemp(join(tmpdir(), "ori-admin-search-")));
const session = portalSession(directory);
const { navigate, wait, evaluate, cdp, captureRequests, forEachLayout, checkScreen, previewsActivate, errors } = session;
let lexical;
let vectors;
const release = join(directory, "release");

const { node, exists, text, attr, contains, ready, gone, visible } = pageProbes(evaluate, wait);
const focused = (selector) => evaluate(`document.activeElement.matches(${js(selector)})`);
const count = (selector) => evaluate(`document.querySelectorAll(${js(selector)}).length`);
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
  return startFixture(ori, path, [], env);
}

const mouse = (point) => mouseClick(cdp, point);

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

const key = (name) => pressKey(cdp, name, 0);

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
  assert.equal(requests.filter(({ url }) => url.endsWith("/taskShow")).length, 0, "Search serves task paths");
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
    tags: ["api", "harbourtag"],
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

async function rankedMarkdown(fixture, api, task) {
  const path = project(fixture);
  const term = "LanternTransfer";
  const literal = "**" + term + "**";
  await api("task_log", { project: path, task, text: "灯 " + literal + " confirmed", author: OWNER });
  await waitIndex(api, { project: path, text: term, mode: "ranked" },
    ({ items }) => items.some((hit) => hit.task_id === task && hit.field === "log"));
  for (const mode of ["ranked", "exact", "regex"]) {
    await navigate(url(fixture, { project: path, search: term, mode, sfield: "log" }));
    const row = group(path, task);
    await ready(row + " mark");
    assert.equal(await text(row + " mark"), term);
    const snippet = await text(row + " .search-snippet");
    assert(snippet.includes("灯 " + (mode === "ranked" ? term : literal)), mode + " " + snippet);
    assert.equal(new URL(await attr(row + " a", "href"), "http://localhost").searchParams.get("dtab"), "log");
  }
}

async function searchContextChange(fixture) {
  const expanded = await evaluate(`(async()=>{
    const {openSearch}=await import("/admin/search.js");
    const vocabulary=await import("/admin/vocabulary.js");
    const ui={vocabulary,router:{route:()=>({project:null})},projects:{name:()=>"BCN",paths:()=>[]},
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
  const [scopeBox] = await session.rects(options + " .search-mode-group");
  assert(scopeBox && Math.abs(queryBox.left - scopeBox.left) <= 1);
  for (const [selector, countExpected, height] of [[".seg:not(.search-modes)", 2, 28], [".filter-chip", 4, 28],
    [".search-semantic-info", 1, 28]]) {
    const controls = options + " " + selector;
    assert.equal(await count(controls), countExpected);
    const boxes = await session.rects(controls);
    for (const box of boxes) {
      if (selector === ".search-semantic-info" ? width > PHONE_VIEWPORT_WIDTH : width > TOUCH_VIEWPORT_WIDTH) {
        assert(Math.abs(box.height - height) <= 1, selector + " " + box.height);
      } else {
        assert(box.height >= TOUCH_HEIGHT - 1, selector + " is 40px high at " + width + ": " + box.height);
        if (selector === ".search-semantic-info") assert(box.width >= TOUCH_HEIGHT - 1, selector + " is 40px wide at " + width + ": " + box.width);
      }
    }
    assert(boxes.every(box => box.left >= 0 && box.right <= width));
  }
  if (width === DESKTOP_VIEWPORT_WIDTH) {
    const groups = options + " > :not(.search-settings)";
    assert.equal(await count(groups), 3);
    const boxes = await session.rects(groups);
    assert.equal(boxes[0].top, boxes[1].top);
  }
}

async function shortSearch(fixture) {
  for (const [width,height] of [[820,320],[800,300],[1024,280],[761,320],[760,320],[390,320],[320,320]]) {
    await session.viewport(width, height);
    await navigate(url(fixture,{project:project(fixture),search:"beacon"}));
    await ready(RESULTS + " .search-hit");
    await click(control("stype"));
    await click(control("semantic-info"));
    for (const facet of ["stype","sfield","sstatus"]) {
      if (facet !== "stype") await click(control(facet));
      await ready(control(facet) + "[aria-expanded=true]");
      const outcome = await evaluate(`(()=>{
        const results=document.querySelector(".search-results");
        const footer=document.querySelector(".search-footer").getBoundingClientRect();
        const dialog=document.querySelector("dialog[open]").getBoundingClientRect();
        const filters=document.querySelector(".search-filters");
        const controls=[...filters.querySelectorAll("button:not([hidden]), .search-settings-fix")].filter(e=>e.checkVisibility());
        const missed=controls.filter(e=>{
          e.scrollIntoView({block:"center"});
          const b=e.getBoundingClientRect();
          return !e.contains(document.elementFromPoint(b.left+b.width/2,b.top+b.height/2));
        }).map(e=>e.innerText);
        return {missed,height:results.clientHeight,footer:footer.bottom<=dialog.bottom};
      })()`);
      assert(!outcome.missed.length && outcome.height>=88 && outcome.footer,js({width,height,facet,outcome}));
      await evaluate(`document.querySelector(${js(INPUT)}).focus()`);
      await key("ArrowDown");
      assert(await focused(".search-hit"));
      assert(await evaluate(`(()=>{
        const hit=document.activeElement;
        const area=document.querySelector(".search-results").getBoundingClientRect();
        return hit.contains(document.elementFromPoint(area.left+20,area.bottom-12));
      })()`),"The focused hit remains reachable at " + width);
      await key("ArrowUp");
      await searchScreen(fixture);
    }
  }
  await session.viewport(...LAYOUTS[0]);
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
  let dashboardIntercepted = false;
  let holdSearch = false;
  const hold = await session.interceptRequests("*" + SETTINGS_PATH, () => {
    if (holdSearch) return "hold";
    dashboardIntercepted = true;
    return "continue";
  });
  try {
    await navigate(url(fixture));
    await ready("#view [data-view=needs] .queue [data-group]");
    assert(dashboardIntercepted, "Dashboard settings intercepted");
    holdSearch = true;
    await key("/");
    await ready(INPUT);
    await wait(() => hold.held() === 1, "Search settings held");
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
  assert.equal(await pressed(control("closed-shown")), "true");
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
  assert.equal(actualWidth, Math.min(680, .95 * width, width - 32));
  await contains(SEARCH + " .search-footer", "Results open in a new tab");
  await searchScreen(fixture);
  await querySent(() => type(PHRASE), { all: true, text: PHRASE, mode: "ranked" });
  assert(await focused(INPUT), "The non-empty search input has focus");
  assert.equal(await evaluate(`document.querySelector(${js(SEARCH + " .search-engine")}).textContent`),
    await evaluate(`document.querySelector(${js(control("ranked"))}).textContent.trim()`), "The footer names the search mode as its button does");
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
  await querySent(() => type(PHRASE), { project: project(fixture), all: undefined, mode: "ranked", active_only: false, archived: false });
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
  assert.equal(await text(row + " .chip .chip-label"), "Planned");
  if (width === PHONE_DEVICE_WIDTH) {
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
  await querySent(() => click(control("closed-hidden")), { active_only: true, archived: undefined });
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
  assert.equal(await pressed(control("closed-hidden")), "true", "Back restores Hide closed");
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
  const storedLink = RESULTS + " " + file(stored.name) + "[data-project=" + js(path) + "][data-task-id=" + js(stored.task) + "]";
  const projectLink = RESULTS + ' [aria-label="Stored and linked files"] ' + file(owned.name);
  await ready(storedLink);
  await ready(projectLink);
  assert.equal(await pressed(control("closed-shown")), "true", "Show closed is pressed by default");
  assert.equal(await text(RESULTS + " .search-project-files h3"), "STORED & LINKED FILES · 2");
  assert.equal(await text(storedLink + " .search-where"), "File on " + stored.task);
  assert.equal(await text(projectLink + " .search-where"), "Project file in BCN");
  assert.equal(await text(storedLink + " .search-file-kind"), "Stored");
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
  const locationSnippet = RESULTS + " " + file(urlArtifact.name) + ' [data-field="location"]';
  await ready(locationSnippet);
  assert.equal(await text(RESULTS + " " + file(urlArtifact.name) + " .search-file-kind"), "Linked");
  assert.equal(await text(locationSnippet), "Location\n" + location);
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

/** Task groups show the flow mark between the ID and the title, including note-only matches. */
async function flowMarks(fixture, api) {
  const path = project(fixture);
  const scope = { project: path, author: OWNER };
  const probe = "FlowMarkProbe";
  const noteProbe = "FlowNoteProbe";
  const { id: waiting } = await api("task_add", { ...scope, type: "task", title: "Waiting " + probe });
  await api("flow_start", { ...scope, task: waiting });
  await api("flow_await", { ...scope, task: waiting, reason: "Await a reply", wait_key: "probe-reply" });
  const { id: plain } = await api("task_add", { ...scope, type: "task", title: "Plain " + probe });
  const { id: noted } = await api("task_add", { ...scope, type: "task", title: "Quiet task" });
  await api("flow_start", { ...scope, task: noted });
  await api("task_note", { ...scope, task: noted, text: noteProbe });
  await api("task_note", { ...scope, task: plain, text: noteProbe });
  await waitIndex(api, { project: path, text: probe, mode: "exact" },
    ({ items, partial }) => !partial && items.filter((hit) => hit.field === "title").length === 2);
  await waitIndex(api, { project: path, text: noteProbe, mode: "exact" }, ({ items, partial }) => !partial && items.length === 2);
  await navigate(url(fixture, { project: path, tab: "tasks", mode: "exact", search: probe }));
  const mark = (task) => group(path, task) + " > a .search-hit-title > .id + .flow-mark";
  await ready(mark(waiting));
  assert.equal(await attr(mark(waiting) + " .flow-dot", "data-state"), "waiting");
  const label = await attr(mark(waiting), "aria-label");
  assert(label.includes("probe-reply") && await attr(mark(waiting), "title") === label, "The mark names the wait key: " + label);
  assert.equal(await attr(mark(plain) + " .flow-dot", "data-state"), "inactive", "A task without a flow shows the no-flow dot");
  await navigate(url(fixture, { project: path, tab: "tasks", mode: "exact", search: noteProbe }));
  await ready(group(path, noted));
  assert.equal(await attr(mark(noted) + " .flow-dot", "data-state"), "running");
  assert.equal(await attr(mark(plain) + " .flow-dot", "data-state"), "inactive");
  await searchScreen(fixture);
}

async function paging(fixture, api) {
  const path = project(fixture);
  const spec = fixture.ids.BCN.spec;
  async function checkGroup(items) {
    const hits = items.filter(hit => hit.task_id === spec && hit.project === path);
    assert(hits.length > 3);
    assert.equal(new Set(hits.map(hit => hit.hit)).size, hits.length);
    const target = group(path, spec);
    assert.equal(await count(target), 1);
    const snippets = await evaluate(`[...document.querySelectorAll(${js(target + " [data-field=note] > span")})].map(el=>el.textContent)`);
    assert.deepEqual(snippets, hits.slice(0, 3).map(hit =>
      (hit.snippet_truncated_start ? "…" : "") + hit.snippet + (hit.snippet_truncated_end ? "…" : "")));
    assert.equal(await text(target + " .search-more-matches"), (hits.length - 3) + " more matches in this task");
  }
  async function merged(body) {
    const first = await api("search_query", body);
    const second = await api("search_query", { ...body, cursor: first.next_cursor });
    assert.equal(second.next_cursor, null);
    assert(second.items.some(hit => hit.task_id === spec && hit.project === path));
    await checkGroup([...first.items, ...second.items]);
  }
  await navigate(url(fixture, { project: path, tab: "tasks", mode: "regex", search: PAGING, sfield: "note" }));
  await ready(control("more"));
  assert.equal(await text(control("more")), "Load more results");
  await searchScreen(fixture);
  const first = await querySent(() => mousePress(cdp, evaluate, wait, control("more")), { mode: "regex", text: PAGING });
  assert.equal(typeof first.cursor, "string", "Load more sends the daemon cursor");
  await contains(RESULTS + " .search-end", "No more results.");
  assert.equal(await count(group(path, fixture.ids.BCN.spec)), 1, "The second page joins the existing task group");
  await merged({ ...first, cursor: undefined });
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
  const staleResponse = await httpFetch(origin(fixture) + QUERY_PATH, {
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
  await checkGroup(reply.items);
  await searchScreen(fixture);
  const restarted = await querySent(() => click(control("restart")), { cursor: undefined, mode: "regex", text: PAGING });
  await gone(control("restart"));
  await ready(control("more"));
  await querySent(() => click(control("more")), { mode: "regex" });
  assert.equal(await text(RESULTS + " .search-end"), "No more results.");
  await merged(restarted);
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
  const args = { all: true, text: INDEX_TEXT, mode: "exact", active_only: false, archived: false };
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

const UNREADABLE_FILE = "external.md";

/** S50: a source the search could not read is counted in the summary; its project is not named as unsearchable. */
async function unavailableSources(fixture, api) {
  const since = new Date().toISOString();
  const query = { all: true, text: PHRASE, mode: "exact", active_only: false, archived: false };
  const unavailable = page => page.coverage.find(row => row.project === fixture.projects.BCN).unavailable_count;
  const before = unavailable(await waitIndex(api, query, page => !page.partial));
  const bytes = Buffer.concat([Buffer.from("misleadingterm\n".repeat(5000)), Buffer.from([0x63, 0x61, 0x66, 0xe9])]);
  const stored = await api("artifact_add", { project: fixture.projects.BCN, name: UNREADABLE_FILE, filename: UNREADABLE_FILE,
    bytes_base64: bytes.toString("base64"), author: OWNER });
  await ownerWrites(api, fixture.projects.BCN, since);
  const known = { ...fixture.known, sha256: [...fixture.known.sha256, stored.sha256] };
  const page = await waitIndex(api, query, page => unavailable(page) === before + 1);
  const total = page.coverage.reduce((sum, row) => sum + row.unavailable_count, 0);
  assert(page.coverage.every((row) => row.state !== "unavailable"), "No project is unsearchable");
  await forEachLayout(async () => {
    await navigate(url(fixture, { sscope: "all", mode: "exact", search: PHRASE }));
    await contains(SEARCH + " .search-unavailable", "Unavailable sources: " + total);
    assert.equal(await text(SEARCH + " .search-unavailable"), "Unavailable sources: " + total);
    assert.equal(await exists(SEARCH + " .search-read-error"), false, "No project is named as unavailable");
    await searchScreen({ known });
  }, { phone: true });

  const SERVER_TOTAL = total + 7;
  let postData = null;
  const hold = await session.interceptRequests("*" + QUERY_PATH, (request) => {
    postData = request.postData;
    return "hold";
  });
  try {
    await navigate(url(fixture, { sscope: "all", mode: "exact", search: PHRASE }));
    await wait(() => postData !== null, "Search request held");
    const reply = await (await httpFetch(origin(fixture) + QUERY_PATH, {
      method: "POST", headers: { Origin: origin(fixture), "Content-Type": "application/json" }, body: postData,
    })).json();
    await hold.release({ fulfill: { status: 200, headers: { "Content-Type": "application/json" },
      body: JSON.stringify({ ...reply, unavailableCount: SERVER_TOTAL }) } });
    await contains(SEARCH + " .search-unavailable", "Unavailable sources: " + SERVER_TOTAL);
    assert.equal(await text(SEARCH + " .search-unavailable"), "Unavailable sources: " + SERVER_TOTAL);
  } finally {
    await hold.remove();
  }
}

const CLOSED_PHRASE = "Quillfeather";
const SHIFT = 8;
const NO_MATCH = "zzqxnomatch";
const FILTER_NOUN = "type, status, field and tag filters";
const NO_MATCH_HINTS = Object.freeze({
  hidden: "Try Show closed or Show archived, or clear the " + FILTER_NOUN + ".",
  shown: "Try Show archived or clear the " + FILTER_NOUN + ".",
  archived: "Try clearing the " + FILTER_NOUN + ".",
});

/** The three closed states: default request, listed hits, URL forms, history, keyboard, no-match sentences and phone geometry. */
async function closedStates(fixture, api) {
  const path = project(fixture);
  const since = new Date().toISOString();
  const open = (await api("task_add", { project: path, type: "task", title: CLOSED_PHRASE + " open task", author: OWNER })).id;
  const closed = (await api("task_add", { project: path, type: "task", title: CLOSED_PHRASE + " closed task", author: OWNER })).id;
  await api("task_update", { project: path, task: closed, status: "closed", disposition: "completed", reason: "Done.", author: OWNER });
  const rejected = (await api("task_add", { project: path, type: "task", title: CLOSED_PHRASE + " rejected task",
    status: "closed", disposition: "rejected", author: OWNER })).id;
  const root = (await api("task_add", { project: path, type: "task", title: CLOSED_PHRASE + " archived root", author: OWNER })).id;
  const child = (await api("task_add", { project: path, type: "task", title: CLOSED_PHRASE + " archived child", parent: root, author: OWNER })).id;
  await api("task_update", { project: path, task: child, status: "closed", disposition: "completed", reason: "Done.", author: OWNER });
  await api("task_archive", { project: path, task: root, archive_disposition: "completed", reason: "Replaced.", author: OWNER });
  await ownerWrites(api, path, since);
  const ids = new Set([open, closed, rejected, root, child]);
  await waitIndex(api, { project: path, text: CLOSED_PHRASE, mode: "exact", active_only: false }, page => {
    const indexed = new Set(page.items.map(hit => hit.task_id));
    return !page.partial && [...ids].every(id => indexed.has(id));
  });
  const listed = (id) => exists(group(path, id));
  const hits = async () => ({ open: await listed(open), closed: await listed(closed), root: await listed(root), child: await listed(child) });
  const state = async (key) => assert.deepEqual(
    Object.fromEntries(await Promise.all(["hidden", "shown", "archived"].map(async (name) => [name, await pressed(control("closed-" + name))]))),
    Object.fromEntries(["hidden", "shown", "archived"].map((name) => [name, String(name === key)])), "Pressed state " + key);
  const settle = async (expected, what) => wait(async () => JSON.stringify(await hits()) === JSON.stringify(expected), what + " " + JSON.stringify(await hits()));
  const page = (params) => url(fixture, { project: path, tab: "tasks", ...params });

  await navigate(page({}));
  await click(TRIGGER);
  await ready(control("closed-shown"));
  assert.equal(await attr(SEARCH + " [aria-label='Closed and archived']", "role"), "group");
  await state("shown");
  const first = await querySent(() => type(CLOSED_PHRASE), { active_only: false, archived: false });
  assert.equal(first.text, CLOSED_PHRASE);
  await settle({ open: true, closed: true, root: false, child: false }, "Default lists closed, not archived");
  await querySent(() => click(control("closed-hidden")), { active_only: true, archived: undefined });
  await state("hidden");
  await settle({ open: true, closed: false, root: false, child: false }, "Hide closed");
  assert.match(await evaluate("location.search"), /sclosed=hidden/);
  await querySent(() => click(control("closed-archived")), { active_only: false, archived: undefined });
  await state("archived");
  await settle({ open: true, closed: true, root: true, child: true }, "Show archived lists the archived root and child");
  assert.match(await evaluate("location.search"), /sclosed=archived/);
  const chipBox = (id) => evaluate(`(()=>{const c=document.querySelector(${js(group(path, id) + " .chip")}),r=c.getBoundingClientRect();
    return {text:(c.querySelector(".chip-label")??c).innerText,archived:c.classList.contains("chip-archived"),height:r.height,right:r.right}})()`);
  const archivedChip = await chipBox(root);
  const statusBox = await chipBox(closed);
  assert.equal((await chipBox(rejected)).text, "Rejected");
  assert.deepEqual([archivedChip.text, archivedChip.archived], ["Archived", true], "An archived hit shows the Archived chip");
  assert.deepEqual([statusBox.text, statusBox.archived], ["Closed", false], "A closed hit keeps its status chip");
  assert(Math.abs(archivedChip.height - statusBox.height) <= 1 && Math.abs(archivedChip.right - statusBox.right) <= 1,
    "The Archived chip has the status chip's size and right edge: " + JSON.stringify([archivedChip, statusBox]));
  assert.equal((await chipBox(child)).text, "Archived", "A descendant of an archived root is marked too");
  await querySent(() => click(control("closed-shown")), { active_only: false, archived: false });
  await state("shown");
  assert.doesNotMatch(await evaluate("location.search"), /sclosed=(hidden|archived)/);

  for (const [params, expected] of [[{ sactive: "1" }, "shown"], [{ sclosed: "hidden" }, "hidden"],
    [{ sclosed: "archived" }, "archived"], [{}, "shown"]]) {
    await navigate(page({ search: CLOSED_PHRASE, ...params }));
    await ready(control("closed-shown"));
    await state(expected);
    await idle();
  }
  const sent = (params, where) => async () => {
    await navigate(page({ search: CLOSED_PHRASE, ...params }));
    await idle();
  };
  for (const [params, where] of [[{ sclosed: "hidden" }, { active_only: true, archived: undefined }],
    [{}, { active_only: false, archived: false }]]) {
    await querySent(sent(params), where);
  }

  await navigate(page({ search: CLOSED_PHRASE }));
  await idle();
  await click(control("closed-hidden"));
  await idle();
  await click(control("closed-archived"));
  await idle();
  await evaluate("history.back()");
  await ready(control("closed-hidden"));
  await wait(async () => await pressed(control("closed-hidden")) === "true" &&
    await evaluate("new URL(location.href).searchParams.get('sclosed')") === "hidden", "Back restores Hide closed");
  await settle({ open: true, closed: false, root: false, child: false }, "Back filters the results");
  await state("hidden");
  await evaluate("history.forward()");
  await wait(async () => await pressed(control("closed-archived")) === "true", "Forward restores Show archived");
  assert.equal(await evaluate("new URL(location.href).searchParams.get('sclosed')"), "archived");
  await settle({ open: true, closed: true, root: true, child: true }, "Forward restores the archived results");

  await evaluate("document.activeElement.blur()");
  await evaluate(`document.querySelector(${js(control("closed-hidden"))}).focus()`);
  for (const [next, modifiers, expected] of [["Tab", 0, "closed-shown"], ["Tab", 0, "closed-archived"],
    ["Tab", SHIFT, "closed-shown"], ["Tab", SHIFT, "closed-hidden"]]) {
    await pressKey(cdp, next, modifiers);
    assert.equal(await attr(":focus", "data-focus"), "search-" + expected, "Focus moves with Tab and Shift+Tab");
    assert(await evaluate(`getComputedStyle(document.activeElement).outlineStyle!=="none"||getComputedStyle(document.activeElement).boxShadow!=="none"`),
      "Visible focus on " + expected);
  }

  for (const closedState of ["hidden", "shown", "archived"]) {
    await navigate(page({ search: NO_MATCH, sclosed: closedState === "shown" ? "" : closedState }));
    await idle();
    await contains(RESULTS, "No matches for “" + NO_MATCH + "”");
    assert((await text(RESULTS)).includes(NO_MATCH_HINTS[closedState]), "No-match sentence for " + closedState + ": " + await text(RESULTS));
    assert(!(await text(RESULTS)).includes("Try Exact text"), "The old Exact text sentence is gone");
  }

  for (const [width, height] of [[390, 844], [320, 720]]) {
    await session.viewport(width, height);
    await navigate(page({ search: CLOSED_PHRASE }));
    await idle();
    const geometry = await evaluate(`(()=>{const dialog=document.querySelector(${js(SEARCH)}).getBoundingClientRect(),
      controls=[...document.querySelectorAll(${js(SEARCH + " .search-options .seg button, " + SEARCH + " .search-options .filter-chip")})]
        .filter((e)=>e.checkVisibility()).map((e)=>{const r=e.getBoundingClientRect();return {label:e.textContent,height:r.height,left:r.left,right:r.right}});
      const groups=[...document.querySelectorAll(${js(SEARCH + " .search-options .seg")})].map((e)=>({overflow:e.scrollWidth-e.clientWidth,width:e.getBoundingClientRect().width}));
      return {dialog:{left:dialog.left,right:dialog.right},controls,groups,page:document.documentElement.scrollWidth-innerWidth}})()`);
    assert(geometry.page <= 0, "No page overflow at " + width);
    assert.deepEqual(geometry.controls.map(control => control.label), ["Best match", "Exact text", "Pattern",
      "Similar meaning", "In BCN", "All projects", "Type", "Status", "Field", "Tag", "Hide closed", "Show closed", "Show archived"]);
    for (const control of geometry.controls) {
      assert(control.height >= TOUCH_HEIGHT, "Control is 40px at " + width + ": " + js(control));
      assert(control.left >= geometry.dialog.left - 1 && control.right <= geometry.dialog.right + 1, "Control inside the dialog at " + width + js(control));
    }
    for (const group of geometry.groups) assert(group.overflow <= 0, "Group has no overflow at " + width + js(group));
  }
  await session.viewport(...LAYOUTS[0]);
}

const COUNT_TEXT = /^(\d+)(\+?) match(es)?$/;
const listedResults = () => evaluate(`document.querySelectorAll(${js(RESULTS + " [data-list=items] [data-task-id]")}).length
  + document.querySelectorAll(${js(RESULTS + " .search-project-files > :not(h3)")}).length`);

/** Closed and status filters agree, Clear resets the filter row, and the total counts listed results. */
async function filtersAndTotals(fixture) {
  const path = project(fixture);
  const page = (params) => url(fixture, { project: path, tab: "tasks", ...params });
  const query = () => evaluate("Object.fromEntries(new URLSearchParams(location.search))");

  await navigate(page({ search: PHRASE }));
  await idle();
  const total = COUNT_TEXT.exec(await text(SEARCH + " .count-neutral"));
  assert(total, "Match total text: " + await text(SEARCH + " .count-neutral"));
  assert.equal(Number(total[1]), await listedResults(), "The total counts the results listed, one per task and per file");
  assert.equal(await exists(control("clear-filters")), false, "No Clear control while the filters are at their defaults");

  const mixed = "CompassArchive";
  const api = adminApi(fixture.port);
  const task = await api("task_add", { project: path, type: "task", title: mixed, author: OWNER });
  const name = "archive.txt";
  await api("artifact_add", { project: path, name, filename: name, bytes_base64: Buffer.from(mixed).toString("base64"), author: OWNER });
  await waitIndex(api, { project: path, text: mixed, mode: "exact" }, ({ items, partial }) =>
    !partial && items.some(hit => hit.task_id === task.id) && items.some(hit => hit.artifact === name));
  await navigate(page({ search: mixed, mode: "exact" }));
  await idle();
  assert.equal(await count(group(path, task.id)), 1);
  await contains(RESULTS + " .search-project-files", name);
  assert.equal(await listedResults(), 2);
  assert.equal(await text(SEARCH + " .count-neutral"), "2 matches");

  await navigate(page({ search: CLOSED_PHRASE, sclosed: "hidden" }));
  await idle();
  await click(control("sstatus"));
  await click(control("sstatus-closed"));
  await wait(async () => (await query()).sstatus === "closed", "Status Closed is applied");
  assert.equal((await query()).sclosed ?? "", "", "Choosing Closed while closed tasks are hidden shows them");
  assert.equal(await pressed(control("closed-shown")), "true");
  await idle();
  await click(control("sstatus-planned"));
  await wait(async () => (await query()).sstatus === "closed,planned", "A second status is added");
  await idle();
  await click(control("closed-hidden"));
  await wait(async () => (await query()).sclosed === "hidden", "Hide closed is applied");
  assert.equal((await query()).sstatus, "planned", "Hide closed removes Closed from the status filter");
  assert.equal(await pressed(control("closed-hidden")), "true");

  await navigate(page({ search: CLOSED_PHRASE, mode: "exact", stype: "task", sstatus: "closed", sfield: "title", sclosed: "archived" }));
  await idle();
  assert.equal(await exists(control("clear-filters")), true, "Clear is shown while filters differ from the default");
  assert.equal(await text(control("clear-filters")), "Clear");
  await click(control("clear-filters"));
  await wait(async () => !(await exists(control("clear-filters"))), "Clear leaves the filter row");
  const reset = await query();
  for (const key of ["stype", "sstatus", "sfield", "sclosed"]) assert.equal(reset[key] ?? "", "", key + " is reset");
  assert.equal(reset.mode, "exact", "Clear keeps the match mode");
  assert.equal(await pressed(control("closed-shown")), "true");
  assert.equal(await pressed(control("exact")), "true");

  await navigate(page({ search: CLOSED_PHRASE, sclosed: "hidden" }));
  await ready(control("clear-filters"));
  await navigate(page({ search: CLOSED_PHRASE, stype: "task" }));
  await ready(control("clear-filters"));

  for (const [width, height] of [[390, 844], [320, 720]]) {
    await session.viewport(width, height);
    await navigate(page({ search: CLOSED_PHRASE, sstatus: "closed,planned" }));
    await idle();
    await click(control("sstatus"));
    const heights = await evaluate(`[...document.querySelectorAll(${js(SEARCH + " #search-facet button")})]
      .filter((e)=>e.checkVisibility()).map((e)=>({label:e.textContent,height:e.getBoundingClientRect().height}))`);
    assert(heights.length >= 3, "Facet options and Clear are listed at " + width);
    assert.deepEqual(heights.map(button => button.label), ["Blocked", "Closed", "In progress", "Paused", "Planned", "Clear"]);
    for (const button of heights) assert(button.height >= TOUCH_HEIGHT, "Facet button is 40px at " + width + ": " + js(button));
    const outer = await evaluate(`[...document.querySelectorAll(${js(SEARCH + " .search-options .link-btn")})].filter((e)=>e.checkVisibility())
      .map((e)=>({label:e.textContent,height:e.getBoundingClientRect().height}))`);
    assert(outer.length >= 1);
    assert.deepEqual(outer.map(button => button.label), ["Clear"]);
    for (const button of outer) assert(button.height >= TOUCH_HEIGHT, "Clear is 40px at " + width + ": " + js(button));
  }
  await session.viewport(...LAYOUTS[0]);
}

async function semanticResults(fixture) {
  const path = project(fixture);
  const api = adminApi(fixture.port);
  const since = new Date().toISOString();
  const { id: task } = await api("task_add", { project: path, type: "task", status: "planned",
    title: SEMANTIC_TITLE, author: OWNER });
  await ownerWrites(api, path, since);
  const args = { project: path, text: SEMANTIC_TEXT, mode: "semantic", type: ["task"], field: ["title"],
    active_only: false, archived: false, limit: 20 };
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
    assert.equal(await text(titleSnippet), "Title\n" + hit.snippet);
    assert.equal(await count(titleSnippet + " mark"), 0, "The semantic-only hit has no lexical highlights");
    assert.equal(await pressed(control("semantic")), "true");
    await checkLinks();
    await searchScreen(fixture);
  }, { phone: true });
}

let failure;
try {
  lexical = await startWithIndexingHold(await mkdir(join(directory, "lexical"), { recursive: true }));
  const { fixture } = lexical;
  const api = adminApi(fixture.port);
  const task = await seedFields(fixture, api);
  await session.start();
  await navigate(url(fixture, { project: project(fixture), search: "harbourtag", stag: "#HARBOURTAG", sfield: "tag" }));
  await idle();
  assert.equal(await text(control("stag")), "Tag: #harbourtag");
  assert.equal(await text(control("sfield")), "Field: Tags");
  const snippet = group(project(fixture), task) + " [data-field=tag]";
  await ready(snippet + " mark");
  assert.equal(await text(snippet + " b"), "Tags");
  await click(control("stag"));
  await contains(SEARCH, "Matches all selected tags");
  await ready(control("stag-api"));
  await evaluate(`document.querySelector(${js(control("stag-api"))}).focus()`);
  await querySent(() => key("Enter"), { tag: ["api", "harbourtag"] });
  assert(await focused(control("stag-api")), "Toggling a tag keeps keyboard focus in the picker");
  assert.equal(await pressed(control("stag-api")), "true");
  const partial = await evaluate(`(async () => {
    const {tagPicker} = await import("/admin/tags.js");
    const api = {call: async () => ({items: [], unavailable: [{project: "offline", error: {code: "project_unavailable", message: "offline", fix: "Restore access."}}]})};
    const picker = tagPicker({api}, {all:true}, ["api"], () => {}, true);
    const until = performance.now() + 2000;
    while (!picker.el.textContent.includes("Unavailable projects: 1") && performance.now() < until) await new Promise(requestAnimationFrame);
    return picker.el.textContent;
  })()`);
  // Clear hides itself; before the tags load, or when loading failed, the input takes its focus.
  assert.deepEqual(await evaluate(`(async () => {
    const {tagPicker} = await import("/admin/tags.js");
    const focused = [];
    for (const call of [() => new Promise(() => {}), () => Promise.reject(new Error("offline"))]) {
      const picker = tagPicker({api: {call, isError: () => true}}, {all:true}, ["api"], tags => picker.update(tags), true);
      // Inside the open dialog: the rest of the document is inert.
      (document.querySelector("dialog[open]") ?? document.body).append(picker.el);
      await new Promise(r => setTimeout(r));
      const clear = picker.el.querySelector(".link-btn");
      clear.focus();
      clear.click();
      focused.push(document.activeElement === picker.el.querySelector("input"));
      picker.el.remove();
    }
    return focused;
  })()`), [true, true], "Clear keeps focus in a picker without tags");
  // A list short enough to need no input arrives while the input has focus, after Clear or Enter.
  assert.deepEqual(await evaluate(`(async () => {
    const {tagPicker} = await import("/admin/tags.js");
    const focused = [];
    for (const act of [
      picker => { const clear = picker.el.querySelector(".link-btn"); clear.focus(); clear.click(); },
      picker => {
        const input = picker.el.querySelector("input");
        input.focus();
        input.value = "fresh";
        input.dispatchEvent(new KeyboardEvent("keydown", {key: "Enter", bubbles: true, cancelable: true}));
      },
    ]) {
      let respond;
      const picker = tagPicker({api: {call: () => new Promise(r => respond = r)}}, {all:true}, ["api"], tags => picker.update(tags));
      (document.querySelector("dialog[open]") ?? document.body).append(picker.el);
      act(picker);
      respond({items: [{tag: "api", count: 1}], unavailable: []});
      await new Promise(r => setTimeout(r));
      focused.push(picker.el.contains(document.activeElement) && document.activeElement.checkVisibility());
      picker.el.remove();
    }
    return focused;
  })()`), [true, true], "A late short tag list keeps focus in the picker");
  assert.match(partial, /Unavailable projects: 1/);
  assert.doesNotMatch(partial, /#api \(0\)|No tags in this view/);
  assert.equal(await text(control("stag")), "Tag: 2");
  await click(control("clear-filters"));
  await idle();
  assert.equal(await evaluate("new URL(location.href).searchParams.has(\"stag\")"), false);
  await scrollAfterSearch(fixture);
  await forEachLayout(async ({ width }) => {
    await openingAndChips(fixture, task, width);
    await resultLinks(fixture, task);
    await paging(fixture, api);
    await readError(fixture, api);
  }, { phone: true });
  await shortSearch(fixture);
  await flowMarks(fixture, api);
  await rankedMarkdown(fixture, api, task);
  await debounce(fixture);
  await searchContextChange(fixture);
  await closedStates(fixture, api);
  await filtersAndTotals(fixture);
  await partialCoverage(fixture, api);
  await unavailableSources(fixture, api);
  vectors = await startFixture(ori, await mkdir(join(directory, "vectors"), { recursive: true }), ["--search-vectors", "usearch"]);
  await semanticResults(vectors.fixture);
  assert.deepEqual(errors, [], "The original page has no errors");
  console.log("Verified portal search, facets, paging, coverage notices and entry links with vectors off and on.");
} catch (error) {
  failure = error;
  throw error;
} finally {
  await finishSuite(session, failure, [() => writeFile(release, ""), () => vectors?.stop(), () => lexical?.stop(),
    () => rm(directory, { recursive: true, force: true, maxRetries: 4 })]);
}
