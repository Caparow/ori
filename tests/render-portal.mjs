// node tests/render-portal.mjs ORI OUTPUT
// Captures portal states beside the approved mock as NAME-WIDTH-SCHEME-{portal,mock}.png and asserts contrast,
// focus visibility and the absence of horizontal overflow on the portal.
import assert from "node:assert/strict";
import { execFileSync, spawn } from "node:child_process";
import { access, mkdir, mkdtemp, realpath, rename, rm, writeFile } from "node:fs/promises";
import { tmpdir } from "node:os";
import { dirname, join, resolve } from "node:path";
import { fileURLToPath, pathToFileURL } from "node:url";
import { stopProcess } from "./support/browser.mjs";
import { adminApi, readRequest, portalSession, startFixture } from "./support/portal.mjs";

const [, , binary, output] = process.argv;
assert(binary && output, "usage: node tests/render-portal.mjs ORI OUTPUT");
const commonGit = execFileSync("git", ["rev-parse", "--path-format=absolute", "--git-common-dir"], {
  cwd: fileURLToPath(new URL("..", import.meta.url)), encoding: "utf8",
}).trim();
const drafts = join(dirname(commonGit), "docs", "drafts");
const MOCK = join(drafts, "20261218-ori-portal-mock-v3.html");
await access(MOCK);
const LAYOUTS = Object.freeze([[1440, 900], [820, 1180]]);
const PHONE = Object.freeze([390, 844]);
const SCHEMES = Object.freeze(["light", "dark"]);
const TEXT_CONTRAST = 4.5;
const LARGE_TEXT_CONTRAST = 3;
const LARGE_TEXT_PX = 24;
const LARGE_BOLD_TEXT_PX = 18.66;
const BOLD = 700;
const FOCUS_CONTRAST = 3;
const OWNER = Object.freeze({ kind: "owner" });
const AGENT = Object.freeze({ kind: "agent", agent: "Harbour reviewer", session: "portal-render" });
const MODAL = "dialog#modal[open]";
const TASK = MODAL + " [data-dialog=task]";
const ACTIONS = TASK + " .task-actions";
const STATUS = TASK + " [data-status-panel]";
const DECISION = MODAL + " [data-dialog=decision]";
const SEARCH = MODAL + " [data-dialog=search]";
const TOAST = "#toasts .toast";
const TIMELINE = "#view .timeline-event";
const NEEDS = "#view [data-view=needs] .timeline-mini";
const js = JSON.stringify;

// Page-side measurements: every visible text run against its effective background, and the document's overflow.
const MEASURE = `(()=>{
  const rgba=(c)=>{const m=c.match(/[\\d.]+/g)?.map(Number)??[0,0,0,0];return m.length===3?[...m,1]:m;};
  const lum=([r,g,b])=>[r,g,b].map((v)=>v/255).map((v)=>v<=.04045?v/12.92:((v+.055)/1.055)**2.4)
    .reduce((s,v,i)=>s+v*[.2126,.7152,.0722][i],0);
  const ratio=(a,b)=>{const x=lum(a),y=lum(b);return (Math.max(x,y)+.05)/(Math.min(x,y)+.05);};
  const background=(e)=>{for(let n=e;n;n=n.parentElement){const c=rgba(getComputedStyle(n).backgroundColor);if(c[3]>=.99)return c;
    if(n.tagName==='DIALOG'&&n.open)break;}return rgba(getComputedStyle(document.body).backgroundColor);};
  const low=[];const walk=document.createTreeWalker(document.body,NodeFilter.SHOW_TEXT);
  for(let t=walk.nextNode();t;t=walk.nextNode()){const e=t.parentElement;
    if(!t.data.trim()||!e.checkVisibility({visibilityProperty:true,opacityProperty:true})||e.closest('[inert],[aria-hidden=true]'))continue;
    const s=getComputedStyle(e),size=parseFloat(s.fontSize),large=size>=${LARGE_TEXT_PX}||(size>=${LARGE_BOLD_TEXT_PX}&&Number(s.fontWeight)>=${BOLD});
    const r=ratio(rgba(s.color),background(e));
    if(r<(large?${LARGE_TEXT_CONTRAST}:${TEXT_CONTRAST}))low.push({text:t.data.trim().slice(0,40),ratio:Math.round(r*100)/100});}
  const wide=[...document.querySelectorAll('body *')].filter((e)=>e.checkVisibility()&&e.getBoundingClientRect().right>innerWidth+1)
    .map((e)=>e.tagName+'.'+e.className).slice(0,8);
  return {low,wide,scroll:document.documentElement.scrollWidth,viewport:innerWidth};})()`;

// The query input uses the outline on the whole search bar.
const FOCUS = `(()=>{const active=document.activeElement;
  const e=active.matches('.search-dialog .dlg-title input')?active.closest('.search-input-wrap'):active,s=getComputedStyle(e);
  const rgba=(c)=>c.match(/[\\d.]+/g).map(Number);
  const lum=([r,g,b])=>[r,g,b].map((v)=>v/255).map((v)=>v<=.04045?v/12.92:((v+.055)/1.055)**2.4)
    .reduce((s,v,i)=>s+v*[.2126,.7152,.0722][i],0);
  let n=e.parentElement;while(n&&rgba(getComputedStyle(n).backgroundColor)[3]===0)n=n.parentElement;
  const bg=rgba(getComputedStyle(n??document.body).backgroundColor),fg=rgba(s.outlineColor),x=lum(fg),y=lum(bg);
  return {element:e.outerHTML.slice(0,80),width:parseFloat(s.outlineWidth),style:s.outlineStyle,
    ratio:(Math.max(x,y)+.05)/(Math.min(x,y)+.05)};})()`;

const directory = await realpath(await mkdtemp(join(tmpdir(), "ori-render-portal-")));
await mkdir(output, { recursive: true });
const session = portalSession(directory);
const { cdp, evaluate, wait, navigate, clickByName, interceptRequests } = session;
const problems = [];

const query = (selector) => "document.querySelector(" + js(selector) + ")";
const visible = (selector) => evaluate("Boolean(" + query(selector) + "?.checkVisibility())");
const ready = (selector) => wait(() => visible(selector), selector);
const form = (kind) => MODAL + " [data-form=" + kind + "]";
const card = (id) => ".dcard[data-task-id=" + js(id) + "]";
const file = (name) => "[data-file=" + js(name) + "]";
const first = (code) => ({ path: MOCK, code });
const second = (chip, code = "") => ({ path: MOCK, code: "setState(" + js(chip) + ");" + code });

async function click(selector) {
  await ready(selector);
  await evaluate(query(selector) + ".click()");
}

function named(root, selector, label) {
  return evaluate(`(()=>{
    const matches=[...document.querySelectorAll(${js(root + " " + selector)})]
      .filter((e)=>e.checkVisibility()&&e.textContent.trim()===${js(label)});
    if(matches.length!==1)throw Error(${js(label)}+" matched "+matches.length+" controls");
    matches[0].click();
  })()`);
}

async function fill(selector, value, event) {
  await ready(selector);
  await evaluate(`(()=>{const input=${query(selector)};input.value=${js(value)};
    if(${js(event)}==="change")input.dispatchEvent(new Event("input",{bubbles:true}));
    input.dispatchEvent(new Event(${js(event)},{bubbles:true}));})()`);
}

async function contents(selector, fragment) {
  await wait(() => evaluate("Boolean(" + query(selector) + "?.innerText.includes(" + js(fragment) + "))"),
    selector + " contains " + fragment);
}

async function submit(kind) {
  await click(form(kind) + ' [type=submit]:enabled');
}

async function disclose(selector, loaded) {
  await click(selector + " summary");
  await ready(selector + "[open] " + loaded);
  await evaluate(query(selector) + ".scrollIntoView({block:'nearest'})");
}

async function capture(file, selector) {
  await evaluate("document.fonts.ready.then(()=>new Promise((r)=>requestAnimationFrame(()=>requestAnimationFrame(r))))");
  const options = { format: "png" };
  if (selector) {
    options.clip = await evaluate(`(()=>{const {x,y,width,height}=${query(selector)}.getBoundingClientRect();
      return {x:x+scrollX,y:y+scrollY,width,height,scale:1};})()`);
    options.captureBeyondViewport = true;
  }
  const { data } = await cdp("Page.captureScreenshot", options);
  await writeFile(join(output, file), Buffer.from(data, "base64"));
}

async function layout(width, height, scheme) {
  await cdp("Emulation.setDeviceMetricsOverride", { width, height, deviceScaleFactor: 1, mobile: false });
  await cdp("Emulation.setEmulatedMedia", {
    features: [{ name: "prefers-color-scheme", value: scheme }, { name: "prefers-reduced-motion", value: "reduce" }],
  });
}

async function measurePortal(name, width, scheme) {
  const { low, wide, scroll, viewport } = await evaluate(MEASURE);
  const where = `${name}-${width}-${scheme}`;
  if (low.length) problems.push({ where, check: "text contrast", low });
  if (wide.length || scroll !== viewport) problems.push({ where, check: "overflow", wide, scroll, viewport });
}

async function measureFocus(name, width, scheme) {
  await cdp("Page.bringToFront");
  await cdp("Emulation.setFocusEmulationEnabled", { enabled: true });
  await wait(() => evaluate("document.hasFocus()"), "The portal document has focus");
  const tab = async () => {
    for (const type of ["keyDown", "keyUp"]) {
      await cdp("Input.dispatchKeyEvent", { type, key: "Tab", code: "Tab", windowsVirtualKeyCode: 9 });
    }
  };
  await tab();
  // Tab from the last tabbable element leaves the document; the next Tab enters it at the first one.
  if (await evaluate("document.activeElement === document.body")) await tab();
  const focus = await evaluate(FOCUS);
  if (focus.style === "none" || focus.width < 2 || focus.ratio < FOCUS_CONTRAST) {
    problems.push({ where: `${name}-${width}-${scheme}`, check: "focus indicator", focus });
  }
}

async function clickWithDiscard(selector) {
  await ready(selector);
  // Ask the portal whether this action would prompt, then accept the real prompt if needed.
  const asks = await evaluate(`(()=>{
    const confirm = window.confirm;
    let asks = false;
    window.confirm = () => { asks = true; return false; };
    try {
      ${query(selector)}.click();
      return asks;
    } finally {
      window.confirm = confirm;
    }
  })()`);
  if (asks) {
    const prompt = session.expectDialog({ accept: true });
    await click(selector);
    await prompt.answered();
  }
}

async function leavePortal() {
  const close = MODAL + " .close-x";
  while (await visible(MODAL)) {
    await ready(close);
    await evaluate("void (window.captureLayer = " + query(MODAL + " > [data-layer]") + ")");
    await clickWithDiscard(close);
    await wait(() => evaluate("!window.captureLayer.isConnected"), "The top dialog layer closed");
  }
  const sheet = "#sidebar[data-sheet]";
  const hasDraft = () => evaluate('!window.dispatchEvent(new Event("beforeunload", { cancelable: true }))');
  if (await visible("#view .dcard .confirm") || await hasDraft()) {
    const otherView = ' a:not([aria-current="page"])';
    let link = "#top .views" + otherView;
    if (!await visible(link)) {
      if (!await visible(sheet)) await click("#top .browse");
      link = sheet + " .wsnav.sheet-only" + otherView;
    }
    await clickWithDiscard(link);
    assert.equal(await hasDraft(), false, "The portal released its page draft");
  }
  if (await visible(sheet)) await click(sheet + " .close-x");
}

async function resetPortalTheme() {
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

async function pair(name, width, scheme, mock, { portalClip, mockClip, afterClose } = {}) {
  const stem = `${name}-${width}-${scheme}`;
  await resetPortalTheme();
  await capture(stem + "-portal.png", portalClip);
  await measurePortal(name, width, scheme);
  await measureFocus(name, width, scheme);
  await leavePortal();
  if (afterClose) await afterClose();
  await navigate(pathToFileURL(mock.path).href);
  await evaluate(mock.code + "render()");
  if (mock.after) await evaluate(mock.after);
  assert(await evaluate("S.notes === false && !document.querySelector('.notes-drawer')"));
  await capture(stem + "-mock.png", mockClip);
}

async function desktop(fixture, width, scheme) {
  const base = "http://127.0.0.1:" + fixture.port + "/";
  const api = adminApi(fixture.port);
  const { projects: { BCN: project, ATL: destination, ATL2: unreadable, HRB: empty }, ids: { BCN: ids }, artifacts } = fixture;
  const stored = file(artifacts.stored.name);
  const modalStored = TASK + " " + stored;
  const mockProject = 'S.view="project";';
  const mockTask = (tab, id = "BCN-T-1") => mockProject + "S.dialog={type:'task',id:" + js(id) + ",tab:" + js(tab) + "};";
  const mockWork = second("flow-root", 'S.dialog.tab="work";');
  const mockStatus = (to) => "S.statusDraft={id:'BCN-T-1',to:" + js(to) + "};";
  const mockEdit = 'S.conflict=false;';
  const mockAnswer = 'S.dialog={type:"task",id:"BCN-Q-9"};';
  const render = (name, mock, options) => pair(name, width, scheme, mock, options);
  const address = (params) => base + "?" + new URLSearchParams(params);
  const show = async (params, selector) => {
    await navigate(address(params));
    await ready(selector);
  };
  const view = (key, selector, filters = {}) => show({ view: key, ...filters }, selector);
  const projectTab = (key, selector) => show({ project, tab: key }, selector);
  const task = (id, tab = "work", filters = {}) => show({ project, tproject: project, task: id, dtab: tab, ...filters },
    TASK + "[data-tab=" + tab + "]");
  const dialog = (id) => show({ project, tproject: project, decision: id }, DECISION + " " + card(id));
  const taskForm = (kind, id, selector = form(kind)) => show({ project, tproject: project, task: id, form: kind }, selector);
  const shot = async (name, mock, action, options) => {
    await action();
    await render(name, mock, options);
  };
  const add = async (title, fields = {}) => (await api("task_add", { project, type: "task", title, author: OWNER, ...fields })).id;
  const status = (key) => fill(TASK + " select[name=status]", key, "change");
  const changeStatus = () => named(STATUS, "button", "Change status");
  const toast = async (name, message, mock, action, mockMessage = message) => {
    await action();
    await contents(TOAST, message);
    await session.checkToastPaint();
    await render("toast-" + name, { ...mock, after: "toast(" + js(mockMessage) + ")" });
  };

  await cdp("Browser.grantPermissions", { origin: new URL(base).origin, permissions: ["clipboardReadWrite", "clipboardSanitizedWrite"] });
  await cdp("Browser.setDownloadBehavior", { behavior: "allow", downloadPath: directory });

  await shot("needs", first("S.view='needs';"), async () => {
    await view("needs", NEEDS);
    assert.equal(await evaluate("document.querySelectorAll('#view [data-view=needs] .dcard').length"), 6);
    const { counts } = await api("project_status", { all: true });
    assert.equal(await evaluate("document.querySelector('#view [data-view=needs] [data-more]:last-child').innerText"),
      "Show " + (counts.open_decisions - 6) + " more in Decisions");
    assert.equal(await evaluate(`(()=>{
      const row=document.querySelector('#view [data-view=needs] .timeline-mini[data-event-type="status"]');
      if(!row)return false;
      const id=row.querySelector('.id'), trans=row.querySelector('.timeline-transition');
      return Boolean(id&&trans&&(id.compareDocumentPosition(trans)&Node.DOCUMENT_POSITION_FOLLOWING));
    })()`), true, "Needs you Recent changes status row puts ID before status chips");
  });
  await shot("decisions-open", first("S.view='decisions';S.dScope='open';"),
    () => view("decisions", "#view " + card(ids.decisions[0])));
  await shot("decisions-answered", second("v:tasks", "S.view='decisions';S.dScope='answered';"),
    () => view("decisions", "#view .answer-line .ans", { scope: "answered" }));
  await shot("timeline", first("S.view='timeline';"), () => view("timeline", TIMELINE));
  await shot("timeline-logs", first("S.view='timeline';S.tlTypes.add('log');"), async () => {
    const entry = "Surveyed the north pier for the harbour beacon.";
    await api("task_log", { project, task: ids.root, text: entry, author: OWNER });
    await view("timeline", TIMELINE);
    await click('#view [data-focus="timeline-type:log"]');
    await contents(TIMELINE + "[data-event-type=log]", entry);
  });
  await shot("timeline-details", { ...first("S.view='timeline';"),
    after: "document.querySelector('#main .ev details').open=true" }, async () => {
    await view("timeline", TIMELINE);
    await disclose(TIMELINE + " details", "dd");
  });

  await shot("project-tasks", first(mockProject), () => projectTab("tasks", "#view [role=treeitem]"));
  await shot("project-rail", second("v:tasks", mockProject + "S.ptab='tasks';"),
    () => projectTab("tasks", "#view aside.rail .timeline-mini"),
    { portalClip: "#view aside.rail", mockClip: "#main aside.rail" });
  await shot("project-decisions", first(mockProject + "S.ptab='decisions';"),
    () => projectTab("decisions", "#view " + card(ids.decisions[0])));
  await shot("project-timeline", first(mockProject + "S.ptab='timeline';"), () => projectTab("timeline", TIMELINE));
  await shot("project-files", { ...second("files", "S.dialog=null;S.ptab='files';"),
    after: "document.querySelector('#main .revs').open=true" }, async () => {
    await projectTab("files", "#view " + stored);
    await disclose("#view " + stored + " details", ".file-revision");
  });
  await shot("empty-project", second("empty"), () => show({ project: empty }, "#view .project-empty"));
  await shot("workspace-tasks", second("v:tasks"), () => view("tasks", "#view [role=treeitem]"));
  await shot("workspace-flows", second("v:flows"), () => view("flows", '#view [data-list=items] .qrow'));
  await shot("workspace-projects", second("v:projects"), () => view("projects", "#view .workspace-project-row"));
  for (const segment of ["active", "waiting", "running", "paused", "closed", "all"]) {
    await shot("all-flows-" + segment, second("v:flows", "S.wsFlows=" + js(segment) + ";"),
      () => view("flows", "#view [data-list=items] .qrow", { fstate: segment }));
  }

  let held = false;
  const hold = await interceptRequests("*/api/TaskService/taskShow*", ({ postData }) => {
    if (readRequest(postData).task !== ids.root) return "continue";
    held = true;
    return "hold";
  });
  try {
    await show({ project, tproject: project, task: ids.root }, MODAL + " [data-dialog=loading] .close-x");
    await wait(() => held, "Loading frame with task_show held");
    await render("loading", second("loading"), { afterClose: hold.release });
  } finally {
    await hold.remove();
  }
  await shot("task-work", first(mockTask("work")), () => task(ids.root));
  await shot("task-decisions", first(mockTask("decisions")), async () => {
    await task(ids.root, "decisions");
    await ready(TASK + " " + card(ids.decisions[0]));
  });
  await shot("task-files", second("files"), async () => {
    await task(ids.root, "files");
    await ready(modalStored);
  });
  await shot("task-log", first(mockTask("log")), async () => {
    await task(ids.spec, "log");
    await ready(TASK + " [data-log]");
  });
  for (const [name, id, chip, state] of [
    ["running", ids.root, "flow-root", "running"], ["waiting", ids.wait_child, "flow-wait", "waiting"],
    ["paused", ids.paused, "flow-paused", "paused"], ["non-root", ids.pass_child, "flow-sub", "running"],
    ["closed", ids.closed_flow, "flow-closed", "closed"],
  ]) {
    await shot("flow-" + name, second(chip), async () => {
      await task(id, "flow");
      await ready(TASK + " .task-flow-head .fstate[data-state=" + state + "]");
    });
  }
  await shot("task-timeline", first(mockTask("timeline")), async () => {
    await task(ids.root, "timeline");
    await ready(TASK + " .timeline-event");
  });
  await shot("actions", first(mockTask("work") + "S.menu=true;"), async () => {
    await task(ids.root);
    await click(ACTIONS + " button");
    await ready(ACTIONS + " [role=menuitem]");
  });
  await shot("actions-archived", second("restore"), async () => {
    await task(ids.archived, "work", { filter: "archived" });
    await ready(TASK + " .task-archived button");
  });
  await shot("status-blocked", first(mockTask("work") + mockStatus("blocked")), async () => {
    await task(ids.root);
    await status("blocked");
    await ready(STATUS + ' textarea[placeholder="What is it waiting for?"]');
  });
  await shot("status-closed", first(mockTask("work") + mockStatus("closed")), async () => {
    await task(ids.root);
    await status("closed");
    await contents(STATUS, "Closed as");
  });
  await shot("status-refusal", second("refusal"), async () => {
    await task(ids.root);
    await status("closed");
    await named(STATUS, "button", "Close task");
    await ready(STATUS + " .refusal");
  });
  await shot("decision-reopen", second("decision-reopen"), async () => {
    await dialog(ids.answered);
    await click(DECISION + " [aria-haspopup=menu]");
    await ready(DECISION + " [role=menuitem][aria-disabled=true]");
  });
  await shot("decision-dialog", second("longq", mockAnswer), () => dialog(ids.decisions[0]));
  await shot("decision-confirm", second("longq", mockAnswer + 'S.pending["BCN-Q-9"]={i:1};'), async () => {
    await dialog(ids.decisions[0]);
    await click(DECISION + ' [data-option="1"]');
    await ready(DECISION + " .confirm");
  });
  await shot("written-answer", second("longq", 'S.dialog={type:"task",id:"BCN-Q-10"};S.pending["BCN-Q-10"]={i:0};'),
    async () => {
      await dialog(ids.written_open);
      await click(DECISION + ' [data-option="0"]');
      await ready(DECISION + " .confirm [name=answer]");
    });
  await shot("answered-card", second("longq", 'S.dialog={type:"task",id:"BCN-Q-11"};'), async () => {
    await dialog(ids.answered);
    await ready(DECISION + " .answer-line .ans");
  });

  await shot("register", first("S.dialog={type:'register',path:''};"), () => show({ form: "register" }, form("register")));
  await shot("new-task", first(mockProject + "S.dialog={type:'new',id:null};"),
    () => show({ project, form: "new-task" }, form("new-task") + " input[name=title]"));
  await shot("add-subtask", first(mockProject + "S.dialog={type:'new',id:'BCN-T-1'};"),
    () => taskForm("subtask", ids.root, form("subtask") + " input[name=title]"));
  await shot("edit-fields", second("edit-conflict", mockEdit), () => taskForm("edit", ids.root, form("edit") + " output"));
  async function editConflict(id) {
    await taskForm("edit", id, form("edit") + " output");
    await fill(form("edit") + " input[name=title]", "Owner's harbour survey", "input");
    await api("task_update", { project, task: id, title: "Reviewer's harbour survey", author: AGENT });
    await submit("edit");
    await ready(form("edit") + " .form-conflict tbody tr");
  }
  await shot("edit-conflict", second("edit-conflict"), async () => editConflict(await add("Harbour survey in review")));

  async function move(cross) {
    const id = await add("Prepare the new survey");
    if (cross) await add("Review the new survey", { parent: id });
    await taskForm("move", id, form("move") + " select[name=parent]");
    if (cross) {
      await fill(form("move") + " select[name=to_project]", destination, "change");
      await ready(form("move") + ' [data-cross=true]');
      await ready(form("move") + " select[name=parent]:enabled");
    } else {
      await fill(form("move") + " select[name=parent]", ids.root, "change");
    }
    return id;
  }
  async function mappedMove() {
    await move(true);
    await submit("move");
    await ready(form("move") + " .form-mapping tbody tr");
  }
  await shot("move-warning", second("move", "delete S.dialog.result;"), () => move(true));
  await shot("move-mapping", second("move"), mappedMove);
  await shot("archive-warnings", second("flow-root", 'S.dialog={type:"archive",id:"BCN-T-1"};'),
    () => taskForm("archive", ids.root, form("archive") + " .form-archive-blockers.form-conflict"));
  await shot("restore", second("restore", 'S.menu=false;S.dialog={type:"restore",id:"BCN-T-18"};'),
    () => taskForm("restore", ids.archived, form("restore") + " textarea"));
  await shot("link", first(mockProject + "S.dialog={type:'link',id:'BCN-T-1'};"),
    () => taskForm("link", ids.root, form("link") + " input[name=targets]"));
  await shot("remove-link-row", second("links", 'S.unlink={id:"BCN-D-6",i:0};'), async () => {
    await task(ids.defect);
    await click(TASK + ' [aria-label=' + js("Remove link blocks " + ids.pass_child) + "]");
    await ready(TASK + " [data-unlink-panel]");
  });
  await shot("remove-link-actions", second("links", 'S.dialog={type:"unlink",id:"BCN-D-6",back:S.dialog};'),
    () => taskForm("unlink", ids.defect, form("unlink") + " input[name=link]"));
  await shot("artifact", second("art"), () => show({
    project, tab: "files", tproject: project, artifact: artifacts.stored.name, atask: artifacts.stored.task,
  }, MODAL + " [data-dialog=artifact] .file-preview-body"));

  const search = { project, mode: "regex", search: "Beacon report|Harbour plan", sfield: "file" };
  const fileHit = (name, within = SEARCH) => within + " a[data-artifact=" + js(name) + "]";
  await shot("search-results", second("search", 'S.search.q="fsync";S.search.scope="project";S.view="project";'), async () => {
    const more = SEARCH + " .search-paging button";
    await show({ project, search: "Beacon report|beacon-report\\.txt|Lantern drawings|Survey note", mode: "regex" },
      more);
    await contents(more, "Load more results");
    await ready(fileHit(artifacts.stored.name, SEARCH + " .search-task-group"));
    await contents(SEARCH + " [data-task-id=" + js(ids.milestone) + "] > .search-hit .search-where",
      " / Release the harbour beacon");
  });
  await shot("search-file-hits", second("search-file"), async () => {
    await show(search, fileHit(artifacts.stored.name));
    await ready(fileHit(artifacts.project.name));
  });
  await shot("search-partial", second("search-partial"), async () => {
    const args = { all: true, mode: "exact", text: "Release the harbour beacon", active_only: true, verbose: true, limit: 20 };
    const page = await api.wire("search_query", args);
    const coverage = page.coverage.map((row) => row.project === project
      ? { ...row, partial: true, pendingFiles: "1" } : row);
    assert(coverage.some((row) => row.project === project && row.partial));
    const partial = await interceptRequests("*/api/SearchService/searchQuery", ({ postData }) => {
      assert.deepEqual(readRequest(postData), args);
      return { fulfill: { status: 200, headers: { "Content-Type": "application/json" }, body: js({ ...page, coverage }) } };
    });
    try {
      await show({ search: "Release the harbour beacon", mode: "exact" }, SEARCH + " .search-partial");
    } finally {
      await partial.remove();
    }
  });
  await shot("search-similar-meaning-disabled", second("search-semantic-disabled"), async () => {
    const info = SEARCH + ' [data-focus="search-semantic-info"]';
    await show({ search: "" }, info);
    await ready(SEARCH + ' [data-focus="search-semantic"][aria-disabled=true]');
    assert.equal(await evaluate("document.querySelectorAll('#search-semantic-fix').length"), 1);
    assert.equal(await visible(SEARCH + " #search-semantic-fix"), false, "Notice is hidden before disclosure");
    await click(info);
    await ready(SEARCH + " #search-semantic-fix");
    await contents(SEARCH + " #search-semantic-fix", "Similar meaning is off.");
  });
  await shot("stale-link", second("missing-task"), () => show({ project, tproject: project, task: "BCN-T-999999" },
    "#notice:not([hidden])"));
  await shot("unregistered-link", second("missing-project"), () => show({ project: join(directory, "legacy-api") },
    "#notice:not([hidden])"));
  await shot("offline", second("offline"), async () => {
    await view("needs", NEEDS);
    const unavailable = await interceptRequests("*/api/ProjectService/projectStatus", () =>
      ({ fulfill: { status: 503, headers: { "Content-Type": "text/plain" }, body: "Service Unavailable" } }));
    try {
      await add("Observe a connection loss");
      await ready("#banner:not([hidden]) time");
    } finally {
      await unavailable.remove();
    }
  });

  const sample = await add("Complete the harbour survey", { status: "in-progress" });
  const editTitle = form("edit") + " input[name=title]";
  await toast("answer", 'Recorded "Northlight" for ' + ids.decisions[0] + ".",
    second("longq", mockAnswer + 'tasks["BCN-Q-9"].answer=tasks["BCN-Q-11"].answer;'), async () => {
      await dialog(ids.decisions[0]);
      await click(DECISION + ' [data-option="1"]');
      await click(DECISION + " .confirm [type=submit]");
    }, 'Recorded "Size-tiered" for BCN-Q-9.');
  for (const [name, tab, button, message] of [
    ["note", "work", "Add note", "Note added."], ["log", "log", "Append", "Log entry appended."],
  ]) {
    await toast(name, message, second("flow-root", "S.dialog.tab=" + js(tab) + ";"), async () => {
      await task(sample, tab);
      await fill(TASK + " textarea[name=text]", "The harbour survey is complete.", "input");
      await named(TASK, "button", button);
      await contents(TASK + " [data-" + name + "]", "The harbour survey is complete.");
    });
  }
  await toast("status", sample + " is now Blocked.", second("flow-root", 'S.dialog.tab="work";tasks["BCN-T-1"].status="blocked";'),
    async () => {
      await task(sample);
      await status("blocked");
      await changeStatus();
    }, "BCN-T-1 is now Blocked.");
  await toast("edit", "Changes saved.", mockWork, async () => {
    await taskForm("edit", sample, editTitle);
    await fill(editTitle, "Complete the north pier survey", "input");
    await submit("edit");
  });
  await toast("edit-overwrite", "Saved over the newer version. Both versions are in history.", mockWork, async () => {
      await editConflict(sample);
      await named(form("edit"), "button", "Save mine over it");
    });
  await toast("edit-use-saved", "Loaded the saved version. Your draft was discarded.", second("edit-conflict", mockEdit),
    async () => {
      await editConflict(await add("Harbour survey awaiting review"));
      await named(form("edit"), "button", "Use the saved version");
    });
  await toast("copy-import", "Copied: ori project import SNAPSHOT", second("empty"), async () => {
    await show({ project: empty }, "#view .project-empty");
    await clickByName("button", "Copy import command");
  });
  await toast("restore", ids.archived + " restored.", second("restore",
    'S.menu=false;S.filter="open";tasks["BCN-T-18"].status=tasks["BCN-T-18"].archived.before;tasks["BCN-T-18"].archived=null;'),
    async () => {
      await taskForm("restore", ids.archived, form("restore") + " textarea");
      await submit("restore");
    }, "BCN-T-18 restored.");
  await toast("archive", sample + " archived as completed.", second("restore", 'S.filter="open";S.menu=false;'),
    async () => {
      await taskForm("archive", sample, form("archive") + " [type=submit]:enabled");
      await submit("archive");
    }, "BCN-T-18 archived as completed.");
  const moving = await add("Move the spare buoy");
  await toast("move", moving + " moved.", mockWork, async () => {
    await taskForm("move", moving, form("move") + " select[name=parent]");
    await fill(form("move") + " select[name=parent]", ids.root, "change");
    await submit("move");
  }, "BCN-T-1 moved.");
  await toast("remove-link", "Removed the link blocks " + ids.pass_child + " from " + ids.defect + ".",
    second("links", 'tasks["BCN-D-6"].links.splice(1,1);'), async () => {
      await task(ids.defect);
      await click(TASK + ' [aria-label=' + js("Remove link blocks " + ids.pass_child) + "]");
      const confirm = TASK + " [data-unlink-panel]";
      await ready(confirm);
      await named(confirm, "button", "Remove link");
    }, "Removed the link blocks BCN-T-14 from BCN-D-6.");
  const registered = join(project, "..", "New project");
  await mkdir(registered);
  await toast("register", "Registered " + registered + ".", second("empty"), async () => {
    await show({ form: "register" }, form("register") + " input[name=project]");
    await fill(form("register") + " input[name=project]", registered, "input");
    await fill(form("register") + " input[name=key]", "NEW", "input");
    await submit("register");
    await ready('#view [data-project=' + js(registered) + '] .project-empty');
  }, "Registered ~/work/new-project.");
  const linked = await api("artifact_show", { project, ...artifacts.path });
  await toast("copy-path", "Copied: " + linked.location, second("files"), async () => {
    await task(ids.root, "files");
    await clickByName("button", "Copy path");
  }, "Copied: ~/work/beacon/bench/raw-latency.csv");
  await toast("copy-mapping", "Copied 2 lines: old ID, new ID.", second("move"), async () => {
    await mappedMove();
    await clickByName("button", "Copy the list");
  }, "Copied 4 lines: old ID, new ID.");
  await toast("reload-draft", "Reloaded " + moving + ". Your draft was kept.", second("deferred", "S.deferred=false;"),
    async () => {
      await task(moving);
      await fill(TASK + " textarea[name=text]", "Keep the harbour notes.", "input");
      await api("task_update", { project, task: moving, title: "Keep the spare buoy with the beacon", author: AGENT });
      await ready(TASK + " [data-deferred]");
      await named(TASK + " [data-deferred]", "button", "Reload");
    }, "Reloaded BCN-T-1. Your draft was kept.");
  await toast("readable", "ATL2 is readable again.", second("readerr", "S.readError=false;S.view='needs';"), async () => {
    const moved = unreadable + "-moved";
    await rename(unreadable, moved);
    const retry = '#view button[aria-label="Retry reading ATL2"]';
    try {
      await view("needs", retry);
    } finally {
      await rename(moved, unreadable);
    }
    await click(retry);
  }, "atlas-cli is readable again.");
  await toast("download", "Download started: " + artifacts.stored.name, second("files"), async () => {
    await task(ids.root, "files");
    await ready(modalStored);
    await named(modalStored, "a", "Download");
  }, "Download started: reports/fsync-bench.md");
}

let failure;
try {
  await session.start();
  for (const [width, height] of LAYOUTS) {
    for (const scheme of SCHEMES) {
      const fixtureDirectory = join(directory, "fixture-" + width + "-" + scheme);
      await mkdir(fixtureDirectory);
      const started = await startFixture(resolve(binary), fixtureDirectory, []);
      try {
        if (width === LAYOUTS[0][0]) {
          const base = "http://127.0.0.1:" + started.fixture.port + "/";
          const phoneShot = async (name, selector) => {
            await resetPortalTheme();
            await capture(name + "-" + PHONE[0] + "-" + scheme + "-portal.png", selector);
            await measurePortal(name, PHONE[0], scheme);
            await measureFocus(name, PHONE[0], scheme);
          };
          await layout(...PHONE, scheme);
          await navigate(base);
          await ready(NEEDS + '[data-event-type="status"]');
          await phoneShot("needs", "#view [data-view=needs]");
          await navigate(base + "?view=timeline");
          await ready(TIMELINE);
          await phoneShot("timeline");
          await cdp("Browser.grantPermissions", { origin: new URL(base).origin, permissions: ["clipboardReadWrite", "clipboardSanitizedWrite"] });
          await navigate(base + "?" + new URLSearchParams({ project: started.fixture.projects.HRB }));
          await ready("#view .project-empty");
          await clickByName("button", "Copy import command");
          await contents(TOAST, "Copied: ori project import SNAPSHOT");
          await session.checkToastPaint();
          await phoneShot("toast-copy-import");
          await navigate(base + "?" + new URLSearchParams({ project: started.fixture.projects.ATL2, tab: "tasks" }));
          await ready("#view aside.rail .timeline-mini[data-event-type=status]");
          await phoneShot("project-rail", "#view aside.rail");
          await navigate(base + "?search=");
          const info = SEARCH + ' [data-focus="search-semantic-info"]';
          await ready(info);
          await phoneShot("search", MODAL);
          await click(info);
          await ready(SEARCH + " #search-semantic-fix");
          await phoneShot("search-similar-meaning-disabled", MODAL);
          await leavePortal();
          await navigate(base + "?" + new URLSearchParams({ project: started.fixture.projects.BCN, tab: "tasks" }));
          await ready("#view [role=treeitem]");
          await pair("project-tasks", PHONE[0], scheme, first("S.view='project';"));
          const project = started.fixture.projects.BCN;
          await navigate(base + "?" + new URLSearchParams({ project, tproject: project, task: started.fixture.ids.BCN.root }));
          await ready(TASK + " .task-work");
          await pair("task-work", PHONE[0], scheme, second("flow-root", 'S.dialog.tab="work";'));
          await navigate(base + "?view=tasks");
          await ready("#view [role=treeitem]");
          await pair("workspace-tasks", PHONE[0], scheme, second("v:tasks"));
        }
        await layout(width, height, scheme);
        await desktop(started.fixture, width, scheme);
        if (width === LAYOUTS[0][0]) {
          await layout(...PHONE, scheme);
          await navigate("http://127.0.0.1:" + started.fixture.port + "/");
          await ready(NEEDS);
          await click(".top .browse");
          await ready("#sidebar[data-sheet]");
          await pair("sheet", PHONE[0], scheme, second("sheet"));
        }
      } finally {
        await started.stop();
      }
    }
  }
  const emptyHome = join(directory, "empty-home");
  await mkdir(emptyHome);
  const emptyDaemon = spawn(resolve(binary), ["--port", "0", "serve"], {
    env: { ...process.env, ORI_HOME: emptyHome }, stdio: ["ignore", "ignore", "pipe"],
  });
  let emptyLog = "";
  emptyDaemon.stderr.on("data", (chunk) => emptyLog += chunk);
  try {
    const emptyBase = await wait(() => {
      assert.equal(emptyDaemon.exitCode, null, emptyLog);
      return emptyLog.match(/http:\/\/127\.0\.0\.1:\d+\//)?.[0];
    }, "Empty daemon listens");
    for (const [width, height] of LAYOUTS) {
      for (const scheme of SCHEMES) {
        await layout(width, height, scheme);
        await navigate(emptyBase);
        await ready("#view .empty-workspace");
        await pair("empty-workspace", width, scheme, second("empty-workspace"));
      }
    }
    const calmProject = join(directory, "HRB-calm");
    await mkdir(calmProject);
    await adminApi(new URL(emptyBase).port)("project_add", { project: calmProject, key: "HRB" });
    for (const [width, height] of LAYOUTS) {
      for (const scheme of SCHEMES) {
        await layout(width, height, scheme);
        await navigate(emptyBase);
        await ready("#view [data-calm]");
        await pair("calm", width, scheme, second("calm"));
      }
    }
  } finally {
    await stopProcess(emptyDaemon, "SIGINT");
  }
  assert.deepEqual(session.errors, []);
  assert.deepEqual(problems, [], js(problems, null, 1));
} catch (error) {
  failure = error;
  throw error;
} finally {
  try {
    await session.close(failure);
  } finally {
    await rm(directory, { recursive: true, force: true, maxRetries: 4 });
  }
}
