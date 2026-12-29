// Run with Node 22+ and Chrome or Chromium: node tests/check-admin-browser.mjs ./result/bin/ori
// Portal shell: empty workspace, registration, sidebar, views and history, phone sheet, notices, read errors, offline,
// router memory, modal layers and the dialog return, zone labels, refused registrations.
import assert from "node:assert/strict";
import { httpFetch } from "./support/browser.mjs";
import { mkdir, mkdtemp, readFile, realpath, rename, rm } from "node:fs/promises";
import { setTimeout as pause } from "node:timers/promises";
import { tmpdir } from "node:os";
import { join, resolve } from "node:path";
import { startDaemon, stopProcess } from "./support/daemon.mjs";
import { PHONE_DEVICE_WIDTH } from "./support/design.mjs";
import { mouseClick, mousePress, pressKey } from "./support/input.mjs";
import { LAYOUTS, PHONE, adminApi, finishSuite, pageProgress, readRequest, portalSession, startFixture } from "./support/portal.mjs";

const ori = resolve(process.argv[2] || "./result/bin/ori");
const [DESKTOP, TABLET] = LAYOUTS;
const SIDEBAR_PLUS = "Register project from the sidebar";
const RELATIVE_FIX = "Give an absolute path.";
const DIRECTORY_FIX = "Give the absolute path of an existing directory.";
// How long a held request stays held before the check concludes the page waits for it.
const HOLD_MS = 700;
const LOOP_HOLD_MS = 2000;
const MEMORY_SCROLL = 200;
const TREE_PAGE = 256;
const VIEWS = Object.freeze(["needs", "decisions", "timeline", "tasks", "flows", "projects"]);
const TITLES = Object.freeze({
  needs: "Needs you",
  decisions: "Decisions",
  timeline: "Timeline",
  tasks: "All tasks",
  flows: "All flows",
  projects: "All projects",
});
const READ_FIX = "Check the project folder and restore access, or restore the .ori folder and its ledger from a consistent backup, then retry.";
const KEY_LIST = Object.freeze([
  ["Navigation", [["Needs you / Decisions / Timeline / All tasks / All flows / All projects", "1 – 6"], ["Projects", "p"], ["Register project", "R"], ["Move the selection", "↑ ↓ · k j"],
    ["Open the selected row", "Enter"], ["Tree: collapse or go to the parent / expand or enter", "← / →"],
    ["Tab bar: previous / next tab", "← / →"], ["Browser history back", "Alt+←"], ["Search", "/"],
    ["Command palette", "Ctrl/⌘+K · :"], ["Close the top layer", "Esc"], ["Key list", "?"]]],
  ["Task keys", [["Actions", "a"], ["Edit fields / Change status", "e / s"], ["Add note / Append log", "c / L"],
    ["Add a subtask", "n"], ["Link to another task / Remove a link…", "l / u"],
    ["Move to another parent or project / Archive branch", "m / x"],
    ["Write an answer", "w"], ["Reopen decision / Restore branch", "R"], ["New task", "N"]]],
]);
async function checkListedKeys(sections) {
  const source = name => readFile(new URL("../src/admin/" + name + ".js", import.meta.url), "utf8");
  const app = await source("app");
  const task = await source("task");
  const keys = (text, pattern) => [...text.matchAll(pattern)].map(match => match[1]);
  const shortcuts = await Promise.all(["dom", "files", "decision_card", "forms", "timeline"].map(source));
  const views = JSON.parse((await source("router")).match(/const VIEWS = Object.freeze\((\[.*\])\)/)[1]);
  const handled = new Set([
    ...keys(app, /label: "[^"]+", key: "([^"]+)"/g),
    ...views.map((_, index) => String(index + 1)),
    ...shortcuts.flatMap(text => keys(text, /\bbindShortcut\(\w+, "([^"]+)"/g)).map(key => ({ ArrowUp: "↑", ArrowDown: "↓" })[key] ?? key),
    ...keys(app.slice(app.indexOf("const key = event.key;")), /\bkey(?: === |: )"([^"]+)"/g),
    ...keys(task, /(?:item|form|shortcuts\.set)\("([^"]+)"/g),
    ...keys(app, /event.key.toLowerCase\(\) !== "(.)"/g).map(key => "Ctrl/⌘+" + key.toUpperCase()),
  ]);
  const menuWords = sections.find(([title]) => title === "Task keys")[1].flatMap(([label]) => label.split(" / "))
    .filter((word) => !["Actions", "New task"].includes(word));
  for (const word of menuWords) assert(task.includes('"' + word + '"'), "The key list says '" + word + "' as the actions menu does");
  // Native navigation, the tree and tab handlers and the closing of layers are outside the global dispatcher.
  const local = new Set(["←", "→", "Enter", "Alt+←", "Escape"]);
  const listed = sections.flatMap(([, rows]) => rows.flatMap(([, label]) =>
    label.replace("1 – 6", "1 2 3 4 5 6").replace("Esc", "Escape").split(/ · | \/ | /)));
  assert.deepEqual(new Set(listed.filter(key => !local.has(key))), handled);
}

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

const mouse = (point) => mouseClick(cdp, point);
const key = (name) => pressKey(cdp, name, 0);
const escape = () => key("Escape");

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

const viewport = ([width, height]) => session.viewport(width, height);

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

const serve = (home, port) => startDaemon({ binary: ori, home, port, extraArguments: [], wait, name: "Ori" });

/** Empty workspace, registration, its error, the offline banner and the draft it keeps. */
async function emptyWorkspace() {
  const home = join(directory, "home");
  const started = await serve(home, "0");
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
      if (view !== "timeline") assert(await evaluate("document.querySelector('#view .empty-workspace .btn.you').checkVisibility()"));
      if (view !== "timeline") assert(await evaluate("document.querySelector('#view .empty-workspace .btn.you').hasAttribute('data-write')"));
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
  const plus = "#sidebar .side-head .link-btn";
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
  assert(await evaluate(`(()=>{const b=document.querySelector("#toasts").getBoundingClientRect();
    return b.left >= 16 && b.right <= innerWidth-16})()`), "The visible toast stays inside both margins");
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
  const disabled = () => evaluate("document.querySelector('[data-form=register] button[type=submit]').disabled");
  assert.equal(await disabled(), true);
  await evaluate("document.querySelector('[data-form=register]').requestSubmit()");
  assert.equal(await evaluate("document.querySelector('[data-form=register] .form-errors').innerText.includes('Ori did not register this directory.')"), true);
  processes.daemon = (await serve(home, port)).daemon;
  await wait(() => evaluate("document.querySelector('#banner').hidden"), "Reconnected");
  assert.equal(await evaluate("document.querySelector('input[name=project]').value"), draft);
  assert.equal(await disabled(), false);
  await prompted(true, () => clickByName("button", "Cancel"));
  await modalClosed();
  await attentionAndPalette(base, adminApi(port));
  await stopProcess(processes.daemon, "SIGINT");
}

async function attentionAndPalette(base, api) {
  const project = join(directory, "Harbour");
  await mkdir(project);
  await api("project_add", { project, key: "HRB" });
  const author = { kind: "owner" };
  const add = async (title, type, status) => (await api("task_add", { project, type, title, status, author })).id;
  const blocked = await add("Blocked and waiting", "task", "blocked");
  await navigate(base);
  await viewIs("needs");
  const badges = () => evaluate(`Object.fromEntries([...document.querySelectorAll('#sidebar .wsnav a')].map(a =>
    [new URL(a.href).searchParams.get('view') ?? 'needs', a.querySelector('.count-you,.count-neutral,.n')?.textContent ?? null]))`);
  const expected = { needs: "1", decisions: null, timeline: null, tasks: "1", flows: null, projects: "2" };
  assert.deepEqual(await badges(), expected, "Desktop sidebar omits zero counts");
  await viewport(PHONE);
  await press(".top .browse");
  await wait(() => evaluate("document.querySelector('#sidebar[data-sheet]')?.checkVisibility()"), "Sheet open");
  assert.deepEqual(await badges(), expected, "Phone menu omits zero counts");
  await escape();
  await wait(() => evaluate("!document.querySelector('#sidebar[data-sheet]')"), "Sheet closed");
  await viewport(DESKTOP);
  const decision = await add("Which beacon?", "decision", "planned");
  const waiting = await add("Inspect the lantern", "task", "in-progress");
  const working = await add("Review tide tables", "task", "in-progress");
  for (const task of [blocked, decision, waiting]) {
    await api("flow_start", { project, task, author });
    await api("flow_await", { project, task, reason: "Reply", wait_key: task, author });
  }
  await navigate(base);
  await viewIs("needs");
  await wait(() => evaluate("document.querySelector('.queue [data-group=in-progress]') !== null"), "All four sections");
  const sections = await evaluate(`Object.fromEntries([...document.querySelectorAll(".queue [data-group]")].map(group =>
    [group.dataset.group, [...group.querySelectorAll(".dcard,.qrow")].map(row => row.dataset.taskId)]))`);
  assert.deepEqual(sections, { decisions: [decision], blocked: [blocked], waiting: [waiting], "in-progress": [working] });
  assert.deepEqual(Object.keys(sections), ["decisions", "blocked", "waiting", "in-progress"]);
  assert.equal(await badgeText(), "3");
  const input = "dialog[open] [data-dialog=palette] input";
  const requests = [];
  const hold = await interceptRequests("*/api/TaskService/taskList*", ({ postData }) => {
    const args = readRequest(postData);
    if (!args.all || args.view !== "current") return;
    requests.push(args);
    if (args.words === "tide") return "hold";
  });
  try {
    await press(".command-trigger");
    await wait(() => focused(input), "Focus command filter");
    await wait(() => requests.length > 0, "Blank palette request");
    const blank = { all: true, view: "current", limit: 10 };
    assert.deepEqual(requests[0], blank);
    await type(input, "tide");
    await wait(() => hold.held() === 1, "Earlier palette query held");
    const results = () => evaluate("[...document.querySelectorAll('#command-list [role=option]')].map(row => row.innerText)");
    for (const words of ["lantern inspect", "Harbour lantern"]) {
      await evaluate(`document.querySelector(${js(input)}).select()`);
      await type(input, words);
      await wait(async () => requests.at(-1).words === words && (await results())[0]?.includes(waiting), words);
      assert.deepEqual(requests.at(-1), { ...blank, words });
    }
    const current = await results();
    await session.releaseResponse(hold, "text", "/api/TaskService/taskList");
    assert.deepEqual(await results(), current, "A late answer cannot change the new matches");
    await escape();
    await modalClosed();
  } finally {
    await hold.remove();
  }
}

/**
 * Check 3: Esc on a dirty form asks once; declined, the form stays, also after a forced close; accepted, the form
 * closes through history.back() without a second prompt.
 */
async function dirtyDiscard(plus) {
  await evaluate(`(()=>{const m=document.querySelector('dialog#modal');window.modalEvents=[];
    m.addEventListener('cancel',(e)=>modalEvents.push({type:'cancel',cancelable:e.cancelable}));
    m.addEventListener('close',()=>modalEvents.push({type:'close',open:m.open}));})()`);
  const opener = (await stateOf()).id;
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
  assert.equal((await stateOf()).id, opener, "The same entry regains focus even at the history cap");
}

/** Expected sidebar and badge values, read from the daemon the way the plan defines them. */
async function expected(api) {
  const status = await api("project_status", { all: true, limit: 100 });
  const flows = [];
  const progress = pageProgress();
  let cursor = null;
  do {
    const page = await api("flow_list", cursor ? { all: true, cursor } : { all: true });
    flows.push(...page.items);
    cursor = page.next_cursor;
    if (cursor) progress([cursor]);
  } while (cursor);
  return {
    badge: status.counts.attention,
    open_decisions: status.counts.open_decisions,
    pages: { tasks: status.counts.open_tasks, flows: flows.filter((f) => f.state !== "closed").length, projects: status.counts.projects },
    projects: status.projects,
  };
}

async function sidebar(fixture, want) {
  const entries = await evaluate(`[...document.querySelectorAll('#sidebar .proj-entry')].map((e)=>({project:e.dataset.project,
    mark:e.querySelector('.mark').textContent,name:e.querySelector('b').textContent,height:e.querySelector('a').getBoundingClientRect().height,
    count:e.querySelector('.count-you')?.textContent??null,title:e.querySelector('.count-you')?.title??null}))`);
  const total = (title) => title.split(", ").reduce((sum, part) => sum + Number.parseInt(part, 10), 0);
  const nav = await evaluate(`(b=>[b.textContent,b.title])(document.querySelector("#sidebar .views a[href='/'] .count-you"))`);
  assert.equal(total(nav[1]), Number(nav[0]), "The Needs you tooltip adds up to its badge: " + nav[1]);
  for (const entry of entries.filter((e) => e.count !== null && e.count !== "!")) {
    assert.equal(total(entry.title), Number(entry.count), "The project tooltip adds up to its badge: " + entry.title);
  }
  const names = Object.fromEntries(Object.entries(fixture.projects).map(([name, path]) => [path, name]));
  assert.deepEqual(entries.map((e) => e.project), want.projects.map((p) => p.project));
  for (const row of want.projects) {
    const entry = entries.find((e) => e.project === row.project);
    assert.equal(entry.name, names[row.project]);
    assert.equal(entry.mark, row.key.slice(0, 2));
    assert.equal(entry.count, row.attention ? String(row.attention) : null, entry.name);
    assert(entry.height > 0 && entry.height <= 40, "One compact project row: " + js(entry));
  }
  assert.deepEqual(await evaluate(`(()=>{const button=document.querySelector("#sidebar .side-head .link-btn"),head=button.parentElement;
    return {text:button.textContent,title:button.title,clipped:head.scrollWidth>head.clientWidth||button.getBoundingClientRect().right>head.getBoundingClientRect().right};})()`),
  { text: "+ Register project", title: "Register project", clipped: false }, "The sidebar registration button names the action and fits");
  const pages = await evaluate(`Object.fromEntries([...document.querySelectorAll('#sidebar .wsnav:not(.views) a')].map((a)=>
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
      brand:req('#top a.brand'),sidebar:req('#sidebar'),views:req('#sidebar .views'),
      firstTab:req('#sidebar .views a:first-child'),main:req('#main'),h1:req('#view h1'),
    };})()`);
  assert.equal(boxes.brandHref, "/", "Brand is a home link");
  assert.equal(boxes.brandLabel, "Ori home", "Brand accessible label");
  for (const key of ["brand", "sidebar", "views", "firstTab", "main", "h1"]) {
    assert(boxes[key], "Missing visible shell element: " + key);
  }
  assert(Math.abs(boxes.brand.right - boxes.sidebar.right) <= 1, "R1 brand.right === sidebar.right: " + js(boxes));
  assert(Math.abs(boxes.sidebar.right - 236) <= 1, "R1 sidebar width 236px: " + js(boxes.sidebar));
  assert(boxes.views.right <= boxes.sidebar.right && boxes.views.left >= boxes.sidebar.left, "Views inside sidebar");
  assert.equal(boxes.firstTab.left, boxes.views.left);
  assert.deepEqual(await evaluate("[...document.querySelectorAll('#sidebar .wsnav kbd')].map(k=>k.textContent)"), ["1","2","3","4","5","6"]);
}

async function views(base, want) {
  await navigate(base);
  await viewIs("needs");
  await shellAlignment();
  if (want.open_decisions > 0) {
    assert.equal(await evaluate("document.querySelector('#sidebar .views a[href=\"/?view=decisions\"] .count-neutral')?.textContent??null"),
      String(want.open_decisions), "Decisions top-bar count-neutral badge");
  }
  const links = [["decisions", want.open_decisions ? "Decisions " + want.open_decisions : "Decisions"], ["timeline", "Timeline"],
    ["tasks", "All tasks " + want.pages.tasks], ["flows", "All flows " + want.pages.flows], ["projects", "All projects " + want.pages.projects]];
  for (const [view, name] of links) {
    await clickByName("link", name);
    await viewIs(view);
    assert.equal((await query()).view, view);
    if (want.open_decisions > 0) {
      const row = { decisions: ".dcard", timeline: ".timeline-event", tasks: ".row", flows: ".qrow", projects: ".workspace-project-row" };
      await wait(() => evaluate("Boolean(document.querySelector(" + js("#view " + row[view]) + "))"), "Loaded " + view);
    }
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
  const before = await evaluate("[location.href, history.state.id, document.querySelector('dialog[open]')?.id]");
  assert(await evaluate(`(()=>{
    const send=(target,key,mods)=>target.dispatchEvent(new KeyboardEvent("keydown",{key,bubbles:true,cancelable:true,...mods}));
    for(const tag of ["input","textarea","select","div"]){
      const field=document.createElement(tag);
      if(tag==="div")field.contentEditable="plaintext-only";
      document.body.append(field);
      try{
        field.focus();
        if(document.activeElement!==field || !send(field,"/",{}) || !send(field,"k",{ctrlKey:true}) || document.activeElement!==field)return false;
      }finally{field.remove()}
    }
    return ["altKey","shiftKey","ctrlKey","metaKey"].every(mod=>send(document.body,"/",{[mod]:true})) &&
      ["altKey","shiftKey","metaKey"].every(mod=>send(document.body,"k",{ctrlKey:true,[mod]:true}));
  })()`), "Editing and extra modifiers suppress Search");
  await evaluate("new Promise(requestAnimationFrame)");
  assert.deepEqual(await evaluate("[location.href, history.state.id, document.querySelector('dialog[open]')?.id]"), before);
  assert(await evaluate("document.activeElement === document.body"));
  for (const modifier of ["ctrlKey", "metaKey"]) {
    assert.equal(await evaluate(`document.body.dispatchEvent(new KeyboardEvent("keydown",
      {key:"k",bubbles:true,cancelable:true,${modifier}:true}))`), false);
    await wait(() => modalRoot("[data-dialog=palette]"), "Commands open with " + modifier);
    assert(await evaluate(`document.querySelector("dialog[open] .close-x").dispatchEvent(new KeyboardEvent("keydown",
      {key:"k",ctrlKey:true,bubbles:true,cancelable:true}))`), "Modal owns the keyboard");
    await escape();
    await modalClosed();
    assert.deepEqual(await query(), { view: "decisions" });
  }
  await key("/");
  await wait(() => modalRoot("[data-dialog=search]"), "Search dialog");
  assert(await focused("dialog#modal [data-dialog=search] input"), "Search input focused");
  assert.equal((await query()).search, "");
  await evaluate("history.back()");
  await modalClosed();
  assert.deepEqual(await query(), { view: "decisions" });
}

async function commands(base, fixture) {
  await navigate(base);
  await viewIs("needs");
  const command = "dialog[open] [data-dialog=palette] input";
  const selection = "#command-list [aria-selected=true]";
  const send = (name) => evaluate(`document.activeElement.dispatchEvent(new KeyboardEvent("keydown",
    {key:${js(name)},bubbles:true,cancelable:true}))`);
  const expect = (selector) => wait(() => modalRoot(selector), "Opened " + selector);
  const close = async () => { await escape(); await modalClosed(); };
  await wait(() => evaluate("document.querySelectorAll('.metric').length === 4"), "Four attention metrics");
  assert.deepEqual(await evaluate("[...document.querySelectorAll('.metric a')].map(a=>Object.fromEntries(new URL(a.href).searchParams))"),
    [{ view: "decisions", scope: "open" }, { view: "tasks", wstatus: "blocked" },
      { view: "flows", fstate: "waiting" }, { view: "flows", fstate: "active" }]);
  for (const [index, view] of VIEWS.entries()) {
    await send(String(index + 1));
    await viewIs(view);
  }
  // Nothing is open and an earlier entry exists: Esc leaves history alone.
  assert(await evaluate("history.state.index > 0 && !document.activeElement.closest('input,textarea,select,dialog')"));
  const here = await evaluate("location.href");
  await escape();
  await pause(300);
  assert.equal(await evaluate("location.href"), here, "Esc with nothing open does not navigate");
  await evaluate("history.back()");
  await viewIs("flows");
  await send("p");
  await viewIs("projects");
  for (const [shortcut, modal] of [["?", "[data-dialog=help]"], ["N", "[data-form=new-task]"], ["R", "[data-form=register]"]]) {
    await send(shortcut);
    await expect(modal);
    await close();
  }
  await send("?");
  await expect("[data-dialog=help]");
  const readKeys = () => evaluate(`(()=>{const root=document.querySelector("[data-dialog=help]");
    return {title:root.querySelector("h2").textContent,
      sections:[...root.querySelectorAll("section")].map((e)=>[e.querySelector("h3").textContent,
        [...e.querySelectorAll(".command-item")].map((r)=>[r.querySelector("span").textContent,r.querySelector("kbd").textContent])]),
      columns:getComputedStyle(root.querySelector(".shortcut-columns")).gridTemplateColumns.split(" ").length}})()`);
  const keyList = await readKeys();
  assert.deepEqual(keyList.sections, KEY_LIST);
  assert.equal(keyList.title, "Key list");
  await checkListedKeys(keyList.sections);
  await close();
  await send(":");
  await expect("[data-dialog=palette]");
  assert.equal(await evaluate(`document.querySelector("[data-dialog=palette] h2").textContent`), "Command palette");
  await close();
  await send("?");
  await expect("[data-dialog=help]");
  const reopened = await readKeys();
  assert.deepEqual(reopened.sections, KEY_LIST, "Key list columns and rows");
  assert.equal(reopened.columns, 2, "Two columns on a wide window");
  await viewport(PHONE);
  await wait(async () => await evaluate(`getComputedStyle(document.querySelector("[data-dialog=help] .shortcut-columns")).gridTemplateColumns.split(" ").length`) === 1,
    "One column at 390");
  await viewport(DESKTOP);
  await close();
  const pick = async (term) => {
    await wait(() => focused(command), "Focus command filter");
    await type(command, term);
    await wait(() => evaluate(`document.querySelector("${selection}")?.innerText.includes(${js(term)})`), "Command " + term);
    await key("Enter");
  };
  for (const view of VIEWS) {
    await send(":");
    await pick(TITLES[view]);
    await modalClosed();
    await viewIs(view);
  }
  for (const [label, selector] of [["Search", "[data-dialog=search]"], ["New task", "[data-form=new-task]"],
    ["Register project", "[data-form=register]"], ["Keyboard shortcuts", "[data-dialog=help]"]]) {
    await send(":");
    await pick(label);
    await expect(selector);
    await close();
  }
  const theme = () => evaluate("document.documentElement.dataset.theme ?? null");
  const previous = await theme();
  await send(":");
  await pick("Switch theme");
  await modalClosed();
  await wait(async () => await theme() !== previous, "Switch theme changes the active theme");

  const page = await adminApi(fixture.port).wire("task_list", { all: true, view: "current", limit: 10 });
  assert.equal(page.items.length, 10);
  let matched = false;
  const mixed = await interceptRequests("*/api/TaskService/taskList*", ({ postData }) => {
    if (readRequest(postData).words !== "task") return "continue";
    matched = true;
    const items = page.items.map((row, i) => ({ ...row, title: "Palette task " + i }));
    return { fulfill: { status: 200, headers: { "content-type": "application/json" }, body: js({ ...page, items }) } };
  });
  try {
    await send(":");
    await wait(() => focused(command), "Palette input");
    await type(command, "task");
    const labels = () => evaluate(`[...document.querySelectorAll("#command-list [role=option] > span")].map(e => e.textContent)`);
    await wait(async () => matched && (await labels()).some(label => label.includes("Palette task")), "Mixed local and task results");
    const choices = await labels();
    assert.deepEqual(choices.slice(0, 2), ["All tasks", "New task"]);
    assert.equal(choices.length, 10);
    assert.deepEqual(choices.slice(2).map(label => label.split(" · ")[0]), page.items.slice(0, 8).map(item => item.id));
    await close();
  } finally {
    await mixed.remove();
  }
  await press(".command-trigger");
  await pick(fixture.projects.BCN);
  await wait(async () => (await query()).project === fixture.projects.BCN, "Palette opens project");
  const openDecision = async () => {
    const id = fixture.ids.BCN.decisions[0];
    await send(":");
    await pick(id);
    await expect("[data-dialog=decision]");
    assert.equal((await dialogRoot()).decision, id);
    await escape();
  };
  await openDecision();
  await modalClosed();
  await send(":");
  await pick(fixture.ids.BCN.root);
  await expect("[data-dialog=task]");
  await wait(() => modalRoot("[data-focus=task-actions]"), "Task actions ready");
  assert.equal((await query()).task, fixture.ids.BCN.root);
  assert.equal((await query()).tproject, fixture.projects.BCN);
  await openDecision();
  await expect("[data-dialog=task]");
  assert.equal((await query()).task, fixture.ids.BCN.root);
  await send("a");
  await wait(() => focused("[role=menuitem][data-key=s]"), "Change status selected");
  await send("j");
  assert(await focused("[role=menuitem][data-key=c]"));
  await send("k");
  assert(await focused("[role=menuitem][data-key=s]"));
  await escape();
  const focusTitle = () => evaluate("document.querySelector('dialog[open] h2').focus()");
  await send("s");
  assert(await focused("select[name=status]"));
  await focusTitle();
  for (const [shortcut, form] of [["e", "edit"], ["n", "subtask"], ["l", "link"], ["m", "move"], ["x", "archive"]]) {
    await send(shortcut);
    await expect("[data-form=" + form + "]");
    await escape();
    await wait(async () => await modalRoot("[data-dialog=task]") && await focused("[data-focus=task-actions]"), "Return from " + form);
    await focusTitle();
  }
  await send("L");
  await wait(() => focused("textarea[name=text]"), "Append log");
  assert.equal((await query()).dtab, "log");
  await focusTitle();
  await send("c");
  await wait(() => focused("textarea[name=text]"), "Add note");
  assert.equal((await query()).dtab, "work");
  await send("N");
  assert.equal((await query()).form, undefined, "Editor owns shortcuts");
  await close();
}

async function filter() {
  await press("#sidebar .side-search");
  assert(await focused("#sidebar .find"));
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
  const LIGHT_BG = "rgb(246, 247, 249)";
  const DARK_BG = "rgb(12, 16, 22)";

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
    const {createStorage}=await import("/admin/shell.js");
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
  const decBadge = () => evaluate("document.querySelector('#sidebar .views a[href=\"/?view=decisions\"] .count-neutral')?.textContent??null");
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
    if (width !== PHONE_DEVICE_WIDTH) {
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
    const links = await evaluate("[...document.querySelectorAll('#sidebar a')].filter((a)=>a.checkVisibility()&&!a.closest('.projects')).map((a)=>a.querySelector('span').textContent)");
    assert.deepEqual(links, VIEWS.map((v) => TITLES[v]));
    assert(await evaluate("document.querySelector('#sidebar .side-head .link-btn').checkVisibility()"), "Register in the sheet");
    await evaluate("[...document.querySelectorAll('#sidebar a')].filter(e=>e.checkVisibility()).at(-1).focus()");
    await key("Tab");
    assert(await evaluate("document.activeElement.matches('#sidebar .sheet-head button')"));
    await evaluate("document.querySelector('#sidebar').append(document.createElement('select'))");
    await evaluate("document.querySelector('#sidebar > select').focus()");
    await key("Tab");
    assert(await evaluate("document.activeElement.matches('#sidebar .sheet-head button')"));
    await evaluate("document.querySelector('#sidebar > select').remove()");
    await checkScreen(fixture.known);
    await escape();
    await wait(() => evaluate("!document.querySelector('#sidebar[data-sheet]')"), "Esc closes the sheet");
    assert(await focused(browse), "Focus returns to Browse after Esc");
    await open();
    await mouse({ x: PHONE_DEVICE_WIDTH - 10, y: 400 });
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

/** A press on the sidebar's register button that is still held when the first overview lands keeps its click. */
async function pressDuringFirstLoad(base, fixture) {
  const unreadable = fixture.projects.HRB;
  const REGISTER_BUTTON = `#sidebar button[aria-label="${SIDEBAR_PLUS}"]`;
  const top = () => evaluate(`document.querySelector(${js(REGISTER_BUTTON)}).getBoundingClientRect().top`);
  await rename(unreadable, unreadable + "-moved");
  let paused = false;
  const first = await interceptRequests("*/api/ProjectService/projectStatus*", () => {
    if (paused) return "continue";
    paused = true;
    return "hold";
  });
  try {
    await navigate(base + "?" + new URLSearchParams({ project: fixture.projects.BCN }));
    await wait(() => paused, "The first project_status is held");
    const point = await wait(() => evaluate(`(()=>{const e=document.querySelector(${js(REGISTER_BUTTON)});
      if(!e?.checkVisibility())return null;const r=e.getBoundingClientRect(),x=r.left+r.width/2,y=r.top+r.height/2;
      return e.contains(document.elementFromPoint(x,y))?{x,y}:null})()`), "The register button before the first overview");
    const before = await top();
    const down = { ...point, button: "left", buttons: 1, clickCount: 1 };
    await cdp("Input.dispatchMouseEvent", { type: "mouseMoved", ...point });
    await cdp("Input.dispatchMouseEvent", { type: "mousePressed", ...down });
    await session.releaseResponse(first, "text", "/api/ProjectService/projectStatus");
    assert.equal(await top(), before, "The first overview does not move the register button while it is pressed");
    await cdp("Input.dispatchMouseEvent", { type: "mouseReleased", ...down, buttons: 0 });
    await wait(() => modalRoot("[data-form=register]"), "The register dialog opens from the press held across the first overview");
    await wait(() => evaluate("document.querySelector('#sidebar .side-unavailable')?.innerText.includes('Unavailable projects')"),
      "The unavailable projects render after the release");
  } finally {
    await first.remove();
    await rename(unreadable + "-moved", unreadable);
  }
}

/** P24: an unreadable project shows the daemon's fix text and Retry recovers it. */
async function readError(base, fixture) {
  const path = fixture.projects.HRB;
  const entry = `#sidebar .proj-entry[data-project=${js(path)}]`;
  await rename(path, path + "-moved");
  try {
    await navigate(base);
    await wait(() => evaluate(`document.querySelector(${js(entry + " .err")})?.textContent==='!'`), "Unreadable mark in the sidebar");
    assert(!(await evaluate(`document.querySelector(${js(entry)}).innerText`)).includes(READ_FIX), "The sidebar carries the mark only");
    await wait(() => evaluate(`document.querySelector('#view .readerr')?.innerText.includes(${js(READ_FIX)})`), "Read error with fix text in the banner");
    const banner = await evaluate("document.querySelector('#view .readerr').innerText");
    assert(!banner.includes("Cannot read the project: "), "The banner states the failure once: " + banner);
    assert.equal(await evaluate("document.body.innerText.split('Unavailable projects: 1').length - 1"), 1, "The count appears once");
    await checkScreen(fixture.known);
  } finally {
    await rename(path + "-moved", path);
  }
  await clickByName("button", "Retry reading HRB");
  await toastShows("HRB is readable again.");
  assert(await evaluate("document.activeElement.matches('#view h1')"));
  await wait(() => evaluate(`Boolean(document.querySelector(${js(entry + " .proj")})) && !document.querySelector(${js(entry + " .err")})`), "Recovered entry");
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

  await viewport(TABLET);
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
  await zonesAre(0, "No timestamps in the compact project switcher");
  await press("#sidebar .side-search");
  const find = "#sidebar .find";
  await type(find, "HRB");
  await zonesAre(0, "No zone label when the sidebar shows no time");
  await evaluate(`(()=>{const f=document.querySelector(${js(find)});f.value='';f.dispatchEvent(new Event('input'))})()`);
  await zonesAre(0, "Clearing a project filter adds no page time");
  await type(find, "HRB");
  await zonesAre(0, "No zone label when the sidebar shows no time");
  await escape();
  await wait(() => evaluate("!document.querySelector('#sidebar[data-sheet]')"), "Sheet closed");
  await zonesAre(0, "No zone label after closing the filtered sheet");
  await viewport(DESKTOP);
  await zonesAre(0, "The filter still hides every sidebar time at 1440");
  await evaluate(`(()=>{const f=document.querySelector(${js(find)});f.value='';f.dispatchEvent(new Event('input'))})()`);
  await zonesAre(0, "No timestamps on the empty project");
  await navigate(base);
  await zonesAre(1, "Exactly one zone with recent events");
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
    await key("Enter");
    await wait(async () => (await dialogRoot())?.decision === decision, "Decision dialog " + decision);
    assert.equal((await query()).tproject, project);
    const state = await stateOf();
    assert.deepEqual(state.under, { kind: "task", project, id: task, tab });
    assert.equal(state.pushed.from, taskEntry);
    if (closing === "×") await clickByName("button", "Close");
    else await escape();
    await wait(async () => (await dialogRoot())?.dialog === "task", "The task dialog returns");
    assert.deepEqual(await dialogRoot(), { dialog: "task", task, tab, decision: null });
    assert.equal((await query()).task, task);
    assert.equal((await query()).tproject, project);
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
  await evaluate("document.querySelector('#sidebar [data-focus=\"view:timeline\"]').click()");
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
  await evaluate("document.querySelector('#sidebar [data-focus=\"view:timeline\"]').click()");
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
    records:[...document.querySelectorAll(${js(rows)})].filter(e=>!e.hidden).map(e=>[e.closest("[data-project]").dataset.project,e.dataset.taskId]),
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
  await evaluate("document.querySelector('#sidebar [data-focus=\"view:timeline\"]').click()");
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
  const scope = { project: atl, view: "current", limit: TREE_PAGE, exclude_decisions: true, include_status_history: true };
  const head = await api("task_list", scope);
  assert(head.next_cursor);
  const next = await api("task_list", { ...scope, cursor: head.next_cursor });
  await navigate(base + "?" + new URLSearchParams({ project: atl, tab: "tasks" }));
  await treeReady();
  const first = await treeShows();
  assert(first.rows <= TREE_PAGE, "A fresh entry loads one page: " + js(first));
  const loadedCount = () => evaluate("document.querySelectorAll(" + js(rows) + ").length");
  assert.equal(await loadedCount(), head.items.length);
  const { id, index: pageIndex } = await stateOf();
  await mousePress(cdp, evaluate, wait, "#project-panel .more-row button");
  await wait(async () => (await treeShows()).rows > first.rows, "One click loads the second project task page");
  const clicked = await treeShows();
  assert.equal(await loadedCount(), head.items.length + next.items.length);
  assert.deepEqual(await stateOf(), { id, index: pageIndex, pages: 2 });
  await evaluate("window.scrollTo(0, 0)");
  await session.reload();
  await wait(async () => (await treeShows()).rows > first.rows, "pages: 2 loads the second page");
  // The unload writes the shell's scroll and focus into the entry; the view's own memory stays as it was.
  assert.deepEqual(await stateOf(), { id, index: pageIndex, pages: 2, scroll: 0, focus: null });
  const paged = await treeShows();
  assert.equal(paged.rows, clicked.rows, "Reload restores the rows loaded by the click");
  assert(clicked.records.every(([path, id]) => path === atl && id));
  assert.deepEqual(paged.records, clicked.records);
  assert.equal(paged.selected, 0, "No remembered selection");
  assert.equal(paged.expanded, first.expanded, "Default expansion");
}

async function pointerPaging(base, fixture) {
  const project = fixture.projects.BCN;
  const task = fixture.ids.BCN.spec;
  const mouse = selector => mousePress(cdp, evaluate, wait, selector);
  async function append(button, rows, before, after) {
    const count = () => evaluate("document.querySelectorAll(" + js(rows) + ").length");
    await wait(async () => await count() === before, "First page of " + rows);
    await mouse(button);
    await wait(async () => await count() === after, "One click appends the next page of " + rows);
  }
  for (const [dtab, row, size] of [["work", "note", 5], ["log", "log", 25]]) {
    await navigate(base + "?" + new URLSearchParams({ project, tproject: project, task, dtab }));
    await append(".task-dialog .task-load-older button", ".task-dialog [data-" + row + "]", size, size * 2);
  }

  const api = adminApi(fixture.port);
  const name = "revisions.txt";
  const page = 20;
  let revision;
  for (let n = 1; n <= page + 1; n += 1) {
    const file = await api("artifact_add", { project, name, filename: name, author: { kind: "owner" },
      bytes_base64: Buffer.from(String(n)).toString("base64"), if_revision: revision });
    revision = file.revision;
  }
  await navigate(base + "?" + new URLSearchParams({ project, tab: "files" }));
  const file = ".file-row[data-file=" + js(name) + "]";
  await mouse(file + " [data-revision]");
  await mouse(file + " summary");
  await append(file + " .file-revisions button", file + " .file-revision", page, page + 1);
  await mouse(file + " .file-name");
  await mouse("[data-dialog=artifact] summary");
  await append(".file-versions button", ".file-versions tbody tr", page, page + 1);
}

const OFFLINE_MESSAGE = "Ori daemon is not reachable.";

/** S50: while the daemon cannot be reached the write controls are disabled and write keys open nothing; reconnecting enables them. */
async function offlineWrites(base, fixture) {
  const project = fixture.projects.BCN;
  await navigate(base + "?" + new URLSearchParams({ tproject: project, task: fixture.ids.BCN.root }));
  await wait(async () => (await dialogRoot())?.dialog === "task", "Task dialog");
  const controls = `[...document.querySelectorAll("dialog#modal [data-dialog=task] [data-write]")].map((e)=>[e.dataset.action??e.dataset.focus??e.name??e.textContent,e.disabled])`;
  const edit = `document.querySelector("dialog#modal [data-dialog=task] [data-action=e]")`;
  assert.equal(await evaluate(edit + ".disabled"), false, "Edit starts enabled");
  const before = await evaluate(controls);
  const probe = `document.getElementById("write-probe")`;
  await evaluate(`(()=>{const b=document.createElement("button");b.id="write-probe";b.type="button";b.setAttribute("data-write","true");
    document.querySelector("dialog#modal [data-dialog=task]").append(b)})()`);
  const panel = `document.querySelector(${js("dialog#modal [data-dialog=task] form.task-status")})`;
  await evaluate(`(()=>{const s=${panel}.querySelector("select[name=status]");
    s.value=s.options[(s.selectedIndex+1)%s.options.length].value;s.dispatchEvent(new Event("change",{bubbles:true}))})()`);
  assert.equal(await evaluate(panel + `.querySelector("button[type=submit]").disabled`), false, "A changed status enables its submit");
  const unavailable = await interceptRequests("*/api/*Service/*", ({ url }) => {
    if (!/\/(projectStatus|flowList)$/.test(new URL(url).pathname)) return "continue";
    return { fulfill: { status: 503, headers: { "Content-Type": "text/plain" }, body: "Service Unavailable" } };
  });
  await adminApi(fixture.port)("task_add", { project: fixture.projects.HRB, type: "task", title: "Offline probe", author: { kind: "owner" } });
  await wait(() => evaluate("!document.querySelector('#banner').hidden"), "Offline banner");
  assert.equal(await evaluate(edit + ".disabled"), true, "Edit is disabled offline");
  assert.equal(await evaluate(`document.querySelector("#sidebar .link-btn[title='Register project']").disabled`), true, "Sidebar + Add is disabled offline");
  const blocked = await evaluate(controls);
  assert(blocked.length >= 6 && blocked.every(([, disabled]) => disabled), "Write controls disabled " + js(blocked));
  assert.equal(await evaluate(edit + `.getAttribute("aria-describedby")`), "banner");
  assert((await evaluate("document.querySelector('#banner').innerText")).includes(OFFLINE_MESSAGE));
  await evaluate(probe + ".disabled = true");
  await evaluate(panel + `.querySelector("[data-panel-cancel]").click()`);
  assert.equal(await evaluate(panel + `.querySelector("button[type=submit]").disabled`), true, "A reverted status leaves Update disabled");
  for (const key of ["e", "m", "n", "l", "c"]) {
    await evaluate(`document.body.dispatchEvent(new KeyboardEvent("keydown",{key:${js(key)},bubbles:true,cancelable:true}))`);
    assert.equal((await query()).form, undefined, "Key " + key + " opens no form offline");
  }
  await evaluate(edit + ".click()");
  assert.equal((await query()).form, undefined, "A disabled Edit opens nothing");
  const reconnect = await interceptRequests("*/api/TaskService/taskShow", () => "hold");
  try {
    await unavailable.remove();
    await evaluate("document.querySelector('#banner button').click()");
    await wait(() => evaluate("document.querySelector('#banner').hidden"), "Banner hidden after reconnecting");
    await wait(async () => (await evaluate(panel + `.querySelector("select[name=status]").disabled`)) === false, "Status select re-enabled");
    assert.equal(await evaluate(panel + `.querySelector("button[type=submit]").disabled`), true, "Update stays disabled after reconnecting");
    await wait(() => reconnect.held() > 0, "Task read during reconnect");
    assert.equal(await evaluate(probe + ".disabled"), true, "A control its owner disabled while offline stays disabled");
    const choice = await evaluate(`(()=>{
      const s=${panel}.querySelector("select[name=status]");
      s.value=s.options[(s.selectedIndex+1)%s.options.length].value;
      for (const type of ["input","change"]) s.dispatchEvent(new Event(type,{bubbles:true}));
      return s.value;
    })()`);
    await session.releaseResponse(reconnect, "text", "/api/TaskService/taskShow");
    assert.equal(await evaluate(panel + '.querySelector("select[name=status]").value'), choice);
    assert.equal(await evaluate(panel + `.querySelector("button[type=submit]").disabled`), false, "A changed status enables its submit again");
  } finally {
    await reconnect.remove();
  }
  await evaluate(panel + `.querySelector("[data-panel-cancel]").click()`);
  await evaluate(probe + ".remove()");
  await wait(async () => js(await evaluate(controls)) === js(before), "Write controls back to their state before the loss");
  assert.equal(await evaluate(edit + `.hasAttribute("aria-describedby")`), false);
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
  await wait(() => evaluate("Boolean(document.querySelector('#view [role=status]'))"), "Connecting status while the first overview is held");
  assert.equal(await evaluate("document.querySelector('#view [role=status]')?.textContent"), "Connecting to Ori…");
  assert.equal(await evaluate("document.querySelectorAll('#view .loading-queue .panel:has(.skel-line)').length"), 1);
  assert.deepEqual(await evaluate(`[...document.querySelectorAll('#view .loading-queue .panel .skel-line')].map(e=>e.offsetHeight)`),
    [44, 44, 44, 44], "Four queue placeholders in one panel");
  assert.equal(await evaluate("document.querySelectorAll('#view .metrics .metric .skel').length"), 8);
  assert(await evaluate("document.querySelector('#banner').hidden"), "No banner during the first load");
  const sidebarButtonTop = () => evaluate(`document.querySelector('#sidebar button[aria-label="${SIDEBAR_PLUS}"]').getBoundingClientRect().top`);
  const topBeforeOverview = await sidebarButtonTop();
  await first.release();
  await viewIs("needs");
  assert.equal(await sidebarButtonTop(), topBeforeOverview, "The first overview does not move the sidebar's register button");
  assert.equal(await evaluate("document.querySelectorAll('[data-view]').length"), 1);
  assert(await evaluate("document.querySelector('#view .page-head [role=status]') === null"), "Connecting clears once the overview arrives");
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
  await evaluate("document.querySelector('#sidebar [data-focus=\"view:decisions\"]').click()");
  await viewIs("decisions");
  await evaluate("document.querySelector('#sidebar [data-focus=\"view:needs\"]').click()");
  await viewIs("needs");
  await pause(HOLD_MS);
  assert(!await evaluate("document.querySelector('#banner').hidden"), "The banner stays while the overview fails");
  await unavailable.remove();
  await clickByName("button", "Retry now");
  await wait(() => evaluate("document.querySelector('#banner').hidden"), "Retry now hides the banner");

  // A transient failure of a view's own fetch shows the banner; the overview fetch it queues clears it.
  await evaluate("document.querySelector('#sidebar [data-focus=\"view:needs\"]').click()");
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

  // Answering a held request the page has abandoned is not an error: Chrome has dropped its interception.
  const PROBE_BODY = "{}";
  const abandoned = await interceptRequests("*/api/ProjectService/projectStatus*", ({ postData }) => postData === PROBE_BODY ? "hold" : "continue");
  await evaluate(`(()=>{window.abandon=new AbortController();
    fetch("/api/ProjectService/projectStatus",{method:"POST",body:${js(PROBE_BODY)},signal:abandon.signal}).catch(()=>{});})()`);
  await wait(() => abandoned.held() === 1, "The probe request is held");
  await evaluate("abandon.abort()");
  await wait(() => abandoned.failed(), "Chrome reports the abandoned request failed");
  await abandoned.release();
  await abandoned.remove();
  assert.deepEqual(errors, []);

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
  await wait(() => failed.overviews > 0, "The failed filtered list triggers an overview");
  await pause(LOOP_HOLD_MS);
  assert.equal(failed.overviews, 1);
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
  assert(await evaluate("document.querySelector('#view .page-head [role=status]') === null"), "Connecting clears on first-load failure");
  assert.equal(await evaluate("document.querySelector('#banner button')?.textContent"), "Retry now");
  await checkScreen(fixture.known);
  await down.remove();
  await clickByName("button", "Retry now");
  await viewIs("needs");
  await wait(() => evaluate("document.querySelector('#banner').hidden"), "Retry now recovers from first-load failure");
}

/** `s` on a linked file, which has no download link, does nothing and raises no page error. */
async function linkedFileKey(base, fixture) {
  await navigate(base + "?" + new URLSearchParams({ view: "project", project: fixture.projects.BCN, tab: "files" }));
  const linked = ".file-row:has([data-storage=linked]):not(:has(a[download]))";
  await wait(() => evaluate(`Boolean(document.querySelector(${js(linked)}))`), "A linked file row");
  const observeDownloads = () => evaluate(`window.downloads=[];document.addEventListener("click",(e)=>{
    if(e.target.matches("a[download]")){e.preventDefault();window.downloads.push(e.target.href)}})`);
  await observeDownloads();
  const entry = await evaluate("location.href");
  const before = errors.length;
  await evaluate(`(()=>{const row=document.querySelector(${js(linked)});row.querySelector(".file-name").focus();
    document.activeElement.dispatchEvent(new KeyboardEvent("keydown",{key:"s",bubbles:true,cancelable:true}))})()`);
  await evaluate("new Promise((r)=>setTimeout(r,200))");
  assert.deepEqual(errors.slice(before), [], "No page error for s on a linked file");
  assert.deepEqual(await evaluate("window.downloads"), []);
  assert.equal(await evaluate("location.href"), entry);
  await navigate(base + "?" + new URLSearchParams({ tproject: fixture.projects.BCN, task: fixture.ids.BCN.root, dtab: "files" }));
  await wait(async () => (await dialogRoot())?.tab === "files", "Task dialog on Files");
  await wait(() => evaluate(`Boolean(document.querySelector("dialog#modal " + ${js(linked)}))`), "A linked file row in the dialog");
  await observeDownloads();
  const filesEntry = await evaluate("location.href");
  await evaluate(`document.querySelector("dialog#modal " + ${js(linked)} + " .file-name").focus()`);
  const beforeDialog = errors.length;
  await key("s");
  await evaluate("new Promise((r)=>setTimeout(r,200))");
  assert.equal((await dialogRoot()).tab, "files", "s on a file row without a download link keeps the Files tab");
  assert.equal(await evaluate("location.href"), filesEntry);
  assert.deepEqual(await evaluate("window.downloads"), []);
  assert.deepEqual(errors.slice(beforeDialog), [], "No page error");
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
    const refusal = await (await httpFetch(origin + "/api/TaskService/taskShow", {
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
  assert.equal((await dialogRoot()).task, task);
  assert.equal((await query()).tproject, path);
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
        if (how === "Enter") await key("Enter");
        else await key(" ");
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
    assert.equal(await evaluate(`Promise.all([import("/admin/task.js"), import("/admin/dom.js")]).then(([task, dom]) => task.TASK_TABS[0] === dom.WORK_TAB)`), true,
      "The first task tab is the default tab constant");
    assert.equal(await badgeText(), String(want.badge));
    await checkScreen(fixture.known);
    await session.previewsActivate(["task", "event"]);
    await views(base, want);
    await search(base);
  }, { phone: false });
  await navigate(base);
  await viewIs("needs");
  await filter();
  await commands(base, fixture);
  await themeAndBadge(base, fixture, want);
  await sheet(base, fixture, want);
  await zoneLabels(base, fixture);
  await readError(base, fixture);
  await links(base, fixture);
  await dialogReturn(base, fixture);
  await doubleClose(base);
  await routerMemory(base, fixture);
  await openFailure(base, fixture);
  await linkedFileKey(base, fixture);
  await pointerPaging(base, fixture);
  await dialogFrame(base);
  await loading(base, fixture);
  await pressDuringFirstLoad(base, fixture);
  await offlineWrites(base, fixture);
  // Last: the relative-path fix text depends on the daemon's validation error reaching the portal unchanged.
  await refusedRegistration(base);
  assert.deepEqual(errors, []);
  console.log("Verified the empty workspace, registration, sidebar counts and filter, badge, views and history, search entry, phone sheet, zone labels, read errors, link notices, the offline banner, dialog return, router memory, open failures, the dialog frame, first load and refused registrations.");
} catch (error) {
  failure = error;
  throw error;
} finally {
  await finishSuite(session, failure, [() => stopProcess(processes.daemon, "SIGINT"), () => processes.fixture?.stop(),
    () => rm(directory, { recursive: true, force: true, maxRetries: 4 })]);
}
