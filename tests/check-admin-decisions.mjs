import assert from "node:assert/strict";
import { httpFetch } from "./support/browser.mjs";
import { mkdir, mkdtemp, realpath, rename, rm } from "node:fs/promises";
import { tmpdir } from "node:os";
import { join, resolve } from "node:path";
import { PHONE_DEVICE_WIDTH, RAIL_NARROW_COLUMN, RAIL_NARROW_WIDTH, RAIL_STACK_WIDTH, TOUCH_VIEWPORT_WIDTH, rootTokenPx } from "./support/design.mjs";
import { startDaemon, stopProcess } from "./support/daemon.mjs";
import { mouseClick, mousePress, pressKey } from "./support/input.mjs";
import { OWNER, pageProbes } from "./support/page.mjs";
import { adminApi, finishSuite, pageProgress, readRequest, portalSession, startFixture } from "./support/portal.mjs";

const ori = resolve(process.argv[2] || "./result/bin/ori");
const PAGE_SIZE = 12;
const NEEDS_DECISION_LIMIT = 6;
const OPTION_LIMIT = 20;
const MAX_PRESS_ATTEMPTS = 5;
const ABANDONED = Symbol("abandoned");
const pressesRepeated = [];
// The press helper's own probe repeats a press on purpose; the summary counts the other repeats.
const COVERED_PROBE = "#covered-probe";
const AGENT = Object.freeze({ kind: "agent", agent: "Portal reviewer", session: "decisions-suite" });
const EMPTY_KNOWN = Object.freeze({ eventIds: [], sha256: [], sessions: [] });
const REASON = "The alternative misses the delivery date.";
const WRITTEN = "Notify the harbour master.\nConfirm the reply with the deputy.";
const MODAL = "dialog#modal[open]";
const NEEDS = "#view [data-view=needs]";
const CARDS = "#view .dcard";
const PATH = MODAL + ' input[name="project"]';
const CLOSE = 'dialog#modal[open]:not(:has(.dlg-loading)) button[aria-label="Close"]';
const REGISTER = '#sidebar button[aria-label="Register project from the sidebar"]';
const js = JSON.stringify;

const directory = await realpath(await mkdtemp(join(tmpdir(), "ori-admin-decisions-")));
const session = portalSession(directory);
const { navigate, evaluate, wait, waitWithin, cdp, forEachLayout, checkScreen, previewsActivate, captureRequests, interceptRequests,
  errors } = session;
let seeded;
let emptyDaemon;

function address(base, params) {
  const url = new URL(base);
  for (const [key, value] of Object.entries(params)) url.searchParams.set(key, value);
  return url.href;
}

const { node, exists, text, attr, contains, ready, gone } = pageProbes(evaluate, wait);
const LOAD_MORE = "[data-focus=decision-load-more]";
// The product sets aria-disabled while the page it requested is being read and rendered, and clears it afterwards.
const LOAD_MORE_IDLE = LOAD_MORE + ":not([aria-disabled=true])";
async function checkDismissButton() {
  await session.checkToastPaint();
  assert.equal(await evaluate("document.querySelectorAll('#toasts button.toast-close').length"), 1);
  assert(!await exists("#toasts button:not(.toast-close)"));
  await ready('#toasts [aria-label="Dismiss notification"] svg');
}

async function toastTiming() {
  const states = await evaluate(`(async()=>{
    const {createToasts}=await import("/admin/shell.js");
    let now=0;
    const timers=new Map();
    const view={performance:{now:()=>now},setTimeout(fn,delay){timers.set(fn,delay);return fn},clearTimeout(fn){timers.delete(fn)}};
    const root=document.createElement("div");
    const show=createToasts({ownerDocument:{defaultView:view},replaceChildren:node=>root.replaceChildren(node)});
    show("first");
    const toast=root.querySelector(".toast");
    const fire=type=>{toast.dispatchEvent(new Event(type));return [...timers.values()]};
    const states=[[...timers.values()]];
    now=1250;
    states.push(fire("mouseenter"),fire("focusin"),fire("mouseleave"));
    now=8000;
    states.push(fire("focusout"));
    show("second");
    states.push([...timers.values()]);
    for(const expire of timers.keys())expire();
    return [states,root.childElementCount];
  })()`);
  assert.deepEqual(states, [[[5000], [], [], [], [3750], [5000]], 0]);
}

async function reveal(selector) {
  await ready(CARDS);
  const progress = pageProgress();
  while (!(await exists(selector))) {
    const current = await shown();
    progress(current);
    const count = current.length;
    // The last page removes the button together with the card appearing: the button is acted on only while it is there.
    if (!await pressElement(LOAD_MORE_IDLE, "The card or a further page of decisions", () => exists(selector))) return;
    await wait(async () => (await exists(selector)) || (await shown()).length > count, "A further page of decisions");
  }
}
const card = (project, id, within = "#view") => within + " .dcard[data-project=" + js(project) + "][data-task-id=" + js(id) + "]";
const row = (project, id, within = NEEDS) => within + " .qrow[data-project=" + js(project) + "][data-task-id=" + js(id) + "]";
const option = (selector, i) => selector + " [data-option=" + js(String(i)) + "]";
const reason = (selector) => selector + ' textarea[name="reason"]';
const record = (selector) => click(selector + ' button[type="submit"]');
const cancel = (selector) => click(selector + ' .row-btns [data-panel-cancel]');
const segment = (scope) => click('[data-scope=' + scope + ']');
const shown = () => evaluate("[...document.querySelectorAll('#view .dcard')].map(e=>[e.dataset.project,e.dataset.taskId])");
const argumentsFor = (project, task) => ({ project, task });

const key = (name) => pressKey(cdp, name, 0);

const enter = () => key("Enter");

const clickPoint = (selector) => evaluate(`(()=>{
    const e=document.querySelector(${js(selector)});
    if(!e||e.disabled||!e.checkVisibility())return null;
    e.scrollIntoView({block:"center",inline:"nearest"});
    const r=e.getBoundingClientRect(),x=r.left+r.width/2,y=r.top+r.height/2;
    return e.contains(document.elementFromPoint(x,y))?{x,y}:null;
  })()`);

const pressAt = (point) => mouseClick(cdp, point);

/**
 * Presses the element at the centre of its box. A render between resolving the point and the press can put another
 * element under the pointer or disable the target. The press is repeated from a fresh point only when the page proves
 * it had no effect: the pointer went down elsewhere (the page then discards that press at pointerdown, pointerup and
 * click, and prevents the default of pointerdown, so no mouse event, focus change or press hold follows), or it went
 * down on a target that was disabled. A pointer that went down on an enabled target without a click on it following
 * is a failure, not a repeat: the product's hold on renders under a pressed pointer, or the target, did not survive
 * the press. Every repeat is logged and counted in the final line. Resolves false when `abandoned` holds first.
 */
async function pressElement(selector, description, abandoned) {
  for (let attempt = 0; attempt < MAX_PRESS_ATTEMPTS; attempt++) {
    let point;
    try {
      point = await wait(async () => (await abandoned()) ? ABANDONED : clickPoint(selector), description);
    } catch (error) {
      error.message += "; after " + pressesRepeated.length + " repeated presses, the page had " + await evaluate(`JSON.stringify({exists:Boolean(document.querySelector(${js(selector)})),disabled:document.querySelector(${js(selector)})?.disabled,dialogs:document.querySelectorAll("dialog[open]").length,cards:document.querySelectorAll("#view .dcard").length})`);
      throw error;
    }
    if (point === ABANDONED) return false;
    await evaluate(`(()=>{
      const seen=window.__press={down:null,disabledAtDown:null,downTarget:null,landed:false,clickTarget:null};
      const target=()=>document.querySelector(${js(selector)});
      const describe=(event)=>event.target.tagName+"."+event.target.className;
      const discard=(event)=>{event.preventDefault();event.stopImmediatePropagation();};
      window.__guards={
        pointerdown:(event)=>{
          const e=target();
          seen.down=e?.contains(event.target)?"target":"elsewhere";
          seen.disabledAtDown=e?e.disabled:null;
          seen.downTarget=describe(event);
          if(seen.down==="elsewhere")discard(event);
        },
        pointerup:(event)=>{if(seen.down==="elsewhere")discard(event);},
        click:(event)=>{
          if(target()?.contains(event.target))seen.landed=true;
          else{seen.clickTarget=describe(event);discard(event);}
        },
      };
      for(const [type,handler] of Object.entries(window.__guards))addEventListener(type,handler,true);
    })()`);
    let press;
    try {
      await pressAt(point);
    } finally {
      press = await evaluate(`(()=>{for(const [type,handler] of Object.entries(window.__guards))removeEventListener(type,handler,true);return window.__press})()`);
    }
    if (press.landed) return true;
    const repeatable = press.down === "elsewhere" || (press.down === "target" && press.disabledAtDown === true);
    const record = { selector, attempt, point, press };
    assert(repeatable, "The pointer went down on " + selector + " and no click on it followed: " + JSON.stringify(record));
    pressesRepeated.push(record);
    console.log("Press repeated: " + JSON.stringify(record));
  }
  assert.fail("Pressing " + selector + " did not click it in " + MAX_PRESS_ATTEMPTS + " attempts: " + JSON.stringify(pressesRepeated.slice(-MAX_PRESS_ATTEMPTS)));
}

const click = async (selector) => {
  await pressElement(selector, "Clickable " + selector, async () => false);
};

async function type(selector, value) {
  await ready(selector);
  await evaluate(`document.querySelector(${js(selector)}).focus()`);
  await cdp("Input.insertText", { text: value });
  assert.equal(await node(selector, "value"), value);
}

async function screen(known) {
  await checkScreen(known);
  assert(await evaluate("document.documentElement.scrollWidth <= innerWidth"), "No horizontal overflow");
  await previewsActivate();
}

async function progressPages(base, api, fixture) {
  const args = { all: true, root: true, attention: "in_progress_roots", exclude_decisions: true };
  const page = await api.wire("task_list", args);
  const root = page.items.find((item) => item.project === fixture.projects.BCN && item.id === fixture.ids.BCN.root);
  assert(root);
  const cursor = "next-progress-page";
  const pages = await interceptRequests("*/api/TaskService/taskList*", ({ postData }) => {
    const request = readRequest(postData);
    if (!request.all || !request.root || !request.exclude_decisions || request.attention !== args.attention) return;
    const next = request.cursor === cursor;
    const items = next ? [{ ...root, assignee: "ada" }] : page.items.filter((item) => item !== root);
    return { fulfill: { status: 200, headers: { "content-type": "application/json" },
      body: js({ ...page, items, nextCursor: next ? null : cursor }) } };
  });
  try {
    await navigate(base);
    await ready(CARDS);
    const progress = row(root.project, root.id, NEEDS + " [data-group=in-progress]");
    assert(await exists(progress), "In progress includes the second page");
    assert.equal(await node(progress + " [data-assignee]", "textContent"), "ada", "An assigned row names the assignee");
    for (const item of page.items) {
      const target = row(item.project, item.id, NEEDS + " [data-group=in-progress]");
      assert.equal(await node(target + " [data-assignee]", "textContent"), item === root ? "ada" : "unassigned");
    }
    const others = await evaluate(`[...document.querySelectorAll(${js(NEEDS + " [data-group=in-progress] [data-assignee]")})]
      .filter((e)=>e.closest("[data-task-id]").dataset.taskId!==${js(root.id)}).map((e)=>e.textContent)`);
    assert(others.length > 0 && others.every((word) => word === "unassigned"), "An unassigned row reads unassigned: " + js(others));
    for (const item of page.items) {
      const selector = row(item.project, item.id, NEEDS + " [data-group=in-progress]");
      assert.equal(await node(selector + " [data-assignee]", "textContent"), item === root ? "ada" : item.assignee ?? "unassigned");
    }
  } finally {
    await pages.remove();
  }
}

async function stageFirstChoice(selector) {
  await click(option(selector, 1));
  await type(reason(selector), REASON);
}

async function draftHistory(base, fixture) {
  const project = fixture.projects.BCN;
  const selector = card(project, fixture.ids.BCN.decisions[0]);
  const task = row(project, fixture.ids.BCN.defect);
  const work = MODAL + " [data-dialog=task][data-tab=work]";
  await navigate(base);
  await stageFirstChoice(selector);
  const prompts = session.prompts();
  await evaluate(`window.needsPage=document.querySelector(${js(NEEDS)})`);
  await click(task);
  await ready(work);
  await click("#task-tab-files");
  const files = MODAL + " [data-dialog=task][data-tab=files]";
  await ready(files);
  async function traverse(direction, rendered) {
    await evaluate("history." + direction + "()");
    await rendered();
    assert.equal(session.prompts(), prompts);
    assert(await evaluate(`window.needsPage===document.querySelector(${js(NEEDS)})`));
    assert.equal(await node(reason(selector), "value"), REASON);
  }
  await traverse("back", () => ready(work));
  await traverse("forward", () => ready(files));
  await traverse("back", () => ready(work));
  await traverse("back", () => gone(MODAL));
  await cancel(selector);

  await click(task);
  const note = work + " textarea[name=text]";
  await type(note, WRITTEN);
  await session.declineTraversal(-1);
  assert.equal(session.prompts(), prompts + 1);
  assert.equal(await node(note, "value"), WRITTEN);
  const close = session.expectDialog({ accept: true });
  await evaluate("history.back()");
  await close.answered();
  await gone(MODAL);
  assert.equal(session.prompts(), prompts + 2);

  await click(NEEDS + " [data-more]");
  const decision = card(project, fixture.ids.BCN.decisions[0], "#view [data-view=decisions]");
  await reveal(decision);
  await click(option(decision, 1));
  await type(reason(decision), REASON);
  const leave = session.expectDialog({ accept: true });
  await evaluate("history.back()");
  await leave.answered();
  await ready(NEEDS + " .dcard");
  assert.equal(session.prompts(), prompts + 3);
}

async function draftUnderDialogs(base, api, fixture) {
  const project = fixture.projects.BCN;
  const { id } = await api("task_add", { project, title: "Move during a draft", type: "task", author: AGENT });
  await api("task_update", { project, task: id, status: "blocked", reason: "Waiting", author: AGENT });
  await navigate(base);
  const selector = card(project, fixture.ids.BCN.decisions[0]);
  await stageFirstChoice(selector);
  const prompts = session.prompts();
  const settings = "/api/StatusService/settings";
  let pending = false;
  const hold = await interceptRequests("*" + settings, () => {
    pending = true;
    return "hold";
  });
  try {
    await click("#top .search-trigger");
    await type(MODAL + ' input[aria-label="Search"]', "l");
    await wait(() => pending, "Search settings pending");
    await click(CLOSE);
    await gone(MODAL);
    await session.releaseResponse(hold, "text", settings);
  } finally {
    await hold.remove();
  }
  await click(row(project, fixture.ids.BCN.defect));
  await click("#task-tab-files");
  await ready(MODAL + " [data-tab=files][data-dialog=task]");
  await click(CLOSE);
  await gone(MODAL);
  const entry = await evaluate("history.state.id");
  await click(row(project, id));
  await ready(MODAL + " [data-dialog=task]");
  const task = await api("task_show", { project, task: id });
  await api("task_move", { project, task: id, to_project: fixture.projects.ATL, root: true,
    if_revision: task.revision, author: AGENT });
  await gone(MODAL);
  await contains("#notice", id);
  assert.equal(await evaluate("history.state.id"), entry);
  assert.equal(session.prompts(), prompts);
  assert.equal(await node(reason(selector), "value"), REASON);
  // Cancel releases the dashboard refresh deferred by the dirty decision.
  const tasks = "/api/TaskService/taskList";
  let held = false;
  const refresh = await interceptRequests("*" + tasks, () => {
    held = true;
    return "hold";
  });
  try {
    await cancel(selector);
    await wait(() => held, "Dashboard refresh after cancel");
    await focusIn(option(selector, 1));
    await evaluate(`window.oldOption = document.activeElement;
      document.addEventListener("scrollend", () => window.scrolled = scrollY, { once: true })`);
    await cdp("Input.dispatchMouseEvent", { type: "mouseWheel", x: 600, y: 400, deltaX: 0, deltaY: 1304 });
    const offset = await wait(() => evaluate("window.scrolled"), "Dashboard scrolled after cancel");
    await session.releaseResponse(refresh, "text", tasks);
    await wait(() => evaluate("!window.oldOption.isConnected"), "Decision controls replaced");
    await focusIn(option(selector, 1));
    assert.equal(await evaluate("scrollY"), offset, "Restoring decision focus preserves dashboard scrolling");
  } finally {
    await refresh.remove();
  }
}

async function needs(base, api, fixture, width) {
  await navigate(base);
  const overview = await api("project_status", { all: true, limit: 100 });
  await ready(CARDS);
  assert.deepEqual(await shown(), overview.decisions_open.slice(0, NEEDS_DECISION_LIMIT).map((q) => [q.project, q.id]),
    "Oldest 6, across projects");
  const total = overview.counts.open_decisions;
  const badge = width === PHONE_DEVICE_WIDTH ? "#top .browse .count-you" : "#sidebar .views a[href='/'] .count-you";
  assert.equal(await text(badge), String(overview.counts.attention));
  assert.equal(await text(NEEDS + ' [data-count=decisions]'), String(total));
  assert.equal(await evaluate("document.querySelectorAll('.metrics .needs-jump').length"), 3);
  await metricColours();
  await click(NEEDS + " [data-tone=blocked] .needs-jump");
  assert(await evaluate("document.activeElement===document.querySelector('[data-group=blocked] h2')"),
    "Needs you count jump focuses the section heading");
  await contains(NEEDS + ' [data-group=decisions] h2', total + " open, oldest first");
  assert.equal(await attr(NEEDS + " [data-more]", "data-more"), String(total - NEEDS_DECISION_LIMIT));
  assert.equal(await text(NEEDS + " [data-more]"), "All decisions →");
  const moreParams = new URL(await attr(NEEDS + " [data-more]", "href"), base).searchParams;
  assert.equal(moreParams.get("view"), "decisions");
  assert.equal(moreParams.get("scope"), null);

  const project = fixture.projects.BCN;
  const ids = fixture.ids.BCN;
  const blocked = overview.blocked.find((item) => item.id === ids.defect && item.project === project);
  await contains(row(project, ids.defect), "“" + blocked.reason + "”");
  assert.equal(await attr(row(project, ids.defect) + " time", "datetime"), blocked.recorded_at);
  assert.equal(await attr(row(project, ids.defect) + " .sev", "data-severity"), blocked.severity);
  const { counts } = await api("task_show", argumentsFor(project, ids.root));
  assert(counts.child_total > 0);
  assert.equal(await text(row(project, ids.root) + " .child-progress"), counts.child_done + "/" + counts.child_total);
  const flow = row(project, ids.wait_child);
  await contains(flow, "await: " + ids.wait_key);
  await contains(flow, "Harbour master confirms the characteristic.");
  await contains(flow + " .ctx", "BCN / Release the harbour beacon / Commission the lantern");
  if (width <= TOUCH_VIEWPORT_WIDTH) {
    const narrow = await evaluate(`[...document.querySelectorAll(".queue .qrow[data-list=items]")].filter((q)=>q.checkVisibility()).map((q)=>{
      const t=q.querySelector(".t").getBoundingClientRect(),side=q.querySelector(".side-meta").getBoundingClientRect(),box=q.getBoundingClientRect(),
        pad=parseFloat(getComputedStyle(q).paddingLeft)+parseFloat(getComputedStyle(q).paddingRight),id=q.querySelector(".qrow-key, .id").getBoundingClientRect();
      return {id:q.dataset.taskId,below:side.top>=t.bottom-1,titleWidth:t.width,room:box.width-pad-id.width-14}})`);
    assert(narrow.length > 0);
    for (const row of narrow) assert(row.below && row.titleWidth >= row.room - 1, "Narrow Needs row at " + width + js(row));
  }
  const roots = evaluate("[...document.querySelectorAll('[data-group=in-progress] [data-task-id]')].map(e=>[e.dataset.project,e.dataset.taskId])");
  for (const [path, id] of await roots) assert.equal((await api("task_show", argumentsFor(path, id))).parent, null);
  await contains(row(project, ids.root), "Next: Verify the light sequence.");
  assert(!(await exists('[data-group=in-progress] [data-task-id=' + js(ids.milestone) + ']')));
  assert.equal(fixture.ids.ATL.root, fixture.ids.ATL2.root);
  assert(await exists(row(fixture.projects.ATL, fixture.ids.ATL.root)));
  assert(await exists(row(fixture.projects.ATL2, fixture.ids.ATL2.root)));

  const [top, sidebar, main, rail] = await evaluate(`['#top','#sidebar','.cols>.queue','.cols>aside'].map(s=>{
    const {width,height,top,left,bottom}=document.querySelector(s).getBoundingClientRect();
    return {width,height,top,left,bottom};
  })`);
  assert.equal(top.height, await evaluate(rootTokenPx("--top")));
  if (width !== PHONE_DEVICE_WIDTH) assert.equal(sidebar.width, await evaluate(rootTokenPx("--side")));
  if (width > RAIL_STACK_WIDTH) {
    assert.equal(rail.width, width > RAIL_NARROW_WIDTH ? await evaluate(rootTokenPx("--rail")) : RAIL_NARROW_COLUMN);
    assert(rail.top >= main.top && rail.top <= Math.max(main.top, 62), "Rail stays in its column while scrolling");
    assert(rail.left > main.left);
  } else {
    assert.equal(rail.left, main.left);
    assert(rail.top > main.bottom);
  }
  await screen(fixture.known);
}

async function decisionsPaging(base, api, fixture) {
  await ready(NEEDS + " [data-more]");
  await evaluate(`document.querySelector(${js(NEEDS + " [data-more]")}).focus()`);
  await enter();
  await ready("#view [data-view=decisions] h1");
  const project = fixture.projects.BCN;
  const query = (k) => evaluate("new URL(location.href).searchParams.get(" + js(k) + ")");
  const load = '[data-focus=decision-load-more]';
  await ready(CARDS);
  assert.equal(await query("view"), "decisions");
  assert.equal(await query("scope"), null);
  assert.equal(await attr('[data-scope=open]', "aria-pressed"), "true");
  assert(await evaluate('document.activeElement === document.querySelector("#view [data-view=decisions] h1")'),
    "Show N more link moves keyboard focus to Decisions");
  async function page(state, cursor) {
    return api("task_decisions", { all: true, state, limit: PAGE_SIZE, ...(cursor === null ? {} : { cursor }) });
  }
  const first = await page("open", null);
  const second = await page("open", first.next_cursor);
  const status = await api("project_status", { all: true });
  assert.equal(await text('[data-scope=open] .tabcount'), String(status.counts.open_decisions));
  const answeredPage = await page("answered", null);
  const suffix = answeredPage.next_cursor === null ? "" : "+";
  assert.equal(await text("[data-scope=answered] .tabcount"), answeredPage.items.length + suffix);
  assert.equal(await text("[data-scope=all] .tabcount"), (status.counts.open_decisions + answeredPage.items.length) + suffix);
  const groupCounts = () => evaluate(`[...document.querySelectorAll('.decision-group')].map(s=>[
    s.dataset.project, s.getAttribute("aria-label").match(/ · (\\d+) open decisions$/)?.[1] ?? null
  ])`);
  const order = (items) => status.projects.flatMap(({ project: p }) => items
    .filter((item) => item.project === p).map((item) => [item.project, item.id]));
  assert.deepEqual(await shown(), order(first.items));
  await mousePress(cdp, evaluate, wait, load);
  const paged = order([...first.items, ...second.items]);
  await wait(async () => js(await shown()) === js(paged), "Second Open page");
  assert.equal(await evaluate("history.state.pages"), 2);
  assert.deepEqual(await groupCounts(),
    status.projects.filter((entry) => entry.open_decisions > 0).map((entry) => [entry.project, String(entry.open_decisions)]));

  const answered = card(project, fixture.ids.BCN.answered);
  await segment("answered");
  await ready(answered + " .answer-line");
  assert.equal(await query("scope"), "answered");
  assert.equal(await attr('[data-scope=answered]', "aria-pressed"), "true");
  assert.equal(await text('[data-scope=open] .tabcount'), String(status.counts.open_decisions));
  assert(!(await exists('.decision-group h2 small')), "Answered scope omits open counts on project headings");
  const answeredTimes = answeredPage.items.filter((item) => item.project === project).map((item) => item.answered_at);
  assert(answeredTimes.length >= 2, "Two answered decisions in the project");
  assert.deepEqual(answeredTimes, [...answeredTimes].sort().reverse(), "Answered decisions come newest answer first");
  assert.deepEqual(await shown(), order(answeredPage.items), "Answered scope keeps the server order");
  await answeredCard(api, project, fixture.ids.BCN.answered, "option 1 of 2", "Steel survives the salt spray.");
  await answeredCard(api, project, fixture.ids.BCN.written, "written answer", null);
  await screen(fixture.known);

  const allFirst = await page("any", null);
  const waitAll = async () => {
    await ready('[data-scope=all][aria-pressed=true]');
    await wait(async () => js(await shown()) === js(order(allFirst.items)), "All decisions in server order");
  };
  await segment("all");
  await waitAll();
  assert.equal(await query("scope"), "all");
  assert.equal(await attr('[data-scope=all]', "aria-pressed"), "true");
  assert.equal(await text('[data-scope=open] .tabcount'), String(status.counts.open_decisions));
  assert(!(await exists('.decision-group h2 small')), "All scope omits open counts on project headings");
  assert.deepEqual(await shown(), order(allFirst.items), "All scope keeps the server order");
  await screen(fixture.known);
  await evaluate("history.back()");
  await ready(answered + " .answer-line");
  assert.equal(await query("scope"), "answered");
  await evaluate("history.back()");
  await wait(async () => js(await shown()) === js(paged), "Back restores two Open pages");
  assert.equal(await query("scope"), null);
  await evaluate("history.forward()");
  await ready(answered + " .answer-line");
  assert.equal(await query("scope"), "answered");
  await evaluate("history.forward()");
  await waitAll();
  assert.equal(await query("scope"), "all");
}

async function answeredCard(api, project, id, kind, why) {
  const selector = card(project, id);
  const answer = await api("task_show", argumentsFor(project, id));
  await contains(selector + " .answer-line", kind);
  await contains(selector + " .answer-line", answer.answer);
  await contains(selector + " .answer-line", "You");
  assert.equal(answer.answerer.kind, "owner");
  if (why !== null) await contains(selector + " .why", why);
  const events = (await api("task_history", argumentsFor(project, id))).events;
  assert.equal(await attr(selector + " .answer-line time", "datetime"),
    events.find((event) => event.type === "task_answer").recorded_at);
  assert(!(await exists(selector + " .opts")));
  const items = await evaluate(`[...document.querySelectorAll(${js(selector + " .answer-options li")})]
    .map(e=>[e.querySelector(".option-label").textContent,e.querySelector(".chosen")?.textContent??null])`);
  assert.deepEqual(items, answer.options.map((label, index) => [label, answer.chosen_option === index + 1 ? "Chosen" : null]),
    "The answered card marks the chosen option");
  assert.equal(await exists(selector + " .answer-options"), answer.options.length > 0);
  assert.equal(await exists(selector + " .answer-options .rec"), false, "An answered decision has no Recommended mark");
}

async function watchOverview(project) {
  const selector = '#sidebar .proj-entry[data-project=' + js(project) + ']';
  await ready(selector);
  await evaluate("void (window.projectBeforeUpdate = document.querySelector(" + js(selector) + "))");
  return (message) => wait(() => evaluate("!window.projectBeforeUpdate.isConnected && Boolean(document.querySelector(" + js(selector) + "))"), message);
}

async function liveCounts(api, fixture, width) {
  const status = await api("project_status", { all: true });
  const badge = width === PHONE_DEVICE_WIDTH ? "#top .browse .count-you" : "#sidebar .views a[href='/'] .count-you";
  const total = status.counts.open_decisions;
  await wait(async () => await text(badge) === String(status.counts.attention), "Live Needs you badge");
  for (const entry of status.projects.filter((row) => row.open_decisions)) {
    const count = '#sidebar [data-project=' + js(entry.project) + '] .count-you';
    assert.equal(await node(count, "textContent"), String(entry.attention));
  }
  await wait(async () => await text(NEEDS + " [data-count=decisions]") === String(total), "Exact open decisions count");
}

async function layerDrafts(base, api, fixture, round, width) {
  await navigate(base);
  const project = fixture.projects.BCN;
  const { decisions, defect } = fixture.ids.BCN;
  const selector = card(project, decisions[0]);
  await stageFirstChoice(selector);
  const prompts = session.prompts();
  await click(row(project, defect));
  await ready(MODAL + " [data-dialog=task]");
  assert.equal(session.prompts(), prompts, "No prompt for a task opening over a dirty page");
  assert.equal(await node(reason(selector), "value"), REASON);
  const title = "Lantern rotation needs adjustment " + round;
  await api("task_update", { ...argumentsFor(project, defect), title, author: AGENT });
  await contains(MODAL + " h2", title);
  assert.equal(await node(reason(selector), "value"), REASON);
  assert(!(await exists("[data-deferred]")));
  await checkScreen(fixture.known);
  await click(CLOSE);
  await gone(MODAL);
  assert.equal(session.prompts(), prompts, "Closing a clean dialog keeps the page draft");
  await cancel(selector);

  await click(REGISTER);
  await type(PATH, "/draft-harbour-" + round);
  const previous = await text(NEEDS + " [data-count=decisions]");
  const extra = await api("task_add", { project, parent: fixture.ids.BCN.root, type: "decision",
    title: "Confirm tide-table delivery " + round, options: ["Confirm"], author: AGENT });
  await wait(async () => await text(NEEDS + " [data-count=decisions]") !== previous, "Needs you refreshes under dirty register");
  await liveCounts(api, fixture, width);
  assert.equal(await node(PATH, "value"), "/draft-harbour-" + round);
  await checkScreen(fixture.known);
  const expected = session.expectDialog({ accept: true });
  await click(CLOSE);
  await expected.answered();
  await gone(MODAL);
  assert.equal(session.prompts(), prompts + 1, "The register draft asks once on close");
  await api("task_answer", { ...argumentsFor(project, extra.id), answer: 1, author: AGENT });
  await liveCounts(api, fixture, width);
}

async function deferredPage(base, api, fixture, round) {
  const project = fixture.projects.BCN;
  const [submit, discard] = fixture.ids.BCN.decisions;
  await navigate(base);
  for (const [id, save] of [[submit, true], [discard, false]]) {
    const selector = card(project, id);
    await stageFirstChoice(selector);
    const before = await text(selector + " h3");
    const title = "Confirm the supplier " + round + (save ? " before ordering" : " before testing");
    // The sidebar shows this API write via the overview before either card may repaint.
    const refreshed = await watchOverview(project);
    await api("task_update", { ...argumentsFor(project, id), title, author: AGENT });
    await refreshed("Overview receives the concurrent title");
    assert.equal(await text(selector + " h3"), before);
    assert.equal(await node(reason(selector), "value"), REASON);
    assert(!(await exists(NEEDS + " [data-deferred]")));
    assert.equal((await api("task_show", argumentsFor(project, id))).resolution, "open");
    await checkScreen(fixture.known);
    if (save) {
      await record(selector);
      await contains("#toasts", 'Recorded "Northlight" for ' + id + ".");
      await checkDismissButton();
      await toastTiming();
      const result = await api("task_show", argumentsFor(project, id));
      assert.equal(result.reason, REASON);
      assert.equal(result.answerer.kind, "owner");
      await contains(selector + " .answer-line", "Northlight");
      await evaluate(`[...document.querySelectorAll(${js(selector + " button")})].find(button=>button.textContent==="Dismiss card").click()`);
      await gone(selector);
      assert(await evaluate("document.activeElement.matches('.dcard button, #view h1')"));
      await navigate(address(base, { view: "decisions", scope: "answered" }));
      await contains(selector + " h3", title);
      await answeredCard(api, project, id, "option 1 of 2", REASON);
      await screen(fixture.known);
      await navigate(base);
    } else {
      await cancel(selector);
      await contains(selector + " h3", title);
      assert(!(await exists(reason(selector))));
      assert.equal((await api("task_show", argumentsFor(project, id))).resolution, "open");
    }
  }
}

async function cardScopes(base, api, fixture, round) {
  const project = fixture.projects.BCN;
  const { duplicate_labels: duplicate, written_open: written, many_options: many } = fixture.ids.BCN;
  const context = "Keep the harbour entrance visible in fog. ".repeat(120) + "Review the lantern report.";
  await api("task_update", { ...argumentsFor(project, many), desc: context, author: AGENT });
  const selector = card(project, duplicate);
  const structure = () => evaluate(`[...document.querySelector(${js(selector)}).querySelectorAll("*")]
    .map(e=>[e.tagName,e.className])`);
  await navigate(address(base, { view: "decisions" }));
  await reveal(selector);
  const workspace = await structure();
  await navigate(address(base, { project, tab: "decisions" }));
  await reveal(selector);
  const initialOpenCount = (await api("project_status", { project })).counts.open_decisions;
  assert.equal(await text('[data-scope=open] .tabcount'), String(initialOpenCount));
  assert.equal(await evaluate("getComputedStyle(document.querySelector('.project-decisions .decisions-view')).maxWidth"), "none", "Project decisions fill the shared stage");
  assert.deepEqual(await structure(), workspace);
  await screen(fixture.known);
  assert.equal(await text(option(selector, 2)), await text(option(selector, 3)));
  await click(option(selector, 3));
  await type(reason(selector), REASON);
  await api("task_answer", { ...argumentsFor(project, duplicate), answer: 2, author: OWNER });
  await record(selector);
  await contains(selector + " [data-answer-conflict]", "You chose option 3 “Revised report”.");
  await api("task_reopen", { ...argumentsFor(project, duplicate), author: AGENT });
  await navigate(address(base, { project, tab: "decisions" }));
  await reveal(selector);
  await click(option(selector, 3));
  assert.equal(await attr(option(selector, 3), "aria-pressed"), "true");
  assert.equal((await api("task_show", argumentsFor(project, duplicate))).resolution, "open");
  await type(reason(selector), REASON);
  await evaluate(`document.querySelector(${js(selector + ' button[type="submit"]')}).focus()`);
  await enter();
  await contains("#toasts", 'Recorded "Revised report" for ' + duplicate + ".");
  assert.equal((await api("task_show", argumentsFor(project, duplicate))).chosen_option, 3);
  await gone(selector);
  assert(await evaluate("document.activeElement.matches('.dcard button, #view h1, #view h2')"));

  const writtenCard = card(project, written);
  assert(await exists(writtenCard + ' textarea[name="answer"]'), "Written-only decisions expose the answer field immediately");
  assert.equal(await node(writtenCard + " button[type=submit]", "disabled"), true);
  assert(!await exists(option(writtenCard, 0)), "There are no options to toggle");
  assert(!await exists(writtenCard + " [data-option]"));
  assert.equal(await evaluate("document.activeElement === document.querySelector(" + js(writtenCard + " textarea[name=answer]") + ")"), false);
  await type(writtenCard + ' textarea[name="answer"]', WRITTEN);
  await record(writtenCard);
  await wait(async () => (await node("#toasts", "textContent")).includes('Recorded "' + WRITTEN + '" for ' + written + "."),
    "Multiline answer toast");
  await checkDismissButton();
  await click("#toasts .toast-close");
  await gone("#toasts .toast");
  const result = await api("task_show", argumentsFor(project, written));
  assert.equal(result.answer, WRITTEN);
  assert.equal(result.chosen_option, null);
  assert.equal(result.answerer.kind, "owner");
  await gone(writtenCard);
  await wait(async () => await text('[data-scope=open] .tabcount') === String(initialOpenCount - 2),
    "Open segment count updates after answering two decisions");

  const manyCard = card(project, many);
  await click(manyCard + " .decision-open");
  const dialog = card(project, many, MODAL);
  await ready(dialog);
  const detail = await api("task_show", argumentsFor(project, many));
  assert(detail.continuations.some(({ field }) => field === "/desc"));
  const initialText = Array.from(context).slice(0, 512).join("");
  assert.equal(await text(dialog + " .dd"), initialText + "… Show the full context");
  const requests = await captureRequests(async () => {
    await click(dialog + " .dd button");
    await wait(async () => await text(dialog + " .dd") === context, "Full decision context");
    assert.equal(await evaluate(`document.querySelectorAll(${js(dialog + " [data-option]:not([data-option='0'])")}).length`), OPTION_LIMIT);
    await click(dialog + " .opts button:not([data-option])");
    await ready(option(dialog, 25));
    assert.equal(await evaluate(`document.querySelectorAll(${js(dialog + " [data-option]:not([data-option='0'])")}).length`), 25);
  });
  assert.equal(requests.filter(({ url }) => url.endsWith("/taskShow")).length, 0, "The inspector already has the detail");
  assert.equal(requests.filter(({ url }) => url.endsWith("/taskRead")).length, 1);
  await click(option(dialog, 1));
  await type(reason(dialog), REASON);
  const before = await text(dialog + " h3");
  const next = "Select the first berth " + round;
  await api("task_update", { ...argumentsFor(project, many), title: next, author: AGENT });
  await contains(MODAL + " [data-deferred]", "Portal reviewer changed this task while you were typing. Your draft is kept.");
  assert.equal(await text(dialog + " h3"), before);
  assert.equal(await node(reason(dialog), "value"), REASON);
  await checkScreen(fixture.known);
  await click(MODAL + " [data-deferred] button");
  await contains(dialog + " h3", next);
  await contains("#toasts", "Reloaded " + many + ". Your draft was kept.");
  assert.equal(await node(reason(dialog), "value"), REASON);
  await gone(MODAL + " [data-deferred]");
  await cancel(dialog);
  await click(CLOSE);
  await gone(MODAL);

  await segment("answered");
  await answeredCard(api, project, duplicate, "option 3 of 3", REASON);
  await answeredCard(api, project, written, "written answer", null);
  await click(writtenCard + " .decision-open");
  await click(MODAL + " summary");
  await contains(MODAL + " details", "Asked with no options");
  await contains(MODAL + " details", "Answered " + WRITTEN);
  const entries = await evaluate(`[...document.querySelectorAll(${js(MODAL + " details li")})].map(e=>
    [e.querySelector(".actor").textContent,e.querySelector("time")?.dateTime])`);
  const { items } = await api("task_decisions", { ...argumentsFor(project, written), direct: true, state: "answered" });
  const [answer] = items;
  assert.deepEqual(entries, [[answer.asker.agent, answer.created_at], ["You", answer.answered_at]]);
  assert.equal(await evaluate(`[...document.querySelectorAll("button,a")].filter(e=>
    /ask a decision/i.test(e.innerText)).length`), 0);
  assert.equal(await evaluate(`document.querySelector(${js(MODAL)}).getBoundingClientRect().width`), await evaluate(rootTokenPx("--drawer-w")));
  await decisionActions("answered", false, false);
  await checkScreen(fixture.known);
  await click(CLOSE);
  await gone(MODAL);
}

/** The owner's own earlier submit decides: the same choice is a recorded answer, another one a conflict (2.1). */
async function ownerConflict(base, api, project, id) {
  const selector = card(project, id);
  for (const [chosen, committed] of [[2, true], [1, false]]) {
    await navigate(base);
    await click(option(selector, 2));
    await type(reason(selector), REASON);
    await api("task_answer", { ...argumentsFor(project, id), answer: chosen, author: OWNER });
    await record(selector);
    if (committed) {
      await contains("#toasts", 'Recorded "Harbourlamp" for ' + id + ".");
      await gone(selector);
      assert(await evaluate("document.activeElement.matches('.dcard button, #view h1')"));
      assert(!(await exists("[data-answer-conflict]")), "An answer of the owner's own is not a conflict");
    } else {
      await contains(selector + " [data-answer-conflict]", "Your answer was not recorded.");
      await contains(selector + " [data-answer-conflict]", "You answered this decision");
      await contains(selector + " [data-answer-conflict]", "You chose option 2 “Harbourlamp”.");
      await contains(selector + " [data-answer-conflict] [data-unsent]", REASON);
    }
    await api("task_reopen", { ...argumentsFor(project, id), author: AGENT });
  }
}

async function conflictAndMissing(base, api, fixture, width) {
  await navigate(base);
  const project = fixture.projects.BCN;
  const { decisions, root } = fixture.ids.BCN;
  const id = decisions[2];
  const selector = card(project, id);
  await click(option(selector, 2));
  await type(reason(selector), REASON);
  await api("task_answer", { ...argumentsFor(project, id), answer: 1, reason: "Use the confirmed supplier.", author: AGENT });
  await record(selector);
  const alert = selector + " [data-answer-conflict]";
  await contains(alert, "Your answer was not recorded.");
  await contains(alert, "Portal reviewer answered this decision");
  await contains(alert, "You chose option 2 “Harbourlamp”.");
  await contains(selector + " .answer-line", "Northlight");
  const result = await api("task_show", argumentsFor(project, id));
  assert.deepEqual(result.answerer, AGENT);
  assert.equal(result.reason, "Use the confirmed supplier.");
  const { items } = await api("task_decisions", { ...argumentsFor(project, id), direct: true, state: "answered" });
  assert.equal(await attr(alert + " time", "datetime"), items[0].answered_at);
  await liveCounts(api, fixture, width);
  await checkScreen(fixture.known);

  await ownerConflict(base, api, project, decisions[1]);

  await navigate(address(base, { view: "decisions", tproject: project, decision: root }));
  await contains("#notice", root + " is not in BCN");
  await ready(CARDS);
  assert(!(await exists(MODAL)));
  assert.equal(await evaluate("new URL(location.href).search"), "?view=decisions");
  await screen(fixture.known);
}

const active = () => evaluate("document.activeElement?.outerHTML.slice(0, 120) ?? null");
const focusIn = async (selector) => assert(await evaluate(`document.querySelector(${js(selector)})?.contains(document.activeElement) ?? false`),
  "Focus stays in " + selector + "; it is on " + await active());

/** A live refresh keeps focus in a clean confirm panel and updates the kept card. */
async function focusInPanel(base, api, fixture, round) {
  await navigate(base);
  const project = fixture.projects.BCN;
  const kept = fixture.ids.BCN.decisions[1];
  const confirm = card(project, kept);
  await click(option(confirm, 1));
  await ready(confirm + " .confirm");
  await focusIn(reason(confirm));
  const title = "Confirm the harbour supplier " + round;
  await api("task_update", { ...argumentsFor(project, kept), title, author: AGENT });
  await contains(confirm + " h3", title);
  assert(await exists(confirm + " .confirm"), "The clean confirm panel stays");
  await focusIn(reason(confirm));
  await cancel(confirm);
  await gone(confirm + " .confirm");
}

/** A live refresh keeps focus on a focused option of a clean card. */
async function focusOnOption(base, api, fixture, round) {
  await navigate(base);
  const project = fixture.projects.BCN;
  const target = fixture.ids.BCN.decisions[2];
  const other = card(project, target);
  await ready(other);
  await evaluate(`document.querySelector(${js(option(other, 2))}).focus()`);
  const renamed = "Pick the supplier for the reserve berth " + round;
  await api("task_update", { ...argumentsFor(project, target), title: renamed, author: AGENT });
  await contains(other + " h3", renamed);
  assert.equal(await evaluate(`document.activeElement === document.querySelector(${js(option(other, 2))})`), true,
    "Focus stays on the option; it is on " + await active());
  assert.equal(await evaluate(`document.querySelector(${js(other)}).getAttribute("aria-labelledby")
    === document.querySelector(${js(other + " h3")}).id`), true);
  await evaluate(`document.querySelector(${js(other + " .decision-open")}).focus()`);
  await api("task_update", { ...argumentsFor(project, target), title: renamed + " again", author: AGENT });
  await contains(other + " h3", renamed + " again");
  assert.equal(await evaluate(`document.activeElement === document.querySelector(${js(other + " .decision-open")})`), true,
    "Focus stays on the ID button; it is on " + await active());
  await evaluate(`document.querySelector(${js(option(other, 1))}).focus()`);
  const successor = await evaluate(`document.querySelector(${js(other)}).nextElementSibling.dataset.taskId`);
  await api("task_answer", { ...argumentsFor(project, target), answer: 1, author: AGENT });
  await gone(other);
  assert.equal(await evaluate("document.activeElement.closest('.dcard')?.dataset.taskId ?? null"), successor,
    "Focus moves to the next card when its card leaves; it is on " + await active());
  await api("task_reopen", { ...argumentsFor(project, target), author: AGENT });
  await ready(other);
}

/** Load more with a dirty draft appends the next page and keeps the dirty card and its draft. */
async function loadMoreDirty(base, api, fixture, round) {
  await navigate(address(base, { view: "decisions" }));
  await ready(CARDS);
  const project = fixture.projects.BCN;
  const [first] = fixture.ids.BCN.decisions;
  const selector = card(project, first);
  await reveal(selector);
  const before = (await shown()).length;
  await stageFirstChoice(selector);
  const title = "Hold the first lantern order " + round;
  await api("task_update", { ...argumentsFor(project, first), title, author: AGENT });
  await wait(async () => await exists(LOAD_MORE), "Load more offered");
  await click(LOAD_MORE_IDLE);
  await wait(async () => (await shown()).length > before, "Load more appends the next page over a dirty draft");
  assert.equal(await node(reason(selector), "value"), REASON);
  assert.notEqual(await text(selector + " h3"), title, "The dirty card keeps its title until it settles");
  await cancel(selector);
  await contains(selector + " h3", title);
  await gone(selector + " .confirm");
}

/** A long first option wraps its label and keeps "Recommended" whole (F2). */
async function longOption(base, api, fixture) {
  const project = fixture.projects.BCN;
  const label = "Commission the harbour entrance lantern with the red sector filter before the winter storms arrive";
  const added = await api("task_add", { project, parent: fixture.ids.BCN.root, type: "decision",
    title: "Which sector filter goes first?", options: [label, "Defer"], author: AGENT });
  await navigate(address(base, { view: "decisions" }));
  const selector = card(project, added.id);
  await reveal(selector);
  const rec = selector + " [data-option='1'] .rec";
  const metrics = await evaluate(`(()=>{const r=document.querySelector(${js(rec)}),b=r.parentElement;
    const box=r.getBoundingClientRect(),line=parseFloat(getComputedStyle(r).lineHeight)||box.height;
    return {lines:Math.round(box.height/line),fits:b.scrollWidth<=b.clientWidth,page:document.documentElement.scrollWidth<=innerWidth}})()`);
  assert.deepEqual(metrics, { lines: 1, fits: true, page: true });
  assert(await evaluate(`(()=>{
    const button=document.querySelector(${js(rec)}).parentElement;
    const node=[...button.childNodes].find(child=>child.textContent===${js(label)});
    if(!node)return false;
    const range=document.createRange();range.selectNodeContents(node);
    const lines=[...range.getClientRects()],bounds=button.getBoundingClientRect();
    return lines.length>1&&lines.every(r=>r.left>=bounds.left&&r.right<=bounds.right&&r.top>=bounds.top&&r.bottom<=bounds.bottom);
  })()`), "The complete option label wraps inside its button");
  await api("task_answer", { project, task: added.id, answer: 2, author: AGENT });
}

const MODAL_TITLE = MODAL + " #modal-title";
const SECONDARY = MODAL + " [data-dialog=decision]";

/** Retry on the read-error block of Needs you recovers an unreadable project and toasts (P24). */
async function retryRead(base, fixture) {
  const path = fixture.projects.HRB;
  await rename(path, path + "-moved");
  try {
    await navigate(base);
    await contains(NEEDS + " .needs-read-errors .readerr", "HRB could not be read: ");
  } finally {
    await rename(path + "-moved", path);
  }
  await click(NEEDS + ' .needs-read-errors .readerr button');
  await contains("#toasts", "HRB is readable again.");
  await gone(NEEDS + " .needs-read-errors .readerr");
}

async function openTaskDecision() {
  const layer = MODAL + " [data-dialog=task]";
  if (await exists(layer + '[data-tab="work"]')) {
    await click(layer + " .task-work > details > summary");
    await click(layer + " [data-preview=decision]");
  }
  await click(layer + " .dcard .decision-open");
}

/**
 * Layers: a decision dialog over the task dialog. A change made while it is on top leaves the task dialog stale until
 * the decision dialog closes (discardTop); cancelling a draft in a layer runs its deferred refresh (settleDraft); and
 * replacing layers that hold drafts asks once per navigation, declined or accepted.
 */
async function layerStack(base, api, fixture, round) {
  await navigate(base);
  const project = fixture.projects.BCN;
  const { root } = fixture.ids.BCN;
  await click(row(project, root));
  await ready(MODAL + " [data-dialog=task]");
  await openTaskDecision();
  await ready(SECONDARY);
  const original = (await api("task_show", argumentsFor(project, root))).title;
  const task = original + ", round " + round;
  await api("task_update", { ...argumentsFor(project, root), title: task, author: AGENT });
  const decision = SECONDARY + " .dcard";
  const [shown] = await evaluate(`[...document.querySelectorAll(${js(decision)})].map(e=>e.dataset.taskId)`);
  const title = "Order the lantern by berth " + round;
  await click(option(decision, 1));
  await type(reason(decision), REASON);
  await api("task_update", { ...argumentsFor(project, shown), title, author: AGENT });
  await contains(MODAL + " [data-deferred]", "Your draft is kept.");
  await cancel(decision);
  await gone(MODAL + " [data-deferred]");
  await contains(decision + " h3", title);

  await click(CLOSE);
  await gone(SECONDARY);
  await contains(MODAL_TITLE, task);
  await openTaskDecision();
  await ready(SECONDARY);
  await click(option(decision, 1));
  await type(reason(decision), REASON);
  const declined = session.expectDialog({ accept: false });
  await click(decision + " .ctx button");
  await declined.answered();
  assert(await exists(SECONDARY), "A declined discard keeps the decision dialog");
  assert.equal(await node(reason(decision), "value"), REASON);
  const accepted = session.expectDialog({ accept: true });
  await click(decision + " .ctx button");
  await accepted.answered();
  await ready(MODAL + " [data-dialog=task]");
  await gone(SECONDARY);
  const layerRoot = () => evaluate(`document.querySelector("dialog#modal[open] [data-dialog], dialog#modal[open] [data-form]")
    ?.outerHTML.slice(0, 200) ?? null`);
  for (let before = await layerRoot(); before !== null; before = await layerRoot()) {
    await click(CLOSE);
    await wait(async () => await layerRoot() !== before, "The closed layer is replaced or gone");
  }
  await api("task_update", { ...argumentsFor(project, root), title: original, author: AGENT });
}

/**
 * A layer that loses the top while its refresh fetch is held applies nothing and stays stale: the task dialog's
 * title changes only after the decision dialog opened over it closes (discardTop).
 */
async function layerLosesTop(base, api, fixture, round) {
  await navigate(base);
  const project = fixture.projects.BCN;
  const { root } = fixture.ids.BCN;
  await click(row(project, root));
  await ready(MODAL + " [data-dialog=task]");
  const original = await text(MODAL_TITLE);
  await evaluate(`window.coveredTask = document.querySelector(${js(MODAL + " [data-dialog=task]")});void 0`);
  let armed = false;
  let held = 0;
  const hold = await interceptRequests("*/api/TaskService/taskShow*", ({ postData }) => {
    if (!armed || readRequest(postData).task !== root) return "continue";
    held += 1;
    return "hold";
  });
  try {
    armed = true;
    const title = original + ", held " + round;
    await api("task_update", { ...argumentsFor(project, root), title, author: AGENT });
    await wait(() => held > 0, "The task dialog's refresh fetch is held");
    await openTaskDecision();
    await ready(SECONDARY);
    const before = await text(SECONDARY + " .dcard h3");
    armed = false;
    await hold.release();
    // The queue runs one part at a time: a change of another project shows in the sidebar only after the held part ended.
    const other = fixture.projects.ATL;
    const refreshed = await watchOverview(other);
    await api("task_update", { ...argumentsFor(other, fixture.ids.ATL.root), desc: "Barrier, round " + round,
      author: AGENT });
    await refreshed("The held refresh part ended");
    assert.equal(await text(SECONDARY + " .dcard h3"), before, "The decision dialog is unchanged");
    assert.equal(await evaluate("window.coveredTask.querySelector('h2').textContent"), original);
    const requests = await captureRequests(() => click(CLOSE));
    await gone(SECONDARY);
    assert(requests.some(({ url, postData }) => url.endsWith("/taskShow") && readRequest(postData).task === root),
      "Closing the decision dialog refreshes the task dialog below it (discardTop)");
    await contains(MODAL_TITLE, title);
    await click(CLOSE);
    await gone(MODAL);
    await api("task_update", { ...argumentsFor(project, root), title: original, author: AGENT });
  } finally {
    await hold.remove();
  }
}

/**
 * Opens the All scope once the page shows the daemon's open decisions as the suite's preceding write left them: the live
 * refresh for that write re-sorts the list and moves everything below the changed card, Load more included. The wait
 * detects only writes that change the open count; a write that leaves the count unchanged is not waited for.
 */
async function allScope(base, api, selector) {
  await navigate(address(base, { view: "decisions", scope: "all" }));
  await wait(async () => await text("[data-scope=open] .tabcount") === String((await api("project_status", { all: true })).counts.open_decisions),
    "The page counts the open decisions the daemon holds");
  await reveal(selector);
  // Answered decisions sort after the open ones, so the second page keeps the card on screen once it is answered.
  const moreShown = () => evaluate(`Boolean(document.querySelector(${js(LOAD_MORE)})?.checkVisibility())`);
  if (await moreShown()) {
    const before = (await shown()).length;
    await pressElement(LOAD_MORE_IDLE, "Clickable " + LOAD_MORE_IDLE, async () => !await moreShown());
    await wait(async () => (await shown()).length > before, "The second page of All");
  }
}

async function lostReply(base, api, fixture) {
  const project = fixture.projects.BCN;
  const id = fixture.ids.BCN.decisions[1];
  const selector = card(project, id);
  await allScope(base, api, selector);
  await click(option(selector, 2));
  await ready(selector + " .confirm");
  let replies = 0;
  const lost = await interceptRequests("*/api/DecisionService/taskAnswer*", ({ postData }) => {
    const sent = readRequest(postData);
    assert.deepEqual([sent.project, sent.task, sent.answer], [project, id, 2]);
    replies++;
    return { fulfill: { status: 503, headers: { "content-type": "text/plain" }, body: "Service Unavailable" } };
  });
  try {
    await record(selector);
    await contains(selector + " .answer-line", "Harbourlamp");
  } finally {
    await lost.remove();
  }
  assert.equal(replies, 1);
  assert(!(await exists(selector + " .confirm")), "No live confirm panel beside the answered state");
  assert(!(await exists(selector + " [data-answer-conflict]")), "The owner's own answer is not a conflict");
  await answeredCard(api, project, id, "option 2 of 2", null);
  await api("task_reopen", { ...argumentsFor(project, id), author: AGENT });

  await allScope(base, api, selector);
  await stageFirstChoice(selector);
  await record(selector);
  await contains("#toasts", 'Recorded "Northlight" for ' + id + ".");
  await focusIn(selector + " .decision-open");
  await answeredCard(api, project, id, "option 1 of 2", REASON);
  assert(!(await exists(selector + " .confirm")));
  await api("task_reopen", { ...argumentsFor(project, id), author: AGENT });
}

/** A re-read that fails after a recorded answer reports a read error, never a refusal (2.1). */
async function readFailsAfterAnswer(base, api, fixture) {
  const project = fixture.projects.BCN;
  const id = fixture.ids.BCN.decisions[1];
  const selector = card(project, id);
  await allScope(base, api, selector);
  await click(option(selector, 1));
  await ready(selector + " .confirm");
  let answered = false;
  const failing = await interceptRequests("*/api/*Service/task*", ({ url, postData }) => {
    // The list read of the live refresh would replace the read error with the answered row, so it is held meanwhile.
    if (answered && url.endsWith("/taskDecisions")) return "hold";
    if (readRequest(postData).task !== id) return "continue";
    if (url.endsWith("/taskAnswer")) answered = true;
    if (!answered || !url.endsWith("/taskShow")) return "continue";
    return {
      fulfill: { status: 503, headers: { "content-type": "text/plain" }, body: "Service Unavailable" },
    };
  });
  try {
    await record(selector);
    await contains("#toasts", 'Recorded "Northlight" for ' + id + ".");
    await contains(selector + " .refusal", "Ori did not read " + id + ".");
    await wait(() => failing.held() > 0, "The list read of the live refresh is held");
    assert(!(await text(selector)).includes("did not record"));
    assert.equal((await api("task_show", argumentsFor(project, id))).resolution, "answered");
  } finally {
    await failing.remove();
  }
  assert(!(await text(selector)).includes("did not record"), "A recorded answer is never shown as refused");
  await contains(selector + " .answer-line", "Northlight");
  await wait(async () => !await exists(selector + " .refusal"), "The answered row clears the read error");
  assert(!(await text(selector)).includes("did not record"), "A recorded answer is never shown as refused");
  assert.equal((await api("task_show", argumentsFor(project, id))).resolution, "answered");
  await api("task_reopen", { ...argumentsFor(project, id), author: AGENT });
}

/**
 * A refresh that reaches the card while its submit is in flight does not disturb it: the first page of a two-page
 * refresh is held, Record is pressed with its reply held too, and the second page then carries the answered row.
 */
async function refreshDuringSubmit(base, api, fixture) {
  const project = fixture.projects.BCN;
  const [, picked, other] = fixture.ids.BCN.decisions;
  const selector = card(project, picked);
  await allScope(base, api, selector);
  await click(option(selector, 2));
  await ready(selector + " .confirm");
  let armed = false;
  let heldPage = 0;
  const page = await interceptRequests("*/api/DecisionService/taskDecisions*", ({ postData }) => {
    if (!armed || "cursor" in readRequest(postData)) return "continue";
    heldPage += 1;
    return "hold";
  });
  const reply = await interceptRequests("*/api/DecisionService/taskAnswer*", () => "hold");
  try {
    armed = true;
    const title = "Choose the reserve supplier";
    await api("task_update", { ...argumentsFor(project, other), title, author: AGENT });
    await wait(() => heldPage > 0, "The first page of the refresh is held");
    armed = false;
    await record(selector);
    await wait(async () => await attr(selector + " form", "aria-busy") === "true", "The submit is in flight");
    // The answer replaces the form, so check cleanup on the original controls.
    assert(await evaluate(`(()=>{
      const form=document.querySelector(${js(selector + " form[aria-busy=true]")});
      const submit=form.querySelector('button[type=submit]');
      window.pendingDecision={form,submit};
      const style=getComputedStyle(submit,'::before');
      return submit.checkVisibility({opacityProperty:true,visibilityProperty:true}) &&
        style.content==='""' && style.display!=='none' && style.visibility==='visible' &&
        Number(style.opacity)>0 && parseFloat(style.width)>0 && parseFloat(style.height)>0 &&
        parseFloat(style.borderTopWidth)>0 && style.borderTopStyle==='solid';
    })()`), "The pending indicator is visible on the submit button");
    assert.equal(await attr(selector + " form button[type=submit]", "aria-disabled"), "true");
    await page.release();
    await contains(card(project, other) + " h3", title);
    assert(await exists(selector + " .confirm"), "The refresh leaves the card in flight alone");
    await reply.release();
  } finally {
    await page.remove();
    await reply.remove();
  }
  await contains(selector + " .answer-line", "Harbourlamp");
  assert.deepEqual(await evaluate(`(()=>{
    const {form,submit}=window.pendingDecision;
    delete window.pendingDecision;
    return [form.getAttribute('aria-busy'),submit.getAttribute('aria-disabled')];
  })()`), [null, null], "The completed submission clears both busy attributes");
  await answeredCard(api, project, picked, "option 2 of 2", null);
  assert(!(await exists(selector + " .confirm")));
  await api("task_reopen", { ...argumentsFor(project, picked), author: AGENT });
}

/** `w` on a list card writes an answer and `R` or Reopen decision reviews before the write (S44, S53). */
async function listCardKeys(base, api, fixture) {
  const project = fixture.projects.BCN;
  const id = fixture.ids.BCN.decisions[2];
  if ((await api("task_show", argumentsFor(project, id))).resolution === "answered") {
    await api("task_reopen", { ...argumentsFor(project, id), author: AGENT });
  }
  const selector = card(project, id);
  const press = (name) => evaluate(`document.activeElement.dispatchEvent(new KeyboardEvent("keydown",{key:${js(name)},bubbles:true,cancelable:true}))`);
  await allScope(base, api, selector);
  await evaluate(`document.querySelector(${js(selector + " .decision-open")}).focus()`);
  assert(await evaluate(`document.activeElement.dispatchEvent(new KeyboardEvent("keydown",
    {key:"w",bubbles:true,cancelable:true,altKey:true}))`), "Modified keys leave the card alone");
  const handled = await evaluate(`(() => {
    const button = document.activeElement;
    let handledOnCard = false;
    button.closest(".dcard").addEventListener("keydown", event => {
      handledOnCard = event.defaultPrevented;
    }, { once: true });
    button.dispatchEvent(new KeyboardEvent("keydown", { key: "w", bubbles: true, cancelable: true }));
    return handledOnCard;
  })()`);
  assert(handled, "The inline card consumes w before the page");
  await ready(selector + " textarea[name=answer]");
  assert(await evaluate("document.activeElement.matches('textarea[name=answer]')"), "w focuses the written answer");
  await cancel(selector);
  await api("task_answer", { ...argumentsFor(project, id), answer: 2, author: OWNER });
  await allScope(base, api, selector);
  await ready(selector + " .answer-line");
  const reopen = selector + " [data-focus^='decision-reopen:']";
  const review = selector + " [data-reopen-review]";
  const reopened = async (action) => (await captureRequests(action)).filter((call) => call.url.endsWith("/taskReopen"));
  assert.equal((await reopened(async () => {
    await click(reopen);
    await ready(review);
    await cancel(review);
    await gone(review);
  })).length, 0, "Reopen decision writes nothing before the review is confirmed");
  assert.equal((await api("task_show", argumentsFor(project, id))).resolution, "answered");
  const calls = await reopened(async () => {
    await evaluate(`document.querySelector(${js(selector + " .decision-open")}).focus()`);
    await press("R");
    await ready(review);
    await type(reason(review), REASON);
    await record(review);
    await gone(review);
  });
  assert.equal(calls.length, 1);
  const request = readRequest(calls[0].postData);
  assert.equal(request.reason, REASON);
  assert.deepEqual(request.author, OWNER);
  assert.equal((await api("task_show", argumentsFor(project, id))).resolution, "open");
}

/** A blocked task with a waiting flow counts once in the badge, and the tooltip parts add up to it. */
async function blockedAndWaiting(base, api, fixture) {
  const project = fixture.projects.BCN;
  const badge = "#sidebar .views a[href='/'] .count-you";
  const attention = async () => (await api("project_status", { all: true })).counts.attention;
  const { id: earlier } = await api("task_add", { project, type: "task", title: "Blocked earlier", author: AGENT });
  await api("task_update", { project, task: earlier, status: "blocked", reason: "Waiting for a part.", author: AGENT });
  const before = await attention();
  const { id } = await api("task_add", { project, type: "task", title: "Blocked and waiting", author: AGENT });
  await api("task_update", { project, task: id, status: "in-progress", author: AGENT });
  await api("task_update", { project, task: id, status: "blocked", reason: "Waiting on a reply.", author: AGENT });
  await api("flow_start", { project, task: id, author: AGENT });
  await api("flow_await", { project, task: id, reason: "Needs the harbour master.", wait_key: "blocked-and-waiting", author: AGENT });
  assert.equal(await attention(), before + 1, "The server counts the task once");
  await navigate(base);
  await wait(async () => await text(badge) === String(before + 1), "The badge counts the task once");
  const parts = (await attr(badge, "title")).split(", ");
  assert.equal(parts.reduce((sum, part) => sum + Number.parseInt(part, 10), 0), before + 1, "The tooltip adds up to the badge: " + parts);
  assert(parts.some((part) => part.endsWith("blocked")), "The tooltip names the blocked count: " + parts);
  const blockedRow = row(project, id, NEEDS + " [data-group=blocked]");
  await ready(blockedRow);
  const pairs = (items) => items.map((item) => [item.project, item.id]);
  const listed = pairs((await api("task_list", { all: true, attention: "blocked" })).items);
  const { blocked } = await api("project_status", { all: true });
  assert.notDeepEqual(pairs(blocked), listed, "The task list and the status order these tasks differently");
  assert.deepEqual(await evaluate(`[...document.querySelectorAll(${js(NEEDS + " [data-group=blocked] .qrow")})]
    .map(e=>[e.dataset.project,e.dataset.taskId])`), listed, "Blocked tasks in the order of the task list");
  const mark = await evaluate(`(()=>{const r=document.querySelector(${js(blockedRow)});
    const key=r.querySelector(":scope > .qrow-key"),m=key?.querySelector(":scope > .id + .flow-mark");
    return m&&{state:m.querySelector(".flow-dot")?.dataset.state,label:m.getAttribute("aria-label"),title:m.title,
      beforeTitle:key.nextElementSibling.classList.contains("t")}})()`);
  assert(mark, "A blocked row carries the flow mark between the ID and the title");
  assert.equal(mark.state, "waiting");
  assert(mark.label.includes("blocked-and-waiting") && mark.title === mark.label, "The mark names the wait key: " + js(mark));
  assert.equal(mark.beforeTitle, true);
  await api("flow_close", { project, task: id, outcome: "Closed by the check.", author: AGENT });
  for (const task of [id, earlier]) await api("task_update", { project, task, status: "in-progress", author: AGENT });
  await navigate(base);
}

/** Reopening from a dialog's actions menu reviews first and raises no page error. */
async function dialogReopen(base, api, fixture) {
  const project = fixture.projects.BCN;
  const id = fixture.ids.BCN.decisions[2];
  await api("task_answer", { ...argumentsFor(project, id), answer: 1, author: OWNER });
  const before = errors.length;
  await navigate(address(base, { project, tproject: project, decision: id }));
  await ready(MENU);
  await click(MENU);
  await click(BAR + " [data-key=R]");
  await ready(MODAL + " [data-reopen-review]");
  await record(MODAL + " [data-reopen-review]");
  await contains("#toasts", "Reopened " + id);
  await wait(async () => (await api("task_show", argumentsFor(project, id))).resolution === "open", "Reopened");
  await ready(SECONDARY + " [data-option]");
  await gone(SECONDARY + " [data-reopen-review]");
  assert.deepEqual(errors.slice(before), [], "No page error after the reopen review");
  await navigate(base);
}

/** The Move form offers only readable projects, and a destination that fails after the form opened is refused with the daemon's wording. */
async function moveDestinations(base, api, fixture) {
  const { BCN: project, ATL: destination, HRB: unreadable } = fixture.projects;
  const { id } = await api("task_add", { project, type: "task", title: "Move destinations", author: AGENT });
  const open = async () => {
    await navigate(address(base, { project, tproject: project, task: id }));
    await ready(MODAL + " [data-action=m]");
    await click(MODAL + " [data-action=m]");
    await ready(MOVE + " [name=to_project]");
  };
  await rename(unreadable, unreadable + "-moved");
  try {
    await navigate(base);
    await wait(() => evaluate(`Boolean(document.querySelector('#sidebar .proj-entry[data-project=${js(unreadable)}] .err'))`),
      "The unreadable project is marked");
    await open();
    const values = await evaluate(`[...document.querySelectorAll(${js(MOVE + " [name=to_project] option")})].map(e=>e.value)`);
    assert(!values.includes(unreadable), "An unreadable project is not a destination: " + js(values));
    assert(values.includes(destination));
  } finally {
    await rename(unreadable + "-moved", unreadable);
  }
  await open();
  await evaluate(`(()=>{const e=document.querySelector(${js(MOVE + " [name=to_project]")});e.value=${js(destination)};
    e.dispatchEvent(new Event("change",{bubbles:true}))})()`);
  await wait(async () => !(await node(MOVE + " [name=parent]", "disabled")), "Destination parents loaded");
  await rename(destination, destination + "-moved");
  try {
    await record(MOVE);
    await ready(MOVE + " .refusal");
    const refused = await evaluate(`document.querySelector(${js(MOVE + " .refusal")}).textContent`);
    const origin = "http://127.0.0.1:" + fixture.port;
    const direct = await (await httpFetch(origin + "/api/TaskService/taskShow", { method: "POST",
      headers: { Origin: origin, "Content-Type": "application/json" }, body: js({ project: destination, task: id }) })).json();
    assert.equal(direct.code, "project_unavailable");
    assert(refused.includes(direct.message) && refused.includes(direct.fix) && refused.includes("project_unavailable"), refused);
    assert(!refused.includes("failed inside the daemon"), refused);
  } finally {
    await rename(destination + "-moved", destination);
  }
  await click(MODAL + " .close-x");
  await navigate(base);
}

/** Someone else answers a decision whose card only holds a selection: the plain answered card, no conflict line. */
async function answeredElsewhere(base, api, fixture) {
  const project = fixture.projects.BCN;
  const id = fixture.ids.BCN.decisions[1];
  const selector = card(project, id);
  await allScope(base, api, selector);
  await click(option(selector, 1));
  await ready(selector + " .confirm");
  await api("task_answer", { ...argumentsFor(project, id), answer: 2, author: AGENT });
  await contains(selector + " .answer-line", "Harbourlamp");
  assert(!(await exists(selector + " .confirm")), "No live panel beside the answered state");
  assert(!(await exists(selector + " [data-answer-conflict]")), "The conflict line needs a pressed Record answer");
  await api("task_reopen", { ...argumentsFor(project, id), author: AGENT });
}

/** Another author answers while the dialog holds a typed draft: Reload shows the answered card with the lost draft. */
async function answeredWhileTyping(base, api, fixture) {
  const project = fixture.projects.BCN;
  const id = fixture.ids.BCN.decisions[1];
  const dialog = card(project, id, MODAL);
  const alert = dialog + " [data-answer-conflict]";
  const open = async () => {
    await navigate(address(base, { view: "decisions", tproject: project, decision: id }));
    await ready(dialog + " .opts");
  };
  const reload = async () => {
    await ready(MODAL + " [data-deferred]");
    await click(MODAL + " [data-deferred] button");
    await contains("#toasts", "Reloaded " + id + ".");
    assert(!(await text("#toasts")).includes("draft was kept"), "The draft was released, not kept");
    assert(!(await exists(dialog + " .confirm")), "No live panel beside the answered state");
  };
  const reopen = async () => {
    await click(CLOSE);
    await gone(MODAL);
    await api("task_reopen", { ...argumentsFor(project, id), author: AGENT });
  };

  await open();
  await click(option(dialog, 1));
  await type(reason(dialog), REASON);
  await api("task_answer", { ...argumentsFor(project, id), answer: 2, author: AGENT });
  await reload();
  await contains(dialog + " .answer-line", "Harbourlamp");
  await contains(alert, "while you were typing. Your answer was not recorded.");
  await contains(alert, AGENT.agent);
  await contains(alert + " [data-unsent]", "option 1 “Northlight”");
  await contains(alert + " [data-unsent]", REASON);
  const stamp = await attr(alert + " time", "datetime");
  assert.equal(stamp, await attr(dialog + " .answer-line time", "datetime"), "The line carries the answer time");
  await reopen();

  await open();
  await click(option(dialog, 1));
  await type(reason(dialog), REASON);
  await click(option(dialog, 0));
  const answerField = dialog + ' textarea[name="answer"]';
  await type(answerField, WRITTEN);
  await click(dialog + " [data-toggle-written]");
  assert(await evaluate('!window.dispatchEvent(new Event("beforeunload",{cancelable:true}))'), "The unsent answer remains guarded");
  assert(await evaluate("document.querySelector(" + js(option(dialog, 1)) + ").checkVisibility()"));
  assert.equal(await node(dialog + " button[type=submit]", "disabled"), true);
  await click(option(dialog, 2));
  await click(option(dialog, 0));
  assert.equal(await node(answerField, "value"), WRITTEN);
  assert.equal(await node(reason(dialog), "value"), REASON, "Retain the rationale when switching to a custom answer");
  await cancel(dialog);
  await click(option(dialog, 0));
  assert.equal(await node(answerField, "value"), "");
  assert.equal(await node(reason(dialog), "value"), "");
  await type(reason(dialog), REASON);
  await api("task_answer", { ...argumentsFor(project, id), answer: 2, author: AGENT });
  await reload();
  await contains(alert + " [data-unsent]", REASON);
  assert.equal(await evaluate("document.querySelectorAll(" + js(alert + " [data-unsent] p") + ").length"), 1,
    "Only the reason when no answer text was typed");
  await reopen();

  await open();
  await click(option(dialog, 1));
  await type(reason(dialog), REASON);
  await api("task_answer", { ...argumentsFor(project, id), answer: 1, author: OWNER });
  await reload();
  await contains(dialog + " .answer-line", "Northlight");
  assert(!(await exists(alert)), "The owner's own answer from another session is not lost");
  await reopen();
}

async function phoneMenu(base, fixture) {
  await navigate(base);
  await ready(CARDS);
  await click("#top .browse");
  await ready('#sidebar[data-sheet="open"]');
  const menu = "#sidebar .wsnav";
  await contains(menu, "Needs you");
  await contains(menu, "Decisions");
  await contains(menu, "Timeline");
  await checkScreen(fixture.known);
  await click(menu + ' a[href="/?view=decisions"]');
  await gone('#sidebar[data-sheet="open"]');
  await ready("#view [data-view=decisions] .dcard");
  await screen(fixture.known);
}

async function startEmpty() {
  const project = join(directory, "HRB");
  await mkdir(project);
  const started = await startDaemon({ binary: ori, home: join(directory, "empty-home"), port: "0", extraArguments: [], wait,
    name: "The isolated HRB" });
  emptyDaemon = started.daemon;
  await adminApi(started.port)("project_add", { project, key: "HRB" });
  return started.base;
}

const METRIC_COLOURS = {
  light: { you:"rgb(99, 56, 196)", blocked:"rgb(197, 40, 32)", waiting:"rgb(99, 56, 196)", active:"rgb(0, 107, 112)", zero:"rgb(89, 101, 119)", line:"rgb(221, 226, 234)" },
  dark: { you:"rgb(191, 166, 255)", blocked:"rgb(245, 136, 128)", waiting:"rgb(191, 166, 255)", active:"rgb(79, 209, 203)", zero:"rgb(138, 151, 168)", line:"rgb(35, 45, 59)" },
};

/** Per tone: edge and value colour; a zero metric loses its tone and takes the faint value on a line edge. */
async function metricColours() {
  for (const [scheme, colours] of Object.entries(METRIC_COLOURS)) {
    await cdp("Emulation.setEmulatedMedia", { features:[{ name:"prefers-color-scheme", value:scheme }] });
    const metrics = await evaluate(`[...document.querySelectorAll(".metrics .metric")].map((m)=>{
      const s=getComputedStyle(m);return {tone:m.dataset.tone,zero:m.hasAttribute("data-zero"),value:getComputedStyle(m.querySelector("strong")).color,
        count:m.querySelector("strong").textContent,edge:s.boxShadow}})`);
    assert(metrics.length === 4, "Four metrics in " + scheme);
    for (const metric of metrics) {
      assert.equal(metric.zero, metric.count === "0", "data-zero follows the value " + js(metric));
      const edge = metric.zero ? colours.line : colours[metric.tone];
      assert.equal(metric.value, metric.zero ? colours.zero : colours[metric.tone], "Metric value " + scheme + " " + js(metric));
      assert.equal(metric.edge, edge + " 0px 2px 0px 0px inset", "Metric edge " + scheme + " " + js(metric));
    }
  }
  await cdp("Emulation.setEmulatedMedia", { features:[{ name:"prefers-color-scheme", value:"" }] });
}

async function calm(base) {
  await navigate(base);
  await contains(NEEDS + " [data-calm] h3", "Nothing needs you right now");
  assert(await evaluate("getComputedStyle(document.querySelector('[data-calm] .calm')).textAlign==='center'"));
  await contains(NEEDS + " [data-calm] p",
    "No open decisions, no blocked tasks and no flows waiting on a reply. New ones appear here as agents work.");
  assert(!(await exists(NEEDS + " [data-group]")), "Groups without rows stay out of the page");
  assert.equal(await exists(".metrics .needs-jump"), false);
  await metricColours();
  await screen(EMPTY_KNOWN);
}

/** S25: an unreadable project in scope replaces the calm panel with its read error at the head of the queue. */
async function calmUnreadable(base) {
  const path = join(directory, "HRB");
  await rename(path, path + "-moved");
  try {
    await navigate(base);
    await contains(NEEDS + " .queue .needs-read-errors .readerr", "HRB could not be read: ");
    assert(!(await exists(NEEDS + " [data-calm]")), "The calm panel is not rendered beside an unreadable project");
    assert.equal(await evaluate("document.querySelector('.queue').firstElementChild.matches('.needs-read-errors')"), true);
    await navigate(base + "?" + new URLSearchParams({ project: path }));
    await contains("#view .project-callout h2", "This project could not be read");
    assert(!(await exists("#view [data-calm]")), "The project scope shows no calm panel");
  } finally {
    await rename(path + "-moved", path);
  }
  await navigate(base);
  await contains(NEEDS + " [data-calm] h3", "Nothing needs you right now");
  assert(!(await exists(NEEDS + " .needs-read-errors .readerr")), "A readable project has no read error");
}

async function decisionAndWaiting(base) {
  const project = join(directory, "HRB");
  const api = adminApi(new URL(base).port);
  const { id } = await api("task_add", { project, type: "decision", title: "Which beacon?", options: ["East", "West"], author: AGENT });
  const write = { project, task: id, author: AGENT };
  await api("flow_start", write);
  await api("flow_await", { ...write, reason: "Choose", wait_key: id });
  await navigate(base);
  const selector = card(project, id);
  await ready(selector);
  const badge = "#sidebar .views a[href='/'] .count-you";
  assert.deepEqual(await shown(), [[project, id]]);
  assert.equal(await exists(row(project, id)), false);
  assert.equal(await text(badge), "1");
  await click(option(selector, 1));
  await record(selector);
  await ready(selector + " .answer-line");
  await ready(row(project, id, NEEDS + " [data-group=waiting]"));
  assert(await exists(selector + " .answer-line"), "The kept answer does not hide its waiting flow");
  assert.equal(await text(NEEDS + " [data-count=decisions]"), "0");
  assert.equal(await text(badge), "1");
  await api("flow_resume", { ...write, answer: "East", wait_key: id });
  await api("flow_close", { ...write, outcome: "Chosen" });
}

async function needsDecisionCap(base) {
  const project = join(directory, "HRB");
  const api = adminApi(new URL(base).port);
  const add = (n) => api("task_add", {
    project, type: "decision", title: "Decision " + n, options: ["Yes", "No"], author: AGENT,
  });
  const more = NEEDS + " [data-more]";
  const badge = "#sidebar .views a[href='/'] .count-you";
  async function check(total) {
    const extra = total - NEEDS_DECISION_LIMIT;
    const header = total + (total === 1 ? " decision" : " decisions");
    await wait(async () => await text(NEEDS + " [data-count=decisions]") === String(total), header);
    assert.equal(await text(badge), String(total));
    assert.equal(await attr('#sidebar [data-project=' + js(project) + '] .count-you', "title"),
      total + (total === 1 ? " open decision" : " open decisions"));
    const status = await api("project_status", { all: true });
    assert.deepEqual(await shown(), status.decisions_open.slice(0, NEEDS_DECISION_LIMIT).map((q) => [q.project, q.id]));
    assert.equal(await evaluate(`document.querySelectorAll(${js(more)}).length`), 1);
    if (extra > 0) {
      assert.equal(await attr(more, "data-more"), String(extra));
      assert.equal(await text(more + ":last-child"), "All decisions →");
    }
  }
  await add(1);
  await navigate(base);
  await check(1);
  for (let n = 2; n <= NEEDS_DECISION_LIMIT; n += 1) {
    await add(n);
    await check(n);
  }
  await check(6);
  await add(7);
  await cdp("Page.bringToFront");
  await check(7);
  await evaluate(`document.querySelector(${js(more)}).focus()`);
  await add(8);
  await check(8);
  assert(await exists(more + ":focus"));
  for (const total of [7, 6]) {
    const [[, task]] = await shown();
    await api("task_answer", { project, task, answer: 1, author: OWNER });
    await check(total);
    assert(await exists(more + ":focus"));
  }
  await add(9);
  await check(7);
  await evaluate(`(async()=>{
    const {updateMoreDecisions}=await import("/admin/decision_card.js");
    const link=document.querySelector(${js(more)});
    link.focus();
    updateMoreDecisions(link,0,0);
  })()`);
  assert(await exists(NEEDS + " h1:focus"), "A refresh that empties the section focuses the page heading");
  for (let remaining = 7; remaining > 0; remaining--) {
    await evaluate(`document.querySelector(${js(more)}).focus()`);
    assert(await exists(more + ":focus"));
    const [[, task]] = await shown();
    await api("task_answer", { project, task, answer: 1, author: OWNER });
    await wait(async () => await text(NEEDS + " [data-count=decisions]") === String(remaining - 1), "One fewer open decision");
  }
  await ready(NEEDS + " h1:focus");
}

const BAR = MODAL + " .decision-bar";
const MENU = BAR + " [aria-haspopup=menu]";
const EDIT = MODAL + " [data-form=edit]";
const MOVE = MODAL + " [data-form=move]";
const OPTIONS = EDIT + " .option-row textarea";

async function decisionActions(state, root, linked) {
  await ready(MENU);
  assert.equal(await exists(BAR + " > [data-action=R]"), state === "answered");
  assert.equal(await exists(BAR + " > [data-action=e]"), state === "open");
  assert.equal(await exists(BAR + " > [data-action=m]"), state !== "historical");
  await click(MENU);
  const entries = await evaluate(`[...document.querySelectorAll(${js(BAR + " [role=menuitem]")})]
    .map(e=>[e.firstChild.textContent,e.getAttribute("aria-disabled"),e.querySelector("small")?.textContent])`);
  const reason = state === "historical" ? ["true", "Archived branch is read-only"] : [null, null];
  assert.equal(await exists(SECONDARY + " [role=tab][data-tab=log]"), root);
  assert.equal(await exists(SECONDARY + " [data-edge]"), linked);
  assert.deepEqual(entries, [
    [state === "open" ? "Write an answer" : "Reopen decision", state === "historical" ? "true" : null,
      state === "historical" ? "Archived branch is read-only" : null],
    ["Add note", ...reason],
    ...root ? [["Append log", ...reason]] : [],
    ["Edit question & options", state === "open" ? null : "true", state === "answered"
      ? "Reopen the decision before editing" : state === "open" ? null : "Archived branch is read-only"],
    ["Add a subtask", ...reason],
    ["Link to another task", ...reason],
    ...linked ? [["Remove a link…", ...reason]] : [],
    ["Move to another parent or project", state === "historical" ? "true" : null,
      state === "historical" ? "Archived branch is read-only" : null],
  ]);
  await click(BAR + " .menu-heading button");
}

async function rejectChangedOptions(selector) {
  const notice = selector + " [data-options-changed]";
  const requests = await captureRequests(async () => {
    await record(selector);
    await contains(notice, REASON);
  });
  assert(!requests.some(request => request.url.endsWith("/taskAnswer")));
  await focusIn(notice);
  assert(!await exists(selector + " .confirm"));
}

const mouse = (type, point) => cdp("Input.dispatchMouseEvent", { type, ...point, button: "left", buttons: type === "mouseReleased" ? 0 : 1, clickCount: 1 });

/** Presses on target and marks the node whose replacement the checks watch; the pointer stays down. */
async function pressTarget(target, marker) {
  const point = await wait(() => clickPoint(target), "Clickable " + target);
  await evaluate(`window.__held=document.querySelector(${js(marker)})`);
  await mouse("mouseMoved", point);
  await evaluate(`document.addEventListener("pointerdown",(e)=>{window.__pointerId=e.pointerId},{once:true,capture:true})`);
  await mouse("mousePressed", point);
  return point;
}

async function assertNotReplaced(marker, message) {
  assert(await evaluate(`window.__held===document.querySelector(${js(marker)})`), message);
}

/** Presses on target, writes through the daemon while the pointer is down, and checks that no render replaced the nodes meanwhile. */
async function pressDuringWrite(project, target, write, marker) {
  const point = await pressTarget(target, marker);
  await session.waitForChange(project, write);
  await assertNotReplaced(marker, "No render replaces " + marker + " while the pointer is pressed");
  return point;
}

const HELD_RELEASE_DEADLINE_MS = 2000;
async function heldRefresh(base, api, fixture) {
  const project = fixture.projects.BCN;
  const { id: task } = await api("task_add", { project, type: "task", title: "Pressed row", author: AGENT });
  const row = "#view [role=treeitem][data-task-id=" + js(task) + "]";
  const route = () => evaluate("Object.fromEntries(new URL(location.href).searchParams)");
  for (const ending of ["release", "pointercancel"]) {
    const title = "Pressed row " + ending;
    await navigate(address(base, { project }));
    await ready(row);
    const point = await pressDuringWrite(project, row, () => api("task_update", { ...argumentsFor(project, task), title, author: AGENT }),
      "#view .tree-rows");
    if (ending === "release") {
      await mouse("mouseReleased", point);
      await wait(async () => (await route()).task === task, "The pressed row opens");
      await contains(row, title);
    } else {
      await evaluate(`document.dispatchEvent(new PointerEvent("pointercancel",{pointerId:window.__pointerId,pointerType:"mouse",bubbles:true}))`);
      // The deadline lies below the hold's time limit, so the limit alone cannot satisfy the check.
      await waitWithin(HELD_RELEASE_DEADLINE_MS, async () => (await text(row))?.includes(title),
        "The held render applies on pointercancel while the button is down, before the hold's time limit");
      await mouse("mouseReleased", point);
    }
    await navigate(base);
  }

  // A press that starts while the refresh's read is in flight.
  const title = "Pressed row, read in flight";
  await navigate(address(base, { project }));
  await ready(row);
  let armed = false;
  let held = false;
  const read = await interceptRequests("*/api/TaskService/taskList*", () => {
    if (!armed || held) return "continue";
    held = true;
    return "hold";
  });
  try {
    armed = true;
    await api("task_update", { ...argumentsFor(project, task), title, author: AGENT });
    await wait(() => held, "The refresh's read is held");
    const point = await pressTarget(row, "#view .tree-rows");
    await session.releaseResponse(read, "text", "/api/TaskService/taskList");
    await assertNotReplaced("#view .tree-rows", "No render replaces the rows when the read returns during a press");
    await mouse("mouseReleased", point);
    await wait(async () => (await route()).task === task, "The row pressed during the read opens");
    await contains(row, title);
  } finally {
    await read.remove();
  }
  await navigate(base);

  const { id: decision } = await api("task_add", { project, type: "decision", title: "Pressed decision", options: ["One", "Two"], author: AGENT });
  const selector = card(project, decision);
  await navigate(address(base, { view: "decisions" }));
  await reveal(selector);
  const point = await pressDuringWrite(project, selector + " .decision-open", () => api("task_update",
    { ...argumentsFor(project, decision), title: "Pressed decision, revised", author: AGENT }), selector);
  await mouse("mouseReleased", point);
  await ready(MODAL);
  await contains(MODAL, "Pressed decision, revised");
  await click(CLOSE);
  await gone(MODAL);
}

/** An open Actions menu is an interaction in progress: a refresh that changes what the menu lists waits for it to close. */
const ACTIONS_BUTTON = MODAL + " [data-dialog=task] .task-actions > .menu-wrap > button";
const ACTIONS_MENU = MODAL + " [data-dialog=task] .task-actions [role=menu]";
const menuOpen = () => evaluate(`(()=>{const m=document.querySelector(${js(ACTIONS_MENU)});return Boolean(m&&m.checkVisibility())})()`);
const escape = () => key("Escape");

async function heldMenu(base, api, fixture) {
  const project = fixture.projects.BCN;
  for (const closing of ["item", "escape", "pressed"]) {
    const { id: parent } = await api("task_add", { project, type: "task", title: "Menu parent " + closing, author: AGENT });
    const { id: task } = await api("task_add", { project, type: "task", title: "Menu child " + closing, author: AGENT });
    await navigate(address(base, { project, tproject: project, task, dtab: "work" }));
    await ready(ACTIONS_BUTTON);
    const move = () => api("task_move", { project, task, parent, author: AGENT });
    if (closing === "pressed") {
      const point = await wait(() => clickPoint(ACTIONS_BUTTON), "Clickable " + ACTIONS_BUTTON);
      await mouse("mouseMoved", point);
      await mouse("mousePressed", point);
      await session.waitForChange(project, move);
      await mouse("mouseReleased", point);
      await wait(menuOpen, "The pressed menu opens after release");
      assert(await menuOpen(), "The menu opened by a press with a refresh pending stays open");
    } else {
      await click(ACTIONS_BUTTON);
      await wait(menuOpen, "The Actions menu opens");
      await session.waitForChange(project, move);
      assert(await menuOpen(), "A refresh that changes the menu does not close it under the user");
    }
    if (closing === "item") {
      await click(ACTIONS_MENU + ' [role=menuitem][data-key=m]');
      await ready(MODAL + " [data-form=move]");
      await click(CLOSE);
    } else {
      await escape();
    }
    await contains(MODAL + " [data-dialog=task]", parent);
    await mouse("mouseMoved", { x: 0, y: 0 });
    await navigate(base);
  }
}

/** A project registered elsewhere re-renders the page; an open menu holds that render too. */
async function heldMenuProjectChange(base, api, fixture) {
  const project = fixture.projects.BCN;
  const { id: task } = await api("task_add", { project, type: "task", title: "Menu beside a new project", author: AGENT });
  await navigate(address(base, { project, tproject: project, task, dtab: "work" }));
  await ready(ACTIONS_BUTTON);
  await click(ACTIONS_BUTTON);
  await wait(menuOpen, "The Actions menu opens");
  const added = join(directory, "Registered while a menu is open");
  await mkdir(added);
  await session.waitForChange(added, () => api("project_add", { project: added, key: "MNU" }));
  assert(await menuOpen(), "A project registered elsewhere does not close the open menu");
  assert(!await exists('#sidebar .proj-entry[data-project=' + js(added) + "]"), "The sidebar waits for the menu to close");
  await escape();
  await ready('#sidebar .proj-entry[data-project=' + js(added) + "]");
  await navigate(base);
}

async function editDuringAnswer(base, api, fixture) {
  const project = fixture.projects.BCN;
  for (const replace of [true, false]) {
    const { id } = await api("task_add", { project, type: "decision", title: "Choose a crossing",
      options: ["Bridge", "Ferry"], author: AGENT });
    const scope = argumentsFor(project, id);
    const selector = card(project, id);
    await navigate(address(base, { view: "decisions" }));
    await reveal(selector);
    await click(option(selector, 1));
    await contains(selector + " .confirm b", "Bridge");
    await type(reason(selector), REASON);
    const before = await api("task_show", scope);
    const revisions = [];
    let held = false;
    const hold = await interceptRequests("*/api/*Service/task*", ({ url, postData }) => {
      const args = readRequest(postData);
      if (args.task !== id) return "continue";
      if (url.endsWith("/taskAnswer")) revisions.push(args.if_revision);
      if (held || !url.endsWith("/taskShow")) return "continue";
      held = true;
      return "hold";
    });
    try {
      await record(selector);
      await wait(() => held, "Verification read completed");
      const patch = replace ? { options: ["Tunnel", "Ferry"] } : { title: "Choose a river crossing" };
      await api("task_update", { ...scope, ...patch, author: AGENT });
      const edited = await api("task_show", scope);
      await hold.release();
      if (replace) {
        const notice = selector + " [data-options-changed]";
        await contains(notice, REASON);
        await focusIn(notice);
        assert(!await exists(selector + " .confirm"));
        await contains(option(selector, 1), "Tunnel");
        assert.equal((await api("task_show", scope)).resolution, "open");
        assert.deepEqual(revisions, [before.revision]);
      } else {
        await contains("#toasts", 'Recorded "Bridge" for ' + id + ".");
        await gone(selector);
        const recorded = await api("task_show", scope);
        assert.equal(recorded.answer, "Bridge");
        assert.equal(recorded.reason, REASON);
        assert.deepEqual(revisions, [before.revision, edited.revision]);
      }
    } finally {
      await hold.remove();
    }
    await navigate(base);
  }
}

/** A press on a button that is disabled when the pointer arrives waits for it to be enabled and then clicks it once. */
async function pressWaitsForEnabled(base) {
  await navigate(base);
  await ready("#view");
  await evaluate(`(()=>{
    const probe=document.createElement("button");
    probe.id="press-probe";probe.type="button";probe.disabled=true;probe.textContent="Probe";probe.dataset.clicks="0";
    probe.addEventListener("click",()=>{probe.dataset.clicks=String(Number(probe.dataset.clicks)+1);});
    document.body.append(probe);
    Object.defineProperty(probe,"disabled",{configurable:true,get(){
      probe.dataset.observed=String(probe.matches(":disabled"));
      queueMicrotask(()=>{delete probe.disabled;probe.disabled=false;});
      return true;
    }});
  })()`);
  await click("#press-probe");
  assert.equal(await attr("#press-probe", "data-observed"), "true");
  assert.equal(await attr("#press-probe", "data-clicks"), "1", "A disabled button is clicked once, after it is enabled");
  await evaluate(`document.querySelector("#press-probe").remove()`);
}

/** A target replaced while the pointer is down is a failure: the press is not repeated. */
async function pressFailsWhenTargetReplaced(base) {
  await navigate(base);
  await ready("#view");
  await evaluate(`(()=>{
    const probe=document.createElement("button");
    probe.id="replaced-probe";probe.type="button";probe.textContent="Probe";
    // Fixed, because the view renders after this and would move a probe in the page flow before the press reaches it.
    probe.style.cssText="position:fixed;left:50%;top:50%;z-index:2147483646";
    probe.addEventListener("pointerdown",()=>probe.replaceWith(probe.cloneNode(true)));
    document.body.append(probe);
  })()`);
  const repeated = pressesRepeated.length;
  await assert.rejects(click("#replaced-probe"), /no click on it followed/);
  assert.equal(pressesRepeated.length, repeated, "A press that failed is not counted as repeated");
  await evaluate(`document.querySelector("#replaced-probe").remove()`);
}

/** A press that goes down on another element is swallowed without moving the focus to it, and is repeated. */
async function swallowedPressKeepsFocus(base) {
  await navigate(base);
  await ready("#view");
  await evaluate(`(()=>{
    const probe=document.createElement("button");
    probe.id="covered-probe";probe.type="button";probe.textContent="Probe";probe.dataset.clicks="0";
    probe.style.cssText="position:fixed;left:50%;top:50%;z-index:2147483646";
    probe.addEventListener("click",()=>{probe.dataset.clicks=String(Number(probe.dataset.clicks)+1);});
    const cover=document.createElement("div");
    cover.id="probe-cover";cover.tabIndex=0;
    cover.style.cssText="position:fixed;inset:0;z-index:2147483647";
    document.body.append(probe);
    const resolve=document.elementFromPoint.bind(document);
    document.elementFromPoint=(x,y)=>{
      const found=resolve(x,y);
      document.elementFromPoint=resolve;
      document.body.append(cover);
      return found;
    };
    window.__focused=[];
    addEventListener("focusin",(event)=>window.__focused.push(event.target.id),true);
    addEventListener("pointerdown",(event)=>{if(event.target===cover)setTimeout(()=>cover.remove(),0);},true);
  })()`);
  const repeated = pressesRepeated.length;
  await click(COVERED_PROBE);
  assert.equal(pressesRepeated.length, repeated + 1, "The press that went down on the cover is repeated once");
  assert.equal(await attr("#covered-probe", "data-clicks"), "1");
  assert.deepEqual(await evaluate("window.__focused"), ["covered-probe"], "The swallowed press did not focus the element it went down on");
  await evaluate(`document.querySelector("#covered-probe").remove()`);
}

async function answerBeyondPreview(base, api, project) {
  const prefix = "選".repeat(512);
  const options = Array.from({ length: OPTION_LIMIT }, (_, i) => String(i + 1));
  const answer = prefix + "択".repeat(1024);
  options.push(answer);
  const { id } = await api("task_add", { project, type: "decision", title: "Choose a route", options, author: AGENT });
  await api("task_answer", { project, task: id, answer: options.length, author: OWNER });
  await navigate(address(base, { project, tproject: project, decision: id }));
  await ready(MODAL + " .answer-line .ans");
  const detail = await api("task_show", { project, task: id });
  assert(detail.continuations.some(part => part.field === "/answer"));
  assert.equal(await text(MODAL + " .answer-line .ans"), detail.answer + "…");
  await navigate(address(base, { view: "decisions", scope: "answered" }));
  const selector = card(project, id);
  await reveal(selector);
  assert.equal(await text(selector + ' [data-option-number="' + options.length + '"] .option-label'), prefix + "…");
  assert.equal(await text(selector + " .answer-line .ans"), prefix + "…");
}

async function listOptions(base, api, fixture) {
  const project = fixture.projects.BCN;
  const previewLength = 512;
  const prefix = "A".repeat(previewLength);
  const long = prefix + "B";
  const answerPreview = "A".repeat(120) + "…";
  for (const [label, replacement, toastAnswer] of [
    ["Alpha", "Delta", "Delta"],
    [prefix, null, answerPreview],
    [long, null, answerPreview],
    [long, prefix + "C", answerPreview],
  ]) {
    const { id } = await api("task_add", { project, type: "decision", title: "Choose a route",
      options: [label, "Bravo"], author: AGENT });
    const ref = argumentsFor(project, id);
    const selector = card(project, id);
    await navigate(address(base, { view: "decisions" }));
    await reveal(selector);
    assert.equal(await node(option(selector, 1), "firstChild.textContent"), label === long ? prefix + "…" : label);
    const reads = await captureRequests(async () => {
      await click(option(selector, 1));
      await contains(selector + " .confirm b", label);
    });
    assert.equal(reads.filter(({ url }) => url.endsWith("/taskShow")).length, label === long ? 1 : 0);
    await type(reason(selector), REASON);
    if (replacement !== null) {
      const refreshed = await watchOverview(project);
      await api("task_update", { ...ref, options: [replacement, "Bravo"], author: AGENT });
      await refreshed("Overview receives option edit");
      assert.equal(await node(reason(selector), "value"), REASON);
      await rejectChangedOptions(selector);
      assert.equal((await api("task_show", ref)).resolution, "open");
      await contains(option(selector, 1), replacement.slice(0, previewLength));
      await click(option(selector, 1));
      await contains(selector + " .confirm b", replacement);
    }
    assert(!await exists(selector + " [data-options-changed]"));
    await record(selector);
    await contains("#toasts", 'Recorded "' + toastAnswer + '" for ' + id + ".");
    await gone(selector);
    const recorded = await api("task_show", ref);
    assert.equal(recorded.resolution, "answered");
    assert.equal(recorded.chosen_option, 1);
    assert.equal(recorded.answer, replacement ?? label);
    await navigate(address(base, { view: "decisions", scope: "answered" }));
    await reveal(selector);
    assert.equal(await text(selector + ' [data-option-number="1"] .option-label'),
      label === long ? prefix + "…" : recorded.answer);
  }
  await navigate(base);
}

async function decisionLifecycle(base, api, fixture) {
  const { BCN: project, ATL: destination } = fixture.projects;
  const options = ["First\nline", "Repeat", "Repeat", "選択".repeat(1800)];
  const add = async args => (await api("task_add", { project, title: "Choose a route", author: AGENT, ...args })).id;
  const task = await add({ type: "decision", options, desc: "**Context** " + "word ".repeat(1000) + " *end*" });
  const scope = { project, task };
  const read = () => api("task_show", scope);
  const show = id => navigate(address(base, { project, tproject: project, decision: id }));
  const openForm = async kind => {
    await click(MENU);
    await click(BAR + " [data-key=" + (kind === "edit" ? "e" : "m") + "]");
    await ready(kind === "edit" ? EDIT : MOVE);
  };
  const values = () => evaluate(`[...document.querySelectorAll(${js(OPTIONS)})].map(e=>e.value)`);
  const save = async (selector, settled) => {
    const requests = await captureRequests(async () => {
      await record(selector);
      await settled();
    });
    return requests.filter(r => r.url.endsWith("/taskUpdate")).map(r => readRequest(r.postData));
  };
  await api("task_answer", { ...scope, answer: 2, author: OWNER });
  const initial = await read();
  assert(initial.continuations.some(part => part.field === "/options"));
  const detailReads = await captureRequests(async () => {
    await show(task);
    await ready(MODAL + " .answer-line");
  });
  assert.equal(detailReads.filter(({ url, postData }) => url.endsWith("/taskDecisions") && readRequest(postData).task === task).length, 0);
  assert.equal(await text(MODAL + ' [data-option-number="4"] .option-label'), options[3]);
  await decisionActions("answered", true, false);
  const crumb = MODAL + " .decision-breadcrumb";
  await contains(crumb, "Project decisions");
  assert.equal((await text(crumb)).replace(/\s+/g, " "), "BCN / Project decisions");
  const card = MODAL + " .dcard";
  await ready(card);
  const [pathBox, cardBox] = await session.rects(crumb + ", " + card);
  assert(Math.abs(pathBox.left - cardBox.left) <= 1);
  await contains(card + " .dd strong", "Context");
  await click(card + " .dd button");
  await contains(card + " .dd em", "end");
  const calls = await captureRequests(async () => {
    await evaluate('document.activeElement.dispatchEvent(new KeyboardEvent("keydown",{key:"R",bubbles:true,cancelable:true}))');
    await ready(card + " [data-reopen-review]");
    await record(card + " [data-reopen-review]");
    await ready(option(card, 2));
  });
  const request = readRequest(calls.find(r => r.url.endsWith("/taskReopen")).postData);
  assert.equal(request.if_revision, initial.revision);
  assert.deepEqual(request.author, OWNER);
  assert.match(request.request_key, /^[0-9a-f-]{36}$/);
  await decisionActions("open", true, false);
  await evaluate('document.activeElement.dispatchEvent(new KeyboardEvent("keydown",{key:"w",bubbles:true,cancelable:true}))');
  await ready(card + " textarea[name=answer]");
  assert(await evaluate("document.activeElement.matches('textarea[name=answer]')"));
  await cancel(card);
  for (const [edit, dirty] of [["replace", true], ["remove", true], ["remove", false], ["replace", false], ["title", false]]) {
    const id = await add({ type: "decision", options: ["Alpha", "Bravo", "Charlie"] });
    const ref = argumentsFor(project, id);
    await show(id);
    await ready(option(card, 1));
    await click(option(card, 1));
    await contains(card + " .confirm", "Alpha");
    if (dirty) await type(reason(card), REASON);
    await openForm("edit");
    const question = "Route after " + edit;
    const title = EDIT + " [name=title]";
    await ready(title);
    await evaluate(`document.querySelector(${js(title)}).select()`);
    await type(title, question);
    if (edit === "remove") await click(EDIT + " .option-row button");
    else if (edit === "replace") {
      await ready(OPTIONS);
      await evaluate(`document.querySelector(${js(OPTIONS)}).select()`);
      await type(OPTIONS, "Delta");
    }
    await save(EDIT, () => gone(EDIT));
    if (dirty) {
      await ready(MODAL + " [data-deferred]");
      await rejectChangedOptions(card);
    }
    await contains(card + " h3", question);
    const after = await api("task_show", ref);
    assert.equal(after.resolution, "open");
    const notice = card + " [data-options-changed]";
    if (edit === "title") {
      assert.deepEqual(after.options, ["Alpha", "Bravo", "Charlie"]);
      assert(!await exists(notice));
    } else {
      assert.deepEqual(after.options, edit === "remove" ? ["Bravo", "Charlie"] : ["Delta", "Bravo", "Charlie"]);
      await ready(notice);
      await contains(notice, "The options changed. Choose an answer again.");
      await focusIn(notice);
      assert(!await exists(card + " .confirm"));
      assert(!await exists(card + ` [aria-pressed="true"][data-option]`));
      await contains(option(card, 1), after.options[0]);
      await click(option(card, 1));
      assert(!await exists(notice));
    }
    await contains(card + " .confirm b", after.options[0]);
    await contains(MODAL + " h2", question);
    // The History disclosure stays closed, so its text is read from textContent.
    await wait(async () => (await evaluate(`document.querySelector(${js(MODAL + " .decision-history")})?.textContent`))
      ?.includes("Asked with " + after.options.length + " options"), "The inspector's history shows the current options");
    await record(card);
    await contains(card + " .answer-line .ans", after.options[0]);
    const recorded = await api("task_show", ref);
    assert.equal(recorded.chosen_option, 1);
    assert.equal(recorded.answer, after.options[0]);
  }
  await show(task);
  await ready(option(card, 1));
  await openForm("edit");
  assert.deepEqual(await values(), options);
  assert(!await exists(EDIT + " [name=status]"));
  const title = EDIT + " [name=title]";
  await evaluate(`document.querySelector(${js(title)}).select()`);
  await type(title, "Revised question");
  const [patch] = await save(EDIT, () => gone(EDIT));
  assert(!Object.hasOwn(patch, "options") && !Object.hasOwn(patch, "status"));
  await contains(card + " h3", "Revised question");
  await openForm("edit");
  const conflict = EDIT + " .form-conflict";
  for (const suffix of ["reload", "overwrite"]) {
    await click(EDIT + " .option-row button");
    const saved = [...options, suffix];
    await api("task_update", { ...scope, options: saved, author: AGENT });
    await save(EDIT, () => contains(conflict, suffix));
    await contains(conflict, "Options");
    if (suffix === "reload") {
      await click(conflict + " .form-buttons button:first-child");
      await gone(conflict);
      assert.deepEqual(await values(), saved);
    } else {
      const calls = await captureRequests(async () => {
        await click(conflict + " .you");
        await gone(EDIT);
      });
      const overwrite = readRequest(calls.find(r => r.url.endsWith("/taskUpdate")).postData);
      assert.deepEqual(overwrite.options, [...options.slice(1), "reload"]);
      assert(!Object.hasOwn(overwrite, "status"));
    }
  }
  await openForm("edit");
  await click(EDIT + " .option-list + button");
  await type(EDIT + " .option-row:last-child textarea", "Added");
  const remaining = await values();
  assert.equal(remaining.at(-1), "Added");
  for (let i = 0; i < remaining.length; i += 1) await click(EDIT + " .option-row button");
  const [cleared] = await save(EDIT, () => gone(EDIT));
  assert.deepEqual(cleared.options, []);
  const select = async (name, value) => {
    const selector = MOVE + " [name=" + name + "]";
    await ready(selector);
    await evaluate(`(()=>{const e=document.querySelector(${js(selector)});e.value=${js(value)};
      e.dispatchEvent(new Event("change",{bubbles:true}));})()`);
    assert.equal(await node(selector, "value"), value);
  };
  const parent = await add({ type: "task" });
  await openForm("move");
  await select("parent", parent);
  await record(MOVE);
  await gone(MOVE);
  await ready(MODAL + " .task-path nav button");
  assert.equal(await text(MODAL + " .task-path nav button"), parent);
  assert.equal((await read()).parent, parent);
  await openForm("move");
  await select("to_project", destination);
  await ready(MOVE + " [name=parent]:enabled");
  await record(MOVE);
  const target = MOVE + " .form-mapping button";
  await ready(target);
  const moved = await text(target);
  await click(target);
  await ready(MODAL + " [data-dialog=decision][data-decision=" + js(moved) + "]");
  assert.equal(await evaluate("new URL(location.href).searchParams.get('tproject')"), destination);
  await click(CLOSE);
  await gone(MODAL);
  const historical = await add({ type: "decision", parent });
  await api("task_answer", { project, task: historical, answer: "Accepted", author: OWNER });
  await api("task_archive", { project, task: parent, author: OWNER, archive_disposition: "completed" });
  await show(historical);
  await contains(card + " .answer-line .ans", "Accepted");
  await decisionActions("historical", false, false);
  await click(CLOSE);
  await gone(MODAL);
}

async function taskDecisionRedirect(base, fixture) {
  const project = fixture.projects.BCN;
  const id = fixture.ids.BCN.decisions[0];
  await navigate(address(base, { view: "decisions", tproject: project, task: id }));
  await ready(MODAL + " [data-dialog=decision][data-decision=" + js(id) + "]");
  assert.equal(await evaluate("new URL(location.href).searchParams.get('decision')"), id);
  assert.equal(await evaluate("new URL(location.href).searchParams.get('task')"), null);
  await click(CLOSE);
  await gone(MODAL);

  let held = false;
  const hold = await interceptRequests("*/api/TaskService/taskShow*", ({ postData }) => {
    if (readRequest(postData).task !== id) return "continue";
    held = true;
    return "hold";
  });
  try {
    await navigate(address(base, { view: "decisions", tproject: project, task: id }));
    await wait(() => held, "Decision task_show held before close");
    await ready(MODAL + " [data-dialog=loading]");
    await click(MODAL + ' button[aria-label="Close"]');
    await gone(MODAL);
    await click('#sidebar .views a[href="/?view=timeline"]');
    await ready("#view [data-view=timeline]");
    await evaluate(`(()=>{
      const json=Response.prototype.text;
      Response.prototype.text=async function(){
        const data=await json.call(this);
        if(this.url.endsWith('/taskShow') && JSON.parse(data).task.id===${js(id)}){
          Response.prototype.text=json;
          // The next task runs after the API and dialog promise continuations.
          setTimeout(()=>{window.taskShowConsumed=true;},0);
        }
        return data;
      };
    })()`);
    await hold.release();
    await wait(() => evaluate("window.taskShowConsumed === true"), "Held decision response consumed");
  } finally {
    await hold.remove();
  }
  assert.equal(await exists(MODAL), false, "Stale ?task=<decision> does not redirect after closing");
  assert.equal(await evaluate("new URL(location.href).searchParams.get('view')"), "timeline");
  assert.equal(await evaluate("new URL(location.href).searchParams.get('decision')"), null);
}

let failure;
try {
  seeded = await startFixture(ori, await realpath(await mkdtemp(join(directory, "fixture-"))), []);
  const { fixture } = seeded;
  const base = "http://127.0.0.1:" + fixture.port + "/";
  const api = adminApi(fixture.port);
  const empty = await startEmpty();
  await session.start();
  const project = fixture.projects.BCN;
  const task = fixture.ids.BCN.decisions[0];
  await api("task_update", { project, task, tags: ["stakeholder"], author: OWNER });
  await navigate(address(base, { view: "decisions" }));
  const decision = card(project, task);
  await ready(decision);
  assert.equal(await text(decision + " .task-tag"), "#stakeholder");
  await click(decision + " .task-tag");
  await ready(MODAL + " [data-dialog=search]");
  const query = (k) => evaluate("new URL(location.href).searchParams.get(" + js(k) + ")");
  assert.deepEqual(await Promise.all(["project", "sscope", "stag", "search"].map(query)),
    [project, "project", "stakeholder", "stakeholder"]);
  await api("task_update", { project, task, tags: [], author: OWNER });
  await taskDecisionRedirect(base, fixture);
  await progressPages(base, api, fixture);
  await draftHistory(base, fixture);
  await draftUnderDialogs(base, api, fixture);
  let round = 0;
  await forEachLayout(async ({ width }) => {
    await needs(base, api, fixture, width);
    if (width === PHONE_DEVICE_WIDTH) {
      await phoneMenu(base, fixture);
      await longOption(base, api, fixture);
    } else {
      round += 1;
      await decisionsPaging(base, api, fixture);
      await layerDrafts(base, api, fixture, round, width);
      await focusInPanel(base, api, fixture, round);
      await focusOnOption(base, api, fixture, round);
      await loadMoreDirty(base, api, fixture, round);
      await deferredPage(base, api, fixture, round);
      await layerStack(base, api, fixture, round);
      await retryRead(base, fixture);
      await layerLosesTop(base, api, fixture, round);
      await lostReply(base, api, fixture);
      await readFailsAfterAnswer(base, api, fixture);
      await refreshDuringSubmit(base, api, fixture);
      await answeredElsewhere(base, api, fixture);
      await listCardKeys(base, api, fixture);
      await answeredWhileTyping(base, api, fixture);
      await cardScopes(base, api, fixture, round);
      await conflictAndMissing(base, api, fixture, width);
      const project = fixture.projects.BCN;
      const ids = fixture.ids.BCN;
      for (const task of [ids.decisions[0], ids.decisions[2], ids.duplicate_labels, ids.written_open]) {
        await api("task_reopen", { project, task, author: AGENT });
      }
    }
    await calm(empty);
    await calmUnreadable(empty);
  }, { phone: true });
  await pressWaitsForEnabled(base);
  await pressFailsWhenTargetReplaced(base);
  await swallowedPressKeepsFocus(base);
  await decisionLifecycle(base, api, fixture);
  await moveDestinations(base, api, fixture);
  await dialogReopen(base, api, fixture);
  await blockedAndWaiting(base, api, fixture);
  await listOptions(base, api, fixture);
  await answerBeyondPreview(base, api, project);
  await editDuringAnswer(base, api, fixture);
  await heldRefresh(base, api, fixture);
  await heldMenu(base, api, fixture);
  await heldMenuProjectChange(base, api, fixture);
  await decisionAndWaiting(empty);
  await needsDecisionCap(empty);
  assert.deepEqual(errors, []);
  console.log("Verified Needs you, Decisions, decision answers and history, paging, live drafts, and phone navigation. Presses repeated: " + pressesRepeated.filter((press) => press.selector !== COVERED_PROBE).length + ".");
} catch (error) {
  failure = error;
  throw error;
} finally {
  await finishSuite(session, failure, [() => stopProcess(emptyDaemon, "SIGINT"), () => seeded?.stop(),
    () => rm(directory, { recursive: true, force: true, maxRetries: 4 })]);
}
