import assert from "node:assert/strict";
import { execFile } from "node:child_process";
import { mkdir, mkdtemp, readFile, realpath, rm, writeFile } from "node:fs/promises";
import { tmpdir } from "node:os";
import { join, resolve } from "node:path";
import { promisify } from "node:util";
import { startDaemon, stopProcess } from "./support/daemon.mjs";
import { DESKTOP_VIEWPORT_WIDTH, PHONE_DEVICE_WIDTH, STAGE_MAX_WIDTH, TABLET_VIEWPORT_WIDTH } from "./support/design.mjs";
import { mousePress, pressKey } from "./support/input.mjs";
import { OWNER, pageProbes } from "./support/page.mjs";
import { adminApi, finishSuite, readRequest, methodPath, calls as bodies, pageProgress, ownerWrites, portalSession, startFixture } from "./support/portal.mjs";

const binary = resolve(process.argv[2] || "./result/bin/ori");
const directory = await realpath(await mkdtemp(join(tmpdir(), "ori-admin-timeline-")));
const session = portalSession(directory);
const { evaluate, wait, navigate, forEachLayout, captureRequests, interceptRequests, checkScreen, previewsActivate } = session;
const EMPTY_KNOWN = Object.freeze({ eventIds: [], sha256: [], sessions: [] });
const VIEW = "#view [data-view=timeline]";
const ROWS = VIEW + " .timeline-event";
const LOAD = VIEW + ' [data-focus="timeline-load-older"]';
const TASK = VIEW + ' input[aria-label="Task ID"]';
const PERIOD = VIEW + ' [data-focus="timeline-period"]';
const LOGS = chip("log");
const ALL_TYPES = "status,note,log,decision,artifact,flow,structure";
const EMPTY = "No events yet. Changes appear here as you and your agents work.";
const DATE_ONLY_LOG = "Imported with a date and no time of day.";
const STALE = "The history changed while you were loading older events, so the next page cannot follow on.";
const PAGE_LIMIT = 100;
const DAY_MS = 86400000;
const js = JSON.stringify;
let seeded;
let emptyDaemon;

function address(base, filters = {}) {
  return base + "?" + new URLSearchParams({ view: "timeline", ...filters });
}

function chip(key) {
  return '[data-focus="timeline-type:' + key + '"]';
}

function row(event) {
  return ROWS + "[data-event-id=" + js(event.event_id) + "]";
}

const { node: value, exists, text, contains, ready } = pageProbes(evaluate, wait);
const click = (selector) => evaluate("document.querySelector(" + js(selector) + ").click()");
const count = () => evaluate("document.querySelectorAll(" + js(ROWS) + ").length");
const pressed = (selector) => value(selector, "getAttribute('aria-pressed')");
const query = (key) => evaluate("new URL(location.href).searchParams.get(" + js(key) + ")");

async function fill(selector, value, type) {
  await ready(selector);
  await evaluate(`(()=>{
    const input=document.querySelector(${js(selector)});
    input.focus({preventScroll:true});
    input.value=${js(value)};
    input.dispatchEvent(new Event(${js(type)}, {bubbles:true}));
  })()`);
}


function reply(status, body) {
  return { fulfill: { status, headers: { "Content-Type": "application/json" }, body: js(body) } };
}

async function events(api, selection) {
  const progress = pageProgress();
  let cursor = null;
  const result = [];
  do {
    const args = { all: true, limit: PAGE_LIMIT, ...selection };
    const page = await api("timeline", cursor === null ? args : { ...args, cursor });
    result.push(...page.items);
    cursor = page.next_cursor;
    if (cursor) progress([cursor]);
  } while (cursor !== null);
  return result;
}

// The shared fixture includes an import with neither date nor time. Add a date-only log through the real importer.
async function importDateOnly(api, fixture) {
  const project = join(directory, "Date-only");
  const snapshot = join(directory, "date-only-snapshot");
  const date = new Date(Date.parse(fixture.dates.start) - 10 * DAY_MS).toISOString().slice(0, 10);
  const entry = "date-only-owner";
  await mkdir(project);
  await mkdir(snapshot);
  await api("project_add", { project, key: "DAY" });
  await writeFile(join(snapshot, "snapshot.jsonl"), [
    { version: 1 },
    { record: "entry", author: OWNER, id: entry, title: "Import a date-only log", type: "task", status: "planned" },
    { record: "log", owner: entry, text: DATE_ONLY_LOG, recorded_at: date, author: OWNER },
  ].map((line) => js(line) + "\n").join(""));
  await promisify(execFile)(binary, ["--port", String(fixture.port), "project", "import", snapshot, "--json"],
    { cwd: project, env: { ...process.env, ORI_HOME: join(fixture.projects.BCN, "..", "home") }, timeout: 15000 });
  return date;
}

const STATUS_WORDS = Object.freeze({ planned: "Planned", "in-progress": "In progress", blocked: "Blocked", paused: "Paused", closed: "Closed" });

function statusSentence(event) {
  const to = event.new_status === "closed" && event.patch?.disposition === "rejected" ? "Rejected" : STATUS_WORDS[event.new_status];
  return event.previous_status ? "changed status from " + STATUS_WORDS[event.previous_status] + " to " + to + " on" : "changed status to " + to + " on";
}

function expectedVerb(event) {
  const fixed = {
    note: "added a note to", log: "logged progress on", task_answer: "answered", task_reopen: "reopened the decision",
    archive: "archived", branch_archive: "archived", reopen: "restored", branch_reopen: "restored", move: "moved",
    updated: "edited", task_link: "linked", task_unlink: "unlinked",
    flow_start: "started a flow on", flow_pause: "paused the flow on", flow_await: "is waiting for a reply on",
    flow_resume: "resumed the flow on", flow_close: "closed the flow on", flow_retired: "retired the flow on",
    flow_budget_adopt: "set a budget on", import: "imported",
  };
  switch (event.type) {
    case "status": return statusSentence(event);
    case "flow_await": return event.author?.kind === "owner" ? "are waiting for a reply on" : fixed.flow_await;
    case "created": return event.task_type === "decision" ? "asked" : "created";
    case "artifact_add": return "stored " + event.artifact_change.name + " on";
    case "artifact_replace": return "replaced " + event.artifact_change.name + " on";
    case "artifact_link": return "linked " + event.artifact_change.name + " on";
    case "artifact_remove": return "removed " + event.artifact_change.name + " from";
    case "flow_pass_reserve": return "started pass " + event.key + " on";
    case "flow_pass_finish": return "finished pass " + event.key + " on";
    default:
      assert(Object.hasOwn(fixed, event.type), event.type);
      return fixed[event.type];
  }
}

async function walkOlder(until) {
  const progress = pageProgress();
  while (await exists(LOAD) && !await until()) {
    progress(await evaluate(`[...document.querySelectorAll(${js(ROWS)})].map(row=>row.dataset.eventId)`));
    await ready(LOAD);
    await loadOlder();
  }
}

async function loadOlder() {
  const previous = await count();
  await click(LOAD);
  await wait(async () => await count() > previous, "Load older appends events");
}

async function pointerLoadOlder(base, fixture) {
  const project = fixture.projects.BCN;
  const task = fixture.ids.BCN.spec;
  const pages = {};
  for (const [panel, route] of [
    [VIEW, { view: "timeline" }],
    ["#project-panel", { project, tab: "timeline" }],
    [".task-dialog", { project, tproject: project, task, dtab: "timeline" }],
  ]) {
    const load = panel + ' [data-focus="timeline-load-older"]';
    const rows = () => evaluate("document.querySelectorAll(" + js(panel + " .timeline-event") + ").length");
    await navigate(base + "?" + new URLSearchParams(route));
    await ready(load);
    assert.equal(await rows(), 50);
    const path = methodPath("timeline");
    const cursors = [];
    const hold = await interceptRequests("*" + path, ({ postData }) => {
      cursors.push(typeof readRequest(postData).cursor);
      return "hold";
    });
    try {
      await mousePress(session.cdp, evaluate, wait, load);
      await wait(hold.held, "Load older requests a page in " + panel);
      await session.releaseResponse(hold, "text", path);
      pages[panel] = { cursors, rows: await rows() };
    } finally {
      await hold.remove();
    }
  }
  const appended = { cursors: ["string"], rows: 100 };
  assert.deepEqual(pages, { [VIEW]: appended, "#project-panel": appended, ".task-dialog": appended });
}

async function projectTabs(base, fixture) {
  const project = fixture.projects.BCN;
  const task = fixture.ids.BCN.spec;
  const filters = { tl_task: task, tl_project: project, types: "note", period: "custom",
    since: "2098-01-01T00:00:00.000Z", until: "2099-01-01T00:00:00.000Z" };
  const empty = "#project-panel .timeline-empty";
  const requests = await captureRequests(async () => {
    await navigate(base + "?" + new URLSearchParams({ project, tab: "timeline", filter: "open", ...filters }));
    await contains(empty, "No events match");
  });
  assert.deepEqual(bodies(requests, "task_projects"), [{ project, task }]);
  assert.deepEqual(bodies(requests, "task_show"), []);
  for (const tab of ["tasks", "decisions", "files"]) {
    const selector = "#project-tab-" + tab;
    await ready(selector);
    await click(selector);
    await ready(selector + '[aria-selected="true"]');
    for (const key of Object.keys(filters)) assert.equal(await query(key), null);
    assert.equal(await query("filter"), "open");
    await evaluate("history.back()");
    await contains(empty, "No events match");
    for (const [key, expected] of Object.entries(filters)) assert.equal(await query(key), expected);
    assert.equal(await value("#project-panel [data-focus=timeline-task]", "value"), task);
    assert.equal(await value("#project-panel [data-focus=timeline-period]", "value"), "custom");
    assert.equal(await pressed("#project-panel " + chip("status")), "false");
  }
  await navigate(base);
}

async function dayBoundaries(base, fixture) {
  const project = fixture.projects.BCN;
  const task = fixture.ids.BCN.root;
  for (const params of [{ view: "timeline" }, { project, tab: "timeline" }, { project, tproject: project, task, dtab: "timeline" }]) {
    await navigate(base + "?" + new URLSearchParams(params));
    const root = params.task ? "dialog[open] .dlg-body" : "#view";
    await ready(root + " .timeline-event");
    const offsets = await evaluate(`(()=>{
      const root=document.querySelector(${js(root)});
      const drawer=root.matches('.dlg-body');
      const scroll=drawer?root:document.scrollingElement;
      const top=drawer?root.getBoundingClientRect().top:document.querySelector('#top').getBoundingClientRect().bottom;
      const day=root.querySelector('.timeline-day');
      const heading=day.firstElementChild;
      const at=day.getBoundingClientRect().top-top+scroll.scrollTop;
      const inspect=(y)=>{
        scroll.scrollTop=y;
        const rect=heading.getBoundingClientRect();
        return {delta:rect.top-top,hit:heading.contains(document.elementFromPoint(rect.left+120,top+10))};
      };
      const offset=drawer?206:at+160;
      if (!drawer) {
        scroll.scrollTop=scroll.scrollHeight;
        const bar=document.querySelector("#top");
        if (!bar.contains(document.elementFromPoint(innerWidth/2,top/2))) throw Error("Top bar left the scrollport");
      }
      const first=inspect(offset);
      day.querySelector('summary').click();
      return [first,inspect(offset),inspect(at+30)];
    })()`);
    await evaluate("document.querySelector(" + js(root + " .timeline-event summary") + ").focus()");
    for (const modifiers of [0, 8]) {
      const seen = new Set();
      for (let i = 0; i < 30; i++) {
        await pressKey(session.cdp, "Tab", modifiers);
        const { id, obscured } = await evaluate(`(()=>{
          const el=document.activeElement;
          const id=el.closest(".timeline-event")?.dataset.eventId;
          if(!id)return {obscured:null};
          const box=el.getBoundingClientRect(),hit=document.elementFromPoint(box.x+box.width/2,box.y+box.height/2);
          return {id,obscured:el.contains(hit)?null:[el.tagName,el.className,box.y,hit?.className]};
        })()`);
        if (id) seen.add(id);
        assert.equal(obscured, null, js({ params, modifiers, i, obscured }));
      }
      assert(seen.size > 1, "Traversal reached distinct events in direction " + modifiers);
    }
    for (const { delta, hit } of offsets) {
      assert(Math.abs(delta) <= 1 && hit, "Sticky date flush to scrollport " + js({ params, delta, hit }));
    }
  }
}

async function projectHistory(base, fixture) {
  const project = fixture.projects.BCN;
  const task = fixture.ids.BCN.spec;
  const panel = "#project-panel .timeline-panel";
  const input = panel + " [data-focus=timeline-task]";
  const period = panel + " [data-focus=timeline-period]";
  const note = panel + " .timeline-event[data-category=note][data-task-id=" + js(task) + "]";
  const empty = panel + " .timeline-empty";
  await navigate(base + "?" + new URLSearchParams({ project, tab: "timeline" }));
  await ready(panel + " .timeline-event");
  await evaluate("window.savedTimeline=document.querySelector('#project-panel');void 0");
  await click(panel + " " + LOGS);
  assert.equal(await query("types"), ALL_TYPES);
  await click(panel + " " + LOGS);
  assert.equal(await query("types"), null);
  await fill(input, task, "input");
  assert.equal(await query("tl_task"), task);
  await ready(note);
  await ready(panel + " .input-clear:not([hidden])");
  const clear = await session.rects(panel + " .input-clear");
  assert.equal(clear.length, 1);
  assert(Math.abs(clear[0].height - 24) <= 1);
  await fill(period, "custom", "change");
  const since = "2098-01-01T12:00";
  const until = "2099-01-01T12:00";
  await fill(panel + " [data-focus=timeline-since]", since, "change");
  await fill(panel + " [data-focus=timeline-until]", until, "change");
  await contains(empty, "No events match");
  const dates = await evaluate(`[${js(since)},${js(until)}].map(s=>new Date(s).toISOString())`);
  assert.deepEqual([await query("since"), await query("until")], dates);
  await fill(period, "any", "change");
  await ready(note);
  for (const key of ["period", "since", "until"]) assert.equal(await query(key), null);
  await evaluate("history.back()");
  await contains(empty, "No events match");
  assert.equal(await value(period, "value"), "custom");
  assert.equal(await value(panel + " [data-focus=timeline-since]", "value"), since);
  await evaluate("history.forward()");
  await ready(note);
  assert.equal(await value(period, "value"), "any");
  assert(await evaluate("window.savedTimeline===document.querySelector('#project-panel')"));
  await evaluate("delete window.savedTimeline");
  await click(panel + " " + chip("status"));
  const types = await query("types");
  assert.equal(types, "note,decision,artifact,flow,structure");
  await session.reload();
  await ready(note);
  assert.equal(await value(input, "value"), task);
  assert.equal(await pressed(panel + " " + chip("status")), "false");
  const page = await evaluate("location.href");
  await click(note + " .timeline-target");
  const tab = "dialog[open] [role=tab][data-tab=timeline]";
  await ready(tab);
  await click(tab);
  const dialog = "dialog[open] .timeline-panel";
  await ready(dialog + " .timeline-event");
  assert.equal(await pressed(dialog + " " + chip("status")), "true");
  await click(dialog + " " + LOGS);
  assert.equal(await pressed(dialog + " " + LOGS), "true");
  assert.equal(await query("types"), types);
  await click("dialog[open] .close-x");
  await wait(async () => !await exists("dialog[open]") && await evaluate("location.href") === page, "Close restores page filters");
  assert.equal(await pressed(panel + " " + LOGS), "false");
  await ready(panel + " .input-clear:not([hidden])");
  await click(panel + " .input-clear");
  assert.equal(await query("tl_task"), null);
  await ready(panel + " .timeline-event:not([data-task-id=" + js(task) + "])");
}

async function markdownRows() {
  assert.deepEqual(await evaluate(`(async()=>{
    const {eventRow}=await import("/admin/timeline.js");
    const vocabulary=await import("/admin/vocabulary.js");
    const ui={vocabulary,projects:{name:()=>"Beacon",key:()=>"BCN"},router:{route:()=>({project:null}),href:()=>"/",page:(view,project,tab,filters)=>({view,project,tab,dialog:null,form:null,search:null,filters})}};
    return ["note","log"].flatMap(type=>[true,false].map(mini=>{
      const row=eventRow(ui,{type,task_id:"BCN-T-1",author:{kind:"owner"},text:"**Report** [source](https://example.org)"},{mini});
      return [row.querySelector(".md-prose strong")?.textContent,row.querySelectorAll("a").length];
    }));
  })()`), [[null, 0], ["Report", 1], [null, 0], ["Report", 1]]);
}

async function projectFilterOffline(base, fixture) {
  await navigate(base + "?" + new URLSearchParams({ project: fixture.projects.BCN, tab: "timeline" }));
  await ready("#project-panel .timeline-event");
  assert.equal(await value("#banner", "hidden"), true);
  await evaluate(`window.bannerShown=false;new MutationObserver(()=>{
    if(!document.querySelector('#banner').hidden)window.bannerShown=true;
  }).observe(document.querySelector('#banner'),{attributes:true,attributeFilter:['hidden']})`);
  const offline = await interceptRequests("*/api/ActivityService/timeline", () => ({
    fulfill: { status: 503, headers: { "content-type": "text/plain" }, body: "Service Unavailable" },
  }));
  try {
    await click("#project-panel " + chip("status"));
    await wait(async () => await evaluate("window.bannerShown") || await exists("#project-panel .refusal"),
      "Timeline filter failure rendered");
    assert(await evaluate("window.bannerShown"));
    assert(!await exists("#project-panel .refusal"));
  } finally {
    await offline.remove();
  }
}

async function defaultTimeline(base, fixture, expected) {
  const request = await captureRequests(async () => {
    await navigate(address(base));
    await ready(ROWS);
  });
  const timeline = bodies(request, "timeline");
  assert(timeline.length > 0 && timeline.every((body) => body.all &&
    ["event", "groups", "since", "until"].every((key) => !Object.hasOwn(body, key))), js(timeline));
  assert.equal(await pressed(LOGS), "false");
  assert.equal(await exists(ROWS + '[data-event-type="log"]'), false);

  const status = expected.find((event) => event.type === "status" && event.task_id === fixture.ids.BCN.defect);
  await walkOlder(() => exists(row(status)));
  assert(await exists(row(status)));
  assert.match(await text(row(status) + " blockquote, " + row(status) + " .timeline-quote"), /^Waiting for the replacement motor\.$/);
  const line = await evaluate(`(()=>{
    const e=document.querySelector(${js(row(status))}), l=e.querySelector('.timeline-line'), q=e.querySelector('.timeline-quote');
    return {actor:l.querySelector(".actor").textContent, id:l.querySelector(".timeline-target .id").textContent,
      verb:l.querySelector(".timeline-verb").textContent, quote:l.contains(q),
      below:q.getBoundingClientRect().top>=l.getBoundingClientRect().bottom-1, chips:l.querySelectorAll('[data-status]').length};
  })()`);
  assert.equal(line.chips, 0);
  assert.equal(line.actor, status.author.kind === "owner" ? "You" : status.author.agent);
  assert.equal(line.id, status.task_id);
  assert.equal(line.verb, statusSentence(status));
  await ready(row(status) + " summary svg");
  assert.equal(await evaluate(`getComputedStyle(document.querySelector(${js(row(status) + " details")})).opacity`), "1");
  assert(await evaluate(`[...document.querySelectorAll(${js(ROWS)})].every(row=>
    row.querySelector(".timeline-tag").getBoundingClientRect().width===66 &&
    row.querySelector(".timeline-tag").getBoundingClientRect().height===20 && getComputedStyle(row.querySelector(".timeline-glyph"),"::after").width==="8px")`));
  assert(!line.quote && line.below, "The quoted reason sits below the first line");
  await click(row(status) + " summary");
  const details = await text(row(status) + " details[open]");
  assert(details, "Details opens");
  for (const field of [status.event_id, status.revision, status.recorded_at, status.author.session]) {
    assert(field, "The fixture supplies each Details field");
    assert(details.includes(String(field)), "Details holds " + field);
  }
  assert.equal(await value(row(status) + " .actor", "title"), "Session " + status.author.session);
  assert.equal(await evaluate(`[...document.querySelectorAll(${js(row(status) + " details dt")})]
    .find(dt=>dt.textContent==="Revision").nextElementSibling.textContent`), "r" + status.revision);
  await checkScreen(fixture.known);
  assert.equal(await evaluate("document.querySelectorAll('#view [data-zone]:not([hidden])').length"), 1);
  await previewsActivate();
  const panel = await evaluate("Math.round(document.querySelector('#view .timeline-day').getBoundingClientRect().width)");
  assert(panel <= STAGE_MAX_WIDTH);
  if (await evaluate("innerWidth") === DESKTOP_VIEWPORT_WIDTH) assert.equal(panel, 1148, "Day cards fill the stage");

  await click(LOGS);
  await wait(async () => {
    if (await exists(ROWS + '[data-event-type="log"]')) return true;
    if (await evaluate("document.querySelector(" + js(LOAD) + ")?.disabled === false")) await click(LOAD);
    return false;
  }, "Logs appear after loading older pages");
  assert.equal(await pressed(LOGS), "true");
  assert.equal(await query("types"), ALL_TYPES);
}

const eventOrder = panel => evaluate(`[...document.querySelectorAll(${js(panel + " .timeline-event")})]
  .map(e=>[e.dataset.project,e.dataset.eventId])`);

async function allHistory(base, fixture, expected, dateOnly) {
  await navigate(address(base, { types: ALL_TYPES }));
  await ready(LOAD);
  const dayCounts = () => evaluate(`[...document.querySelectorAll('.timeline-day')].map(day =>
    [day.querySelector('.timeline-day-heading .count-neutral').textContent, day.querySelectorAll('.timeline-event').length])`);
  const first = await dayCounts();
  assert(first.length > 0);
  for (const [index, [label, count]] of first.entries()) {
    assert.equal(label, count + (index === first.length - 1 ? "+ events" : count === 1 ? " event" : " events"));
  }
  await walkOlder(() => false);
  for (const [label, count] of await dayCounts()) assert.equal(label, count + (count === 1 ? " event" : " events"));
  await contains(VIEW, "Start of the history.");
  assert.deepEqual(await eventOrder(VIEW), expected.map(event => [event.project, event.event_id]));
  const projectEvent = expected.findIndex((event, index) => !event.task_id && index > 0 && index + 1 < expected.length);
  assert(projectEvent > 0, "Project events appear between other events");
  const target = (index) => row(expected[index]) + (expected[index].task_id ? " button.timeline-target" : " summary");
  await evaluate("document.querySelector(" + js(target(projectEvent - 1)) + ").focus()");
  for (const [key, offset] of [["ArrowDown", 0], ["j", 1], ["ArrowUp", 0], ["k", -1]]) {
    await pressKey(session.cdp, key, 0);
    assert(await evaluate("document.activeElement===document.querySelector(" + js(target(projectEvent + offset)) + ")"),
      key + " visits the adjacent event");
  }
  const seen = await evaluate(`Object.fromEntries([...document.querySelectorAll(${js(ROWS)})].map(e=>[e.dataset.eventId,
    [...e.querySelectorAll('.timeline-line .actor,.timeline-verb,.timeline-target')].map(n=>n.querySelector('[data-status]')
      ?[...n.querySelectorAll('[data-status]')].map(c=>c.dataset.status).join(' to '):n.innerText.replace(/\\s+/g,' '))]))`);
  for (const event of expected) {
    const author = event.author?.kind === "owner" ? "You" : event.author?.agent ?? "Unknown";
    const target = event.task_id ? [event.task_id, event.task_title].filter(Boolean).join(" ") : "Project";
    assert.deepEqual(seen[event.event_id], [author, expectedVerb(event), target], event.type + " " + event.event_id);
  }

  const headings = await evaluate(`[...document.querySelectorAll('.timeline-day-heading time')].map(t=>[t.dateTime,t.textContent])`);
  // The page labels days by its clock, which may have passed midnight since the seeding: the headings follow the clock now.
  const { expectedDays, seededToday } = await evaluate(`(()=>{
    const day=d=>d.toLocaleDateString('en-GB');
    const now=new Date(), yesterday=new Date(now);
    yesterday.setDate(now.getDate()-1);
    const expectedDays = [${js(fixture.dates.start)}, ...new Set(Object.values(${js(fixture.dates.events)}))].map(value=>{
      const date=new Date(value);
      const label=day(date)===day(now)?'Today':day(date)===day(yesterday)?'Yesterday':
        date.toLocaleDateString('en-GB',{weekday:'long',day:'numeric',month:'long'});
      return [day(date),label];
    });
    return { expectedDays, seededToday:day(now)===day(new Date(${js(fixture.dates.start)})) };
  })()`);
  const actualDays = await evaluate(`${js(headings)}.filter(([at])=>at.includes('T')).map(([at,label])=>[new Date(at).toLocaleDateString('en-GB'),label])`);
  for (const day of expectedDays) assert(actualDays.some((actual) => js(actual) === js(day)), "Day header " + js(day));
  // All three label kinds appear while the page's date is still the seeding's.
  if (seededToday) {
    assert(actualDays.some(([, label]) => label === "Today"), "The page labels a day Today");
    assert(actualDays.some(([, label]) => label === "Yesterday"), "The page labels a day Yesterday");
    assert(actualDays.some(([, label]) => !["Today", "Yesterday"].includes(label)), "The page labels a day by its date");
  }
  const sticky = await evaluate(`(()=>{
    const day=[...document.querySelectorAll('.timeline-day')].find(e=>e.offsetHeight>innerHeight);
    const heading=day.querySelector('h2');
    scrollTo(0,day.getBoundingClientRect().top+scrollY+160);
    return [getComputedStyle(heading).position,Math.round(heading.getBoundingClientRect().top),
      Math.round(document.querySelector('#top').getBoundingClientRect().bottom)];
  })()`);
  assert.equal(sticky[0], "sticky");
  assert.equal(sticky[1], sticky[2], "The day header stays below the top bar as the page scrolls");

  const dated = expected.find((event) => event.text === DATE_ONLY_LOG);
  assert.equal(dated.recorded_date, dateOnly);
  assert.equal(await text(row(dated) + " .timeline-missing-time"), "—");
  assert.equal(await evaluate(`document.querySelector(${js(row(dated))}).closest('.timeline-day').querySelector('h2 time').dateTime`), dateOnly);
  const undated = { event_id: fixture.ids.BCN.undated_log };
  assert.equal(await text(row(undated) + " .timeline-missing-time"), "—");
  assert.equal(await evaluate(`document.querySelector(${js(row(undated))}).closest('.timeline-day').querySelector('h2').textContent`), "Undated1 event");

  const long = expected.find((event) => event.type === "note" && event.truncated && event.text.startsWith("Long survey note."));
  const quote = row(long) + " .timeline-quote";
  assert.equal((await text(quote)).trimEnd(), long.text.trimEnd());
  const reads = await captureRequests(async () => {
    await click(row(long) + ' [data-focus^="timeline-expand:"]');
    await wait(async () => (await text(quote))?.length > long.text.length, "The note expands past the preview bound");
  });
  assert.deepEqual(bodies(reads, "task_read")[0], { project: long.project, task: long.task_id, cursor: long.cursor });
  const full = await adminApi(fixture.port)("task_read", { project: long.project, task: long.task_id, cursor: long.cursor });
  assert.equal((await text(quote)).trimEnd(), JSON.parse(full.text).text.trimEnd());
  await checkScreen(fixture.known);
  await previewsActivate();
}

async function decisionsAndStale(base, api) {
  const empty = await captureRequests(async () => {
    await navigate(address(base, { types: "" }));
    await contains(VIEW, "No events match these filters.");
  });
  assert.deepEqual(bodies(empty, "timeline"), [{ all: true, groups: [], limit: 50 }]);
  assert.equal(await exists(LOAD), false);
  const firstPage = await api.wire("timeline", { all: true, groups: ["decisions"], limit: 1 });
  assert(firstPage.nextCursor !== null);
  let short = true;
  const paging = await interceptRequests("*/api/ActivityService/timeline", ({ postData }) => {
    const args = readRequest(postData);
    if (short && args.groups?.includes("decisions") && !args.cursor) return reply(200, firstPage);
  });
  try {
    await navigate(address(base, { types: "decision" }));
    await ready(LOAD);
    assert.equal(await pressed(chip("decision")), "true");
    assert.equal(await count(), 1, "The first page contains the selected decision event");
    assert.equal(await exists(ROWS + '[data-category="decision"]'), true);
    assert.equal(await exists(ROWS + '[data-category="structure"]'), false);
    short = false;
    const requests = await captureRequests(async () => {
      await click(LOAD);
      await ready(ROWS + '[data-event-type="task_answer"]');
      await contains(ROWS + '[data-event-type="created"] .timeline-verb', "asked");
    });
    assert.deepEqual(bodies(requests, "timeline"), [{ all: true, groups: ["decisions"], cursor: firstPage.nextCursor, limit: 50 }]);
    assert.match(await text(ROWS + '[data-event-type="task_answer"] .timeline-verb'), /^answered$/);
  } finally {
    await paging.remove();
  }

  await navigate(address(base));
  await ready(LOAD);
  const stale = await interceptRequests("*/api/ActivityService/timeline", ({ postData }) => {
    if (readRequest(postData).cursor) return reply(409, { code: "cursor_stale", message: "timeline changed", fix: "Restart" });
  });
  try {
    const ordered = await eventOrder(VIEW);
    const previous = await count();
    await click(LOAD);
    await contains(".timeline-stale", STALE);
    assert.equal(await count(), previous, "A stale cursor retains the loaded rows");
    assert.deepEqual(await eventOrder(VIEW), ordered);
    const request = await captureRequests(async () => {
      await session.clickByName("button", "Restart from newest");
      await ready(LOAD);
    });
    assert(!Object.hasOwn(bodies(request, "timeline")[0], "cursor"), "Restart requests the first page");
  } finally {
    await stale.remove();
  }
}

async function timelineRequest(action, matches) {
  let received = null;
  const probe = await interceptRequests("*/api/ActivityService/timeline", ({ postData }) => {
    const args = readRequest(postData);
    if (matches(args)) received = args;
  });
  try {
    await action();
    return await wait(() => received, "Timeline request with the selected filters");
  } finally {
    await probe.remove();
  }
}

async function periodAndTasks(base, fixture) {
  await navigate(address(base));
  await ready(ROWS);
  for (const [preset, hours] of [["24h", 24], ["7d", 168]]) {
    const before = await evaluate("Date.now()");
    const args = await timelineRequest(() => fill(PERIOD, preset, "change"), ({ since }) =>
      Boolean(since) && Math.abs(Date.parse(since) + hours * 3600000 - before) < 15000);
    assert.equal(await query("period"), preset);
    const anchored = Date.parse(args.since) + hours * 3600000;
    assert(anchored >= before - 1000 && anchored <= await evaluate("Date.now()"), js(args));
    assert(!Object.hasOwn(args, "until"));
  }
  await fill(PERIOD, "custom", "change");
  await ready(VIEW + " .timeline-range:not([hidden])");
  assert.deepEqual(await evaluate(`[...document.querySelectorAll(".timeline-range label")].map(e=>e.firstChild.textContent)`),
    ["From", "To (exclusive)"], "The custom period says its end is exclusive");
  const controls = await session.rects(".timeline-filters :is(.filter-chip,.input-wrap,select,.ctrl-input)");
  assert.equal(controls.length, 11);
  assert(controls.every(box => Math.abs(box.height - 30) <= 1), js(controls));
  assert.equal(await evaluate("document.querySelectorAll('.timeline-filters .filter-chip svg').length"), 7);
  const from = await evaluate(`(()=>{
    const d=new Date(${js(fixture.dates.start)});
    return new Date(d.getTime()-d.getTimezoneOffset()*60000-86400000).toISOString().slice(0,16);
  })()`);
  const until = await evaluate(`(()=>{
    const d=new Date(${js(fixture.dates.start)});
    return new Date(d.getTime()-d.getTimezoneOffset()*60000+86400000).toISOString().slice(0,16);
  })()`);
  const custom = await timelineRequest(async () => {
    await fill('[data-focus="timeline-since"]', from, "change");
    await fill('[data-focus="timeline-until"]', until, "change");
  }, (args) => Boolean(args.since && args.until));
  assert.deepEqual([custom.since, custom.until],
    await evaluate(`[${js(from)},${js(until)}].map(value=>new Date(value).toISOString())`));
  assert.deepEqual([await query("since"), await query("until")], [custom.since, custom.until]);

  await navigate(address(base, { tl_task: fixture.ids.BCN.spec }));
  const spec = fixture.ids.BCN.spec;
  await ready(ROWS + "[data-task-id=" + js(spec) + "]");
  assert.deepEqual(await evaluate(`[...new Set([...document.querySelectorAll(${js(ROWS)})].map(e=>e.dataset.taskId))]`), [spec]);
  const previous = await eventOrder(VIEW);
  assert(previous.length > 0, "The selected task has Timeline events");
  await fill(TASK, "BCN-T-", "input");
  await contains(".timeline-project-choice", "Type a full task ID, like BCN-T-1.");
  assert.deepEqual(await eventOrder(VIEW), previous);
  const exact = await captureRequests(async () => {
    await evaluate(`(()=>{
      const input=document.querySelector(${js(TASK)});
      for(const value of ${js([spec, fixture.ids.BCN.defect.toLowerCase()])}){
        input.value=value;
        input.dispatchEvent(new Event("input",{bubbles:true}));
        if(new URL(location.href).searchParams.get("tl_task")!==value)throw new Error("Task URL lags input");
      }
    })()`);
    await ready(ROWS + "[data-task-id=" + js(fixture.ids.BCN.defect) + "]");
  });
  assert.deepEqual(bodies(exact, "task_projects"), [{ all: true, task: fixture.ids.BCN.defect }]);
  assert.deepEqual(bodies(exact, "task_show"), []);
  assert.deepEqual(bodies(exact, "timeline").map(({ project, task }) => [project, task]), [[fixture.projects.BCN, fixture.ids.BCN.defect]]);

  const duplicate = await captureRequests(async () => {
    await fill(TASK, "ATL-T-1", "input");
    await contains(".timeline-project-choice", "ATL-T-1 exists in 2 projects with the key ATL.");
  });
  assert.deepEqual(bodies(duplicate, "task_projects"), [{ all: true, task: "ATL-T-1" }]);
  assert.deepEqual(bodies(duplicate, "task_show"), []);
  assert.deepEqual(bodies(duplicate, "timeline"), []);
  assert.equal(await count(), 0, "Choosing a project is required for duplicate IDs");
  const choices = await evaluate(`[...document.querySelectorAll('.timeline-project-choice button')].map(e=>e.innerText)`);
  assert(choices.some((label) => label.includes(fixture.projects.ATL)) &&
    choices.some((label) => label.includes(fixture.projects.ATL2)));
  await click('[data-focus=' + js("timeline-project:" + fixture.projects.ATL2) + "]");
  await ready(ROWS + "[data-project=" + js(fixture.projects.ATL2) + "]");
  assert.equal(await query("tl_project"), fixture.projects.ATL2);
  assert.equal(await exists(ROWS + "[data-project=" + js(fixture.projects.ATL) + "]"), false);
  await fill(TASK, "ATL-T-99999", "input");
  await contains(".timeline-project-choice", "No task ATL-T-99999 in any project.");
  assert.equal(await count(), 0);
  await navigate(address(base, { types: "log", tl_task: fixture.ids.BCN.wait_child }));
  await contains(VIEW, "No events match these filters.");
}

async function history(base, fixture) {
  const task = fixture.ids.BCN.spec;
  // Chrome keeps at most 50 history entries. Earlier checks fill the history, and entries this check traverses were
  // then dropped, so it starts from an empty one.
  await session.cdp("Page.resetNavigationHistory");
  await navigate(address(base, { types: "note", period: "7d", tl_task: task }));
  await ready(LOAD);
  await loadOlder();
  const oldCount = await count();
  const snapshot = () => evaluate(`({
    count:document.querySelectorAll(${js(ROWS)}).length, scroll:scrollY,
    task:document.querySelector(${js(TASK)}).value, period:document.querySelector(${js(PERIOD)}).value,
    status:document.querySelector(${js(chip("status"))}).getAttribute('aria-pressed')
  })`);
  // The shell restores focus after scroll without preventScroll and saves scroll only when a push leaves an entry,
  // so the controls are changed without focus and every scrolled entry is left through a push.
  const scrolled = (top) => evaluate("document.activeElement.blur(); scrollTo(0, " + top + ")");
  const change = (selector, next) => evaluate(`(()=>{
    const input=document.querySelector(${js(selector)});
    input.value=${js(next)};
    input.dispatchEvent(new Event("change", {bubbles:true}));
  })()`);
  await scrolled(400);
  await change(PERIOD, "24h");
  await fill(TASK, "", "input");
  await click(chip("status"));
  await wait(async () => await query("types") === "status,note" && await count() < oldCount, "A new filter starts at page one");
  await scrolled(700);
  await click(chip("flow"));
  await wait(async () => await query("types") === "status,note,flow", "The next entry is pushed");
  await evaluate("history.go(-3)");
  await wait(async () => {
    const state = await snapshot();
    return state.count === oldCount && state.scroll === 400;
  }, "Back restores loaded timeline pages and scroll");
  assert.deepEqual(await snapshot(), { count: oldCount, scroll: 400, task, period: "7d", status: "false" });
  await evaluate("history.go(2)");
  await wait(async () => {
    const state = await snapshot();
    return state.status === "true" && state.count < oldCount && state.scroll === 700;
  }, "Forward restores timeline chips, the period, the task and scroll");
  const next = await snapshot();
  assert.deepEqual([next.task, next.period, next.status, next.scroll], ["", "24h", "true", 700]);
}

async function plainHistory(base) {
  await navigate(address(base, { types: "note" }));
  await ready(ROWS);
  await evaluate(`document.querySelector(${js(chip("status"))}).focus({preventScroll:true})`);
  await click(chip("status"));
  await wait(async () => await query("types") === "status,note" && await pressed(chip("status")) === "true", "The chip is applied");
  await ready(ROWS);
  await evaluate("scrollTo(0, 400)");
  assert.equal(await evaluate("scrollY"), 400, "The page is tall enough to scroll");
  assert.equal(await evaluate("document.activeElement.dataset.focus"), "timeline-type:status");
  await evaluate("history.back()");
  await wait(async () => await pressed(chip("status")) === "false", "Back clears the chip");
  await evaluate("history.forward()");
  await wait(async () => await pressed(chip("status")) === "true" && await evaluate("scrollY") === 400,
    "Forward restores the scroll with the focus above the fold");
}

async function plainBack(base, fixture) {
  await navigate(address(base, { types: "note", period: "7d", tl_task: fixture.ids.BCN.spec }));
  await ready(LOAD);
  await loadOlder();
  const loaded = await count();
  await evaluate("scrollTo(0, 400)");
  assert.equal(await evaluate("scrollY"), 400, "The page is tall enough to scroll");
  await fill(PERIOD, "24h", "change");
  await fill(TASK, "", "input");
  await click(chip("status"));
  await wait(async () => await query("types") === "status,note" && await count() < loaded, "A new filter starts at page one");
  await evaluate("history.go(-2)");
  await wait(async () => await query("period") === "7d" && await count() === loaded && await evaluate("scrollY") === 400,
    "Back restores the loaded pages and the scroll while the saved focus is above the fold");
}

async function reloadScroll(base) {
  await navigate(address(base, { types: "note" }));
  await ready(ROWS);
  await click(chip("status"));
  await wait(async () => await query("types") === "status,note", "The chip is applied");
  await ready(ROWS + "[data-category=status]");
  await evaluate("history.back()");
  await wait(async () => await query("types") === "note", "Back lands on the first entry");
  await wait(async () => !await exists(ROWS + "[data-category=status]"), "Back has reloaded the notes and restored the first entry");
  await evaluate("scrollTo(0, 300)");
  assert.equal(await evaluate("scrollY"), 300, "The page is tall enough to scroll");
  await session.reload();
  await wait(async () => await evaluate("scrollY") === 300, "Reload restores the scroll of an entry left only by reload");
}

async function projectPills() {
  const rows = await evaluate(`[...document.querySelectorAll('.timeline-event')].map(row=>{
    const pill=row.querySelector('.timeline-project');
    if(!pill)return {id:row.dataset.eventId,single:false};
    const box=pill.getBoundingClientRect();
    return { id: row.dataset.eventId, single: row.querySelectorAll(".timeline-project").length === 1 && pill.closest("summary") !== null,
      fits: row.scrollWidth <= row.clientWidth && box.left>=0 && box.right <= innerWidth };
  })`);
  assert(rows.length > 0);
  for (const row of rows) assert(row.single && row.fits, "One project in the metadata control without overflow " + js(row));
}

async function phoneTimeline(base, fixture) {
  await navigate(base);
  await ready("#top .browse");
  await click("#top .browse");
  await ready('#sidebar[data-sheet="open"]');
  await ready('#sidebar .wsnav a[href="/?view=timeline"]');
  await click('#sidebar .wsnav a[href="/?view=timeline"]');
  await ready(ROWS);
  assert.equal(await query("view"), "timeline");
  await projectPills();
  assert(await evaluate("document.documentElement.scrollWidth <= innerWidth"), "No horizontal overflow");
  await checkScreen(fixture.known);
  await previewsActivate();
}

const FORMAT_AT = "2026-03-05T14:05:00Z";
const SECOND = 1000;

/** Clock text is 24-hour whatever the locale, and under a minute reads "just now". */
async function timeFormats(base) {
  await navigate(base);
  const rendered = await evaluate(`(async () => {
    const { time } = await import("/admin/dom.js");
    const at = Date.parse(${js(FORMAT_AT)});
    const clock = (now, locale) => ({ locale, zone: "UTC", date: (value) => new Date(value), now: () => now });
    const text = (format, now, locale) => time(${js(FORMAT_AT)}, clock(now, locale), { format }).textContent;
    return {
      clock: ["en-US", "en-GB", "de-DE"].map((locale) => text("clock", at, locale)),
      datetime: text("datetime", at, "en-US"),
      relative: [-40, -29, 0, 29, 40, 59, 60, 89, 119, 120, 3600].map((seconds) => text("relative", at + seconds * ${SECOND}, "en-US")),
    };
  })()`);
  assert.deepEqual(rendered.clock, ["14:05", "14:05", "14:05"], "Clock text is HH:MM in every locale");
  assert.match(rendered.datetime, /14:05$/, "Date and time end in the 24-hour clock: " + rendered.datetime);
  assert(!/[AP]M/i.test(rendered.datetime), "No day period: " + rendered.datetime);
  assert.deepEqual(rendered.relative, ["just now", "just now", "just now", "just now", "just now", "just now",
    "1 min ago", "1 min ago", "1 min ago", "2 min ago", "1 h ago"], "Relative time floors to whole minutes");
}

/** Exact sentences of file, status and rejected-close events, and the rail line of the newest one. */
/** A status key outside the vocabulary fails fast instead of printing "undefined". */
async function unknownStatus() {
  const outcome = await evaluate(`import("/admin/timeline.js").then(({ statusWord }) => {
    try { statusWord({ planned: "Planned" }, "stalled"); return "returned"; } catch (error) { return error.name + ": " + error.message; }
  })`);
  assert.equal(outcome, "RangeError: Unknown status: stalled");
}

async function sharedSentences() {
  const fixture = JSON.parse(await readFile(new URL("./fixtures/rejected-task.json", import.meta.url), "utf8"));
  const rendered = await evaluate(`(async () => {
    const { statusChip } = await import("/admin/dom.js");
    const { eventRow } = await import("/admin/timeline.js");
    const vocabulary = await import("/admin/vocabulary.js");
    const { task, status_event, reopen_event } = ${js(fixture)};
    const ui = { vocabulary, router: { href: () => "/", page: (view, project, tab, filters) => ({ view, project, tab, dialog: null, form: null, search: null, filters }) }, projects: { name: () => "Harbor" },
      clock: { locale: "en", zone: "UTC", date: value => new Date(value), now: Date.now } };
    const line = event => eventRow(ui, event, { mini: true }).querySelector(".timeline-mini-line");
    const file = { ...status_event, type: "artifact_add", new_status: undefined, revision: 9,
      artifact_change: { name: "f.txt", revision: 7, previous_revision: 6 } };
    const revisions = event => [...eventRow(ui, event, { mini: false }).querySelectorAll("details dt")]
      .filter(e => e.textContent === "Revision").map(e => e.nextElementSibling.textContent);
    const verb = event => line(event).querySelector(".timeline-verb").textContent;
    return {
      words: { task: statusChip(vocabulary, task).querySelector(".chip-label").textContent, status_event: verb(status_event), reopen_event: verb(reopen_event) },
      missing: verb({ ...status_event, new_status: undefined }),
      waiting: line({ ...status_event, type: "flow_await" }).textContent,
      fileRevision: revisions(file),
      fileWithoutRevision: revisions({ ...file, revision: undefined }),
    };
  })()`);
  assert.deepEqual(rendered.words, fixture.expected);
  assert.equal(rendered.missing, "changed status of");
  assert.equal(rendered.waiting, "You are waiting for a reply on " + fixture.status_event.task_id);
  assert.deepEqual(rendered.fileRevision, ["r9"], "A file event reads the revision the server serves for the file");
  assert.deepEqual(rendered.fileWithoutRevision, [], "No revision is borrowed from the artifact change");
}

async function eventSentenceLiterals(base, api, fixture) {
  const project = fixture.projects.BCN;
  const scope = { project, author: OWNER };
  const { id: task } = await api("task_add", { ...scope, type: "task", title: "Sentence task" });
  const store = (revision, text) => api("artifact_add", { ...scope, task, name: "sentence-file.txt", filename: "sentence-file.txt",
    bytes_base64: Buffer.from(text).toString("base64"), if_revision: revision });
  await store(undefined, "first");
  const current = (await api("artifact_list", { project, limit: 200 })).items.find((file) => file.name === "sentence-file.txt");
  await store(current.revision, "second");
  await api("artifact_link", { ...scope, task, name: "sentence-link", location: "https://example.test/sentence" });
  const link = (await api("artifact_list", { project, limit: 200 })).items.find((file) => file.name === "sentence-link");
  await api("artifact_remove", { ...scope, task, name: "sentence-link", if_revision: link.revision });
  await api("task_update", { ...scope, task, status: "in-progress" });
  await api("task_update", { ...scope, task, status: "blocked", reason: "Waiting." });
  await api("task_update", { ...scope, task, status: "closed", disposition: "rejected", reason: "No longer needed." });
  await navigate(address(base, { tl_task: task, tl_project: project, types: ALL_TYPES }));
  await ready(ROWS);
  await walkOlder(() => false);
  const lines = await evaluate(`[...document.querySelectorAll(${js(ROWS)})].map((e)=>
    [e.dataset.eventType,e.querySelector(".timeline-verb").innerText.replace(/\\s+/g," ")])`);
  const sentences = Object.fromEntries(lines.map(([type, verb]) => [type + "|" + verb, true]));
  for (const expected of ["status|changed status from Planned to In progress on", "status|changed status from In progress to Blocked on",
    "status|changed status from Blocked to Rejected on", "artifact_add|stored sentence-file.txt on",
    "artifact_replace|replaced sentence-file.txt on", "artifact_link|linked sentence-link on",
    "artifact_remove|removed sentence-link from"]) {
    assert(Object.hasOwn(sentences, expected), "Timeline sentence " + expected + " in " + js(lines));
  }
  await navigate(base);
  const mini = '#view [data-view=needs] .timeline-mini[data-event-type="status"][data-task-id=' + js(task) + "]";
  await ready(mini);
  assert.equal(await text(mini + " .timeline-mini-line"), "You changed status from Blocked to Rejected on " + task);
}

/** The previous side of a status sentence maps a rejected close like the new side; revisions read r<N>. */
async function reopenedStatus(base, api, fixture) {
  const project = fixture.projects.BCN;
  const scope = { project, author: OWNER };
  const { id: task } = await api("task_add", { ...scope, type: "task", title: "Reopened task" });
  await api("task_update", { ...scope, task, status: "closed", disposition: "rejected", reason: "No longer needed." });
  await api("task_update", { ...scope, task, status: "planned", reason: "Needed again." });
  const filters = { tl_task: task, tl_project: project, types: ALL_TYPES };
  const reopened = '[data-event-type="status"]:has(.timeline-verb)';
  const sentence = async () => {
    await ready(ROWS);
    return (await evaluate(`[...document.querySelectorAll(${js(ROWS + reopened)})].map((e)=>e.querySelector(".timeline-verb").innerText.replace(/\\s+/g," "))`))[0];
  };
  await navigate(address(base, filters));
  assert.equal(await sentence(), "changed status from Rejected to Planned on", "Reopening retains the rejected disposition");
  const revision = await evaluate(`document.querySelector(${js(ROWS + reopened + " details dd:nth-of-type(3)")}).textContent`);
  assert.match(revision, /^r\d+$/, "The Revision row reads r<N>");
  assert((await text(ROWS + reopened + " .timeline-project")).endsWith(" · " + revision));
  const details = await evaluate(`Object.fromEntries([...document.querySelector(${js(ROWS + reopened)}).querySelectorAll("details dt")]
    .map(e=>[e.textContent,e.nextElementSibling.textContent]))`);
  assert.deepEqual([details["Previous status"], details["Previous disposition"], details["New status"]],
    ["closed", "rejected", "planned"], "Event details show the stored status keys " + js(details));

  const sentences = await evaluate(`Promise.all([import("/admin/timeline.js"), import("/admin/vocabulary.js")]).then(([{ statusSentence }, vocabulary]) =>
    [{ previous_disposition: "rejected" }, {}, { previous_disposition: "completed" }].map((extra) =>
      statusSentence({ vocabulary }, { new_status: "planned", previous_status: "closed", ...extra })))`);
  assert.deepEqual(sentences, ["changed status from Rejected to Planned on", "changed status from Closed to Planned on",
    "changed status from Closed to Planned on"]);
}

async function startEmpty() {
  const project = join(directory, "Empty");
  await mkdir(project);
  const started = await startDaemon({ binary, home: join(directory, "empty-home"), port: "0", extraArguments: [], wait,
    name: "The isolated empty" });
  emptyDaemon = started.daemon;
  await adminApi(started.port)("project_add", { project, key: "EMP" });
  return { base: started.base, project };
}

async function emptyStates(empty) {
  await navigate(address(empty.base));
  await contains(VIEW + " [data-component=timeline-panel]", EMPTY);
  assert.equal(await exists(ROWS + ", " + LOAD), false);
  await checkScreen(EMPTY_KNOWN);
  await previewsActivate();

  // Hold the host's scoped status reply so the first render through staticPart can be observed.
  const held = await interceptRequests("*/api/ProjectService/projectStatus", ({ postData }) =>
    readRequest(postData).project === empty.project ? "hold" : "continue");
  const panel = "#view [role=tabpanel][data-tab=timeline] [data-component=timeline-panel]";
  try {
    await navigate(empty.base + "?" + new URLSearchParams({ project: empty.project, tab: "timeline" }));
    await wait(() => held.held() > 0, "The project Timeline status reply is held");
    await contains(panel, "Nothing has happened in this project yet.");
    assert.equal(await evaluate(`getComputedStyle(document.querySelector(${js(panel)})).maxWidth`), "none", "Timeline uses the shared stage width");
    assert.equal(await exists(panel + " .timeline-event"), false);
    await checkScreen(EMPTY_KNOWN);
    await previewsActivate();
  } finally {
    await held.remove();
  }
}

async function workspaceFailure(base) {
  const failure = await interceptRequests("*/api/ActivityService/timeline", () =>
    reply(500, { code: "internal", message: "Workspace read failed", fix: "Retry" }));
  try {
    await navigate(address(base));
    await contains(VIEW + " .refusal", "Workspace read failed");
    assert.deepEqual(session.errors, []);
  } finally {
    await failure.remove();
  }
  await click(VIEW + " .refusal + button");
  await ready(ROWS);
  assert.equal(await exists(VIEW + " .refusal"), false);
  assert.deepEqual(session.errors, []);
}

async function watchChanges(base, route, panel, check) {
  const { identifier } = await session.cdp("Page.addScriptToEvaluateOnNewDocument", { source: `
    window.panelChanges = 0;
    const controller = new AbortController();
    const source = window.EventSource;
    window.EventSource = class extends source {
      constructor(...args) {
        super(...args);
        this.addEventListener("change", () => { window.panelChanges++; }, { signal: controller.signal });
      }
    };
    window.stopPanelWatch = () => {
      controller.abort();
      window.EventSource = source;
      delete window.panelChanges;
      delete window.stopPanelWatch;
    };` });
  try {
    await navigate(base + "?" + new URLSearchParams(route));
  } finally {
    await session.cdp("Page.removeScriptToEvaluateOnNewDocument", { identifier });
  }
  try {
    await ready(panel + " [data-event-id]");
    await check();
  } finally {
    await evaluate("window.stopPanelWatch()");
  }
}

async function releaseUnderPointer(panel, hold, path, before) {
  const selector = panel + " .timeline-tag";
  const [tag] = await session.rects(selector);
  const point = { x: tag.left + tag.width / 2, y: tag.top + tag.height / 2 };
  assert(await evaluate(`document.elementFromPoint(${point.x},${point.y}).matches(${js(selector)})`), "Timeline tag receives the press");
  const mouse = type => session.cdp("Input.dispatchMouseEvent", { type, ...point, button: "left", clickCount: 1 });
  await mouse("mousePressed");
  try {
    await session.releaseResponse(hold, "text", path);
    assert.deepEqual(await eventOrder(panel), before, "The held pointer prevents the previous read applying");
  } finally {
    await mouse("mouseReleased");
  }
}

async function livePaging(base, api, fixture, outcome) {
  const project = fixture.projects.BCN;
  const failed = outcome === "failed";
  const panel = failed ? VIEW : "#project-panel";
  const route = failed ? { view: "timeline" } : { project, tab: "timeline" };
  await watchChanges(base, route, panel, async () => {
    const rows = panel + " .timeline-event";
    const load = panel + ' [data-focus="timeline-load-older"]';
    const head = { ...failed ? { all: true } : { project }, limit: 50 };
    const pairs = page => page.items.map(item => [item.project, item.event_id]);
    const original = await api("timeline", head);
    const before = pairs(original);
    assert.equal(before.length, 50);
    assert.equal(typeof original.next_cursor, "string");
    await ready(load);
    assert.deepEqual(await eventOrder(panel), before);
    const note = "Live note after " + outcome + " Load older";
    const path = methodPath("timeline");
    const requests = [];
    const hold = await interceptRequests("*" + path, ({ postData }) => {
      const args = readRequest(postData);
      if (args.task || (failed ? !args.all : args.project !== project)) return "continue";
      requests.push(args);
      return "hold";
    });
    try {
      await click(load);
      await wait(hold.held, "Load older response held");
      assert.deepEqual(requests, [{ ...head, cursor: original.next_cursor }]);
      if (failed) {
        await hold.release(reply(500, { code: "internal", message: "Older events unavailable", fix: "Retry" }));
        await contains(panel + " .refusal", "Older events unavailable");
        assert.deepEqual(await eventOrder(panel), before);
      }
      const changes = await evaluate("window.panelChanges");
      await api("task_note", { project, task: fixture.ids.BCN.spec, text: note, author: OWNER });
      await wait(() => evaluate("window.panelChanges > " + changes), "Ledger change delivered");
      if (!failed) await releaseUnderPointer(panel, hold, path, before);
      await wait(hold.held, "Live refresh reads the timeline");
      assert.deepEqual(await eventOrder(panel), before);
      assert.deepEqual(requests.slice(1), [head]);
      const fresh = await api("timeline", head);
      assert.equal(fresh.items[0].text, note);
      assert.equal(typeof fresh.next_cursor, "string");
      assert.notEqual(fresh.next_cursor, original.next_cursor);
      await hold.release();
      await wait(hold.held, "Live refresh loads the second page");
      assert.deepEqual(requests.slice(2), [{ ...head, cursor: fresh.next_cursor }]);
    } finally {
      await hold.remove();
    }
    await wait(async () => (await eventOrder(panel)).length === PAGE_LIMIT, "Two pages after " + outcome + " Load older");
    const expected = await api("timeline", { ...head, limit: PAGE_LIMIT });
    assert.equal(expected.items[0].text, note);
    assert.equal(await value(rows, "querySelector('.timeline-quote')?.innerText"), note, outcome);
    assert.deepEqual(await eventOrder(panel), pairs(expected), outcome);
    assert.equal(await exists(panel + " .refusal"), false);
    assert.equal(await exists(panel + " .timeline-stale"), false);
  });
}

async function livePanel(base, api, fixture, dialog) {
  const project = fixture.projects.BCN;
  const task = fixture.ids.BCN.root;
  const panel = (dialog ? "dialog[open]" : "#view") + " [data-component=timeline-panel]";
  const route = dialog ? { project, tproject: project, task, dtab: "timeline" } : { project, tab: "timeline" };
  await watchChanges(base, route, panel, async () => {
    const calls = [];
    const capture = await interceptRequests("*/api/ActivityService/timeline", ({ postData }) => {
      const args = readRequest(postData);
      if (args.project !== project || Boolean(args.descendants) !== dialog) return "continue";
      calls.push(args.groups);
      return calls.length === 1 ? "hold" : "continue";
    });
    try {
      const note = (text) => api("task_note", { project, task, text, author: OWNER });
      await note("Start live refresh");
      await wait(() => calls.length === 1, "First live timeline read held");
      await click(panel + " " + chip("status"));
      assert.equal(await pressed(panel + " " + chip("status")), "false");
      const changes = await evaluate("window.panelChanges");
      const second = dialog ? "Second dialog change" : "Second project change";
      await note(second);
      await wait(async () => await evaluate("window.panelChanges") > changes, "Second live change delivered");
      await capture.release();
      await contains(panel, second);
      // A different filter in the next part bounds the completed part's request count.
      await click(panel + " " + LOGS);
      await wait(() => calls.some(types => types?.includes("logs")), "Next part includes logs");
      assert.equal(calls.findIndex(types => types?.includes("logs")), 2);
      assert(calls[1].includes("notes") && !calls[1].includes("status"));
    } finally {
      await capture.remove();
    }
  });
}

async function live(base, api, fixture, text) {
  await navigate(address(base));
  await ready(ROWS);
  assert(!(await value(VIEW, "innerText")).includes(text));
  const since = new Date().toISOString();
  const scope = { project: fixture.projects.BCN, task: fixture.ids.BCN.spec };
  await api("task_note", { ...scope, text, author: OWNER });
  await contains(ROWS + '[data-event-type="note"] .timeline-quote', text);
  await ownerWrites(api, scope.project, since);
  await checkScreen(fixture.known);
  await previewsActivate();
}

let failure;
try {
  seeded = await startFixture(binary, await realpath(await mkdtemp(join(directory, "fixture-"))), []);
  const { fixture } = seeded;
  const base = "http://127.0.0.1:" + fixture.port + "/";
  const api = adminApi(fixture.port);
  const dateOnly = await importDateOnly(api, fixture);
  const empty = await startEmpty();
  await session.start();
  await pointerLoadOlder(base, fixture);
  await projectHistory(base, fixture);
  await projectTabs(base, fixture);
  await markdownRows();
  await timeFormats(base);
  await sharedSentences();
  await projectFilterOffline(base, fixture);
  await forEachLayout(async ({ width, scheme }) => {
    await dayBoundaries(base, fixture);
    if (width === PHONE_DEVICE_WIDTH) {
      await phoneTimeline(base, fixture);
      assert.deepEqual(session.errors, []);
      return;
    }
    const expected = await events(api, { groups: ["status", "notes", "logs", "decisions", "files", "flows", "lifecycle"] });
    await defaultTimeline(base, fixture, expected);
    if (width === TABLET_VIEWPORT_WIDTH) {
      await projectPills();
      const boxes = await session.rects(".timeline-filters > button:not([hidden]), .timeline-filters > label");
      assert.equal(boxes.length, 10);
      assert.equal(new Set(boxes.map(box => Math.round((box.top + box.bottom) / 2))).size, 2);
      const shortRow = ROWS + "[data-task-id=" + js(fixture.ids.BCN.chain[0]) + "]";
      await ready(shortRow);
      const closed = await evaluate(`(()=>{
        const row=document.querySelector(${js(shortRow)});
        const line=row.querySelector('.timeline-line');
        const actor=line.querySelector('.actor').getBoundingClientRect();
        const project=line.querySelector('.timeline-target').getBoundingClientRect();
        const summary=row.querySelector('details summary').getBoundingClientRect();
        return { pad: parseFloat(getComputedStyle(line).paddingInlineEnd), summary: summary.width,
          aligned: actor.left >= line.querySelector(".timeline-tag").getBoundingClientRect().right, clears: project.right <= summary.left };
      })()`);
      assert(closed.pad <= 108 && closed.pad > closed.summary,
        "Timeline line reserves only the Details toggle plus a gap: " + js(closed));
      assert(closed.aligned && closed.clears,
        "Timeline actor follows its tag at 820 and project clears Details: " + js(closed));
      await click(shortRow + " summary");
      await ready(shortRow + " details[open]");
      assert.equal(await evaluate(`parseFloat(getComputedStyle(document.querySelector(${js(shortRow + " .timeline-line")})).paddingInlineEnd)`),
        0, "Row without a closed Details toggle reserves no end padding");
      await click(shortRow + " summary");
      await wait(() => evaluate(`!document.querySelector(${js(shortRow + " details")}).open`), "Details closed");
      await click(".timeline-filters .btn");
      await wait(async () => await pressed(LOGS) === "false" && await query("types") === null, "Reset restores default categories");
    }
    await allHistory(base, fixture, expected, dateOnly);
    await decisionsAndStale(base, api);
    await periodAndTasks(base, fixture);
    await history(base, fixture);
    await plainHistory(base);
    await plainBack(base, fixture);
    await reloadScroll(base);
    await emptyStates(empty);
    await live(base, api, fixture, "Live timeline note at " + width + " width in " + scheme + " mode.");
    assert.deepEqual(session.errors, []);
  }, { phone: true });
  const edit = { project: fixture.projects.BCN, task: fixture.ids.BCN.root, author: OWNER };
  await api("task_update", { ...edit, tags: ["api", "auth", "internal", "legacy", "ux"] });
  await api("task_update", { ...edit, tags: ["web"] });
  await navigate(address(base));
  await ready(ROWS);
  assert.equal(await text(ROWS + " .timeline-verb"), "updated tags (+#web, -#api, -#auth +3 more) on");
  await contains(VIEW, "added tags #api, #auth, #internal +2 more on");
  await click(ROWS + " summary");
  await contains(ROWS + " details", "Tags removed");
  await contains(ROWS + " details", "#legacy");
  await workspaceFailure(base);
  await livePanel(base, api, fixture, false);
  await livePanel(base, api, fixture, true);
  await livePaging(base, api, fixture, "superseded");
  await livePaging(base, api, fixture, "failed");
  const agent = "developer-with-a-very-long-name-in-team".repeat(3);
  await api("task_add", {project:fixture.projects.BCN, type:"task", title:"Read every author name",
    author:{kind:"agent", agent, session:"survey"}});
  for (const width of [1440, 820, 390, 320]) {
    await session.viewport(width, 650);
    await navigate(base + "?view=timeline");
    await ready(ROWS);
    assert(await evaluate(`[...document.querySelectorAll(".timeline-event .actor")].some(el=>el.innerText.includes(${js(agent)})
      && el.scrollWidth<=el.clientWidth+1) && document.documentElement.scrollWidth<=innerWidth`), "Full agent name at " + width);
  }
  const target = fixture.ids.BCN.root;
  const project = fixture.projects.BCN;
  const fileName = "Long source label".repeat(6);
  await api("artifact_link", {project,task:target,name:fileName,location:"https://example.test/source.md",author:OWNER});
  await navigate(base + "?" + new URLSearchParams({project,tproject:project,task:target,dtab:"timeline"}));
  await ready(".task-dialog .timeline-verb .id");
  const linked = ".task-dialog [data-event-type=artifact_link][data-task-id=" + js(target) + "] .timeline-verb .id";
  assert(await evaluate(`[...document.querySelectorAll(${js(linked)})].some(el=>{
    if(el.textContent!==${js(fileName)})return false;
    const line=el.closest(".timeline-line").getBoundingClientRect();
    const range=document.createRange();range.selectNodeContents(el);
    const boxes=[...range.getClientRects()];
    return boxes.length>1&&boxes.every(r=>r.left>=line.left-1&&r.right<=line.right+1&&r.top>=line.top-1&&r.bottom<=line.bottom+1);
  })`), "The newly linked file wraps within its own activity line");
  assert(await evaluate(`[...document.querySelectorAll(".task-dialog .timeline-line")].every(el=>
    el.scrollWidth<=el.clientWidth+1)`), "Timeline wraps long file names at 320px");
  await eventSentenceLiterals(base, api, fixture);
  await reopenedStatus(base, api, fixture);
  await unknownStatus();
  assert.deepEqual(session.errors, []);
  console.log("Timeline event verbs, dates, filters, paging, details, empty states and live refresh verified.");
} catch (error) {
  failure = error;
  throw error;
} finally {
  await finishSuite(session, failure, [() => stopProcess(emptyDaemon, "SIGINT"), () => seeded?.stop(),
    () => rm(directory, { recursive: true, force: true })]);
}
