// Run with Node 22+ and Chrome or Chromium: node tests/check-admin-browser.mjs ./result/bin/ori
// Portal shell: empty workspace, registration, sidebar, views and history, phone sheet, notices, read errors, offline,
// router memory, modal layers and the dialog return, zone labels, refused registrations.
import assert from "node:assert/strict";
import { spawn } from "node:child_process";
import { mkdir, mkdtemp, realpath, rename, rm } from "node:fs/promises";
import { setTimeout as pause } from "node:timers/promises";
import { tmpdir } from "node:os";
import { join, resolve } from "node:path";
import { stopProcess } from "./support/browser.mjs";
import { adminApi, readRequest, portalSession, startFixture } from "./support/portal.mjs";

const ori = resolve(process.argv[2] || "./result/bin/ori");
const PHONE_WIDTH = 390;
const PHONE = Object.freeze({ width: PHONE_WIDTH, height: 844 });
const DESKTOP = Object.freeze({ width: 1440, height: 900 });
const SIDEBAR_PLUS = "Register a project from the sidebar";
const RELATIVE_FIX = "Give an absolute path.";
const DIRECTORY_FIX = "Give the absolute path of an existing directory.";
// How long a held request stays held before the check concludes the page waits for it.
const HOLD_MS = 700;
const LOOP_HOLD_MS = 2000;
const MEMORY_SCROLL = 200;
const TREE_PAGE = 256;
const KEY_TEXT = Object.freeze({ Enter: "\r" });
const VIEWS = Object.freeze(["needs", "decisions", "timeline", "tasks", "flows", "projects"]);
const TITLES = Object.freeze({
  needs: "Needs you",
  decisions: "Decisions",
  timeline: "Timeline",
  tasks: "All tasks",
  flows: "All flows",
  projects: "All projects",
});
const READ_FIX = "Check the project folder, restore access and refresh.";
const NO_DATA = Object.freeze({ eventIds: [], sha256: [], sessions: [] });
const js = JSON.stringify;

const directory = await realpath(await mkdtemp(join(tmpdir(), "ori-admin-browser-")));
const session = portalSession(directory);
const { wait, evaluate, cdp, errors, clickByName, forEachLayout, checkScreen, navigate, expectDialog, interceptRequests } =
  session;
const processes = { daemon: null, fixture: null };

const query = () => evaluate("Object.fromEntries(new URL(location.href).searchParams)");
const viewIs = (view) => wait(() => evaluate(`Boolean(document.querySelector('#view section[data-view=${view}]'))`), "View " + view);
const focused = (selector) => evaluate(`document.activeElement?.matches(${js(selector)})??false`);
const noticeText = () => evaluate("document.querySelector('#notice').hidden?null:document.querySelector('#notice').innerText");
const toastShows = (text) => wait(() => evaluate(`document.querySelector('#toasts').innerText.includes(${js(text)})`), "Toast " + text);
const modalRoot = (selector) => evaluate(`Boolean(document.querySelector('dialog#modal[open] ${selector}'))`);

/** Press and release the mouse at the centre of the one visible element that matches selector. */
async function press(selector) {
  const point = await wait(() => evaluate(`(()=>{const e=[...document.querySelectorAll(${js(selector)})].filter((x)=>x.checkVisibility());
    if(e.length!==1)return null;const r=e[0].getBoundingClientRect(),x=r.left+r.width/2,y=r.top+r.height/2;
    return e[0].contains(document.elementFromPoint(x,y))?{x,y}:null})()`), "One uncovered " + selector);
  await mouse(point);
}

async function mouse(point) {
  for (const type of ["mousePressed", "mouseReleased"]) {
    await cdp("Input.dispatchMouseEvent", { type, ...point, button: "left", clickCount: 1 });
  }
}

async function key(name, code, keyCode) {
  const text = Object.hasOwn(KEY_TEXT, name) ? KEY_TEXT[name] : name.length === 1 ? name : undefined;
  await cdp("Input.dispatchKeyEvent", { type: "keyDown", key: name, code, windowsVirtualKeyCode: keyCode, text });
  await cdp("Input.dispatchKeyEvent", { type: "keyUp", key: name, code, windowsVirtualKeyCode: keyCode });
}
const escape = () => key("Escape", "Escape", 27);

async function type(selector, text) {
  await evaluate(`document.querySelector(${js(selector)}).focus()`);
  await cdp("Input.insertText", { text });
}

async function backdrop(where) {
  const point = await evaluate(`(()=>{const r=document.querySelector('dialog#modal').getBoundingClientRect();
    return ${js(where)}==='inside'?{x:r.left+3,y:r.top+r.height/2}:{x:r.left>4?r.left-3:r.right+2,y:r.top>4?r.top-3:r.bottom+2}})()`);
  await mouse(point);
}

const modalClosed = () => wait(() => evaluate("!document.querySelector('dialog#modal[open], dialog#modal [data-layer]')"), "Modal closed");
const visibleZones = () => evaluate("[...document.querySelectorAll('[data-zone]')].filter((e)=>!e.closest('dialog')&&e.checkVisibility({visibilityProperty:true})).length");
const zonesAre = (count, description) => wait(async () => await visibleZones() === count, description);

async function viewport({ width, height }) {
  await cdp("Emulation.setDeviceMetricsOverride", { width, height, deviceScaleFactor: 1, mobile: false });
}

/** Run action and assert it raised exactly one prompt, answered with accept. */
async function prompted(accept, action) {
  const before = session.prompts();
  const expectation = expectDialog({ accept });
  await action();
  await expectation.answered();
  // A second prompt would follow the first within the same task; give it the chance to appear.
  await evaluate("new Promise((r)=>setTimeout(r,200))");
  assert.equal(session.prompts() - before, 1, "Prompts for one action");
}

async function startDaemon(home, port) {
  const daemon = spawn(ori, ["--port", port, "serve"], { env: { ...process.env, ORI_HOME: home }, stdio: ["ignore", "ignore", "pipe"] });
  let log = "";
  daemon.stderr.on("data", (chunk) => log += chunk);
  const url = await wait(() => {
    assert.equal(daemon.exitCode, null, "Ori daemon exited: " + log);
    return log.match(/http:\/\/127\.0\.0\.1:\d+\//)?.[0];
  }, "Ori daemon did not listen");
  return { daemon, port: new URL(url).port, base: url };
}

/** Empty workspace, registration, its error, the offline banner and the draft it keeps. */
async function emptyWorkspace() {
  const home = join(directory, "home");
  const started = await startDaemon(home, "0");
  processes.daemon = started.daemon;
  const { port, base } = started;
  await navigate(base);
  await viewIs("needs");
  await forEachLayout(async () => {
    for (const view of VIEWS) {
      await navigate(base + "?view=" + view);
      await wait(() => evaluate(`document.querySelector('#view section[data-view=${view}][data-empty]')?.querySelector('h1')?.textContent===${js(TITLES[view])}`), "Empty " + view);
      const text = await evaluate("document.querySelector('#view').innerText");
      assert(text.includes(view === "timeline" ? "No events yet." : "Register a project to start"), text);
      assert.equal(await evaluate("document.querySelectorAll('#view [data-zone]').length"), 1, "Zone label on the empty workspace");
      await zonesAre(0, "No visible zone label without a visible time");
      assert(await evaluate("document.querySelector('#sidebar').innerText.includes('No projects yet. Register a directory to start its ledger.')"));
      await checkScreen(NO_DATA);
    }
  }, { phone: false });

  await navigate(base);
  await viewIs("needs");
  const alpha = join(directory, "Alpha");
  await mkdir(alpha);
  const plus = "#sidebar .side-head button";
  await press(plus);
  await wait(() => modalRoot("form[data-form=register]"), "Register form");
  assert(await focused("input[name=project]"), "Directory field focused");
  await backdrop("inside");
  assert(await modalRoot("form[data-form=register]"), "A click inside the dialog keeps it");
  await backdrop("outside");
  await modalClosed();
  assert(await focused(plus), "Focus returns to + after a backdrop click");
  await press(plus);
  await wait(() => modalRoot("form[data-form=register]"), "Register form");
  await escape();
  await modalClosed();
  assert(await focused(plus), "Focus returns to + after Esc");

  await dirtyDiscard(plus);

  // Check 14: the sidebar + by its own name; the key is upper-cased as typed.
  await clickByName("button", SIDEBAR_PLUS);
  await wait(() => modalRoot("form[data-form=register]"), "Register form");
  await type("input[name=key]", "ab1");
  assert.equal(await evaluate("document.querySelector('input[name=key]').value"), "AB1");
  await evaluate("(()=>{const k=document.querySelector('input[name=key]');k.value='';k.dispatchEvent(new Event('input',{bubbles:true}))})()");
  await type("input[name=project]", alpha);
  // Check 10: at 390 × 844 the toast stays within the viewport margin.
  await viewport(PHONE);
  await clickByName("button", "Register");
  await toastShows("Registered " + alpha + ".");
  const toast = await evaluate("({width:document.querySelector('#toasts').getBoundingClientRect().width,limit:innerWidth-32})");
  assert(toast.width <= toast.limit, "Toast width " + js(toast));
  await viewport(DESKTOP);
  await modalClosed();
  // The page opens after the refresh that registers the project in the overview.
  await viewIs("project");
  assert.deepEqual(await query(), { project: alpha, tab: "tasks" });

  await press(plus);
  await wait(() => modalRoot("form[data-form=register]"), "Register form");
  await type("input[name=project]", alpha);
  // Alpha keeps its key; registering it again under another key is a conflict.
  await type("input[name=key]", "ZZZ");
  await clickByName("button", "Register");
  await wait(() => evaluate("document.querySelector('dialog#modal form[data-form=register]')?.innerText.includes('Ori did not register this directory.')"), "Registration error");
  assert(await modalRoot("form[data-form=register]"), "The form stays open after an error");

  const draft = join(directory, "Beta");
  await evaluate("document.querySelector('input[name=project]').select()");
  await type("input[name=project]", draft);
  await stopProcess(processes.daemon, "SIGINT");
  await wait(() => evaluate("!document.querySelector('#banner').hidden&&document.querySelector('#banner').innerText.includes('ori serve')"), "Offline banner");
  assert.deepEqual(await evaluate(`(()=>{
    const banner=document.querySelector('#banner'), style=getComputedStyle(banner);
    return [style.borderBottomWidth,style.fontSize,getComputedStyle(banner.querySelector('b')).color===getComputedStyle(document.body).color];
  })()`), ["1px", "13px", true]);
  assert.equal(await evaluate("document.querySelectorAll('#banner time').length"), 1, "The banner shows the time of the last data");
  await zonesAre(1, "The banner time shows the zone label");
  await checkScreen(NO_DATA);
  assert.equal(await evaluate("document.querySelector('input[name=project]').value"), draft);
  processes.daemon = (await startDaemon(home, port)).daemon;
  await wait(() => evaluate("document.querySelector('#banner').hidden"), "Reconnected");
  assert.equal(await evaluate("document.querySelector('input[name=project]').value"), draft);
  await prompted(true, () => clickByName("button", "Cancel"));
  await modalClosed();
  await stopProcess(processes.daemon, "SIGINT");
}

/**
 * Check 3: Esc on a dirty form asks once; declined, the form stays, also after a forced close; accepted, the form
 * closes through history.back() without a second prompt.
 */
async function dirtyDiscard(plus) {
  await evaluate(`(()=>{const m=document.querySelector('dialog#modal');window.modalEvents=[];
    m.addEventListener('cancel',(e)=>modalEvents.push({type:'cancel',cancelable:e.cancelable}));
    m.addEventListener('close',()=>modalEvents.push({type:'close',open:m.open}));})()`);
  await press(plus);
  await wait(() => modalRoot("form[data-form=register]"), "Register form");
  const length = await evaluate("history.length");
  const typed = join(directory, "Draft");
  await type("input[name=project]", typed);
  const form = () => evaluate(`document.querySelector('dialog#modal[open] form[data-form=register] input[name=project]')?.value??null`);

  await evaluate("modalEvents.length=0");
  await prompted(false, escape);
  assert.equal(await form(), typed, "The form stays after a declined Esc");
  assert.equal((await query()).form, "register");

  await evaluate("modalEvents.length=0");
  await prompted(false, escape);
  const forced = await evaluate("modalEvents");
  assert(forced.some((e) => e.type === "cancel" && e.cancelable === false) || forced.some((e) => e.type === "close" && !e.open),
    "Forced close observed: " + js(forced));
  await wait(async () => await form() === typed, "The form reopens with the typed value");
  assert.equal((await query()).form, "register");

  await prompted(true, escape);
  await modalClosed();
  assert.equal((await query()).form, undefined);
  assert.equal(await evaluate("history.length"), length, "Closing adds no history entry");
}

/** Expected sidebar and badge values, read from the daemon the way the plan defines them. */
async function expected(api) {
  const status = await api("project_status", { all: true, limit: 100 });
  const flows = [];
  let cursor = null;
  do {
    const page = await api("flow_list", cursor ? { all: true, cursor } : { all: true });
    flows.push(...page.items);
    cursor = page.next_cursor;
  } while (cursor);
  return {
    badge: status.counts.open_decisions + flows.filter((f) => f.state === "waiting").length,
    open_decisions: status.counts.open_decisions,
    pages: { tasks: status.counts.open_tasks, flows: flows.filter((f) => f.state !== "closed").length, projects: status.counts.projects },
    projects: status.projects,
  };
}

async function sidebar(fixture, want) {
  const entries = await evaluate(`[...document.querySelectorAll('#sidebar .proj-entry')].map((e)=>({project:e.dataset.project,
    mark:e.querySelector('.mark').textContent,name:e.querySelector('b').textContent,line:e.querySelector('small').innerText,
    timeText:e.querySelector('small time')?.innerText??null,timeTitle:e.querySelector('small time')?.title??null,
    count:e.querySelector('.count-you')?.textContent??null}))`);
  const names = Object.fromEntries(Object.entries(fixture.projects).map(([name, path]) => [path, name]));
  assert.deepEqual(entries.map((e) => e.project).sort(), want.projects.map((p) => p.project).sort());
  for (const row of want.projects) {
    const entry = entries.find((e) => e.project === row.project);
    assert.equal(entry.name, names[row.project]);
    assert.equal(entry.mark, row.key.slice(0, 2));
    assert.equal(entry.count, row.open_decisions ? String(row.open_decisions) : null);
    if (row.last_activity_at) {
      assert(entry.timeText && !entry.line.startsWith("Last change"), "Concise relative sidebar subtitle: " + js(entry));
      assert(entry.timeTitle?.startsWith("Last change "), "Sidebar time title starts with Last change: " + js(entry));
    } else {
      assert.equal(entry.line, "No tasks yet", js(entry));
    }
  }
  assert.equal((entries.find((e) => e.name === "HRB")).line, "No tasks yet");
  const pages = await evaluate(`Object.fromEntries([...document.querySelectorAll('#sidebar .wsnav:not(.sheet-only) a')].map((a)=>
    [new URL(a.href).searchParams.get('view'),a.querySelector('.n').textContent]))`);
  assert.deepEqual(pages, Object.fromEntries(Object.entries(want.pages).map(([k, v]) => [k, String(v)])));
}

const badgeText = () => evaluate("document.querySelector('.views a[href=\"/\"] .count-you')?.textContent??null");

async function shellAlignment() {
  const boxes = await evaluate(`(()=>{
    const req=(s)=>{const e=document.querySelector(s);if(!e||!e.checkVisibility())return null;const r=e.getBoundingClientRect();
      return {left:r.left,right:r.right,width:r.width};};
    const brand=document.querySelector('#top a.brand');
    return {
      brandHref:brand?.getAttribute('href')??null,brandLabel:brand?.getAttribute('aria-label')??null,
      brand:req('#top a.brand'),sidebar:req('#sidebar'),views:req('#top .views'),
      firstTab:req('#top .views a:first-child'),main:req('#main'),h1:req('#view h1'),
    };})()`);
  assert.equal(boxes.brandHref, "/", "Brand is a home link");
  assert.equal(boxes.brandLabel, "Ori home", "Brand accessible label");
  for (const key of ["brand", "sidebar", "views", "firstTab", "main", "h1"]) {
    assert(boxes[key], "Missing visible shell element: " + key);
  }
  assert(Math.abs(boxes.brand.right - boxes.sidebar.right) <= 1, "R1 brand.right === sidebar.right: " + js(boxes));
  assert(Math.abs(boxes.sidebar.right - 240) <= 1, "R1 sidebar width 240px: " + js(boxes.sidebar));
  assert(Math.abs(boxes.views.left - boxes.main.left) <= 1, "R1 views.left === main.left: " + js(boxes));
  assert(Math.abs(boxes.firstTab.left - boxes.h1.left) <= 1, "R2 first top tab left === h1 left: " + js(boxes));
}

async function views(base, want) {
  await navigate(base);
  await viewIs("needs");
  await shellAlignment();
  if (want.open_decisions > 0) {
    assert.equal(await evaluate("document.querySelector('#top .views a[href=\"/?view=decisions\"] .count-neutral')?.textContent??null"),
      String(want.open_decisions), "Decisions top-bar count-neutral badge");
  }
  const links = [["decisions", want.open_decisions ? "Decisions " + want.open_decisions : "Decisions"], ["timeline", "Timeline"],
    ["tasks", "All tasks " + want.pages.tasks], ["flows", "All flows " + want.pages.flows], ["projects", "All projects " + want.pages.projects]];
  for (const [view, name] of links) {
    await clickByName("link", name);
    await viewIs(view);
    assert.equal((await query()).view, view);
    await checkScreen(NO_DATA);
  }
  const order = ["needs", ...links.map(([view]) => view)];
  for (const view of order.slice(0, -1).reverse()) {
    await evaluate("history.back()");
    await viewIs(view);
  }
  for (const view of order.slice(1)) {
    await evaluate("history.forward()");
    await viewIs(view);
  }
  await press("#top a.brand");
  await viewIs("needs");
  assert.deepEqual(await query(), {}, "Brand link navigates home");
}

async function search(base) {
  await navigate(base + "?view=decisions");
  await viewIs("decisions");
  assert(await evaluate(`(()=>{
    const send=(target,key,mods)=>target.dispatchEvent(new KeyboardEvent("keydown",{key,bubbles:true,cancelable:true,...mods}));
    for(const tag of ["input","textarea","select","div"]){
      const field=document.createElement(tag);
      if(tag==="div")field.contentEditable="plaintext-only";
      document.body.append(field);
      try{
        field.focus();
        if(document.activeElement!==field || !send(field,"/",{}) || !send(field,"k",{ctrlKey:true}))return false;
      }finally{field.remove()}
    }
    return ["altKey","shiftKey","ctrlKey","metaKey"].every(mod=>send(document.body,"/",{[mod]:true})) &&
      ["altKey","shiftKey","metaKey"].every(mod=>send(document.body,"k",{ctrlKey:true,[mod]:true}));
  })()`), "Editing and extra modifiers suppress Search");
  for (const modifier of ["ctrlKey", "metaKey"]) {
    assert.equal(await evaluate(`document.body.dispatchEvent(new KeyboardEvent("keydown",
      {key:"k",bubbles:true,cancelable:true,${modifier}:true}))`), false);
    await wait(() => modalRoot("[data-dialog=search]"), "Search opens with " + modifier);
    assert(await evaluate(`document.querySelector("dialog[open] .close-x").dispatchEvent(new KeyboardEvent("keydown",
      {key:"k",ctrlKey:true,bubbles:true,cancelable:true}))`), "Modal owns the keyboard");
    await escape();
    await modalClosed();
    assert.deepEqual(await query(), { view: "decisions" });
  }
  await key("/", "Slash", 191);
  await wait(() => modalRoot("[data-dialog=search]"), "Search dialog");
  assert(await focused("dialog#modal [data-dialog=search] input"), "Search input focused");
  assert.equal((await query()).search, "");
  await evaluate("history.back()");
  await modalClosed();
  assert.deepEqual(await query(), { view: "decisions" });
}

async function filter() {
  const shown = () => evaluate("[...document.querySelectorAll('#sidebar .proj-entry b')].map((b)=>b.textContent)");
  for (const [query, expected] of [["ATL", ["ATL", "ATL2"]], ["HRB", ["HRB"]], ["no such project", []]]) {
    await evaluate("document.querySelector('#sidebar .find').select()");
    await type("#sidebar .find", query);
    await wait(async () => js(await shown()) === js(expected), "Filtered projects " + js(expected));
    assert.deepEqual(await shown(), expected);
  }
  assert(await evaluate("document.querySelector('#sidebar').innerText.includes('No project matches this filter.')"));
  assert(await evaluate("Boolean(document.querySelector('#sidebar .side-find .input-clear')?.checkVisibility())"),
    "Sidebar find clear button visible");
  await press("#sidebar .side-find .input-clear");
  await wait(async () => (await shown()).length === 4, "Clearing sidebar find restores all projects");
  assert.equal(await evaluate("document.querySelector('#sidebar .find').value"), "");
  assert.equal(await evaluate("document.querySelector('#sidebar .side-find .input-clear').hidden"), true);
}

async function resetTheme() {
  await evaluate(`(()=>{
    delete document.documentElement.dataset.theme;
    const raw=sessionStorage.getItem("ori.portal");
    if(raw===null)return;
    let data;
    try{data=JSON.parse(raw);}catch{return;}
    if(data&&typeof data==="object"&&!Array.isArray(data)&&Object.hasOwn(data,"theme")){
      delete data.theme;
      if(Object.keys(data).length)sessionStorage.setItem("ori.portal",JSON.stringify(data));
      else sessionStorage.removeItem("ori.portal");
    }
  })()`);
}

async function themeAndBadge(base, fixture, want) {
  const api = adminApi(fixture.port);
  const setScheme = (scheme) => cdp("Emulation.setEmulatedMedia", { features: [{ name: "prefers-color-scheme", value: scheme }] });
  const surface = () => evaluate(`({
    theme:document.documentElement.dataset.theme??null,
    scheme:getComputedStyle(document.documentElement).colorScheme,
    bg:getComputedStyle(document.body).backgroundColor,
    label:document.querySelector('#top .theme-btn .theme-label')?.textContent??null,
    stored:sessionStorage.getItem("ori.portal"),
  })`);
  const LIGHT_BG = "rgb(244, 245, 247)";
  const DARK_BG = "rgb(14, 18, 23)";

  await setScheme("light");
  await navigate(base);
  await viewIs("needs");
  await resetTheme();
  await evaluate(`sessionStorage.setItem("ori.portal", JSON.stringify({keep:"yes"}))`);
  await session.reload();
  await viewIs("needs");
  assert(await evaluate("Boolean(document.querySelector('#top .theme-btn'))"), "Theme toggle button exists");
  let cur = await surface();
  assert.equal(cur.theme, null);
  assert.equal(cur.label, "System");
  assert.equal(cur.bg, LIGHT_BG);

  await press("#top .theme-btn");
  await setScheme("dark");
  cur = await surface();
  assert.equal(cur.theme, "light");
  assert.equal(cur.label, "Light");
  assert.equal(cur.scheme, "light");
  assert.equal(cur.bg, LIGHT_BG, "Light theme overrides dark prefers-color-scheme");
  assert.deepEqual(JSON.parse(cur.stored), { keep: "yes", theme: "light" });
  await session.reload();
  await viewIs("needs");
  cur = await surface();
  assert.equal(cur.theme, "light");
  assert.equal(cur.bg, LIGHT_BG, "Light theme survives reload");

  await press("#top .theme-btn");
  await setScheme("light");
  cur = await surface();
  assert.equal(cur.theme, "dark");
  assert.equal(cur.label, "Dark");
  assert.equal(cur.scheme, "dark");
  assert.equal(cur.bg, DARK_BG, "Dark theme overrides light prefers-color-scheme");
  assert.deepEqual(JSON.parse(cur.stored), { keep: "yes", theme: "dark" });
  await session.reload();
  await viewIs("needs");
  cur = await surface();
  assert.equal(cur.theme, "dark");
  assert.equal(cur.bg, DARK_BG, "Dark theme survives reload");

  await press("#top .theme-btn");
  cur = await surface();
  assert.equal(cur.theme, null);
  assert.equal(cur.label, "System");
  assert.equal(cur.bg, LIGHT_BG, "System follows emulated light");
  assert.deepEqual(JSON.parse(cur.stored), { keep: "yes" }, "System removes only theme key and preserves other keys");
  await setScheme("dark");
  assert.equal((await surface()).bg, DARK_BG, "System follows emulated dark");
  await setScheme("light");
  await resetTheme();

  // Separate sessionStorage getter failure test.
  const getterBlock = await cdp("Page.addScriptToEvaluateOnNewDocument", {
    source: "Object.defineProperty(window, 'sessionStorage', { get() { throw new DOMException('Blocked', 'SecurityError'); }, configurable: true });",
  });
  try {
    await navigate(base);
    await viewIs("needs");
    assert(await evaluate("Boolean(document.querySelector('#top .theme-btn'))"), "Theme toggle renders when sessionStorage getter throws");
    await press("#top .theme-btn");
    assert.equal(await evaluate("document.documentElement.dataset.theme"), "light");
    await press("#top .theme-btn");
    assert.equal(await evaluate("document.documentElement.dataset.theme"), "dark");
    await press("#top .theme-btn");
    assert.equal(await evaluate("document.documentElement.dataset.theme ?? null"), null);
  } finally {
    await cdp("Page.removeScriptToEvaluateOnNewDocument", { identifier: getterBlock.identifier });
  }

  await navigate(base);
  await viewIs("needs");
  assert.deepEqual(await evaluate(`(async()=>{
    const {createStorage}=await import("/admin/dom.js");
    const key="ori.portal", before=sessionStorage.getItem(key);
    try {
      sessionStorage.setItem(key,JSON.stringify({sentinel:true}));
      const storage=createStorage({
        getItem(){throw new DOMException("Denied","SecurityError");},
        setItem:sessionStorage.setItem.bind(sessionStorage),
      });
      storage.write("theme","light");
      return JSON.parse(sessionStorage.getItem(key));
    } finally {
      if(before===null)sessionStorage.removeItem(key);
      else sessionStorage.setItem(key,before);
    }
  })()`), { sentinel: true }, "A failed read prevents overwriting unrelated storage keys");

  // Separate sessionStorage read/write/remove failure test.
  const methodBlock = await cdp("Page.addScriptToEvaluateOnNewDocument", {
    source: `for (const name of ['getItem', 'setItem', 'removeItem']) {
      Storage.prototype[name] = function() { throw new DOMException('Denied', 'SecurityError'); };
    }`,
  });
  try {
    await navigate(base);
    await viewIs("needs");
    assert(await evaluate("Boolean(document.querySelector('#top .theme-btn'))"), "Theme toggle renders when storage methods throw");
    await press("#top .theme-btn");
    assert.equal(await evaluate("document.documentElement.dataset.theme"), "light");
    await press("#top .theme-btn");
    assert.equal(await evaluate("document.documentElement.dataset.theme"), "dark");
    await press("#top .theme-btn");
    assert.equal(await evaluate("document.documentElement.dataset.theme ?? null"), null);
  } finally {
    await cdp("Page.removeScriptToEvaluateOnNewDocument", { identifier: methodBlock.identifier });
  }

  // Live Decisions top-bar count tracks answers and reopens.
  await navigate(base);
  await viewIs("needs");
  const decBadge = () => evaluate("document.querySelector('#top .views a[href=\"/?view=decisions\"] .count-neutral')?.textContent??null");
  assert.equal(await decBadge(), String(want.open_decisions));
  const decisionId = fixture.ids.BCN.decisions[0];
  await api("task_answer", { project: fixture.projects.BCN, task: decisionId, answer: 1, author: { kind: "owner" } });
  await wait(async () => await decBadge() === String(want.open_decisions - 1), "Decisions badge decrements on answer");
  await api("task_reopen", { project: fixture.projects.BCN, task: decisionId, author: { kind: "owner" } });
  await wait(async () => await decBadge() === String(want.open_decisions), "Decisions badge increments on reopen");
}

/** Phone navigation sheet: no history entry, six views and register, Esc and backdrop close, entries navigate. */
async function sheet(base, fixture, want) {
  await forEachLayout(async ({ width }) => {
    await navigate(base);
    await viewIs("needs");
    const browse = ".top .browse";
    if (width !== PHONE_WIDTH) {
      assert.equal(await evaluate(`document.querySelector(${js(browse)}).checkVisibility()`), false);
      assert(await evaluate("document.querySelector('#sidebar').checkVisibility()"));
      return;
    }
    assert.equal(await evaluate("document.querySelector('#sidebar').checkVisibility()"), false);
    // history.length stops growing at the browser's cap, so a marker on the current entry detects a new entry.
    await evaluate("history.replaceState({sheetMarker:true},'')");
    const open = async () => {
      await clickByName("button", "Browse " + want.badge);
      await wait(() => evaluate("document.querySelector('#sidebar[data-sheet]')?.checkVisibility()"), "Sheet open");
    };
    await open();
    assert(await evaluate(`document.querySelector("#sidebar .sheet-head button").dispatchEvent(
      new KeyboardEvent("keydown",{key:"k",metaKey:true,bubbles:true,cancelable:true}))`), "Sheet suppresses Search");
    assert.equal(await evaluate("history.state?.sheetMarker"), true, "Opening the sheet adds no history entry");
    assert.deepEqual(await query(), {});
    const links = await evaluate("[...document.querySelectorAll('#sidebar a')].filter((a)=>a.checkVisibility()&&!a.closest('.projects')).map((a)=>a.firstChild.textContent.trim()||a.innerText.split('\\n')[0])");
    assert.deepEqual(links, VIEWS.map((v) => TITLES[v]));
    assert(await evaluate("document.querySelector('#sidebar .side-head button').checkVisibility()"), "Register in the sheet");
    await evaluate("[...document.querySelectorAll('#sidebar a')].filter(e=>e.checkVisibility()).at(-1).focus()");
    await key("Tab", "Tab", 9);
    assert(await evaluate("document.activeElement.matches('#sidebar .sheet-head button')"));
    await evaluate("document.querySelector('#sidebar').append(document.createElement('select'))");
    await evaluate("document.querySelector('#sidebar > select').focus()");
    await key("Tab", "Tab", 9);
    assert(await evaluate("document.activeElement.matches('#sidebar .sheet-head button')"));
    await evaluate("document.querySelector('#sidebar > select').remove()");
    await checkScreen(fixture.known);
    await escape();
    await wait(() => evaluate("!document.querySelector('#sidebar[data-sheet]')"), "Esc closes the sheet");
    assert(await focused(browse), "Focus returns to Browse after Esc");
    await open();
    await mouse({ x: PHONE_WIDTH - 10, y: 400 });
    await wait(() => evaluate("!document.querySelector('#sidebar[data-sheet]')"), "Backdrop closes the sheet");
    assert(await focused(browse), "Focus returns to Browse after the backdrop");
    // Check 7: + inside the sheet closes the sheet and opens the form; Esc then closes the form.
    await open();
    await clickByName("button", SIDEBAR_PLUS);
    await wait(() => modalRoot("form[data-form=register]"), "Register form from the sheet");
    assert.equal(await evaluate("Boolean(document.querySelector('#sidebar[data-sheet]'))"), false, "The sheet closed");
    await escape();
    await modalClosed();
    assert.equal(await evaluate("Boolean(document.querySelector('#sidebar[data-sheet]'))"), false, "Esc did not reopen the sheet");
    assert(await evaluate("document.activeElement.matches('#top .browse')"));
    await open();
    await press(`#sidebar .proj-entry[data-project=${js(fixture.projects.BCN)}] a`);
    await viewIs("project");
    assert.deepEqual(await query(), { project: fixture.projects.BCN, tab: "tasks" });
    assert.equal(await evaluate("Boolean(document.querySelector('#sidebar[data-sheet]'))"), false);
    await open();
    await clickByName("link", "All flows " + want.pages.flows);
    await viewIs("flows");
    assert.equal(await evaluate("Boolean(document.querySelector('#sidebar[data-sheet]'))"), false);
  }, { phone: true });
}

/** P24: an unreadable project shows the daemon's fix text and Retry recovers it. */
async function readError(base, fixture) {
  const path = fixture.projects.HRB;
  const entry = `#sidebar .proj-entry[data-project=${js(path)}]`;
  await rename(path, path + "-moved");
  try {
    await navigate(base);
    await wait(() => evaluate(`document.querySelector(${js(entry)})?.innerText.includes(${js(READ_FIX)})`), "Read error with fix text");
    assert(await evaluate(`document.querySelector(${js(entry + " small.err")}).textContent==='Could not be read'`));
    await checkScreen(fixture.known);
  } finally {
    await rename(path + "-moved", path);
  }
  await clickByName("button", "Retry");
  await toastShows("HRB is readable again.");
  assert(await evaluate("document.activeElement.matches('#view h1')"));
  await wait(() => evaluate(`document.querySelector(${js(entry)}).innerText.includes('No tasks yet')`), "Recovered entry");
}

/** P22 notices for stale and unregistered links; unknown parameters are ignored. */
async function links(base, fixture) {
  const nowhere = join(directory, "nowhere".repeat(20));
  const bcn = fixture.projects.BCN;
  await navigate(base + "?" + new URLSearchParams({ view: "decisions", tproject: nowhere, task: "BCN-T-1" }));
  await viewIs("decisions");
  await wait(() => noticeText(), "Unregistered dialog link notice");
  assert((await noticeText()).includes("The link points to " + nowhere + ", which is not a registered project. The link was left out; the page is unchanged."));
  assert.deepEqual(await query(), { view: "decisions" });

  await navigate(base + "?" + new URLSearchParams({ view: "timeline", tproject: bcn, task: "BCN-T-999" }));
  await viewIs("timeline");
  await wait(() => noticeText(), "Unknown task notice");
  assert(await evaluate("document.activeElement.matches('#view h1[tabindex=\"-1\"]')"));
  assert.equal(await evaluate("getComputedStyle(document.activeElement).outlineStyle"), "none");
  assert((await noticeText()).startsWith("BCN-T-999 is not in BCN. It may have moved to another project, where it has a new ID."), await noticeText());
  await wait(async () => (await query()).task === undefined, "Dialog parameters dropped");
  assert.deepEqual(await query(), { view: "timeline" });
  assert.equal(await evaluate("document.querySelector('dialog#modal').open"), false);
  await checkScreen(fixture.known);

  await viewport({ width: 820, height: 1180 });
  await navigate(base + "?" + new URLSearchParams({ project: nowhere, tab: "files" }));
  await viewIs("needs");
  assert((await noticeText()).includes("The link points to " + nowhere + ", which is not a registered project. Showing Needs you instead."));
  assert.deepEqual(await query(), {});
  await checkScreen(fixture.known);
  assert(await evaluate(`(() => {
    const path = document.querySelector("#notice .id").getBoundingClientRect();
    const button = document.querySelector("#notice button").getBoundingClientRect();
    return path.right <= button.left || path.bottom <= button.top || button.bottom <= path.top;
  })()`), "The path clears the registration button at 820px");
  await viewport(DESKTOP);
  await clickByName("button", "Register this directory");
  await wait(() => modalRoot("form[data-form=register]"), "Register form from the notice");
  assert.equal(await evaluate("document.querySelector('dialog#modal input[name=project]').value"), nowhere);
  await clickByName("button", "Cancel");
  await modalClosed();

  await navigate(base + "?view=timeline&unknown=1");
  await viewIs("timeline");
  assert.equal(await noticeText(), null);
}

/** Check 1: the page-layer zone label shows only while a page-layer time is visible. */
async function zoneLabels(base, fixture) {
  await navigate(base + "?" + new URLSearchParams({ project: fixture.projects.HRB, tab: "decisions" }));
  await viewIs("project");
  await viewport(PHONE);
  await zonesAre(0, "No zone label with the sheet closed");
  await press(".top .browse");
  await wait(() => evaluate("document.querySelector('#sidebar[data-sheet]')?.checkVisibility()"), "Sheet open");
  await zonesAre(1, "One zone label with the sheet open");
  const find = "#sidebar .find";
  await type(find, "HRB");
  await zonesAre(0, "No zone label when the sidebar shows no time");
  await evaluate(`(()=>{const f=document.querySelector(${js(find)});f.value='';f.dispatchEvent(new Event('input'))})()`);
  await zonesAre(1, "The zone label returns with the times");
  await type(find, "HRB");
  await zonesAre(0, "No zone label when the sidebar shows no time");
  await escape();
  await wait(() => evaluate("!document.querySelector('#sidebar[data-sheet]')"), "Sheet closed");
  await zonesAre(0, "No zone label after closing the filtered sheet");
  await viewport(DESKTOP);
  await zonesAre(0, "The filter still hides every sidebar time at 1440");
  await evaluate(`(()=>{const f=document.querySelector(${js(find)});f.value='';f.dispatchEvent(new Event('input'))})()`);
  await zonesAre(1, "One zone label at 1440");
}

const stateOf = () => evaluate("history.state");
const dialogRoot = () => evaluate(`(()=>{const e=document.querySelector('dialog#modal[open]')?.firstElementChild;
  return e?{dialog:e.dataset.dialog??null,task:e.dataset.task??null,tab:e.dataset.tab??null,decision:e.dataset.decision??null}:null})()`);

/** Check 4: a decision opened from the task dialog returns to the same task and tab, by ×, Esc and after a reload. */
async function dialogReturn(base, fixture) {
  const project = fixture.projects.BCN;
  const task = fixture.ids.BCN.root;
  const tab = "decisions";
  const url = base + "?" + new URLSearchParams({ tproject: project, task, dtab: tab });
  let decision = null;
  for (const closing of ["×", "Esc"]) {
    await navigate(url);
    await wait(async () => (await dialogRoot())?.dialog === "task", "Task dialog");
    const taskEntry = (await stateOf()).id;
    assert.equal(typeof taskEntry, "string", "The boot wrote an entry id");
    const button = "dialog#modal [data-dialog=task] [data-focus^='decision:']";
    const target = await evaluate(`(()=>{const e=document.querySelector(${js(button)});
      return {id:e.closest("[data-task-id]").dataset.taskId,focus:e.dataset.focus}})()`);
    decision = target.id;
    const opener = `dialog#modal [data-focus=${js(target.focus)}]`;
    await evaluate(`document.querySelector(${js(opener)}).focus()`);
    await key("Enter", "Enter", 13);
    await wait(async () => (await dialogRoot())?.decision === decision, "Decision dialog " + decision);
    const state = await stateOf();
    assert.deepEqual(state.under, { kind: "task", project, id: task, tab });
    assert.equal(state.pushed.from, taskEntry);
    if (closing === "×") await clickByName("button", "Close");
    else await escape();
    await wait(async () => (await dialogRoot())?.dialog === "task", "The task dialog returns");
    assert.deepEqual(await dialogRoot(), { dialog: "task", task, tab, decision: null });
    assert.equal((await query()).task, task);
    assert.equal((await query()).decision, undefined);
    assert(await focused(opener), "Focus returns to the decision button after " + closing);
    await evaluate("history.forward()");
    await wait(async () => (await dialogRoot())?.decision === decision, "history.forward() reaches the decision entry");
  }
  // Reload on the decision entry: no task layer is opened in advance; closing opens the task dialog fresh.
  await session.reload();
  await wait(async () => (await dialogRoot())?.decision === decision, "Decision dialog after reload");
  assert.equal(await evaluate("document.querySelectorAll('dialog#modal [data-dialog=task]').length"), 0);
  await clickByName("button", "Close");
  await wait(async () => (await dialogRoot())?.dialog === "task", "The task dialog opens fresh");
  assert.equal((await dialogRoot()).tab, tab);
  await checkScreen(fixture.known);
}

/** M2R2-A1: two closes within one traversal go back one entry only. */
async function doubleClose(base) {
  await navigate(base + "?view=decisions");
  await viewIs("decisions");
  await clickByName("button", SIDEBAR_PLUS);
  await wait(() => modalRoot("form[data-form=register]"), "Register form");
  await evaluate("(()=>{const x=document.querySelector('dialog#modal[open] .close-x');x.click();x.click();})()");
  await modalClosed();
  // Wait past the second traversal a lost guard would start.
  await pause(HOLD_MS);
  assert.equal(await evaluate("location.search"), "?view=decisions", "The URL returns to the opener's entry");
  await viewIs("decisions");
  await evaluate("history.forward()");
  await wait(() => modalRoot("form[data-form=register]"), "Forward reaches the form entry: one entry was left");
  await escape();
  await modalClosed();
  assert.equal(await evaluate("location.search"), "?view=decisions");
}

/** Check 5: view memory and the shell's scroll and focus survive Back and a reload; an invalid entry is replaced. */
async function routerMemory(base, fixture) {
  const project = fixture.projects.BCN;
  await navigate(base + "?view=decisions");
  await viewIs("decisions");
  const memory = {
    selection: { project, id: fixture.ids.BCN.root },
    expanded: [{ project, id: fixture.ids.BCN.root }],
    pages: 2,
    focus: "project:" + project,
  };
  const link = `#sidebar [data-focus=${js(memory.focus)}]`;
  await evaluate(`history.replaceState({...history.state,...${js(memory)}},'')`);
  await evaluate(`document.querySelector(${js(link)}).focus()`);
  await evaluate("document.querySelector('#top [data-focus=\"view:timeline\"]').click()");
  await viewIs("timeline");
  await evaluate("history.back()");
  await viewIs("decisions");
  const fields = (state) => ({ selection: state.selection, expanded: state.expanded, pages: state.pages, focus: state.focus });
  assert.deepEqual(fields(await stateOf()), memory);
  assert.equal(typeof (await stateOf()).scroll, "number", "The shell recorded the scroll position");
  await wait(() => focused(link), "Focus restored to the sidebar link after Back");
  await session.reload();
  await viewIs("decisions");
  assert.deepEqual(fields(await stateOf()), memory);
  await wait(() => focused(link), "Focus restored to the sidebar link after a reload");

  await evaluate(`history.replaceState({...history.state,pages:"two"},'')`);
  await evaluate("document.querySelector('#top [data-focus=\"view:timeline\"]').click()");
  await viewIs("timeline");
  await evaluate("history.back()");
  await viewIs("decisions");
  const replaced = await stateOf();
  assert.equal(typeof replaced.id, "string");
  assert.equal(replaced.pages, undefined, "An invalid entry is replaced by valid state: " + js(replaced));
  assert.equal(replaced.selection, undefined);

  // R-M3a-2: an entry holding only the shell's fields has no view memory; the view shows its defaults.
  const rows = "#view [role=treeitem]";
  const treeShows = () => evaluate(`({rows:[...document.querySelectorAll(${js(rows)})].filter((e)=>!e.hidden).length,
    expanded:document.querySelectorAll(${js(rows + "[aria-expanded=true]")}).length,
    selected:document.querySelectorAll(${js(rows + "[aria-selected=true]")}).length})`);
  const treeReady = () => wait(() => evaluate(`document.querySelectorAll(${js(rows)}).length>0`), "Tree rows");
  const projectLink = `#sidebar [data-focus=${js("project:" + project)}]`;
  await evaluate("sessionStorage.clear()");
  await navigate(base + "?" + new URLSearchParams({ project, tab: "tasks" }));
  await treeReady();
  const defaults = await treeShows();
  assert.equal(defaults.selected, 0);
  assert(defaults.expanded > 0, "The default expansion opens branches");
  const { index } = await stateOf();
  assert(Number.isInteger(index), "The shell assigns an integer entry index");
  await evaluate(`window.scrollTo(0, ${MEMORY_SCROLL})`);
  await evaluate(`document.querySelector(${js(projectLink)}).focus()`);
  await evaluate("document.querySelector('#top [data-focus=\"view:timeline\"]').click()");
  await viewIs("timeline");
  assert.equal((await stateOf()).index, index + 1, "Pushing the timeline increments the entry index");
  await evaluate("history.back()");
  await treeReady();
  const shell = await stateOf();
  assert.deepEqual(Object.keys(shell).sort(), ["focus", "id", "index", "scroll"], "The entry holds only the shell's fields");
  assert.equal(shell.index, index, "Replacing the entry to save scroll and focus preserves its index");
  assert.deepEqual(await treeShows(), defaults, "Back to a shell-only entry shows the view's defaults");
  await wait(async () => await evaluate("scrollY") === MEMORY_SCROLL, "Back restores the scroll position");
  await wait(() => focused(projectLink), "Back restores the focus");
  await session.reload();
  await treeReady();
  assert.deepEqual(await treeShows(), defaults, "A reload of a shell-only entry shows the view's defaults");
  await wait(async () => await evaluate("scrollY") === MEMORY_SCROLL, "A reload restores the scroll position");
  await wait(() => focused(projectLink), "A reload restores the focus");

  // An entry holding only pages: the view loads that many pages and falls back to its defaults for the rest.
  const atl = fixture.projects.ATL;
  const api = adminApi(fixture.port);
  for (let n = 1; n <= TREE_PAGE + 1; n += 1) {
    await api("task_add", { project: atl, type: "task", title: "Paint mooring post " + n, author: { kind: "owner" } });
  }
  await navigate(base + "?" + new URLSearchParams({ project: atl, tab: "tasks" }));
  await treeReady();
  const first = await treeShows();
  assert(first.rows <= TREE_PAGE, "A fresh entry loads one page: " + js(first));
  const { id, index: pageIndex } = await stateOf();
  await evaluate(`history.replaceState({id:history.state.id,index:history.state.index,pages:2},'')`);
  await session.reload();
  await wait(async () => (await treeShows()).rows > first.rows, "pages: 2 loads the second page");
  // The unload writes the shell's scroll and focus into the entry; the view's own memory stays as it was.
  assert.deepEqual(await stateOf(), { id, index: pageIndex, pages: 2, scroll: 0, focus: null });
  const paged = await treeShows();
  assert.equal(paged.selected, 0, "No remembered selection");
  assert.equal(paged.expanded, first.expanded, "Default expansion");
}

/** Check 6: the first load waits for its overview without a banner; non-JSON 503 replies show the offline banner. */
async function loading(base, fixture) {
  let paused = false;
  const first = await interceptRequests("*/api/ProjectService/projectStatus*", () => {
    if (paused) return "continue";
    paused = true;
    return "hold";
  });
  await navigate(base + "?view=needs");
  await wait(() => paused, "The first project_status is held");
  await pause(HOLD_MS);
  assert.equal(await evaluate("document.querySelectorAll('[data-view]').length"), 0, "No view before the first overview");
  await wait(() => evaluate("Boolean(document.querySelector('#view > [role=status]'))"), "Connecting status while the first overview is held");
  assert.equal(await evaluate("document.querySelector('#view > [role=status]')?.textContent"), "Connecting to Ori…");
  assert(await evaluate("document.querySelector('#banner').hidden"), "No banner during the first load");
  await first.release();
  await viewIs("needs");
  assert.equal(await evaluate("document.querySelectorAll('[data-view]').length"), 1);
  assert(await evaluate("document.querySelector('#view > [role=status]') === null"), "Connecting clears once the overview arrives");
  assert(await evaluate("document.querySelector('#banner').hidden"), "No banner after the first load");
  await first.remove();

  const api = adminApi(fixture.port);
  const unavailable = await interceptRequests("*/api/*Service/*", ({ url }) => {
    if (!/\/(projectStatus|flowList)$/.test(new URL(url).pathname)) return "continue";
    return { fulfill: { status: 503, headers: { "Content-Type": "text/plain" }, body: "Service Unavailable" } };
  });
  const write = (title) => api("task_add", { project: fixture.projects.HRB, type: "task", title, author: { kind: "owner" } });
  await write("Check the harbour lights");
  await wait(() => evaluate("!document.querySelector('#banner').hidden"), "Offline banner after a non-JSON 503");
  assert.equal(await evaluate("document.querySelectorAll('#banner time').length"), 1, "The banner shows the last data time");
  assert.equal(await evaluate("document.querySelector('#banner button')?.textContent"), "Retry now");
  assert.deepEqual(errors, []);
  await checkScreen(fixture.known);
  // A view refresh that makes no request (the Needs you mount) does not clear the banner while the overview still
  // fails (3.3 online()).
  await evaluate("document.querySelector('#top [data-focus=\"view:decisions\"]').click()");
  await viewIs("decisions");
  await evaluate("document.querySelector('#top [data-focus=\"view:needs\"]').click()");
  await viewIs("needs");
  await pause(HOLD_MS);
  assert(!await evaluate("document.querySelector('#banner').hidden"), "The banner stays while the overview fails");
  await unavailable.remove();
  await clickByName("button", "Retry now");
  await wait(() => evaluate("document.querySelector('#banner').hidden"), "Retry now hides the banner");

  // A transient failure of a view's own fetch shows the banner; the overview fetch it queues clears it.
  await evaluate("document.querySelector('#top [data-focus=\"view:needs\"]').click()");
  await viewIs("needs");
  await evaluate(`window.bannerShown=false;new MutationObserver(()=>{if(!document.querySelector('#banner').hidden)window.bannerShown=true;})
    .observe(document.querySelector('#banner'),{attributes:true,attributeFilter:['hidden']})`);
  const once = { failed: false };
  const transient = await interceptRequests("*/api/TaskService/taskList*", () => {
    if (once.failed) return "continue";
    once.failed = true;
    return { fulfill: { status: 503, headers: { "Content-Type": "text/plain" }, body: "Service Unavailable" } };
  });
  await evaluate(`document.querySelector('#sidebar [data-focus=${js("project:" + fixture.projects.BCN)}]').click()`);
  await wait(() => once.failed, "The project view's task_list failed");
  await wait(() => evaluate("window.bannerShown&&document.querySelector('#banner').hidden"), "The banner showed and cleared");
  await wait(() => evaluate("document.querySelectorAll('#view [role=treeitem]').length>0"), "The tree rows after the banner cleared");
  assert.deepEqual(errors, []);
  await transient.remove();

  // A view fetch that keeps failing while the overview succeeds: one follow-up overview fetch, no loop (R-M3a-4).
  const failed = { lists: 0, overviews: 0 };
  const failing = await interceptRequests("*/api/TaskService/taskList*", () => {
    failed.lists += 1;
    return { fulfill: { status: 503, headers: { "Content-Type": "text/plain" }, body: "Service Unavailable" } };
  });
  const overviews = await interceptRequests("*/api/ProjectService/projectStatus*", ({ postData }) => {
    if (readRequest(postData).all === true) failed.overviews += 1;
    return "continue";
  });
  await evaluate("document.querySelector('#view .tree-tools input').focus()");
  await cdp("Input.insertText", { text: "l" });
  await wait(() => failed.lists > 0, "The filtered task_list failed");
  await pause(LOOP_HOLD_MS);
  assert(failed.lists <= 2, "Bounded task_list retries: " + failed.lists);
  assert(failed.overviews <= 1, "One follow-up overview fetch: " + failed.overviews);
  assert(!await evaluate("document.querySelector('#banner').hidden"), "The banner stays while the view's fetch fails");
  assert.deepEqual(errors, []);
  await overviews.remove();
  await failing.remove();
  await write("Check the harbour beacons");
  await wait(() => evaluate("document.querySelector('#banner').hidden"), "The next change hides the banner");

  // The banner without a time: the first overview fails, so there is no data yet.
  const down = await interceptRequests("*/api/ProjectService/projectStatus*", () =>
    ({ fulfill: { status: 503, headers: { "Content-Type": "text/plain" }, body: "Service Unavailable" } }));
  await navigate(base + "?view=needs");
  await wait(() => evaluate("!document.querySelector('#banner').hidden"), "Offline banner on the first load");
  assert.equal(await evaluate("document.querySelectorAll('#banner time').length"), 0, "No time before the first data");
  assert(await evaluate("document.querySelector('#view > [role=status]') === null"), "Connecting clears on first-load failure");
  assert.equal(await evaluate("document.querySelector('#banner button')?.textContent"), "Retry now");
  await checkScreen(fixture.known);
  await down.remove();
  await clickByName("button", "Retry now");
  await viewIs("needs");
  await wait(() => evaluate("document.querySelector('#banner').hidden"), "Retry now recovers from first-load failure");
}

/** Check 9: an open failure shows the error block with Retry and Close; an unknown form is ignored. */
async function openFailure(base, fixture) {
  const path = fixture.projects.ATL2;
  const task = fixture.ids.ATL2.root;
  await rename(path, path + "-moved");
  try {
    await navigate(base + "?" + new URLSearchParams({ view: "needs", tproject: path, task }));
    await wait(() => modalRoot("[data-dialog=error]"), "Open failure block");
    const text = await evaluate("document.querySelector('dialog#modal [data-dialog=error]').innerText");
    const origin = "http://127.0.0.1:" + fixture.port;
    const refusal = await (await fetch(origin + "/api/TaskService/taskShow", {
      method: "POST",
      headers: { Origin: origin, "Content-Type": "application/json" },
      body: js({ project: path, task }),
    })).json();
    assert(text.includes("Ori did not open " + task + ".") && text.includes(refusal.message) && text.includes(refusal.fix),
      text + " / " + js(refusal));
    await checkScreen(fixture.known);
  } finally {
    await rename(path + "-moved", path);
  }
  await clickByName("button", "Retry");
  await wait(async () => (await dialogRoot())?.dialog === "task", "Retry shows the task dialog");
  await clickByName("button", "Close");
  await modalClosed();

  const unknown = base + "?view=needs&form=unknown";
  await navigate(unknown);
  await viewIs("needs");
  assert.equal(await evaluate("document.querySelector('dialog#modal').open"), false);
  assert.equal(await evaluate("document.querySelectorAll('[data-form]').length"), 0);
  assert.equal(await evaluate("location.href"), unknown);
}

/** Check 10: the register form's head and foot stay in the viewport at 390 × 844 while its body scrolls. */
async function dialogFrame(base) {
  await navigate(base + "?view=needs");
  await viewIs("needs");
  await viewport(PHONE);
  await press(".top .browse");
  await clickByName("button", SIDEBAR_PLUS);
  await wait(() => modalRoot("form[data-form=register]"), "Register form");
  // Content taller than the viewport makes the body scroll.
  await evaluate("document.querySelector('dialog#modal .dlg-body').append(Object.assign(document.createElement('div'),{style:'height:2000px'}))");
  const frame = await evaluate(`(()=>{const q=(s)=>{const r=document.querySelector('dialog#modal '+s).getBoundingClientRect();
      return {top:r.top,bottom:r.bottom,left:r.left,right:r.right};};
    const b=document.querySelector('dialog#modal .dlg-body');b.scrollTop=b.scrollHeight;
    return {head:q('.dlg-head'),foot:q('.dlg-foot'),scrolls:b.scrollHeight>b.clientHeight&&b.scrollTop>0,height:innerHeight,width:innerWidth}})()`);
  assert(frame.scrolls, "The body scrolls");
  for (const part of ["head", "foot"]) {
    const r = frame[part];
    assert(r.top >= 0 && r.bottom <= frame.height && r.left >= 0 && r.right <= frame.width, part + " " + js(r));
  }
  await escape();
  await modalClosed();
  await viewport(DESKTOP);
}

/** Check 8: a refused registration shows the daemon's code and fix; Enter and Space submit like a click. */
async function refusedRegistration(base) {
  await navigate(base + "?view=needs");
  await viewIs("needs");
  const submit = "dialog#modal form[data-form=register] button[type=submit]";
  for (const [path, fix] of [[join(directory, "missing"), DIRECTORY_FIX], ["relative/project", RELATIVE_FIX]]) {
    for (const how of ["click", "Enter", "Space"]) {
      await clickByName("button", SIDEBAR_PLUS);
      await wait(() => modalRoot("form[data-form=register]"), "Register form");
      await type("input[name=project]", path);
      if (how === "click") {
        await clickByName("button", "Register");
      } else {
        await evaluate(`document.querySelector(${js(submit)}).focus()`);
        if (how === "Enter") await key("Enter", "Enter", 13);
        else await key(" ", "Space", 32);
      }
      await wait(() => evaluate("Boolean(document.querySelector('dialog#modal .refusal'))"), "Refusal for " + path + " by " + how);
      const refusal = await evaluate(`({code:document.querySelector('dialog#modal .refusal details .id').textContent,
        text:document.querySelector('dialog#modal .refusal').innerText})`);
      assert.equal(refusal.code, "invalid_argument");
      assert(refusal.text.includes("Fix: " + fix), path + " " + how + ": " + refusal.text);
      assert(await focused(submit), "Focus stays on Register after " + how);
      await prompted(true, () => clickByName("button", "Cancel"));
      await modalClosed();
    }
  }
}

let failure;
try {
  await session.start();
  await emptyWorkspace();

  const started = await startFixture(ori, await realpath(await mkdtemp(join(directory, "fixture-"))), []);
  processes.fixture = started;
  const { fixture } = started;
  const base = "http://127.0.0.1:" + fixture.port + "/";
  const want = await expected(adminApi(fixture.port));
  await forEachLayout(async () => {
    await navigate(base);
    await viewIs("needs");
    await resetTheme();
    await sidebar(fixture, want);
    assert.equal(await badgeText(), String(want.badge));
    await checkScreen(fixture.known);
    await session.previewsActivate();
    await views(base, want);
    await search(base);
  }, { phone: false });
  await navigate(base);
  await viewIs("needs");
  await filter();
  await themeAndBadge(base, fixture, want);
  await sheet(base, fixture, want);
  await zoneLabels(base, fixture);
  await readError(base, fixture);
  await links(base, fixture);
  await dialogReturn(base, fixture);
  await doubleClose(base);
  await routerMemory(base, fixture);
  await openFailure(base, fixture);
  await dialogFrame(base);
  await loading(base, fixture);
  // Last: the relative-path fix text depends on the daemon's validation error reaching the portal unchanged.
  await refusedRegistration(base);
  assert.deepEqual(errors, []);
  console.log("Verified the empty workspace, registration, sidebar counts and filter, badge, views and history, search entry, phone sheet, zone labels, read errors, link notices, the offline banner, dialog return, router memory, open failures, the dialog frame, first load and refused registrations.");
} catch (error) {
  failure = error;
  throw error;
} finally {
  try {
    await session.close(failure);
  } finally {
    await stopProcess(processes.daemon, "SIGINT");
    await processes.fixture?.stop();
    await rm(directory, { recursive: true, force: true, maxRetries: 4 });
  }
}
