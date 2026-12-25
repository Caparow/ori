import assert from "node:assert/strict";
import { mkdtemp, realpath, rm } from "node:fs/promises";
import { tmpdir } from "node:os";
import { join, resolve } from "node:path";
import { RAIL_GAP, RAIL_NARROW_COLUMN, RAIL_NARROW_GAP, RAIL_NARROW_WIDTH, RAIL_STACK_WIDTH, rootTokenPx } from "./support/design.mjs";
import { adminApi, readRequest, ownerWrites, portalSession, startFixture } from "./support/portal.mjs";

const binary = resolve(process.argv[2] || "./result/bin/ori");
const directory = await realpath(await mkdtemp(join(tmpdir(), "ori-admin-rails-")));
const session = portalSession(directory);
const { evaluate, wait, navigate, rects, forEachLayout, checkScreen, previewsActivate, captureRequests } = session;
const js = JSON.stringify;
const OWNER = Object.freeze({ kind: "owner" });
const BUDGET = Object.freeze({ finished: 3, open: 1, cap: 8 });
const WIDTH_TOLERANCE = 1;
const RAIL = "#view aside.rail";
const RECENT = RAIL + ' [aria-label="Recent changes"]';
const RECENT_ROWS = RECENT + " [data-component=recent-list] .timeline-mini";
const FLOWS = RAIL + ' [aria-label="Flows"]';
const FLOW_ROWS = FLOWS + " .rail-budget";
const DECISIONS = "#project-tab-decisions";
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
  assert.equal(await text(selector + " .budget-text"), "4/8 rounds");
  const title = await evaluate(query(selector + " .budget-text") + ".title");
  assert(title.includes("3 of 8 rounds used, 1 in progress") && title.includes(expected), title);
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
    const {ico,inputWithClear,copyText,budgetMeter}=await import("/admin/dom.js");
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
      warnings:[79,80,81].map(used=>budgetMeter({used,cap:100,open:1,deadline:null},null,{size:"mini"}).meter.dataset.warn),
      ns:svg.namespaceURI,cls:svg.getAttribute("class"),w:svg.getAttribute("width"),h:svg.getAttribute("height"),
      sw:svg.getAttribute("stroke-width"),hidden:svg.getAttribute("aria-hidden"),shapes:svg.childNodes.length,
      dotsFill:dots.firstChild.getAttribute("fill"),bad,beforeClear,afterClear,afterSync,
      ok,fail,okToast:toasts[0],failCode:toasts[1].querySelector(".copy-by-hand")?.textContent,
    };
  })()`);
  assert.deepEqual(result, {
    warnings: ["false", "true", "true"],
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
  assert.equal(await style(tab, "borderBottomWidth"), "2px", "Active project tab underline in " + scheme);
  const task = row("#view [role=treeitem]", root);
  await ready(task);
  const accentSoft = scheme === "light" ? "rgb(231, 241, 255)" : "rgb(22, 41, 61)";
  assert.equal(await style(task + " .who", "backgroundColor"), accentSoft, ".who uses --accent-soft in " + scheme);
}

async function agentMarker(cards) {
  assert.equal(await style(cards + " .actor.agent", "borderRadius", "::before"),
    "1.5px", "Agent actor marker uses --r-diamond");
}

async function designPrimitives(scheme) {
  const ink = scheme === "light" ? "rgb(17, 24, 35)" : "rgb(234, 240, 247)";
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
    assert.equal(await text(selector + " .budget-text"), label);
    assert.equal(await evaluate("Boolean(" + query(selector + " .meter") + ")"), false, id);
  }
  const [dated] = expected[1];
  assert.match(await evaluate(query(row(FLOW_ROWS, dated) + " .budget-text") + ".title"), /No round limit\. Deadline/);
  assert.doesNotMatch(await text(FLOWS), /null/);
  assert.equal(await evaluate("document.querySelectorAll(" + js(FLOWS + ' [style*="NaN"]') + ").length"), 0);
}

async function projectFlowGeometry() {
  const rows = await evaluate(`[...document.querySelectorAll(${js(FLOW_ROWS)})].map(row=>{
    const meta=row.querySelector('.rail-meta'), meter=meta.querySelector('.meter');
    return {title:getComputedStyle(row.querySelector('.t')).fontSize,
      fits:meta.scrollWidth<=meta.clientWidth && row.scrollWidth<=row.clientWidth,
      full:!meter||meter.clientWidth>=meta.clientWidth-2};
  })`);
  for (const row of rows) assert.deepEqual(row, { title: "13px", fits: true, full: true });
}

async function railLayout(width) {
  const [rail] = await rects(RAIL);
  const [main] = await rects("#view .cols > :first-child");
  if (width > RAIL_STACK_WIDTH) {
    const wide = width > RAIL_NARROW_WIDTH;
    assert.equal(rail.width, wide ? await evaluate(rootTokenPx("--rail")) : RAIL_NARROW_COLUMN);
    assert(rail.left - main.right === (wide ? RAIL_GAP : RAIL_NARROW_GAP) && rail.top >= main.top, "The rail sits beside the main column");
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
    const box=row.querySelector('.timeline-mini-line');
    return {
      line:box.textContent.replace(/\\s+/g," ").trim(),
      fits:box.scrollWidth<=box.clientWidth,
      chips:box.querySelectorAll('[data-status]').length,
      createdHeight:getComputedStyle(document.querySelector(${js(RECENT_ROWS + '[data-event-type="created"] time')})).lineHeight,
      timeLineHeight:getComputedStyle(row.querySelector('time')).lineHeight,
    };
  })()`);
  const sentence = "You changed status from Planned to Blocked on " + fixture.ids.ATL2.root;
  assert.equal(info.line, sentence, "Recent changes status row reads with the status words");
  assert.equal(info.chips, 0, "The status sentence carries no chips");
  assert(info.fits, "The status sentence fits on one line");
  await wait(async () => (await session.cdp("Accessibility.getFullAXTree")).nodes.some((n) =>
    !n.ignored && n.role.value === "link" && n.name?.value.includes(sentence)), sentence);
  assert.equal(info.timeLineHeight, info.createdHeight, "Consistent timestamp height");
}

async function budgetSentences(base) {
  await navigate(base);
  const lines = await evaluate(`(async () => {
    const { fullBudgetText } = await import("/admin/dom.js");
    const clock = { locale: "en-GB", zone: "UTC", date: (v) => new Date(v), now: () => 0 };
    return [{ used: 4, open: 1, cap: 8, deadline: null }, { used: 3, open: 0, cap: 8, deadline: null },
      { used: 3, open: 0, cap: null, deadline: null }, { used: 4, open: 2, cap: null, deadline: null },
      { used: 1, open: 0, cap: null, deadline: null }].map((budget) => fullBudgetText(budget, clock).textContent.split(". ")[0]);
  })()`);
  assert.deepEqual(lines, ["3 of 8 rounds used, 1 in progress", "3 of 8 rounds used", "3 rounds used",
    "2 rounds used, 2 in progress", "1 round used"]);
}

async function eventSentences() {
  const verbs = { created: "created", archive: "archived", branch_archive: "archived", reopen: "restored",
    branch_reopen: "restored", move: "moved", note: "added a note to" };
  const sentences = await evaluate(`(async()=>{
    const {eventRow}=await import("/admin/timeline.js");
    const vocabulary=await import("/admin/vocabulary.js");
    const ui={vocabulary,projects:{name:()=>"P",key:()=>"P"},router:{route:()=>({project:null}),href:()=>"/",page:(view,project,tab,filters)=>({view,project,tab,dialog:null,form:null,search:null,filters})}};
    const full=eventRow(ui,{type:"status",author:{kind:"owner"},task_type:"task",task_id:"ATL-T-1",
      previous_status:"planned",new_status:"blocked",project:"P"},{mini:false});
    return [full.querySelector(".timeline-verb").textContent,... ${js(["status", ...Object.keys(verbs)])}.map(type=>{
      const row=eventRow(ui,{type,author:{kind:"owner"},task_type:"task",task_id:"ATL-T-1",
        previous_status:null,new_status:"blocked",text:"Note"},{mini:true});
      const line=row.querySelector('.timeline-mini-line');
      for(const e of line.querySelectorAll('[aria-hidden=true],.timeline-event-body'))e.remove();
      return line.textContent.replace(/\\s+/g," ").trim();
    })];
  })()`);
  assert.deepEqual(sentences, ["changed status from Planned to Blocked on", "You changed status to Blocked on ATL-T-1",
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
  assert.deepEqual(await values(FLOW_ROWS, "taskId"), active.map(({ task_id }) => task_id));
  assert.equal(await text(FLOWS + " h3"), "Flow budgets (" + active.length + ")All flows");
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
  assert.equal(events.length, 6);
  assert.deepEqual(events, recent.slice(0, 6).map(({ event_id }) => event_id));
  assert.deepEqual(await values(FLOW_ROWS, "taskId"), active.map(({ task_id }) => task_id));
  assert.equal(await text(FLOWS + " h3"), "Flow budgets (" + active.length + ")All flows");
  assert.deepEqual(await values(FLOW_ROWS + ":has(.meter)", "taskId"), [ids.root]);
  assert.equal(await text(row(FLOW_ROWS, ids.wait_child) + " .fstate"), "await: " + ids.wait_key);
  assert.equal(await text(row(FLOW_ROWS, ids.paused) + " .budget-text"), "—");
  await budget(selector, expected, scheme);
  await designPrimitives(scheme);
  await projectPrimitives(ids.root, scheme);
  await textOnlyBudgets(uncapped);
  await projectFlowGeometry();
  assert.equal(await text(DECISIONS + " .tabcount"), String(counts.open_decisions));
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
  await ready(DECISIONS);
  await click(DECISIONS);
  const decision = row("#view .dcard", id) + " .decision-open";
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
  const more = DECISIONS;
  await ready(more);
  await evaluate(query(more) + ".focus()");
  await activate(more, "#view [role=tabpanel][data-tab=decisions] .dcard", { project, tab: "decisions" }, fixture);
  await ready("#project-tab-decisions .tabcount");
  await agentMarker("#view [role=tabpanel][data-tab=decisions] .dcard");
  await wait(() => evaluate('document.activeElement?.id === "project-tab-decisions"'),
    "Project tab activation focuses the Decisions tab");

  await navigate(url(base, { project: fixture.projects.ATL2 }));
  await ready(FLOWS + " p");
  assert.equal(await text(FLOWS + " p"), "No active flows.");
  assert.equal(await text(FLOWS + " h3"), "Flow budgets (0)All flows");
  assert.deepEqual(await values(FLOW_ROWS, "taskId"), []);
  assert.equal(await evaluate("document.querySelector(" + js(DECISIONS + " .tabcount") + ") === null"), true);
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
  await budgetSentences(base);
  await domHelpers();
  const [uncapped, dated, zero] = await seedTextOnlyBudgets(api, project, fixture.dates.deadline);
  await forEachLayout(async ({ width, scheme }) => {
    const date = await evaluate("new Date(" + js(fixture.dates.deadline) +
      ").toLocaleDateString(undefined, { day: 'numeric', month: 'short' })");
    const expected = date;
    const textOnly = [[uncapped, "0 rounds"], [dated, "0 rounds"], [zero, "0/0 rounds"]];
    await needsRails(base, api, fixture, expected, textOnly, width, scheme);
    await projectRails(base, api, fixture, expected, textOnly, width, scheme);
    const zeroFlow = TASK + '[data-tab=flow][data-task=' + js(zero) + '] .task-flow';
    await navigate(url(base, { project, tproject: project, task: zero, dtab: "flow" }));
    await ready(zeroFlow);
    assert.notEqual(await style("dialog#modal[open]", "boxShadow"),
      "none", "Modal shadow resolves in " + scheme);
    const scrim = scheme === "light" ? "rgba(10, 15, 24, 0.45)" : "rgba(0, 0, 0, 0.55)";
    assert.equal(await evaluate('getComputedStyle(document.querySelector("dialog#modal"),"::backdrop").backgroundColor'), scrim,
      "Drawer backdrop scrim in " + scheme);
    assert.equal(await evaluate('getComputedStyle(document.querySelector("#sheet-scrim")).backgroundColor'), scrim,
      "Sheet scrim in " + scheme);
    assert.match(await text(zeroFlow), /0 of 0 rounds used\. /);
    assert.doesNotMatch(await text(zeroFlow), /in progress/, "No in-progress part when none is in progress");
    assert.doesNotMatch(await text(zeroFlow), /\d+\/\d+ rounds/, "Flow detail does not use the list form");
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
