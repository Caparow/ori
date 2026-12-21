import assert from "node:assert/strict";
import { mkdtemp, realpath, rm } from "node:fs/promises";
import { tmpdir } from "node:os";
import { join, resolve } from "node:path";
import { adminApi, readRequest, ownerWrites, portalSession, startFixture } from "./support/portal.mjs";

const binary = resolve(process.argv[2] || "./result/bin/ori");
const directory = await realpath(await mkdtemp(join(tmpdir(), "ori-admin-rails-")));
const session = portalSession(directory);
const { evaluate, wait, navigate, rects, forEachLayout, checkScreen, previewsActivate, captureRequests } = session;
const js = JSON.stringify;
const OWNER = Object.freeze({ kind: "owner" });
const BUDGET = Object.freeze({ finished: 3, open: 1, cap: 8 });
const WIDTH_TOLERANCE = 1;
const RAIL_BREAKPOINT = 1100;
const RAIL_WIDTH = 320;
const RAIL = "#view aside.rail";
const RECENT = RAIL + ' [aria-label="Recent changes"]';
const RECENT_ROWS = RECENT + " [data-component=recent-list] .timeline-mini";
const FLOWS = RAIL + ' [aria-label="Flows"]';
const FLOW_ROWS = FLOWS + " .qrow";
const WAITING = RAIL + " .project-waiting";
const TASK = 'dialog#modal[open] [data-dialog="task"]';
const DECISION = 'dialog#modal[open] [data-dialog="decision"]';
const PANEL = " [data-component=timeline-panel]";
const PROJECT_TIMELINE = '#view [role=tabpanel][data-tab=timeline]' + PANEL;
const TASK_TIMELINE = TASK + '[data-tab=timeline]' + PANEL;

const query = (selector) => "document.querySelector(" + js(selector) + ")";
const ready = (selector) => wait(() => evaluate("Boolean(" + query(selector) + "?.checkVisibility())"), selector);
const text = (selector) => evaluate(query(selector) + ".textContent");
const click = (selector) => evaluate(query(selector) + ".click()");
const values = (selector, key) => evaluate(
  "[...document.querySelectorAll(" + js(selector) + ")].map(e=>e.dataset[" + js(key) + "])");
const row = (rows, id) => rows + "[data-task-id=" + js(id) + "]";
const url = (base, params) => base + "?" + new URLSearchParams(params);

async function activate(selector, target, params, fixture) {
  await click(selector);
  await ready(target);
  const route = await evaluate("Object.fromEntries(new URL(location.href).searchParams)");
  for (const [key, value] of Object.entries(params)) assert.equal(route[key], value, key);
  await checkScreen(fixture.known);
}

async function requireElement(selector) {
  assert(await evaluate("Boolean(" + query(selector) + ")"), "Missing element " + selector);
}

async function style(selector, property, pseudo = null) {
  await requireElement(selector);
  return evaluate("getComputedStyle(" + query(selector) + "," + js(pseudo) + ")." + property);
}

async function budget(selector, expected, scheme) {
  const meter = selector + ' .meter[data-size="mini"]';
  const guide = scheme === "light" ? "rgb(200, 208, 218)" : "rgb(52, 65, 84)";
  assert.equal(await style(meter, "borderTopColor"), guide, ".meter border uses --guide in " + scheme);
  assert.equal(await style(selector + " .budget-due", "whiteSpace"), "nowrap", ".budget-due does not wrap");
  assert.equal(await text(selector + " .budget-text"), expected);
  const [{ width }] = await rects(meter);
  const [{ width: finished }] = await rects(meter + " .done");
  const [{ width: open }] = await rects(meter + " .open");
  assert(width > 0, "The budget meter is visible");
  assert(Math.abs(finished - width * BUDGET.finished / BUDGET.cap) <= WIDTH_TOLERANCE, "Finished segment width");
  assert(Math.abs(open - width * BUDGET.open / BUDGET.cap) <= WIDTH_TOLERANCE, "In-progress segment width");
  assert.match(await evaluate("getComputedStyle(" + query(meter + " .open") + ").backgroundImage"), /repeating-linear-gradient/);
}

async function domHelpers() {
  const result = await evaluate(`(async()=>{
    const {ico,inputWithClear,copyText}=await import("/admin/dom.js");
    const svg=ico("search","extra");
    const dots=ico("more");
    let bad=false;
    try{ico("missing");}catch(e){bad=e instanceof RangeError;}
    const input=document.createElement("input");
    input.setAttribute("aria-label","Filter tasks");
    input.value="alpha";
    let cleared=0;
    const {wrap,clear,sync}=inputWithClear(input,()=>cleared++,{searchIcon:true,extraClass:"demo"});
    const beforeClear={hasValue:wrap.classList.contains("has-value"),hasIco:wrap.classList.contains("has-ico"),
      clearHidden:clear.hidden,clearLabel:clear.getAttribute("aria-label")};
    clear.click();
    const afterClear={value:input.value,cleared,hasValue:wrap.classList.contains("has-value"),clearHidden:clear.hidden};
    input.value="beta";
    sync();
    const afterSync={hasValue:wrap.classList.contains("has-value"),clearHidden:clear.hidden};
    const toasts=[];
    const ok=await copyText({navigator:{clipboard:{writeText:async()=>{}}}},"cmd",(m)=>toasts.push(m));
    const fail=await copyText({navigator:{clipboard:{writeText:async()=>{throw new Error("denied");}}}},"cmd",(m)=>toasts.push(m));
    return {
      ns:svg.namespaceURI,cls:svg.getAttribute("class"),w:svg.getAttribute("width"),h:svg.getAttribute("height"),
      sw:svg.getAttribute("stroke-width"),hidden:svg.getAttribute("aria-hidden"),shapes:svg.childNodes.length,
      dotsFill:dots.firstChild.getAttribute("fill"),bad,beforeClear,afterClear,afterSync,
      ok,fail,okToast:toasts[0],failCode:toasts[1].querySelector(".copy-by-hand")?.textContent,
    };
  })()`);
  assert.deepEqual(result, {
    ns: "http://www.w3.org/2000/svg", cls: "ico extra", w: "14", h: "14", sw: "1.5", hidden: "true", shapes: 2,
    dotsFill: "currentColor", bad: true,
    beforeClear: { hasValue: true, hasIco: true, clearHidden: false, clearLabel: "Clear Filter tasks" },
    afterClear: { value: "", cleared: 1, hasValue: false, clearHidden: true },
    afterSync: { hasValue: true, clearHidden: false },
    ok: true, fail: false, okToast: "Copied: cmd", failCode: "cmd",
  });
}

async function projectPrimitives(root, scheme) {
  const tab = "#view .project-tabs [role=tab][aria-selected=true]";
  assert.notEqual(await style(tab, "boxShadow"), "none", "Active project tab shadow resolves in " + scheme);
  const task = row("#view [role=treeitem]", root);
  await ready(task);
  const accentSoft = scheme === "light" ? "rgb(230, 240, 248)" : "rgb(23, 43, 62)";
  assert.equal(await style(task + " .who", "backgroundColor"), accentSoft, ".who uses --accent-soft in " + scheme);
}

async function agentMarker(cards) {
  assert.equal(await style(cards + " .actor.agent", "borderRadius", "::before"),
    "1.5px", "Agent actor marker uses --r-diamond");
}

async function designPrimitives(scheme) {
  const ink = scheme === "light" ? "rgb(20, 27, 36)" : "rgb(233, 238, 244)";
  assert.notEqual(await style("#view .panel", "boxShadow"), "none", "Panel shadow resolves in " + scheme);
  await requireElement("#view");
  const styles = await evaluate(`(()=>{
    const btn=document.createElement('button');
    btn.type='button';
    btn.className='btn primary';
    btn.setAttribute('aria-busy','true');
    btn.setAttribute('aria-disabled','true');
    btn.textContent='Saving';
    document.querySelector('#view').append(btn);
    try{
      const b=getComputedStyle(btn), spin=getComputedStyle(btn,'::before');
      return {
        busyCursor:b.cursor,
        busyBg:b.backgroundColor,
        spinnerWidth:spin.width,
        spinnerRadius:spin.borderRadius,
      };
    }finally{btn.remove();}
  })()`);
  assert.equal(styles.busyCursor, "progress", "Busy button uses progress cursor");
  assert.equal(styles.busyBg, ink, "Busy primary button keeps --ink fill in " + scheme);
  assert.equal(styles.spinnerWidth, "12px", "Busy button renders 12px spinner");
  assert.equal(styles.spinnerRadius, "999px", "Busy button spinner is circular");
}

async function textOnlyBudgets(expected) {
  for (const [id, label] of expected) {
    const selector = row(FLOW_ROWS, id);
    assert.equal(await text(selector + " .ctx"), label);
    assert.equal(await evaluate("Boolean(" + query(selector + " .meter") + ")"), false, id);
  }
  const [dated] = expected[1];
  assert.equal(await style(row(FLOW_ROWS, dated) + " .budget-due", "whiteSpace"), "nowrap",
    "Uncapped budget due date does not wrap");
  assert.doesNotMatch(await text(FLOWS), /null/);
  assert.equal(await evaluate("document.querySelectorAll(" + js(FLOWS + ' [style*="NaN"]') + ").length"), 0);
}

async function projectFlowGeometry(budgetIds) {
  const styles = await evaluate(`[...document.querySelectorAll(${js(FLOW_ROWS)})].map((row)=>{
    const box=getComputedStyle(row), title=getComputedStyle(row.querySelector('.t')),
      ctx=getComputedStyle(row.querySelector('.ctx'));
    return { id:row.dataset.taskId, padding:box.padding, borderTop:box.borderTopWidth,
      borderBottom:box.borderBottomWidth, titleSize:title.fontSize, contextWrap:ctx.whiteSpace,
      contextOverflow:ctx.overflow, contextEllipsis:ctx.textOverflow };
  })`);
  for (const style of styles) {
    const wrap = budgetIds.includes(style.id);
    assert.deepEqual(style, { id: style.id, padding: "8px 6px", borderTop: "0px", borderBottom: "0px",
      titleSize: "13px", contextWrap: wrap ? "normal" : "nowrap",
      contextOverflow: wrap ? "visible" : "hidden", contextEllipsis: "ellipsis" });
  }
}

async function railLayout(width) {
  const [rail] = await rects(RAIL);
  const [main] = await rects("#view .cols > :first-child");
  if (width > RAIL_BREAKPOINT) {
    assert.equal(rail.width, RAIL_WIDTH);
    assert(rail.left >= main.right && rail.top === main.top, "The rail sits beside the main column");
  } else {
    assert(rail.top >= main.bottom && rail.left === main.left, "The rail sits below the main column");
  }
}

async function recentStatusRow(base, fixture) {
  const statusRow = RECENT_ROWS + '[data-event-type="status"][data-task-id=' + js(fixture.ids.ATL2.root) + "]";
  await navigate(base);
  await ready(statusRow);
  const info = await evaluate(`(()=>{
    const row=document.querySelector(${js(statusRow)});
    const box=row.lastElementChild;
    const actor=box.querySelector('.actor'), id=box.querySelector('.id'), trans=box.querySelector('.timeline-transition');
    const chips=[...trans.querySelectorAll('[data-status]')];
    const [before,after]=chips;
    const arrow=trans.querySelector('[aria-hidden=true]');
    return {
      actorBeforeId:Boolean(actor.compareDocumentPosition(id)&Node.DOCUMENT_POSITION_FOLLOWING),
      idBeforeChips:Boolean(id.compareDocumentPosition(trans)&Node.DOCUMENT_POSITION_FOLLOWING),
      idText:id.textContent,
      chips:chips.map((c)=>c.dataset.status),
      arrow:arrow.innerText,
      spoken:trans.querySelector(".sr").textContent,
      aligned:[before,arrow,after].every((e)=>Math.abs(e.getBoundingClientRect().top+
        e.getBoundingClientRect().height/2-before.getBoundingClientRect().top-before.getBoundingClientRect().height/2)<1),
      fits:box.scrollWidth<=box.clientWidth,
      createdHeight:getComputedStyle(document.querySelector(${js(RECENT_ROWS + '[data-event-type="created"] time')})).lineHeight,
      timeLineHeight:getComputedStyle(row.querySelector('time')).lineHeight,
    };
  })()`);
  assert.equal(info.actorBeforeId, true, "Actor precedes task ID in Recent changes status row");
  assert.equal(info.idBeforeChips, true, "Task ID precedes status chips in Recent changes status row");
  assert.equal(info.idText, fixture.ids.ATL2.root);
  assert.deepEqual(info.chips, ["planned", "blocked"]);
  assert.equal(info.arrow, "→");
  assert.equal(info.spoken, " to ");
  assert(info.fits && info.aligned, "Both chips and the arrow fit together on one line");
  const sentence = "You changed " + fixture.ids.ATL2.root + " from Planned to Blocked";
  await wait(async () => (await session.cdp("Accessibility.getFullAXTree")).nodes.some((n) =>
    !n.ignored && n.role.value === "link" && n.name?.value.includes(sentence)), sentence);
  assert.equal(info.timeLineHeight, "20px");
  assert.equal(info.createdHeight, "22px", "Non-status rows retain their original line height");
}

async function eventSentences() {
  const verbs = { created: "created", archive: "archived", branch_archive: "archived", reopen: "restored",
    branch_reopen: "restored", move: "moved", note: "added a note to" };
  const sentences = await evaluate(`(async()=>{
    const {eventRow}=await import("/admin/timeline.js");
    const vocabulary=await import("/admin/vocabulary.js");
    const ui={vocabulary,projects:{name:()=>"P"},router:{route:()=>({project:null}),href:()=>"/"}};
    const full=eventRow(ui,{type:"status",author:{kind:"owner"},task_type:"task",task_id:"ATL-T-1",
      previous_status:"planned",new_status:"blocked",project:"P"},{mini:false});
    const transition=full.querySelector(".timeline-transition");
    return [[...transition.childNodes].map(n=>n.textContent),... ${js(["status", ...Object.keys(verbs)])}.map(type=>{
      const row=eventRow(ui,{type,author:{kind:"owner"},task_type:"task",task_id:"ATL-T-1",
        previous_status:null,new_status:"blocked",text:"Note"},{mini:true});
      const line=row.lastElementChild;
      for(const e of line.querySelectorAll('[aria-hidden=true],.timeline-event-body'))e.remove();
      return line.textContent.replace(/\\s+/g," ").trim();
    })];
  })()`);
  assert.deepEqual(sentences, [["Planned", "→", " to ", "Blocked"], "You changed ATL-T-1 to Blocked",
    ...Object.values(verbs).map((verb) => "You " + verb + " ATL-T-1")]);
}

async function needsRails(base, api, fixture, expected, uncapped, width, scheme) {
  const { projects: { BCN: project }, ids: { BCN: ids } } = fixture;
  const { recent } = await api("project_status", { all: true, limit: 100 });
  const { items } = await api("flow_list", { all: true });
  const active = items.filter(({ state }) => state !== "closed");
  const selector = row(FLOW_ROWS, ids.root);
  await navigate(base);
  await ready(selector);
  const events = await values(RECENT_ROWS, "eventId");
  assert.equal(events.length, 6);
  assert.deepEqual(events, recent.slice(0, 6).map(({ event_id }) => event_id));
  assert.deepEqual(await values(FLOW_ROWS, "taskId"), active.filter(({ budget }) => budget !== null).map(({ task_id }) => task_id));
  assert.equal(await text(FLOWS + " h3 small"), active.length + " active All flows");
  await budget(selector, expected, scheme);
  await designPrimitives(scheme);
  await textOnlyBudgets(uncapped);
  await railLayout(width);
  await agentMarker("#view [data-group=decisions] .dcard");
  await checkScreen(fixture.known);
  await previewsActivate();
  await ready(selector);
  await activate(selector, TASK + '[data-tab=flow][data-task=' + js(ids.root) + ']',
    { tproject: project, task: ids.root, dtab: "flow" }, fixture);
  await navigate(base);
  const link = RECENT + " h3 a";
  await ready(link);
  assert.equal(await text(link), "Timeline");
  await activate(link, "#view [data-view=timeline] .timeline-event", { view: "timeline" }, fixture);
}

async function projectRails(base, api, fixture, expected, uncapped, width, scheme) {
  const { projects: { BCN: project }, ids: { BCN: ids } } = fixture;
  const address = url(base, { project });
  const { recent, decisions_open: decisions, counts } = await api("project_status", { project });
  const { items } = await api("flow_list", { project });
  const active = items.filter(({ state }) => state !== "closed");
  const selector = row(FLOW_ROWS, ids.root);
  await navigate(address);
  await ready(selector);
  const events = await values(RECENT_ROWS, "eventId");
  assert.equal(events.length, 5);
  assert.deepEqual(events, recent.slice(0, 5).map(({ event_id }) => event_id));
  assert.deepEqual(await values(FLOW_ROWS, "taskId"), active.map(({ task_id }) => task_id));
  assert.equal(await text(FLOWS + " h3 small"), String(active.length));
  assert.deepEqual(await values(FLOW_ROWS + ":has(.meter)", "taskId"), [ids.root]);
  assert.equal(await text(row(FLOW_ROWS, ids.wait_child) + " .ctx"), "Waiting for " + ids.wait_key);
  assert.equal(await text(row(FLOW_ROWS, ids.paused) + " .ctx"), "Pier sections 1-4 surveyed.");
  await budget(selector, expected, scheme);
  await designPrimitives(scheme);
  await projectPrimitives(ids.root, scheme);
  await textOnlyBudgets(uncapped);
  await projectFlowGeometry([ids.root, ...uncapped.map(([id]) => id)]);
  assert.deepEqual(await values(WAITING + " .qrow", "taskId"), decisions.slice(0, 5).map(({ id }) => id));
  assert.equal(await text(WAITING + " h3 small"), String(counts.open_decisions));
  assert.equal(await text(WAITING + " .project-waiting-more"),
    "Show " + (counts.open_decisions - 5) + " more in Decisions");
  await railLayout(width);
  await checkScreen(fixture.known);
  await previewsActivate();
  for (const id of [ids.root, ids.wait_child, ids.paused]) {
    await ready(row(FLOW_ROWS, id));
    await activate(row(FLOW_ROWS, id), TASK + '[data-tab=flow][data-task=' + js(id) + ']',
      { tproject: project, task: id, dtab: "flow" }, fixture);
    await navigate(address);
  }
  const [{ id }] = decisions;
  const decision = row(WAITING + " .qrow", id);
  await ready(decision);
  await activate(decision, DECISION + "[data-decision=" + js(id) + "]", { tproject: project, decision: id }, fixture);
  await navigate(address);
  const link = RECENT + " h3 a";
  await ready(link);
  assert.equal(await text(link), "Timeline");
  const requests = await captureRequests(async () => {
    await activate(link, PROJECT_TIMELINE + " .timeline-event", { project, tab: "timeline" }, fixture);
    await ready("#project-tab-decisions .tabcount");
  });
  await wait(() => evaluate('document.activeElement?.id === "project-tab-timeline"'),
    "Project rail Timeline link focuses the Timeline tab");
  const timelines = requests.filter(({ url }) => new URL(url).pathname === "/api/ActivityService/timeline")
    .map(({ postData }) => readRequest(postData));
  assert.deepEqual(timelines, [{ project, limit: 50 }], "Opening the project Timeline loads one page");

  await navigate(address);
  const more = WAITING + " .project-waiting-more";
  await ready(more);
  await evaluate(query(more) + ".focus()");
  await activate(more, "#view [role=tabpanel][data-tab=decisions] .dcard", { project, tab: "decisions" }, fixture);
  await ready("#project-tab-decisions .tabcount");
  await agentMarker("#view [role=tabpanel][data-tab=decisions] .dcard");
  await wait(() => evaluate('document.activeElement?.id === "project-tab-decisions"'),
    "Capped rail link focuses the Decisions tab");

  await navigate(url(base, { project: fixture.projects.ATL2 }));
  await ready(FLOWS + " p");
  assert.equal(await text(FLOWS + " p"), "No active flows.");
  assert.equal(await text(FLOWS + " h3 small"), "0");
  assert.deepEqual(await values(FLOW_ROWS, "taskId"), []);
  assert.equal(await evaluate("document.querySelector(" + js(WAITING + " .project-waiting-more") + ") === null"), true);
}

async function seedTextOnlyBudgets(api, project, deadline) {
  const ids = [];
  for (const [title, budget] of [
    ["Flow with no round cap", {}],
    ["Flow with a deadline and no cap", { deadline }],
    ["Flow with cap zero", { cap: 0 }],
  ]) {
    const { id: task } = await api("task_add", { project, type: "task", title, author: OWNER });
    await api("flow_start", { project, task, author: OWNER });
    await api("flow_budget_adopt", { project, task, used: 0, author: OWNER, ...budget });
    ids.push(task);
  }
  return ids;
}

async function liveTimeline(base, api, fixture, params, panel, task, marker) {
  const project = fixture.projects.BCN;
  await navigate(url(base, { project, ...params }));
  await ready(panel + " .timeline-event");
  await evaluate("window.m6Timeline = " + query(panel));
  const since = new Date().toISOString();
  await api("task_note", { project, task, text: marker, author: OWNER });
  const { items } = await api("timeline", { project, task, event: ["note"] });
  const event = items.find(({ text }) => text === marker);
  assert(event, marker);
  const appended = panel + " .timeline-event[data-event-id=" + js(event.event_id) + "]";
  await ready(appended);
  assert((await text(appended + " .timeline-event-body")).includes(marker));
  assert(await evaluate("window.m6Timeline === " + query(panel)), "The open panel remained mounted");
  await ownerWrites(api, project, since);
  await checkScreen({ ...fixture.known, eventIds: [...fixture.known.eventIds, event.event_id] });
  await previewsActivate();
}

let seeded;
try {
  seeded = await startFixture(binary, directory, []);
  const { fixture } = seeded;
  const api = adminApi(fixture.port);
  const base = "http://127.0.0.1:" + fixture.port + "/";
  const { projects: { BCN: project }, ids: { BCN: ids } } = fixture;
  await session.start();
  await forEachLayout(() => recentStatusRow(base, fixture), { phone: true });
  await eventSentences();
  await domHelpers();
  const [uncapped, dated, zero] = await seedTextOnlyBudgets(api, project, fixture.dates.deadline);
  await forEachLayout(async ({ width, scheme }) => {
    const date = await evaluate("new Date(" + js(fixture.dates.deadline) +
      ").toLocaleDateString(undefined, { day: 'numeric', month: 'short' })");
    const expected = BUDGET.finished + " of " + BUDGET.cap + " rounds, " + BUDGET.open + " in progress, due " + date;
    const textOnly = [[uncapped, "0 rounds"], [dated, "0 rounds, due " + date], [zero, "0 of 0 rounds"]];
    await needsRails(base, api, fixture, expected, textOnly, width, scheme);
    await projectRails(base, api, fixture, expected, textOnly, width, scheme);
    const zeroFlow = TASK + '[data-tab=flow][data-task=' + js(zero) + '] .task-flow';
    await navigate(url(base, { project, tproject: project, task: zero, dtab: "flow" }));
    await ready(zeroFlow);
    assert.notEqual(await style("dialog#modal[open]", "boxShadow"),
      "none", "Modal shadow resolves in " + scheme);
    assert.match(await text(zeroFlow), /0 of 0 rounds used/);
    assert.doesNotMatch(await text(zeroFlow), /NaN|No round limit\./);
    assert.equal(await evaluate(query(zeroFlow + ' .meter, ' + zeroFlow + ' [style*="NaN"]') + " === null"), true);
    await liveTimeline(base, api, fixture, { tab: "timeline" }, PROJECT_TIMELINE, ids.root,
      "Project timeline note at " + width + " in " + scheme);
    await liveTimeline(base, api, fixture, { tab: "timeline", tproject: project, task: ids.root, dtab: "timeline" },
      TASK_TIMELINE, ids.pass_child, "Descendant timeline note at " + width + " in " + scheme);
    assert.deepEqual(session.errors, []);
  }, { phone: false });
  console.log("Verified rail rows, counts, budget meters, activation and live Timeline tabs.");
} finally {
  try {
    await session.close();
  } finally {
    try {
      await seeded?.stop();
    } finally {
      await rm(directory, { recursive: true, force: true, maxRetries: 4 });
    }
  }
}
