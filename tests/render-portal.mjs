// node tests/render-portal.mjs ORI OUTPUT
// Captures portal states beside the approved mock as NAME-WIDTH-SCHEME-{portal,mock}.png and asserts contrast,
// focus visibility and the absence of horizontal overflow on the portal.
import assert from "node:assert/strict";
import { access, mkdir, mkdtemp, realpath, rm, writeFile } from "node:fs/promises";
import { tmpdir } from "node:os";
import { join, resolve } from "node:path";
import { fileURLToPath } from "node:url";
import { CONTRAST_SOURCE } from "./support/design.mjs";
import { browseMetrics, compareBrowse, overlayState } from "./support/browse.mjs";
import { startDaemon, stopProcess } from "./support/daemon.mjs";
import { pressKey } from "./support/input.mjs";
import { OWNER, pageProbes } from "./support/page.mjs";
import { LAYOUTS, PHONE, SCHEMES, adminApi, finishSuite, pageProgress, readRequest, portalSession, startFixture, registerProject, withParkedProjects } from "./support/portal.mjs";

const [, , binary, output] = process.argv;
assert(binary && output, "usage: node tests/render-portal.mjs ORI OUTPUT");
const MOCK = new URL("../docs/ui/design-mock.html", import.meta.url);
await access(fileURLToPath(MOCK));
const TEXT_CONTRAST = 4.5;
const LARGE_TEXT_CONTRAST = 3;
const LARGE_TEXT_PX = 24;
const LARGE_BOLD_TEXT_PX = 18.66;
const BOLD = 700;
const FOCUS_CONTRAST = 3;
const AGENT = Object.freeze({ kind: "agent", agent: "Harbour reviewer", session: "portal-render" });
const MODAL = "dialog#modal[open]";
const TASK = MODAL + " [data-dialog=task]";
const ACTIONS = TASK + " .task-actions";
const STATUS = TASK + " [data-status-panel]";
const DECISION = MODAL + " [data-dialog=decision]";
const SEARCH = MODAL + " [data-dialog=search]";
const TOAST = "#toasts .toast";
const GROUP_TOGGLE = "#view .workspace-group-head button.disc";
const GROUP_COLLAPSED = ".workspace-task-group > .tree[hidden]";
const TIMELINE = "#view .timeline-event";
const NEEDS = "#view [data-view=needs] .timeline-mini";
const js = JSON.stringify;

const PAINT = `
  const canvas=document.createElement("canvas").getContext("2d",{willReadFrequently:true});
  const rgba=colour=>{
    canvas.clearRect(0,0,1,1);
    canvas.fillStyle=colour;
    canvas.fillRect(0,0,1,1);
    const [r,g,b,a]=canvas.getImageData(0,0,1,1).data;
    return [r,g,b,a/255];
  };
  ${CONTRAST_SOURCE}
  const over=(fg,bg)=>{
    const behind=bg[3]*(1-fg[3]), alpha=fg[3]+behind;
    return alpha===0 ? bg : [...[0,1,2].map(i=>(fg[i]*fg[3]+bg[i]*behind)/alpha),alpha];
  };
  function ratio(element,colour,opacity,outline){
    let ink=rgba(colour), paper=[0,0,0,0];
    ink[3]*=opacity;
    for(let node=element;node;node=node.parentElement){
      const style=getComputedStyle(node);
      if(!outline || node!==element){
        const fill=rgba(style.backgroundColor);
        ink=over(ink,fill);
        paper=over(paper,fill);
      }
      ink[3]*=Number(style.opacity);
      paper[3]*=Number(style.opacity);
      if(paper[3]===1)break;
    }
    const base=[255,255,255,1];
    return contrastRatio(over(ink,base),over(paper,base));
  }`;

// Page-side measurements: every visible text run against its effective background, and the document's overflow.
const MEASURE = `(()=>{
  ${PAINT}
  const low=[];
  function measure(e,text,placeholder){
    if(!text.trim()||!e.checkVisibility({visibilityProperty:true,opacityProperty:true})||e.closest('[inert],[aria-hidden=true]'))return;
    const s=getComputedStyle(e,placeholder?"::placeholder":null),size=parseFloat(s.fontSize);
    const large=size>=${LARGE_TEXT_PX}||(size>=${LARGE_BOLD_TEXT_PX}&&Number(s.fontWeight)>=${BOLD});
    const r=ratio(e,s.color,placeholder?Number(s.opacity):1,false);
    if(r<(large?${LARGE_TEXT_CONTRAST}:${TEXT_CONTRAST}))low.push({text:text.trim().slice(0,40),ratio:Math.round(r*100)/100});
  }
  const walk=document.createTreeWalker(document.body,NodeFilter.SHOW_TEXT);
  for(let t=walk.nextNode();t;t=walk.nextNode()){
    if(!t.parentElement.closest("textarea,select"))measure(t.parentElement,t.data,false);
  }
  for(const control of document.querySelectorAll("input,textarea,select")){
    if(control.matches("select"))measure(control,control.selectedOptions[0]?.label??"",false);
    else if(!control.matches('input[type=checkbox],input[type=radio],input[type=hidden],input[type=file]')){
      const placeholder=control.matches(":placeholder-shown");
      measure(control,placeholder?control.placeholder:control.value,placeholder);
    }
  }
  const wide=[...document.querySelectorAll('body *')].filter((e)=>{
    if(!e.checkVisibility())return false;
    const tab=e.closest('[role=tab]');
    if(tab&&tab.ariaSelected==='false'&&getComputedStyle(tab.parentElement).overflowX==='auto')return false;
    const pill=e.closest('.swim-narrow-bar > .swim-narrow-btn[aria-pressed=false]');
    if(pill && pill.parentElement.scrollWidth>pill.parentElement.clientWidth &&
        getComputedStyle(pill.parentElement).overflowX==="auto")return false;
    const box=e.getBoundingClientRect();
    if(tab?.ariaSelected==='true'){
      const strip=tab.parentElement.getBoundingClientRect();
      if(box.left<strip.left-1||box.right>strip.right+1)return true;
    }
    if(box.left < -1 || box.right>innerWidth+1)return true;
    const dialog=e.closest("dialog[open]");
    if(!dialog || e.closest(".menu-cover, .drawer-context, #toasts"))return false;
    const bounds=dialog.getBoundingClientRect();
    return box.left<bounds.left-1 || box.right>bounds.right+1;
  })
    .map((e)=>e.tagName+'.'+e.className).slice(0,8);
  return {low,wide,scroll:document.documentElement.scrollWidth,viewport:innerWidth};})()`;

// The query input uses the outline on the whole search bar.
const FOCUS = `(()=>{const active=document.activeElement;
  const e=active.matches('.search-dialog .dlg-title input')?active.closest('.search-input-wrap'):active,s=getComputedStyle(e);
  ${PAINT}
  return {element:e.outerHTML.slice(0,80),width:parseFloat(s.outlineWidth),style:s.outlineStyle,
    ratio:ratio(e,s.outlineColor,1,true)};})()`;

await mkdir(output, { recursive: true });
const directory = await realpath(await mkdtemp(join(tmpdir(), "ori-render-portal-")));
const session = portalSession(directory);
const { cdp, evaluate, wait, navigate, clickByName, interceptRequests } = session;
const problems = [];

const query = (selector) => "document.querySelector(" + js(selector) + ")";
const { exists, visible, shown: ready } = pageProbes(evaluate, wait);
const form = (kind) => MODAL + " [data-form=" + kind + "]";
const card = (id) => ".dcard[data-task-id=" + js(id) + "]";
const file = (name) => "[data-file=" + js(name) + "]";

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

/** The search footer ends with the label of the search mode the driver chose. */
async function modeLabel(selector, label) {
  await wait(() => evaluate(query(selector) + "?.innerText.trim().split('\\n').at(-1) === " + js(label)),
    selector + " ends with the mode " + label);
}

async function submit(kind) {
  await click(form(kind) + ' [type=submit]:enabled');
}

async function disclose(selector, loaded) {
  await click(selector + " summary");
  await ready(selector + "[open] " + loaded);
  await evaluate(query(selector) + ".scrollIntoView({block:'nearest'})");
}

const scrollingOverlays = new Set(["task-work", "task-decisions", "task-log", "flow-running", "flow-waiting",
  "flow-closed", "edit-conflict", "status-blocked", "status-closed", "help", "search-results"]);
const portalOnly = ["empty-workspace", "task-loading", "move-mapping", "offline", "remove-link-row", "search-partial",
  "search-task-path", "search-archived-hit", "stale-link", "status-refusal", "toast-copy-import", "toast-copy-mapping", "toast-copy-path",
  "toast-reload-draft", "unregistered-link"];
const captures = new Set();
// Computed look of the Archived chip on a search hit; the ring is the border (mock) or the inset shadow (portal).
const archivedChips = new Map();
const ARCHIVED_CHIP = (selector) => `(()=>{const e=document.querySelector(${js(selector)}),s=getComputedStyle(e);
  const ring=s.borderTopWidth!=="0px"?s.borderTopColor:s.boxShadow.match(/rgba?\\([^)]*\\)/)[0];
  return {color:s.color,background:s.backgroundColor,ring,height:e.getBoundingClientRect().height};})()`;
const measurements = new Map();
const TWO_FRAMES = "new Promise((r)=>requestAnimationFrame(()=>requestAnimationFrame(r)))";

async function storeOrWrite(key, mock, value, compare) {
  if (!mock) {
    measurements.set(key, value);
    return;
  }
  const portal = measurements.get(key);
  const extra = compare ? compare(portal) : {};
  await writeFile(join(output, key + ".json"), JSON.stringify({ portal, mock: value, ...extra }, null, 2));
}

async function saveScreenshot(file, options) {
  assert(!captures.has(file), "Duplicate capture " + file);
  captures.add(file);
  const { data } = await cdp("Page.captureScreenshot", options);
  await writeFile(join(output, file), Buffer.from(data, "base64"));
}

async function capture(file, selector) {
  await evaluate(`document.fonts.ready.then(()=>${TWO_FRAMES})`);
  const [, name, width, scheme, client] = file.match(/^(.+)-(\d+)-(light|dark)-(mock|portal)\.png$/);
  const mock = client === "mock";
  const paired = overlayState(name) || name.startsWith("toast-") || portalOnly.includes(name);
  if (Number(width) === LAYOUTS[0][0] && paired && !captures.has(`${name}-${PHONE[0]}-${scheme}-${client}.png`) &&
      !["task-work","task-timeline","task-files","search","search-similar-meaning-disabled","empty-workspace"].includes(name)) {
    const restore = !mock && await cdp("Runtime.evaluate", { expression: `(()=>{
      const active=document.activeElement, moved=[document.scrollingElement,...document.querySelectorAll("*")]
        .filter(e=>e.scrollHeight>e.clientHeight||e.scrollWidth>e.clientWidth).map(e=>[e,e.scrollLeft,e.scrollTop]);
      return ()=>{if(active===document.body)document.activeElement.blur();else active.focus({preventScroll:true});
        for(const [e,x,y] of moved)e.scrollTo(x,y);};
    })()` });
    try {
      await layout(...PHONE, scheme);
      await capture(`${name}-${PHONE[0]}-${scheme}-${client}.png`);
      if (!mock) {
        await measurePortal(name, PHONE[0], scheme);
        await measureFocus(name, PHONE[0], scheme);
      }
    } finally {
      await layout(...LAYOUTS[0], scheme);
      await evaluate(TWO_FRAMES);
      if (restore) {
        assert.equal(restore.exceptionDetails, undefined);
        const objectId = restore.result.objectId;
        try {
          const result = await cdp("Runtime.callFunctionOn", { objectId, functionDeclaration: "function(){this()}" });
          assert.equal(result.exceptionDetails, undefined);
        } finally {
          await cdp("Runtime.releaseObject", { objectId });
        }
      }
    }
  }
  const metrics = await browseMetrics(evaluate, name, mock);
  if (metrics) {
    const where = [name, width, scheme].join("-");
    await storeOrWrite(where, mock, metrics, (portal) => {
      const differences = compareBrowse(name, portal, metrics, Number(width));
      if (differences.length) problems.push({ where, check: "browse layout", differences });
      return { differences };
    });
  }
  const options = { format: "png" };
  if (selector) {
    options.clip = await evaluate(`(()=>{const {x,y,width,height}=${query(selector)}.getBoundingClientRect();
      return {x:x+scrollX,y:y+scrollY,width,height,scale:1};})()`);
    options.captureBeyondViewport = true;
  }
  if (name === "offline" && !mock) assert(await visible("#banner:not([hidden]) time"), "Offline during capture");
  await saveScreenshot(file, options);
  if (["timeline", "project-timeline", "task-timeline"].includes(name)) {
    await timelinePositions(name, width, scheme, client);
  } else if (scrollingOverlays.has(name)) {
    await overlayPositions(name, width, scheme, client);
  }
}

async function layout(width, height, scheme) {
  await session.viewport(width, height);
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
  const tab = () => pressKey(cdp, "Tab", 0);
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
    let link = "#sidebar .wsnav" + otherView;
    if (!await visible(link)) {
      if (!await visible(sheet)) await click("#top .browse");
      link = sheet + " .wsnav" + otherView;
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

async function portalShot(name, width, scheme, { portalClip, afterClose } = {}) {
  const stem = `${name}-${width}-${scheme}`;
  await resetPortalTheme();
  await capture(stem + "-portal.png", portalClip);
  await measurePortal(name, width, scheme);
  await measureFocus(name, width, scheme);
  await leavePortal();
  if (afterClose) await afterClose();
}

async function checkTerminalInspector() {
  const width = 482; // 60 columns at 7.526 px, plus shell padding and window borders.
  await layout(width, PHONE[1], "dark");
  const { key } = await referenceContext(width, "dark");
  await click("#btn-mode-tui");
  await click('[data-tui-scope$="/beacon"]');
  await key("4");
  await key("Enter");
  const labels = ["Work", "Decisions", "Files", "Log", "Flow", "Timeline"];
  for (const active of labels) {
    const row = await evaluate(`(() => {
      const bar = document.querySelector(".tui-subbar");
      const bounds = bar.getBoundingClientRect();
      const controls = [bar.querySelector(".tui-accent"), ...bar.querySelectorAll("[data-insp-tab]")];
      return controls.map(element => {
        const { left, right, top, bottom } = element.getBoundingClientRect();
        return { text: element.innerText, active: element.classList.contains("active"), left, right, top, bottom,
          visible: left >= bounds.left && right <= bounds.right && top >= bounds.top && bottom <= bounds.bottom &&
            element.checkVisibility() && element.scrollWidth <= element.clientWidth };
      });
    })()`);
    assert.deepEqual(row.map(item => item.text), ["┌ TASK BCN-T-1", ...labels]);
    assert.deepEqual(row.filter(item => item.active).map(item => item.text), [active]);
    assert(row.every((item, i) => item.visible && item.left < item.right && item.top < item.bottom &&
      item.top < row[0].bottom && item.bottom > row[0].top && (!i || item.left >= row[i - 1].right)), js(row));
    await key("Tab");
  }
}

/** Reloads the mock and returns the helpers that the reference steps share. */
async function referenceContext(width, scheme) {
  const reset = async () => {
    await navigate(MOCK.href);
    await ready("#web-main [data-kpi]");
    if (await evaluate("document.documentElement.dataset.theme") !== scheme) await click("#btn-theme");
  };
  await reset();
  const key = (key) => evaluate(`document.body.dispatchEvent(new KeyboardEvent("keydown",{bubbles:true,key:${js(key)}}))`);
  const mobile = width === PHONE[0];
  const nav = async (selector) => {
    if (mobile) await click("#btn-mobile-menu");
    await click("#web-sidebar " + selector);
    const active = "#web-sidebar " + selector + ".active";
    if (!mobile) return ready(active);
    assert(await exists(active));
    assert(await visible('#btn-mobile-menu[aria-expanded="false"]'));
    assert(!await visible("#web-sidebar"));
    assert(!await visible("#sidebar-scrim"));
    await click("#btn-mobile-menu");
    await ready(active);
    await click("#btn-mobile-menu");
  };
  const view = (name) => nav("[data-nav=" + name + "]");
  const project = () => nav('[data-open-proj$="/beacon"]');
  const close = async (layer) => {
    await click(layer === "drawer" ? "#btn-close-drawer" : "#modal-host [data-close-modal]");
    assert(!await visible("#" + layer + "-host"));
  };
  const shot = async (name, selector, text, clip, offscreen) => {
    await ready(selector);
    const state = await evaluate(`(async () => {
      const element = ${query(selector)};
      if (${Boolean(clip)} || !element.closest("#web-main")) element.scrollIntoView({block:"nearest", inline:"nearest"});
      else document.querySelector("#web-main").scrollTo(0, 0);
      await Promise.all(document.getAnimations().filter(a => a.playState === "running" &&
        a.effect.getTiming().iterations !== Infinity).map(a => a.finished));
      const bounds = element.getBoundingClientRect();
      const top = document.querySelector("#modal-scrim:not([hidden]) #modal-host") ||
        document.querySelector("#drawer-scrim:not([hidden]) #drawer-host");
      return {
        theme: document.documentElement.dataset.theme,
        mode: document.documentElement.dataset.mode,
        text: element.innerText,
        shown: (!top || top.contains(element) || Boolean(element.closest("#toasts"))) && element.checkVisibility({visibilityProperty:true,opacityProperty:true})
          && (${Boolean(offscreen)} || bounds.top < innerHeight && bounds.bottom > 0 && bounds.left < innerWidth && bounds.right > 0),
      };
    })()`);
    assert.equal(state.mode, "web");
    assert.equal(state.theme, scheme);
    assert(state.shown && (!text || state.text.includes(text)), name + " " + selector + " " + state.text);
    await capture(`${name}-${width}-${scheme}-mock.png`, clip);
  };
  const root = '.tree-row[data-open-task$="::BCN-T-1"]';
  const page = (name, selector, text) => shot(name, "#web-main " + selector, text);
  const drawer = (name, selector, text) => shot(name, "#drawer-host " + selector, text);
  const modal = (name, selector, text) => shot(name, "#modal-host " + selector, text);
  const toast = (name, text) => shot("toast-" + name, "#toasts .toast", text);
  async function flowFilters() {
    for (const segment of ["active", "waiting", "running", "paused", "closed", "all"]) {
      await click("[data-flow-seg=" + segment + "]");
      await ready("[data-flow-seg=" + segment + "].active");
      const state = ["all", "active"].includes(segment) ? ".flow-pill" : ".flow-" + segment;
      await page("all-flows-" + segment, ".list-row " + state);
    }
  }

  async function simulatedStates() {
    for (const [state, name, selector, text] of [
      ["empty", "calm-unreadable", ".banner.error", "legacy-sync"],
      ["loading", "loading", ".skeleton"],
      ["error", "project-read-error", ".banner.error", "SQLite busy"],
    ]) {
      if (mobile) await layout(...LAYOUTS[1], scheme);
      await fill("#sim-state", state, "change");
      if (mobile) await layout(...PHONE, scheme);
      await page(name, selector, text);
      if (state === "error") {
        await view("decisions");
        await page("decisions-unreadable", ".decision-unavailable .unavailable-projects", "Unavailable projects");
        await project();
        await page("project-unreadable", ".panel.project-callout", "could not be read");
        await nav('[data-open-proj$="/ori-core"]');
        if (mobile) await click("#btn-mobile-menu");
        await shot("project-unreadable-sibling", (mobile ? "#web-sidebar.open" : "#web-sidebar") + " .side-unavailable .unavailable-projects",
          "Unavailable projects");
        if (mobile) await click("#btn-mobile-menu");
        await view("needs");
      }
      if (state === "empty") {
        await click("#web-main .banner.error [data-retry-proj]");
        await ready("#web-main .empty-state");
        await wait(async () => await evaluate("document.querySelectorAll('#toasts .toast').length") === 0,
          "Reconnect toast removed");
        await page("calm", ".empty-state", "Nothing needs you");
        assert.equal(await evaluate("document.querySelectorAll('#toasts .toast').length"), 0, "calm capture has no toast");
      }
    }
    if (mobile) await reset();
  }

  async function emptyProject() {
    await click("#web-main [data-open-form=register]");
    await fill("#frm-register [name=path]", "/Users/alex/work/new-project", "input");
    await fill("#frm-register [name=key]", "NEW", "input");
    await click("#frm-register [type=submit]");
    await contents("#web-main .page-title", "new-project");
    if (!mobile) await toast("register", "Registered /Users/alex/work/new-project");
    await wait(async () => !(await visible("#toasts .toast")), "Registration toast dismissed");
    await page("empty-project", ".empty-state");
  }
  const tab = async (name) => {
    await click("#drawer-host [data-insp-tab=" + name + "]");
    await ready("#drawer-host [data-insp-tab=" + name + "].active");
  };
  return { width, scheme, reset, key, mobile, nav, view, project, close, shot, root, page, drawer, modal, toast, flowFilters, simulatedStates, emptyProject, tab };
}

/** Needs you, decisions, timeline and task tree states shared by every width. */
async function referenceNeedsTimelineTasks(r) {
  const { reset, mobile, view, project, shot, root, page, drawer } = r;
  assert.equal(await evaluate("document.querySelector('#sim-state').value"), "live");
  await page("needs", ".dec-card.is-open", "ORI-Q-2");
  await click("#web-main [data-dec-pick]");
  await page("needs-selected", ".dec-card:has([data-dec-pick].selected)", "Selected");
  await click("#web-main [data-dec-submit]");
  await wait(async () => !(await visible("#toasts .toast")), "Reference answer toast dismissed");
  await page("needs-kept", ".dec-card:has([data-dismiss-kept])", "Dismiss card");
  await reset();
  await view("decisions");
  await page("decisions-matched", ".dec-card.is-open", "Which release verification report");
  await view("needs");
  if (mobile) {
    await click("#btn-mobile-menu");
    await shot("sheet", "#web-sidebar.open", "Needs you");
    await click("#btn-mobile-menu");
  }
  await view("timeline");
  await page("timeline", ".tl-item");
  await click("[data-tl-cat=log]");
  await page("timeline-logs", "[data-tl-cat=log].active", "Logs");
  await click("[data-tl-detail]");
  await page("timeline-details", "dl.tl-meta-drawer", "Revision");
  await fill("#sel-tl-period", "custom", "change");
  await page("timeline-range", ".tl-range");
  await fill("#sel-tl-period", "any", "change");
  await view("tasks");
  await page("workspace-tasks", ".tree-row");
  await click("#web-main [data-toggle-group]");
  await page("workspace-tasks-collapsed", ".tree-group-head");
  await click("#web-main [data-toggle-group]");
  await project();
  await page("project-tasks", root);
  await shot("project-rail", "#web-main .rail-stack", "RECENT", "#web-main .rail-stack");
  await click(root);
  await drawer("task-work", ".facts-grid", "TYPE");
}

/** States captured at phone width only. */
async function referencePhone(r) {
  const { view, close, shot, page, drawer, modal, flowFilters, simulatedStates, emptyProject, tab } = r;
  await tab("files");
  await drawer("task-files", ".file-row");
  await tab("timeline");
  await drawer("task-timeline", ".tl-item");
  await close("drawer");
  for (const [name, selector] of [["decisions", ".dec-card"], ["timeline", ".tl-item"], ["files", ".file-row"]]) {
    await click("[data-proj-tab=" + name + "]");
    await page("project-" + name, selector);
  }
  await view("decisions");
  await page("decisions-open", ".dec-card.is-open");
  await click("[data-dec-seg=answered]");
  await page("decisions-answered", ".dec-card.is-answered");
  await click("[data-dec-reopen]");
  // The unreadable-project banner pushes the form below the first phone screen.
  await shot("decision-reopen-review", "#web-main form.dec-reopen-review", undefined, undefined, true);
  await click("[data-dec-reopen-cancel]");
  await view("projects");
  await page("workspace-projects", ".list-row[data-open-proj]");
  await view("flows");
  await page("workspace-flows", ".list-row[data-open-task]");
  await flowFilters();
  await click("#btn-search");
  await modal("search", ".search-suggestions");
  await click("[data-search-mode=semantic]");
  await modal("search-similar-meaning-disabled", ".banner.warn", "Similar meaning is off");
  await close("modal");
  await view("needs");
  await simulatedStates();
  await emptyProject();
}

/** Task drawer tabs, task shortcuts, move, status and the archived branch. */
async function referenceTaskDrawer(r) {
  const { key, close, drawer, modal, tab } = r;
  for (const [name, selector] of [
    ["decisions", ".dec-card"], ["files", ".file-row"], ["log", "#inp-log-text"], ["timeline", ".tl-item"],
  ]) {
    await tab(name);
    await drawer("task-" + name, selector);
  }
  await tab("work");
  for (const [name, shortcut, selector] of [
    ["actions", "a", "[data-action-idx]"], ["add-subtask", "n", "#frm-create-task"],
    ["edit-fields", "e", "#frm-edit-task"], ["link", "l", "#frm-link-task"],
    ["remove-link-actions", "u", "[data-do-unlink]"],
    ["archive-warnings", "x", "#frm-archive-task .banner.error"],
  ]) {
    await key(shortcut);
    await modal(name, selector);
    await close("modal");
  }
  await key("m");
  await fill("#sel-move-proj", "/Users/alex/work/ori-core", "change");
  await modal("move-warning", "#frm-move-task .banner.warn");
  await close("modal");
  for (const status of ["blocked", "closed"]) {
    await fill("#insp-status-sel", status, "change");
    assert.equal(await evaluate("document.querySelector('#insp-status-sel').value"), status);
    await drawer("status-" + status, status === "closed" ? "#insp-disp-sel" : "#insp-status-reason");
  }
  await close("drawer");
  await click('[data-task-seg="archived"]');
  await click('.tree-row[data-open-task$="::BCN-T-6"]');
  await drawer("actions-archived", ".banner.warn", "Archived branch");
  await click("#drawer-host [data-open-form=restore]");
  await modal("restore", "#frm-restore-task");
  await close("modal");
  await close("drawer");
}

/** Project tabs, artifacts and the decision drawers. */
async function referenceProjectAndDecisions(r) {
  const { key, view, close, page, drawer, modal } = r;
  await click("[data-task-seg=open]");
  for (const [name, selector] of [["decisions", ".dec-card"], ["timeline", ".tl-item"], ["files", ".file-row"]]) {
    await click("[data-proj-tab=" + name + "]");
    await ready("[data-proj-tab=" + name + "].active");
    await page("project-" + name, selector);
  }
  await click('[data-open-artifact*="reviews/report.md"]');
  await modal("artifact", "pre");
  await close("modal");
  await view("decisions");
  await page("decisions-open", ".dec-card.is-open");
  await click('.dec-card [data-open-task$="::BCN-Q-2"]');
  await drawer("decision-dialog", ".dec-card.is-open", "BCN-Q-2");
  await click("#drawer-host [data-dec-pick]");
  await drawer("decision-confirm", "[data-dec-pick].selected");
  await click("#drawer-host [data-dec-toggle-written]");
  await drawer("written-answer", "[data-dec-text]");
  await close("drawer");
  await click("[data-dec-seg=answered]");
  await page("decisions-answered", ".dec-card.is-answered");
  await click("[data-dec-reopen]");
  await page("decision-reopen-review", "form.dec-reopen-review");
  await click("[data-dec-reopen-cancel]");
  await click('.dec-card [data-open-task$="::ORI-Q-3"]');
  await drawer("answered-card", ".dec-answer-box", "Slide-over drawer");
  await key("a");
  await modal("decision-reopen", "[data-action-idx]", "Reopen decision");
  await close("modal");
  await close("drawer");
}

/** Workspace projects and flows with the flow drawers. */
async function referenceWorkspace(r) {
  const { nav, view, close, page, drawer, flowFilters, tab } = r;
  await view("projects");
  await page("workspace-projects", ".list-row[data-open-proj]", "beacon");
  await view("flows");
  await page("workspace-flows", ".list-row[data-open-task]");
  await flowFilters();
  for (const [state, id] of [["running", "ORI-T-1"], ["waiting", "BCN-T-1"], ["paused", "ORI-P-4"], ["closed", "BCN-S-4"]]) {
    await click('[data-open-task$="::' + id + '::flow"]');
    await contents("#drawer-host .dlg-head", id);
    await ready("#drawer-host [data-insp-tab=flow].active");
    await ready("#drawer-host .flow-tl-item");
    await drawer("flow-" + state, ".flow-summary-card .flow-" + state);
    await close("drawer");
  }
  await nav('[data-open-proj$="/ori-core"]');
  await click('.tree-row[data-open-task$="::ORI-P-4"]');
  await tab("flow");
  await ready("#drawer-host .flow-paused");
  await drawer("flow-non-root", '.dlg-head [data-open-task$="::ORI-T-1"]', "ORI-T-1");
  await close("drawer");
}

/** Registration and task forms, help, commands and search. */
async function referenceDialogs(r) {
  const { width, scheme, view, project, close, modal } = r;
  await view("needs");
  for (const [name, selector] of [["register", "#frm-register"], ["new-task", "#frm-create-task"]]) {
    await click("#web-main [data-open-form=" + name + "]");
    await modal(name, selector);
    await close("modal");
  }
  await click("#btn-help");
  await modal("help", ".dlg-body");
  await close("modal");
  await click("#btn-palette");
  await modal("commands", "[data-pal-idx]");
  await close("modal");
  await click("#btn-search");
  await modal("search", ".search-suggestions");
  await close("modal");
  await project();
  await click("#btn-search");
  await ready("#modal-host .search-suggestions");
  await fill("#inp-search-modal", "report", "input");
  await modal("search-results", ".search-hit");
  await modeLabel("#modal-host .search-foot", "Best match");
  await click("[data-search-filter=fField]");
  await click("[data-search-value=file]");
  await modal("search-file-hits", ".search-results", "reviews/report.md");
  await modeLabel("#modal-host .search-foot", "Best match");
  await close("modal");
  await click("#btn-search");
  await ready("#modal-host .search-suggestions");
  await click("[data-search-mode=semantic]");
  await modal("search-similar-meaning-disabled", ".banner.warn", "Similar meaning is off");
  await close("modal");
  await view("needs");
  await click("#btn-search");
  await fill("#inp-search-modal", "Legacy XML webhook", "input");
  await click("[data-search-closed=archived]");
  const mockChip = "#modal-host .search-hit .chip-archived";
  await ready(mockChip);
  assert.deepEqual(await evaluate(ARCHIVED_CHIP(mockChip)), archivedChips.get(scheme),
    "Archived chip at " + width + " in " + scheme);
  await close("modal");
}

/** Simulated daemon states, the revision conflict and the empty project. */
async function referenceSimulatedStates(r) {
  const { close, modal, simulatedStates, emptyProject } = r;
  await simulatedStates();
  await fill("#sim-state", "conflict", "change");
  await click("#web-main .banner.warn [data-open-task]");
  await click("#drawer-host [data-open-form=edit]");
  await click("#frm-edit-task [type=submit]");
  await modal("edit-conflict", ".banner.error", "Revision conflict");
  await close("modal");
  await close("drawer");
  await fill("#sim-state", "live", "change");
  await emptyProject();
}

/** Results of each mutation as toasts. */
async function referenceMutations(r) {
  const { reset, key, project, root, toast, tab } = r;
  // Start each mutation from the published fixture so a previous toast cannot cover the result.
  const inspect = async (id) => {
    await reset();
    await project();
    if (id === "BCN-T-6") await click("[data-task-seg=archived]");
    await click('.tree-row[data-open-task$="::' + id + '"]');
    await contents("#drawer-host .dlg-head", id);
  };
  for (const [kind, message] of [["note", "Note added"], ["log", "Log entry appended"]]) {
    await inspect("BCN-T-1");
    if (kind === "log") await tab("log");
    await fill("#inp-" + kind + "-text", "Survey complete.", "input");
    await click("#btn-" + kind + "-add");
    await toast(kind, message + " to BCN-T-1");
  }
  await inspect("BCN-T-1");
  await fill("#insp-status-sel", "blocked", "change");
  await click("#btn-insp-status-save");
  await toast("status", "BCN-T-1 → Blocked");
  await inspect("BCN-T-1");
  await key("u");
  await click("[data-do-unlink]");
  await toast("remove-link", "Removed link to");
  await inspect("BCN-T-1");
  await tab("files");
  await click('#drawer-host [data-open-artifact*="reviews/report.md"]');
  await click("#btn-dl-artifact");
  await toast("download", "Saved local copy");
  await inspect("BCN-T-6");
  await key("R");
  await click("#frm-restore-task [type=submit]");
  await toast("restore", "Restored BCN-T-6");
  await inspect("BCN-M-5");
  await key("x");
  await click("#frm-archive-task [type=submit]");
  await toast("archive", "Archived BCN-M-5");
  await inspect("BCN-M-5");
  await key("m");
  await fill("#frm-move-task [name=parent]", "BCN-T-1", "change");
  await click("#frm-move-task [type=submit]");
  await toast("move", "Moved BCN-M-5");
  await reset();
  await click('[data-dec-pick$="::BCN-Q-2"]');
  await click('[data-dec-submit$="::BCN-Q-2"]');
  await toast("answer", "Answered BCN-Q-2");
  await reset();
  await fill("#sim-state", "error", "change");
  await click("[data-readerr-toggle]");
  await click('[data-retry-proj$="/beacon"]');
  await toast("readable", "Reconnected beacon");
  for (const [name, button] of [["edit", null], ["edit-use-saved", "#btn-conflict-reload"], ["edit-overwrite", "#btn-conflict-force"]]) {
    await reset();
    if (button) await fill("#sim-state", "conflict", "change");
    await project();
    await click(root);
    await key("e");
    await fill("#frm-edit-task [name=title]", "Verify release evidence", "input");
    await click("#frm-edit-task [type=submit]");
    if (button) await click(button);
    await toast(name, name === "edit-use-saved" ? "Reloaded latest saved revision" : "Saved changes to BCN-T-1");
  }
}

async function checkBoardStatusBar() {
  const result = await evaluate(`(()=>{
    const bar = document.querySelector(".swim-narrow-bar");
    if (!bar.checkVisibility()) return true;
    const before = bar.scrollLeft;
    const clip = bar.getBoundingClientRect();
    if (clip.left < 0 || clip.right > innerWidth || document.documentElement.scrollWidth > innerWidth) return false;
    const active = bar.querySelector('[aria-pressed=true]');
    for (const [i, button] of [active, bar.firstElementChild, bar.lastElementChild].entries()) {
      if (i) bar.scrollLeft = i === 1 ? 0 : bar.scrollWidth;
      const box = button.getBoundingClientRect();
      if (box.left < clip.left - 1 || box.right > clip.right + 1 || box.top < clip.top - 1 || box.bottom > clip.bottom + 1 ||
          button.scrollWidth > button.clientWidth || button.scrollHeight > button.clientHeight ||
          !button.contains(document.elementFromPoint(box.x + box.width / 2, box.y + box.height / 2))) return button.innerText;
    }
    bar.scrollLeft = before;
    return true;
  })()`);
  assert.equal(result, true, "The selected, last and first board status controls must fit and accept pointer input");
}

async function checkSwimlanes() {
  await ready(".swim-axis .swim-ticks time.swim-tick[datetime]");
  await evaluate(`document.fonts.ready.then(()=>${TWO_FRAMES})`);
  const result = await evaluate(`(()=>{
    if (document.querySelector(".swim-narrow-bar,.swim-col-head")) return "Status columns in Swimlanes";
    const axis = document.querySelector(".swim-ticks").getBoundingClientRect();
    let right = 0;
    for (const tick of document.querySelectorAll(".swim-tick")) {
      if (!tick.checkVisibility()) continue;
      const box = tick.getBoundingClientRect();
      if (box.left < right - 1 || box.right > innerWidth + 1) return "Clipped or overlapping tick " + tick.innerText;
      right = box.right;
    }
    const cards = [...document.querySelectorAll(".swim-card")].filter(card => card.checkVisibility());
    if (!cards.length) return "No visible tasks";
    for (const card of cards) {
      const label = card.querySelector(".swim-label").getBoundingClientRect();
      const tracks = card.querySelectorAll(".swim-track");
      if (tracks.length !== 1 || !tracks[0].checkVisibility()) return card.innerText;
      const track = tracks[0].getBoundingClientRect();
      if (!track.width || !track.height || Math.abs(track.left - axis.left) > 1 || Math.abs(track.right - axis.right) > 1 ||
          (label.right > track.left + 1 && label.bottom > track.top + 1)) return card.innerText;
    }
    return true;
  })()`);
  assert.equal(result, true, "Task tracks must align with the time axis and clear their labels");
}

/** Exercise the same selection, approval and recovery states in the served portal and the reference. */
async function bulkCaptures(width, scheme, fixture) {
  const mock = fixture === null;
  const ref = mock ? await referenceContext(width, scheme) : null;
  const page = mock ? "#web-main" : "#view";
  const drawer = mock ? "#drawer-host" : TASK;
  const root = mock ? "BCN-T-1" : fixture.ids.BCN.root;
  const second = mock ? "BCN-M-5" : fixture.ids.BCN.paused;
  const project = mock ? null : fixture.projects.BCN;
  const api = mock ? null : adminApi(fixture.port);
  const show = async params => {
    await navigate("http://127.0.0.1:" + fixture.port + "/?" + new URLSearchParams(params));
    await resetPortalTheme();
  };
  const pick = (where, label) => click(where + " .bulk-check input:enabled[aria-label$=" + js(" · " + label) + "]");
  const act = (where, key) => click(where + " [data-bulk=" + key + "]:enabled");
  const dialog = '[data-dialog^="bulk-"]';
  const save = dialog + (mock ? " [data-bulk=apply]" : " [data-write]");
  const cancel = async () => {
    if (mock) await ref.close("modal");
    else await leavePortal();
  };
  const shot = async name => {
    await capture(`bulk-${name}-${width}-${scheme}-${mock ? "mock" : "portal"}.png`);
    if (!mock) {
      await measurePortal("bulk-" + name, width, scheme);
      await measureFocus("bulk-" + name, width, scheme);
    }
  };
  for (const scope of ["all", "project"]) {
    if (!mock) await show(scope === "all" ? { view: "tasks" } : { project, tab: "tasks" });
    else if (scope === "all") await ref.view("tasks");
    else await ref.project();
    await click(page + " [data-task-view=tree]");
    const filters = page + " button[data-task-filters]";
    await click(filters + "[aria-expanded=false]");
    await ready(page + " .tree-subfilters select");
    await evaluate((mock ? query(page) : "window") + ".scrollTo(0,0)");
    await shot(scope + "-filters");
    await click(filters + "[aria-expanded=true]");
    await click(page + " [data-task-view=swimlanes]");
    await checkSwimlanes();
    assert(!await visible(page + " .bulk-check input"));
    await evaluate(query(page + " .swim-axis") + ".scrollIntoView({block:'center'})");
    await shot(scope + "-timeline");
    await click(page + " [data-task-view=tree]");
    await click(page + " .bulk-select");
    await pick(page, root);
    assert(!await visible(page + " [data-bulk=drop]"));
    assert(!await visible(page + " [data-bulk=archived]"));
    for (const mode of ["tree", "table", "kanban", "swimlanes"]) {
      if (mode !== "tree") await click(page + " [data-task-view=" + mode + "]");
      await contents(page + " .bulk-count", "1 selected");
      const selected = page + " .bulk-check input:checked";
      await ready(selected);
      await evaluate(query(selected) + ".scrollIntoView({block:'center',inline:'nearest'})");
      if (mode === "kanban") await checkBoardStatusBar();
      if (mode === "swimlanes") await checkSwimlanes();
      await shot(scope + "-" + mode);
    }
    await click(page + " [data-task-view=tree]");
    if (scope === "all") await act(page, "done");
  }
  await act(page, "delete");
  await ready(dialog + (mock ? " .bulk-error:not(:empty)" : " .bulk-problem:not(:empty)"));
  assert(await visible(save + ":disabled"));
  await shot("blocked");
  await cancel();
  await pick(page, second);
  if (mock) await fill("#sim-state", "conflict", "change");
  await act(page, "edit");
  await fill(dialog + " [name=status]", "closed", "change");
  await click(dialog + " [name=disposition][value=rejected]");
  await fill(dialog + " [name=reason]", "Superseded", "input");
  await ready(save + ":enabled");
  await shot("edit");
  if (!mock) await api("task_update", { project, task: second, title: "Survey the new pier " + width, author: AGENT });
  await click(save + ":enabled");
  await ready(dialog + " .bulk-latest.changed:not(:empty)");
  assert(await visible(save + ":disabled"));
  await shot("stale");
  await named(dialog, "button:enabled", "Refresh");
  await ready(save + ":enabled");
  assert.equal(await evaluate(query(dialog + " [name=reason]") + ".value"), "Superseded");
  await shot("review");
  await cancel();
  if (mock) await fill("#sim-state", "live", "change");
  await act(page, "clear");
  await named(page, "button", "Archived");
  await ready(page + " [data-task-view=tree][aria-pressed=true]");
  await click(page + " .bulk-check input:enabled");
  await ready(page + " [data-bulk=archived]");
  assert(await visible(page + " [data-bulk=edit]:disabled"));
  await shot("archived");
  await act(page, "delete");
  await ready(save + ":enabled");
  await shot("delete-tasks");
  await cancel();
  await act(page, "done");

  if (mock) await click(page + " [data-proj-tab=files]");
  else await show({ project, tab: "files" });
  await click(page + " .bulk-select");
  await click(page + " [name=fileScope][value=retired]");
  await ready(page + " [data-bulk=visible]:disabled");
  await contents(page, "No retired");
  await shot("empty-retired");
  await click(page + " [name=fileScope][value=current]");
  const report = mock ? "reviews/report.md" : fixture.artifacts.stored.name;
  await pick(page, report);
  await ready(page + " [data-bulk=edit]:enabled");
  await shot("project-files");
  await act(page, "delete");
  await ready(save + ":enabled");
  await shot("prune");
  await click(dialog + " [name=keepCurrent][value=false]");
  await ready(save + ":enabled");
  await shot("whole-file");
  await cancel();
  await act(page, "clear");
  const oldName = mock ? "release-checklist.md" : (width === PHONE[0] ? fixture.artifacts.url : fixture.artifacts.path).name;
  await pick(page, oldName);
  await act(page, "edit");
  await fill(dialog + " [name=newName]", width === PHONE[0] ? "Lantern charts" : "Lantern survey", "input");
  await shot("rename");
  await click(save + ":enabled");
  await contents(page + " .bulk-count", "0 selected");
  await wait(async () => !await visible(TOAST), "Rename toast dismissed");
  await click(page + " [name=fileScope][value=retired]");
  await pick(page, oldName);
  await shot("retired");
  await act(page, "delete");
  await ready(save + ":enabled");
  await shot("delete-retired");
  await click(save + ":enabled");
  await contents(page, "No retired");
  await wait(async () => !await visible(TOAST), "Deletion toast dismissed");
  await click(page + " [name=fileScope][value=current]");
  if (mock) {
    await click("#btn-palette");
    await fill("#inp-palette", root, "input");
    await click("#modal-host [data-pal-idx='0']");
    await ref.tab("files");
  } else {
    await click(page + " " + file(report) + " .file-owner button");
    await click("#task-tab-files");
  }
  await click(drawer + " .bulk-select");
  await click(drawer + " [name=fileScope][value=retired]");
  await contents(drawer, "No retired");
  assert(await evaluate(query(page + " [name=fileScope][value=current]") + ".checked"), "The project retains Current");
  await click(drawer + " [name=fileScope][value=current]");
  await pick(drawer, report);
  await ready(drawer + " [data-bulk=edit]:enabled");
  await shot("drawer-files");
  await act(drawer, "delete");
  await ready(save + ":enabled");
  await shot("drawer-prune");
  await cancel();
}

async function reference(width, scheme) {
  const r = await referenceContext(width, scheme);
  await referenceNeedsTimelineTasks(r);
  if (r.mobile) {
    await referencePhone(r);
    return;
  }
  await referenceTaskDrawer(r);
  await referenceProjectAndDecisions(r);
  await referenceWorkspace(r);
  await referenceDialogs(r);
  await referenceSimulatedStates(r);
  await referenceMutations(r);
}


/** Grants the browser permissions and returns the helpers that the portal steps share. */
async function desktopContext(fixture, width, scheme) {
  const base = "http://127.0.0.1:" + fixture.port + "/";
  const api = adminApi(fixture.port);
  const { projects: { BCN: project, ATL: destination, ATL2: unreadable, HRB: empty }, ids: { BCN: ids }, artifacts } = fixture;
  const stored = file(artifacts.stored.name);
  const modalStored = TASK + " " + stored;
  const render = async (name, options) => {
    if (width === LAYOUTS[0][0] && (name.startsWith("all-flows-") ||
        ["timeline-logs", "timeline-details", "empty-project", "loading", "offline", "project-read-error", "decisions-unreadable",
          "project-unreadable", "project-unreadable-sibling"].includes(name))) {
      await layout(...PHONE, scheme);
      await evaluate("window.scrollTo(0, 0)");
      if (name === "project-unreadable-sibling") {
        await click("#top .browse");
        await ready("#sidebar[data-sheet] .side-unavailable .unavailable-projects");
      }
      await portalShot(name, PHONE[0], scheme, options);
      await layout(...LAYOUTS[0], scheme);
      await evaluate("window.scrollTo(0, 0)");
    }
    await portalShot(name, width, scheme, options);
  };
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
  const taskForm = async (kind, id, selector = form(kind)) => {
    await task(id);
    await click(ACTIONS + " button");
    const shortcut = { subtask: "n", edit: "e", move: "m", archive: "x", restore: "R", link: "l", unlink: "u" }[kind];
    await click(ACTIONS + " [data-key=" + shortcut + "]");
    await ready(selector);
    await ready(".drawer-context[inert] .task-dialog[data-task=" + js(id) + "]");
  };
  const shot = async (name, action, options) => {
    await action();
    await render(name, options);
  };
  const add = async (title, fields = {}) => (await api("task_add", { project, type: "task", title, author: OWNER, ...fields })).id;
  const status = (key) => fill(TASK + " select[name=status]", key, "change");
  const changeStatus = () => named(STATUS, "button", "Change status");
  const toast = async (name, message, action) => {
    await action();
    await contents(TOAST, message);
    await session.checkToastPaint();
    await render("toast-" + name);
  };

  async function editConflict(id) {
    await taskForm("edit", id, form("edit") + " output");
    await fill(form("edit") + " input[name=title]", "Owner's harbour survey", "input");
    await api("task_update", { project, task: id, title: "Reviewer's harbour survey", author: AGENT });
    await submit("edit");
    await ready(form("edit") + " .form-conflict tbody tr");
  }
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

  await cdp("Browser.grantPermissions", { origin: new URL(base).origin, permissions: ["clipboardReadWrite", "clipboardSanitizedWrite"] });
  await cdp("Browser.setDownloadBehavior", { behavior: "allow", downloadPath: directory });
  return { fixture, width, scheme, base, api, project, destination, unreadable, empty, ids, artifacts, stored, modalStored, render, address, show, view, projectTab, task, dialog, taskForm, shot, add, status, changeStatus, toast, editConflict, move, mappedMove };
}

/** Needs you, decisions and timeline states. */
async function desktopNeedsDecisionsTimeline(r) {
  const { api, project, unreadable, ids, view, task, shot, status } = r;
  await shot("needs", async () => {
    await view("needs", NEEDS);
    assert.equal(await evaluate("document.querySelectorAll('#view [data-view=needs] .dcard').length"), 6);
    const { counts } = await api("project_status", { all: true });
    assert.equal(await evaluate("document.querySelector('#view [data-view=needs] [data-more]').dataset.more"),
      String(counts.open_decisions - 6));
    assert.equal(await evaluate(`(()=>{
      const row=document.querySelector('#view [data-view=needs] .timeline-mini[data-event-type="status"]');
      if(!row)return false;
      const id=row.querySelector('.id'), verb=row.querySelector('.timeline-verb');
      return Boolean(id&&verb&&/^changed status (from .+ )?to .+ on$/.test(verb.textContent)&&(verb.compareDocumentPosition(id)&Node.DOCUMENT_POSITION_FOLLOWING));
    })()`), true, "Needs you Recent changes status row reads with the status words before the ID");
  });
  await withParkedProjects([unreadable], async () => {
    await shot("decisions-open",
      () => view("decisions", "#view " + card(ids.decisions[0])));
    await shot("decisions-answered",
      () => view("decisions", "#view .answer-line .ans", { scope: "answered" }));
    await shot("decision-reopen-review", async () => {
      const reopen = "#view [data-focus^='decision-reopen:']";
      await view("decisions", reopen, { scope: "answered" });
      await click(reopen);
      await ready("#view [data-reopen-review]");
    });
    // The read errors arrive with the project status, after the events; measure only once the banner stands.
    const BANNER = "#view .timeline-read-errors .readerr";
    const timeline = async (filters) => {
      await view("timeline", TIMELINE, filters);
      await ready(BANNER);
    };
    await shot("timeline-range", async () => {
      await view("timeline", "#view .timeline-range", { period: "custom" });
      await ready(BANNER);
    });
    await shot("timeline", () => timeline());
    await shot("timeline-logs", async () => {
      const entry = "Surveyed the north pier for the harbour beacon.";
      await api("task_log", { project, task: ids.root, text: entry, author: OWNER });
      await timeline();
      await click('#view [data-focus="timeline-type:log"]');
      await contents(TIMELINE + "[data-event-type=log]", entry);
    });
    await shot("timeline-details", async () => {
      await timeline();
      await disclose(TIMELINE + " details", "dd");
    });
  });
}

/** Project tabs and the workspace lists. */
async function desktopProjectAndWorkspace(r) {
  const { project, unreadable, empty, ids, stored, show, view, projectTab, shot } = r;
  await shot("project-tasks", () => projectTab("tasks", "#view [role=treeitem]"));
  await shot("project-rail",
    () => projectTab("tasks", "#view aside.rail .timeline-mini"),
    { portalClip: "#view aside.rail" });
  await shot("project-decisions",
    () => projectTab("decisions", "#view " + card(ids.decisions[0])));
  await shot("project-timeline", () => projectTab("timeline", TIMELINE));
  await shot("project-files", async () => {
    await projectTab("files", "#view " + stored);
    assert.equal(await evaluate(query("#view " + stored + " [data-revision]") + ".ariaExpanded"), "false");
  });
  await shot("empty-project", () => show({ project: empty }, "#view .project-empty"));
  await shot("workspace-tasks", () => view("tasks", "#view [role=treeitem]"));
  await shot("workspace-tasks-collapsed", async () => {
    await view("tasks", "#view [role=treeitem]");
    await click(GROUP_TOGGLE);
    await wait(() => evaluate("Boolean(" + query(GROUP_COLLAPSED) + ")"), "The first group collapses");
  });
  await click(GROUP_TOGGLE);
  await withParkedProjects([unreadable], async () => {
    await shot("workspace-flows", () => view("flows", '#view [data-list=items] .qrow'));
    await shot("workspace-projects", () => view("projects", "#view .workspace-project-row"));
  });
  for (const segment of ["active", "waiting", "running", "paused", "closed", "all"]) {
    await shot("all-flows-" + segment,
      () => view("flows", "#view [data-list=items] .qrow", { fstate: segment }));
  }
}

/** Loading states with held requests. */
async function desktopLoading(r) {
  const { api, project, ids, render, show, view, task } = r;
  const boot = await interceptRequests("*/api/ProjectService/projectStatus*", () => "hold");
  try {
    await view("needs", "#view .loading-queue");
    await render("loading");
  } finally {
    await boot.remove();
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
    await render("task-loading", { afterClose: hold.release });
  } finally {
    await hold.remove();
  }
}

/** Task drawer tabs, flows, actions, status changes and decision drawers. */
async function desktopTaskDrawer(r) {
  const { ids, modalStored, task, dialog, shot, status } = r;
  await shot("task-work", () => task(ids.root));
  await shot("task-decisions", async () => {
    await task(ids.root, "decisions");
    await ready(TASK + " " + card(ids.decisions[0]));
  });
  await shot("task-files", async () => {
    await task(ids.root, "files");
    await ready(modalStored);
  });
  await shot("task-log", async () => {
    await task(ids.spec, "log");
    await ready(TASK + " [data-log]");
  });
  for (const [name, id, state] of [
    ["running", ids.root, "running"], ["waiting", ids.wait_child, "waiting"],
    ["paused", ids.paused, "paused"], ["non-root", ids.pass_child, "running"],
    ["closed", ids.closed_flow, "closed"],
  ]) {
    await shot("flow-" + name, async () => {
      await task(id, "flow");
      await ready(TASK + " .task-flow-head .fstate[data-state=" + state + "]");
    });
  }
  await shot("task-timeline", async () => {
    await task(ids.spec, "timeline");
    await ready(TASK + " .timeline-event");
  });
  await shot("actions", async () => {
    await task(ids.root);
    await click(ACTIONS + " button");
    await ready(ACTIONS + " [role=menuitem]");
  });
  await shot("actions-archived", async () => {
    await task(ids.archived, "work", { filter: "archived" });
    await ready(TASK + " .task-archived button");
  });
  await shot("status-blocked", async () => {
    await task(ids.root);
    await status("blocked");
    await ready(STATUS + ' textarea[placeholder="What is it waiting for?"]');
  });
  await shot("status-closed", async () => {
    await task(ids.root);
    await status("closed");
    await contents(STATUS, "Closed as");
  });
  await shot("status-refusal", async () => {
    await task(ids.root);
    await status("closed");
    await named(STATUS, "button", "Close task");
    await ready(STATUS + " .refusal");
  });
  await shot("decision-reopen", async () => {
    await dialog(ids.answered);
    await click(DECISION + " [aria-haspopup=menu]");
    await ready(DECISION + " [role=menuitem][aria-disabled=true]");
  });
  await shot("decision-dialog", () => dialog(ids.decisions[0]));
  await shot("decision-confirm", async () => {
    await dialog(ids.decisions[0]);
    await click(DECISION + ' [data-option="1"]');
    await ready(DECISION + " .confirm");
  });
  await shot("written-answer",
    async () => {
      await dialog(ids.decisions[0]);
      await click(DECISION + ' [data-option="0"]');
      await ready(DECISION + " .confirm [name=answer]");
    });
  await shot("answered-card", async () => {
    await dialog(ids.answered);
    await ready(DECISION + " .answer-line .ans");
  });
}

/** Registration and task forms, conflicts, moves, links and artifacts. */
async function desktopForms(r) {
  const { api, project, destination, ids, artifacts, show, task, taskForm, shot, add, editConflict, move, mappedMove } = r;
  await shot("register", () => show({ form: "register" }, form("register")));
  await shot("new-task",
    () => show({ project, form: "new-task" }, form("new-task") + " input[name=title]"));
  await shot("add-subtask",
    () => taskForm("subtask", ids.root, form("subtask") + " input[name=title]"));
  await shot("edit-fields", () => taskForm("edit", ids.root, form("edit") + " output"));
  await shot("edit-conflict", async () => editConflict(await add("Harbour survey in review")));
  await shot("move-warning", () => move(true));
  await shot("move-mapping", mappedMove);
  await shot("archive-warnings",
    () => taskForm("archive", ids.root, form("archive") + " .form-archive-blockers[role=alert]"));
  await shot("restore",
    () => taskForm("restore", ids.archived, form("restore") + " textarea"));
  await shot("link",
    () => taskForm("link", ids.root, form("link") + " input[name=targets]"));
  await shot("remove-link-row", async () => {
    await task(ids.defect);
    await click(TASK + ' [aria-label=' + js("Remove link blocks " + ids.pass_child) + "]");
    await ready(TASK + " [data-unlink-panel]");
  });
  await shot("remove-link-actions",
    () => taskForm("unlink", ids.defect, form("unlink") + " input[name=link]"));
  await shot("artifact", () => show({
    project, tab: "files", tproject: project, artifact: artifacts.stored.name, atask: artifacts.stored.task,
  }, MODAL + " [data-dialog=artifact] .file-preview-body"));
}

/** Search states, help and commands. */
async function desktopSearch(r) {
  const { scheme, api, project, ids, artifacts, show, view, shot, status } = r;
  const search = { project, mode: "regex", search: "Beacon report|Harbour plan", sfield: "file" };
  const fileHit = (name, within = SEARCH) => within + " a[data-artifact=" + js(name) + "]";
  await shot("search-results", async () => {
    const more = SEARCH + " .search-paging button";
    await show({ project, search: "Beacon report|beacon-report\\.txt|Lantern drawings|Survey note", mode: "regex" },
      more);
    await contents(more, "Load more results");
    await contents(fileHit(artifacts.stored.name) + " .search-where", "File on " + ids.root);
    await contents(fileHit("Lantern drawings") + " .search-where", "File on " + ids.milestone);
    await contents(SEARCH + " .search-task-group", "Survey note");
    await modeLabel(SEARCH + " .search-footer", "Pattern");
  });
  await shot("search-task-path", async () => {
    const path = SEARCH + " .search-task-group[data-task-id=" + js(ids.milestone) + "] .search-where";
    await show({ project, search: "Commission the lantern", mode: "exact" }, path);
    await contents(path, " / Release the harbour beacon");
  });
  await shot("search-archived-hit", async () => {
    const chip = SEARCH + " .search-hit .chip-archived";
    await show({ project, search: "Retire the old foghorn", mode: "exact", sclosed: "archived" }, chip);
    await contents(chip, "Archived");
    archivedChips.set(scheme, await evaluate(ARCHIVED_CHIP(chip)));
  });
  await shot("help", async () => {
    await view("needs", NEEDS);
    await click(".help-trigger");
    await ready(MODAL + " [data-dialog=help] .shortcut-columns");
  });
  await shot("search", () => show({ search: "" }, SEARCH + " .search-suggestions"));
  await shot("commands", async () => {
    await view("needs", NEEDS);
    await click(".command-trigger");
    await ready(MODAL + " [data-dialog=palette] #command-list [aria-selected=true]");
  });
  await shot("search-file-hits", async () => {
    await show(search, fileHit(artifacts.stored.name));
    await ready(fileHit(artifacts.project.name));
    await modeLabel(SEARCH + " .search-footer", "Pattern");
  });
  await shot("search-partial", async () => {
    const args = { all: true, mode: "exact", text: "Release the harbour beacon", active_only: false, archived: false, verbose: true, limit: 20 };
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
  await shot("search-similar-meaning-disabled", async () => {
    const info = SEARCH + ' [data-focus="search-semantic-info"]';
    await show({ project, search: "" }, info);
    await ready(SEARCH + ' [data-focus="search-semantic"][aria-disabled=true]');
    assert.equal(await evaluate("document.querySelectorAll('#search-semantic-fix').length"), 1);
    assert.equal(await visible(SEARCH + " #search-semantic-fix"), false, "Notice is hidden before disclosure");
    await click(info);
    await ready(SEARCH + " #search-semantic-fix");
    await contents(SEARCH + " #search-semantic-fix", "Similar meaning is off.");
  });
}

/** Stale and unregistered links and the offline state. */
async function desktopLinksAndOffline(r) {
  const { api, project, show, view, task, shot, add, status } = r;
  await shot("stale-link", () => show({ project, tproject: project, task: "BCN-T-999999" },
    "#notice:not([hidden])"));
  await shot("unregistered-link", () => show({ project: join(directory, "legacy-api") },
    "#notice:not([hidden])"));
  await view("needs", NEEDS);
  const unavailable = await interceptRequests("*/api/ProjectService/projectStatus", () =>
    ({ fulfill: { status: 503, headers: { "Content-Type": "text/plain" }, body: "Service Unavailable" } }));
  try {
    await shot("offline", async () => {
      await add("Observe a connection loss");
      await ready("#banner:not([hidden]) time");
    });
  } finally {
    await unavailable.remove();
  }
}

/** Toasts after answering, status, edit, copy, restore and archive. */
async function desktopMutationToasts(r) {
  const { project, empty, ids, show, view, task, dialog, taskForm, add, status, changeStatus, toast, editConflict } = r;
  const sample = await add("Complete the harbour survey", { status: "in-progress" });
  const editTitle = form("edit") + " input[name=title]";
  await toast("answer", 'Recorded "Northlight" for ' + ids.decisions[0] + ".",
    async () => {
      await dialog(ids.decisions[0]);
      await click(DECISION + ' [data-option="1"]');
      await click(DECISION + " .confirm [type=submit]");
    });
  for (const [name, tab, button, message] of [
    ["note", "work", "Add note", "Note added."], ["log", "log", "Append", "Log entry appended."],
  ]) {
    await toast(name, message, async () => {
      await task(sample, tab);
      await fill(TASK + " textarea[name=text]", "The harbour survey is complete.", "input");
      await named(TASK, "button", button);
      await contents(TASK + " [data-" + name + "]", "The harbour survey is complete.");
    });
  }
  await toast("status", sample + " is now Blocked.",
    async () => {
      await task(sample);
      await status("blocked");
      await changeStatus();
    });
  await toast("edit", "Changes saved.", async () => {
    await taskForm("edit", sample, editTitle);
    await fill(editTitle, "Complete the north pier survey", "input");
    await submit("edit");
  });
  await toast("edit-overwrite", "Saved over the newer version. Both versions are in history.", async () => {
    await editConflict(sample);
    await named(form("edit"), "button", "Save mine (Ctrl+O)");
  });
  await toast("edit-use-saved", "Loaded the saved version. Your draft was discarded.",
    async () => {
      await editConflict(await add("Harbour survey awaiting review"));
      await named(form("edit"), "button", "Use saved (Ctrl+R)");
    });
  await toast("copy-import", "Copied: ori project import SNAPSHOT", async () => {
    await show({ project: empty }, "#view .project-empty");
    await clickByName("button", "Copy import command");
  });
  await toast("restore", ids.archived + " restored.",
    async () => {
      await taskForm("restore", ids.archived, form("restore") + " textarea");
      await submit("restore");
    });
  await toast("archive", sample + " archived as completed.",
    async () => {
      await taskForm("archive", sample, form("archive") + " [type=submit]:enabled");
      await submit("archive");
    });
}

/** Toasts after move, link removal, registration, copy, reconnect and download. */
async function desktopMoveAndSystemToasts(r) {
  const { api, project, unreadable, ids, artifacts, modalStored, render, show, view, task, taskForm, add, toast, mappedMove } = r;
  const moving = await add("Move the spare buoy");
  await toast("move", moving + " moved.", async () => {
    await taskForm("move", moving, form("move") + " select[name=parent]");
    await fill(form("move") + " select[name=parent]", ids.root, "change");
    await submit("move");
  });
  await toast("remove-link", "Removed the link blocks " + ids.pass_child + " from " + ids.defect + ".",
    async () => {
      await task(ids.defect);
      await click(TASK + ' [aria-label=' + js("Remove link blocks " + ids.pass_child) + "]");
      const confirm = TASK + " [data-unlink-panel]";
      await ready(confirm);
      await named(confirm, "button", "Remove link");
    });
  const registered = join(project, "..", "New project");
  await mkdir(registered);
  await toast("register", "Registered " + registered + ".", async () => {
    await show({ form: "register" }, form("register") + " input[name=project]");
    await fill(form("register") + " input[name=project]", registered, "input");
    await fill(form("register") + " input[name=key]", "NEW", "input");
    await submit("register");
    await ready('#view [data-project=' + js(registered) + '] .project-empty');
  });
  const linked = await api("artifact_show", { project, ...artifacts.path });
  await toast("copy-path", "Copied: " + linked.location, async () => {
    await task(ids.root, "files");
    await click(TASK + " " + file(artifacts.path.name) + " [data-revision]");
    await clickByName("button", "Copy path");
  });
  await toast("copy-mapping", "Copied 2 lines: old ID, new ID.", async () => {
    await mappedMove();
    await clickByName("button", "Copy the list");
  });
  await toast("reload-draft", "Reloaded " + moving + ". Your draft was kept.",
    async () => {
      await task(moving);
      await fill(TASK + " textarea[name=text]", "Keep the harbour notes.", "input");
      await api("task_update", { project, task: moving, title: "Keep the spare buoy with the beacon", author: AGENT });
      await ready(TASK + " [data-deferred]");
      await named(TASK + " [data-deferred]", "button", "Reload");
    });
  await toast("readable", "ATL2 is readable again.", async () => {
    const retry = '#view button[aria-label="Retry reading ATL2"]';
    await withParkedProjects([unreadable], async () => {
      await view("needs", retry);
      await render("project-read-error");
      await view("decisions", "#view .decision-unavailable .unavailable-projects");
      await render("decisions-unreadable");
      await show({ project: unreadable }, "#view .panel.project-callout");
      await render("project-unreadable");
      await show({ project }, "#sidebar .side-unavailable .unavailable-projects");
      await render("project-unreadable-sibling");
      await view("needs", retry);
    });
    await click(retry);
  });
  await toast("download", "Download started: " + artifacts.stored.name, async () => {
    await task(ids.root, "files");
    await ready(modalStored);
    await click(modalStored + " [data-revision]");
    await named(modalStored, "a", "Download");
  });
}

async function desktop(fixture, width, scheme) {
  const r = await desktopContext(fixture, width, scheme);
  await desktopNeedsDecisionsTimeline(r);
  await desktopProjectAndWorkspace(r);
  await desktopLoading(r);
  await desktopTaskDrawer(r);
  await desktopForms(r);
  await desktopSearch(r);
  await desktopLinksAndOffline(r);
  await desktopMutationToasts(r);
  await desktopMoveAndSystemToasts(r);
}


function verifyInventory(width, scheme) {
  const names = (client) => {
    const suffix = `-${width}-${scheme}-${client}.png`;
    return [...captures].filter(file => file.endsWith(suffix)).map(file => file.slice(0, -suffix.length));
  };
  const portal = names("portal");
  const mock = names("mock");
  assert.deepEqual(portal.sort(), [...mock, ...portalOnly].sort(), `Capture inventory at ${width} in ${scheme}`);
  if (width === PHONE[0]) {
    for (const client of ["mock", "portal"]) {
      const suffix = `-${LAYOUTS[0][0]}-${scheme}-${client}.png`;
      const desktop = [...captures].filter(file => file.endsWith(suffix)).map(file => file.slice(0, -suffix.length));
      assert.deepEqual(names(client).sort(), [...desktop, "sheet"].sort(), "All desktop cases and the phone sheet");
    }
  }
  console.log(`${scheme} ${width}px: ${portal.length} portal states, ${mock.length} reference states`);
}

async function reviewIndex() {
  const links = [...captures].filter(name => name.endsWith("-portal.png")).sort().map(file => {
    const stem = file.slice(0, -"-portal.png".length);
    const mock = stem + "-mock.png";
    const link = (src, label) => `<a href="${src}"><img loading="lazy" src="${src}" alt="${label} ${stem}"></a>`;
    const metrics = captures.has(mock) && measurements.has(stem) ? ` · <a href="${stem}.json">Measurements</a>` : "";
    return `<section id="${stem}"><h2><a href="#${stem}">${stem}</a>${metrics}</h2>
      <div>${captures.has(mock) ? link(mock, "Reference") : "Portal only"}${link(file, "Portal")}</div></section>`;
  });
  await writeFile(join(output, "index.html"), `<!doctype html><meta charset="utf-8"><title>Ori · Portal review</title>
    <style>body{font:14px system-ui;color-scheme:light dark}div{display:grid;grid-template-columns:1fr 1fr;gap:8px}img{width:100%;height:auto}h2{font-size:14px}</style>
    <h1>Reference and live portal</h1><p>Reference on the left, live portal on the right. Select an image to inspect at full size.</p>
    ${links.join("\n")}`);
}

async function overlayPositions(name, width, scheme, client) {
  const mock = client === "mock";
  const drawer = name.startsWith("task-") || name.startsWith("flow-") || name.startsWith("status-");
  const frame = mock ? drawer ? "#drawer-host" : "#modal-host" : "dialog[open]";
  const body = query(frame + (name === "search-results" ? " .search-results" : " .dlg-body"));
  const start = await evaluate(body + ".scrollTop");
  const positions = new Set();
  for (const position of ["middle", "boundary", "end"]) {
    const scroll = await evaluate(`(async()=>{
      const b=${body},box=b.getBoundingClientRect();
      const max=b.scrollHeight-b.clientHeight;
      const boundaries=[...b.querySelectorAll("section, article, li, form, label, button, .panel, .flow-tl-item")]
        .filter(el=>el.checkVisibility()).map(el=>el.getBoundingClientRect().top-box.top+b.scrollTop)
        .filter(y=>y>0 && y<max);
      const separate=boundaries.filter(y=>y>0&&y<max-1&&Math.abs(y-max/2)>1);
      const boundary=separate.find(y=>y>=max/2) ?? separate.at(-1) ?? max/4;
      const requested={middle:max/2,boundary,end:max}[${js(position)}];
      b.scrollTop=requested;
      await ${TWO_FRAMES};
      const hit=b.contains(document.elementFromPoint(box.left+box.width/2,box.top+box.height/2));
      return {requested,max,y:b.scrollTop,hit,height:b.clientHeight};
    })()`);
    const pair = [name, position, width, scheme].join("-");
    if (!mock && name === "task-decisions") assert(scroll.max > 0, pair + " must scroll");
    if (scroll.max === 0) {
      scroll.scrollable = false;
      if (position === "middle") console.log(pair, client, "fits without scrolling");
    } else {
      assert(!positions.has(scroll.y), pair + " repeats a scroll position " + js(scroll));
      positions.add(scroll.y);
    }
    assert(Math.abs(scroll.y - scroll.requested) <= 1, pair + " " + js(scroll));
    if (!mock) assert(scroll.height > 0 && scroll.hit, pair + " " + js(scroll));
    await storeOrWrite(pair, mock, scroll);
    await saveScreenshot(pair + "-" + client + ".png", { format: "png" });
  }
  await evaluate(body + ".scrollTop=" + start);
}

async function timelinePositions(stem, width, scheme, client) {
  const mock = client === "mock";
  const task = stem.startsWith("task-");
  const viewport = task ? (mock ? "#drawer-host .dlg-body" : "dialog[open] .dlg-body") : mock ? "#web-main" : "html";
  if (!mock) {
    const panel = task ? "dialog[open] .dlg-body" : "#view";
    const earlier = panel + ' [data-focus="timeline-load-older"]';
    const progress = pageProgress();
    while (!await visible(panel + " .timeline-day:nth-child(3)")) {
      progress(await evaluate(`[...document.querySelectorAll(${js(panel + " .timeline-event")})].map(row=>
        [row.dataset.project,row.dataset.eventId])`));
      const before = await evaluate("document.querySelectorAll(" + js(panel + " .timeline-event") + ").length");
      assert(await visible(earlier), stem + " requires a complete second day of events");
      await click(earlier);
      await wait(() => evaluate("document.querySelectorAll(" + js(panel + " .timeline-event") + ").length>" + before),
        "Load real older events for " + stem);
    }
  }
  for (const position of ["middle", "boundary", "end", "top"]) {
    const scroll = await evaluate(`(async()=>{
      const container=${query(viewport)};
      container.scrollTop=0;
      const days=[...container.querySelectorAll("${mock ? ".tl-day-head" : ".timeline-day-heading"}")];
      const max=container.scrollHeight-container.clientHeight;
      const top=container===document.documentElement?document.querySelector('#top').offsetHeight:container.getBoundingClientRect().top;
      const boundary=days.length>1?days[1].getBoundingClientRect().top-top+8:null;
      const y={top:0,middle:max/2,boundary:boundary??0,end:max}[${js(position)}];
      container.scrollTop=y;
      await new Promise(r=>requestAnimationFrame(r));
      const visible=days.find(day=>day.getBoundingClientRect().bottom>top);
      const bar=document.querySelector("#top");
      const headerHit=bar && bar.contains(document.elementFromPoint(innerWidth/2,bar.offsetHeight/2));
      const second=days[1];
      const hit=second && second.contains(document.elementFromPoint(second.getBoundingClientRect().left+20,top+8));
      return {y:container.scrollTop,requested:y,max,boundary,days:days.length,heading:visible?.innerText,hit,headerHit,
        delta:visible?visible.getBoundingClientRect().top-top:null,articles:container.querySelectorAll("${mock ? ".tl-item" : ".timeline-event"}").length};
    })()`);
    const { y, requested, max, articles } = scroll;
    assert(articles > 0 && Math.abs(y - Math.min(max, Math.max(0, requested))) <= 1, stem + " " + position);
    if (!mock && !task) assert(scroll.headerHit, stem + " header obscured at " + position);
    if (!mock && position === "boundary") {
      assert(scroll.days > 1 && y > 0 && y < max && scroll.hit && Math.abs(scroll.delta) <= 1, stem + " " + js(scroll));
    }
    if (position === "top") assert.equal(y, 0);
    else {
      if (position === "end") assert.equal(y, max);
      const pair = [stem, position, width, scheme].join("-");
      await saveScreenshot(pair + "-" + client + ".png", { format: "png" });
      await storeOrWrite(pair, mock, scroll);
    }
  }
}

// The mock dates its events from the minute it loads, up to ten hours back (docs/ui/design-mock.html, `hrsAgo(10)`), and groups
// them by local day, so its day headings depend on the time of day. Its clock runs from noon on the current date, which
// puts all of its events on the fixture's local day. Neither page advances past the end of that day.
const MOCK_OLDEST_EVENT_MINUTES = 10 * 60;
// The mock's clock reads this many minutes past midnight, which keeps its oldest event on the same day.
const MOCK_CLOCK_MINUTES = MOCK_OLDEST_EVENT_MINUTES + 2 * 60;
const pinnedClock = (seededAt) => `(() => {
  const Real = Date;
  const day = new Real(${js(seededAt)});
  const end = new Real(day.getFullYear(), day.getMonth(), day.getDate() + 1).getTime() - 1;
  const start = Real.now();
  const base = location.protocol === "file:" ? day.setHours(0, ${MOCK_CLOCK_MINUTES}, 0, 0) : Math.max(start, day.getTime());
  const now = () => Math.min(base + (Real.now() - start), end);
  globalThis.Date = class extends Real {
    constructor(...args) { super(...(args.length ? args : [now()])); }
    static now() { return now(); }
  };
})()`;

let failure;
try {
  await session.start();
  let pinnedMock = null;
  for (const [width, height] of LAYOUTS) {
    for (const scheme of SCHEMES) {
      const fixtureDirectory = join(directory, "fixture-" + width + "-" + scheme);
      await mkdir(fixtureDirectory);
      const started = await startFixture(resolve(binary), fixtureDirectory, ["--timeline-days"]);
      try {
        assert.equal(new Date().toDateString(), new Date(started.fixture.dates.start).toDateString(),
          "The fixture's seeding crossed local midnight; run again");
        if (pinnedMock !== null) await cdp("Page.removeScriptToEvaluateOnNewDocument", { identifier: pinnedMock });
        ({ identifier: pinnedMock } = await cdp("Page.addScriptToEvaluateOnNewDocument", { source: pinnedClock(started.fixture.dates.start) }));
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
          await phoneShot("needs");
          // The mock's timeline lists an unreadable project beside the events, so the fixture has one too.
          const unreadableAtlas = started.fixture.projects.ATL2;
          await withParkedProjects([unreadableAtlas], async () => {
            await navigate(base + "?view=timeline");
            await ready(TIMELINE);
            await ready("#view .timeline-read-errors .readerr");
            await phoneShot("timeline");
          });
          await cdp("Browser.grantPermissions", { origin: new URL(base).origin, permissions: ["clipboardReadWrite", "clipboardSanitizedWrite"] });
          await navigate(base + "?" + new URLSearchParams({ project: started.fixture.projects.HRB }));
          await ready("#view .project-empty");
          await clickByName("button", "Copy import command");
          await contents(TOAST, "Copied: ori project import SNAPSHOT");
          await session.checkToastPaint();
          await phoneShot("toast-copy-import");
          await navigate(base + "?" + new URLSearchParams({ project: started.fixture.projects.BCN, tab: "tasks" }));
          await ready("#view aside.rail .timeline-mini");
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
          await portalShot("project-tasks", PHONE[0], scheme);
          const project = started.fixture.projects.BCN;
          await navigate(base + "?" + new URLSearchParams({ project, tproject: project, task: started.fixture.ids.BCN.root }));
          await ready(TASK + " .task-work");
          await portalShot("task-work", PHONE[0], scheme);
          for (const [dtab, selector] of [["files", ".file-row"], ["timeline", ".timeline-event"]]) {
            await navigate(base + "?" + new URLSearchParams({ project, tproject: project, task: dtab === "timeline" ? started.fixture.ids.BCN.spec : started.fixture.ids.BCN.root, dtab }));
            await ready(TASK + " " + selector);
            await portalShot("task-" + dtab, PHONE[0], scheme);
          }
          await navigate(base + "?view=tasks");
          await ready("#view [role=treeitem]");
          await portalShot("workspace-tasks", PHONE[0], scheme);
          await navigate(base + "?view=tasks");
          await ready("#view [role=treeitem]");
          await click(GROUP_TOGGLE);
          await wait(() => evaluate("Boolean(" + query(GROUP_COLLAPSED) + ")"), "The first group collapses");
          await portalShot("workspace-tasks-collapsed", PHONE[0], scheme);
          await click(GROUP_TOGGLE);
          for (const [name, params, selector] of [
            ["project-decisions", { project, tab: "decisions" }, ".dcard"],
            ["project-timeline", { project, tab: "timeline" }, ".timeline-event"],
            ["project-files", { project, tab: "files" }, ".file-row"],
          ]) {
            await navigate(base + "?" + new URLSearchParams(params));
            await ready("#view " + selector);
            await portalShot(name, PHONE[0], scheme);
          }
          // The mock lists an unreadable project in the decisions states, so the fixture has one too.
          const unreadable = started.fixture.projects.ATL2;
          await withParkedProjects([unreadable], async () => {
            for (const [name, params, selector] of [
              ["decisions-open", { view: "decisions" }, ".dcard"],
              ["decisions-answered", { view: "decisions", scope: "answered" }, ".answer-line .ans"],
              ["workspace-flows", { view: "flows" }, ".qrow"],
              ["workspace-projects", { view: "projects" }, ".workspace-project-row"],
              ["timeline-range", { view: "timeline", period: "custom" }, ".timeline-range"],
            ]) {
              await navigate(base + "?" + new URLSearchParams(params));
              await ready("#view " + selector);
              await portalShot(name, PHONE[0], scheme);
            }
            await navigate(base + "?" + new URLSearchParams({ view: "decisions", scope: "answered" }));
            await click("#view [data-focus^='decision-reopen:']");
            await ready("#view [data-reopen-review]");
            await portalShot("decision-reopen-review", PHONE[0], scheme);
          });
        }
        await layout(width, height, scheme);
        await desktop(started.fixture, width, scheme);
        if (width === LAYOUTS[0][0]) {
          await layout(...PHONE, scheme);
          await navigate("http://127.0.0.1:" + started.fixture.port + "/");
          await ready(NEEDS);
          await click(".top .browse");
          await ready("#sidebar[data-sheet]");
          await portalShot("sheet", PHONE[0], scheme);
          await bulkCaptures(PHONE[0], scheme, started.fixture);
          await layout(width, height, scheme);
        }
        await bulkCaptures(width, scheme, started.fixture);
      } finally {
        await started.stop();
      }
    }
  }
  const emptyHome = join(directory, "empty-home");
  await mkdir(emptyHome);
  const { daemon: emptyDaemon, base: emptyBase } = await startDaemon({ binary: resolve(binary), home: emptyHome, port: "0",
    extraArguments: [], wait, name: "Empty" });
  try {
    for (const [width, height] of [...LAYOUTS, PHONE]) {
      for (const scheme of SCHEMES) {
        await layout(width, height, scheme);
        await navigate(emptyBase);
        await ready("#view .empty-workspace");
        await portalShot("empty-workspace", width, scheme);
      }
    }
    const calmProject = join(directory, "HRB-calm");
    await registerProject(adminApi(new URL(emptyBase).port), calmProject, "HRB");
    const unreadable = join(directory, "legacy-sync");
    await registerProject(adminApi(new URL(emptyBase).port), unreadable, "LSY");
    for (const [width, height] of [...LAYOUTS, PHONE]) {
      for (const scheme of SCHEMES) {
        await layout(width, height, scheme);
        await withParkedProjects([unreadable], async () => {
          await navigate(emptyBase);
          await ready("#view .queue .needs-read-errors .readerr");
          await portalShot("calm-unreadable", width, scheme);
        });
        await navigate(emptyBase);
        await ready("#view [data-calm]");
        await portalShot("calm", width, scheme);
      }
    }
    const api = adminApi(new URL(emptyBase).port);
    const beacon = join(directory, "beacon");
    await registerProject(api, beacon, "BCN");
    const project = join(directory, "ori-core");
    await registerProject(api, project, "ORI");
    const { id: parent } = await api("task_add", { project, type: "task",
      title: "Unify Web Portal & TUI interaction model", author: OWNER });
    const { id: needed } = await api("task_add", { project, parent, type: "decision",
      title: "Default timeline view: include or exclude top-level task Logs?",
      desc: "Ori's timeline currently excludes `log` events by default unless explicitly toggled, keeping high-signal status/decision changes clean.",
      options: ["Keep Logs opt-in via filter chip (matches CLI & MCP default)", "Show Logs by default and add a 'Hide logs' toggle"],
      author: { kind: "agent", agent: "design-agent", session: "ux-02" } });
    const { id: verify } = await api("task_add", { project: beacon, type: "task",
      title: "Verify v2.4 release evidence & retry timeout handling", author: OWNER });
    const { id: leading } = await api("task_add", { project: beacon, parent: verify, type: "decision", title: "Which release verification report should ship with v2.4?",
      desc: "The full chaos benchmark report is 18 pages including raw histogram tables. The executive summary covers every release gate in 2 pages with links to the raw SHA-256 artifacts.",
      options: ["Ship Executive Summary + artifact hashes", "Ship Full 18-page benchmark report",
        "Ship Summary now and publish Full report to docs portal"], author: { kind: "agent", agent: "reviewer", session: "rel-17" } });
    // The mock lists an unreadable project in these states, so the fixture has one too.
    await withParkedProjects([unreadable], async () => {
      for (const [width, height] of [...LAYOUTS, PHONE]) {
        for (const scheme of SCHEMES) {
          await layout(width, height, scheme);
          await navigate(emptyBase + "?view=decisions");
          await ready("#view " + card(leading));
          await portalShot("decisions-matched", width, scheme);
          await navigate(emptyBase);
          const decision = "#view " + card(needed);
          await click(decision + " [data-option='1']");
          await ready(decision + " .confirm button[type=submit]:enabled");
          await evaluate("window.scrollTo(0,0)");
          await capture(`needs-selected-${width}-${scheme}-portal.png`);
          await measurePortal("needs-selected", width, scheme);
          await measureFocus("needs-selected", width, scheme);
          await click(decision + " button[type=submit]");
          await contents(decision, "Dismiss card");
          await click(TOAST + " .toast-close");
          await evaluate("window.scrollTo(0,0)");
          await portalShot("needs-kept", width, scheme);
          await api("task_reopen", { project, task: needed, author: OWNER });
        }
      }
    });
  } finally {
    await stopProcess(emptyDaemon, "SIGINT");
  }
  for (const [width, height] of [...LAYOUTS, PHONE]) {
    for (const scheme of SCHEMES) {
      await layout(width, height, scheme);
      await reference(width, scheme);
      await bulkCaptures(width, scheme, null);
      verifyInventory(width, scheme);
    }
  }
  await checkTerminalInspector();
  await reviewIndex();
  console.log(`Captured ${captures.size} images in ${output}`);
  assert.deepEqual(session.errors, []);
  assert.deepEqual(problems, [], js(problems, null, 1));
} catch (error) {
  failure = error;
  throw error;
} finally {
  await finishSuite(session, failure, [() => rm(directory, { recursive: true, force: true, maxRetries: 4 })]);
}
