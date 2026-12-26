// Portal M4: task details, inline drafts, task forms, file actions and modal navigation.
import assert from "node:assert/strict";
import { createHash } from "node:crypto";
import { mkdir, mkdtemp, readFile, realpath, rm } from "node:fs/promises";
import { tmpdir } from "node:os";
import { join, resolve } from "node:path";
import { DESKTOP_VIEWPORT_WIDTH, PHONE_DEVICE_WIDTH, TABLET_VIEWPORT_WIDTH, DRAWER_MAX_WIDTH, DRAWER_WIDTH_FRACTION, FLOW_PULSE_MS, FLOW_STATES, PHONE_VIEWPORT_WIDTH, RESOLVE_STYLE_SOURCE,
  TOUCH_VIEWPORT_WIDTH, contrastRatio } from "./support/design.mjs";
import { mouseClick, pressKey } from "./support/input.mjs";
import { OWNER, pageProbes } from "./support/page.mjs";
import { LAYOUTS, PHONE, TOUCH_HEIGHT, adminApi, readRequest, methodPath, ownerWrites, portalSession, startFixture } from "./support/portal.mjs";
const DESKTOP = LAYOUTS[0];
const DESKTOP_COMPOSER_HEIGHT = 32;
const PHONE_HEIGHT = PHONE[1];
const TAB_REVEAL_MS = 3000;
const STICKY_DAY_SCROLL = 206;
const MAX_PILL_HEIGHT = 23;
const MIN_ROW_TITLE_WIDTH = 120;

const ori = resolve(process.argv[2] || "./result/bin/ori");
const directory = await realpath(await mkdtemp(join(tmpdir(), "ori-admin-dialog-")));
const session = portalSession(directory);
const { cdp, evaluate, wait, navigate, reload, forEachLayout, viewport, checkScreen, previewsActivate,
  interceptRequests, captureRequests, entry, declineTraversal } = session;
const LOST_CLICK_RETRY_MS = 2000;
const MODAL = "dialog#modal[open]";
const TASK = MODAL + " [data-dialog=task]";
const ARTIFACT = MODAL + " [data-dialog=artifact]";
const CLOSE = MODAL + " .close-x";
const BODY = TASK + " .dlg-body";
const TITLE = MODAL + " #modal-title";
const STATUS = TASK + " select[name=status]";
const ACTIONS = TASK + " .task-actions";
const TOASTS = "#toasts";
const AGENT = Object.freeze({ kind: "agent", agent: "Portal surveyor", session: "dialog-suite" });
const js = JSON.stringify;
const query = (selector) => "document.querySelector(" + js(selector) + ")";
const { exists, text, visible, shown: ready } = pageProbes(evaluate, wait);
// Content below the text preview moves when the preview renders: press it after that.
const readyBelowPreview = async (selector) => {
  await ready(selector);
  await wait(async () => !(await text(ARTIFACT + " .file-preview"))?.startsWith("Loading preview"), "The file preview has loaded");
};
const gone = (selector) => wait(async () => !await visible(selector), selector + " is hidden");
const value = (selector) => evaluate(query(selector) + "?.value ?? null");
const attr = (selector, name) => evaluate(query(selector) + "?.getAttribute(" + js(name) + ") ?? null");
const count = (selector) => evaluate("document.querySelectorAll(" + js(selector) + ").length");
const contains = (selector, fragment) => wait(async () => (await text(selector))?.includes(fragment),
  selector + " contains " + fragment);
const route = () => evaluate("Object.fromEntries(new URL(location.href).searchParams)");
const tab = (name) => TASK + " [role=tab][data-tab=" + name + "]";
/** A click can land on a tab that a refresh replaces between the hit test and the mouse events: click again until the tab is the open one. */
const selectTab = (name) => wait(async () => {
  if (await exists(TASK + "[data-tab=" + name + "]")) return true;
  await click(tab(name));
  return false;
}, "The " + name + " tab opens");
/** Closes a secondary dialog, clicking again while it is still the open one; the task dialog or its loading state shows it has closed. */
const closeSecondary = () => wait(async () => {
  if (await exists(TASK) || await exists(MODAL + " [data-dialog=loading]")) return true;
  await click(CLOSE);
  return false;
}, "The secondary dialog closes");
const form = (kind) => MODAL + " [data-form=" + kind + "]";
const field = (kind, name) => form(kind) + " [name=" + name + "]";
const fileRow = (within, name) => within + " [data-file=" + js(name) + "]";
const taskRow = (id) => "#view [role=treeitem][data-task-id=" + js(id) + "]";

let seeded;
let api;
let fixture;
let base;

function url(params) {
  const address = new URL(base);
  for (const [key, value] of Object.entries(params)) address.searchParams.set(key, value);
  return address.href;
}

async function openTask(project, task, dtab = "work") {
  await navigate(url({ project, tproject: project, task, dtab }));
  await ready(TASK + "[data-task=" + js(task) + "][data-tab=" + dtab + "]");
}

const clickPoint = (expression, label) => wait(() => evaluate(`(()=>{
    const e=${expression};
    if(!e?.checkVisibility()||e.disabled)return null;
    e.scrollIntoView({block:"center",inline:"nearest"});
    const r=e.getBoundingClientRect(),x=r.left+r.width/2,y=r.top+r.height/2;
    return e.contains(document.elementFromPoint(x,y))?{x,y}:null;
  })()`), "Clickable " + label);
const mouse = (type, point) => cdp("Input.dispatchMouseEvent", { type, ...point, button: "left", clickCount: 1 });

async function press(expression, label) {
  const point = await clickPoint(expression, label);
  await mouseClick(cdp, point);
}

const click = (selector) => press(query(selector), selector);
const namedControl = (within, name, selector) =>
  `[...document.querySelectorAll(${js(within + " " + selector)})]
    .find(e=>e.checkVisibility()&&e.innerText.trim()===${js(name)})`;
const named = (within, name, selector = "button") => press(namedControl(within, name, selector), name);

const key = (name) => pressKey(cdp, name, 0);

async function type(selector, content) {
  await ready(selector);
  await evaluate(`(()=>{const e=${query(selector)};e.focus();e.select()})()`);
  await cdp("Input.insertText", { text: content });
  assert.equal(await value(selector), content);
}

async function select(selector, next) {
  await ready(selector);
  await evaluate(`(()=>{const e=${query(selector)};e.focus();e.value=${js(next)};
    e.dispatchEvent(new Event("input",{bubbles:true}));e.dispatchEvent(new Event("change",{bubbles:true}));})()`);
}

async function actions(label) {
  if (!(await visible(ACTIONS + " [role=menu]"))) await click(ACTIONS + " button");
  await named(ACTIONS, label, '[role="menuitem"]');
}

async function firstFocus(kind, name) {
  const selector = field(kind, name);
  await ready(selector);
  assert(await evaluate("document.activeElement === " + query(selector)), "First focus on " + selector);
}

async function submit(kind) {
  await click(form(kind) + " [type=submit]");
}

async function toast(message) {
  await contains(TOASTS, message);
}

async function screen() {
  await checkScreen({ ...fixture.known, sessions: [...fixture.known.sessions, AGENT.session] });
  assert(await evaluate("document.documentElement.scrollWidth <= innerWidth"), "The page fits the viewport");
  if (await visible(MODAL)) {
    const measure = () => evaluate(`(() => {
      const dialog = ${query(MODAL)};
      const right = Math.min(document.documentElement.clientWidth,
        dialog.getBoundingClientRect().left + dialog.clientLeft + dialog.clientWidth);
      const clipped = [...dialog.querySelectorAll("*")].filter((node) => node.checkVisibility() &&
        !node.closest('[role=tab][aria-selected=false]') && [...node.getClientRects()].some((box) => box.width > 0 && box.right > right + 0.5))
        .map((node) => node.tagName.toLowerCase() + (node.className ? "." + node.className : ""));
      return { scroll: Math.max(0, dialog.scrollWidth - dialog.clientWidth), clipped };
    })()`);
    // The tab strip scrolls the selected tab into view from a ResizeObserver callback, after the dialog opens.
    let overflow = await measure();
    for (const deadline = Date.now() + TAB_REVEAL_MS; overflow.clipped.length > 0 && Date.now() < deadline;) {
      await new Promise((resolve) => setTimeout(resolve, 50));
      overflow = await measure();
    }
    assert.equal(overflow.scroll, 0, "The dialog has no horizontal overflow");
    assert.deepEqual(overflow.clipped, [], "Every visible dialog descendant fits the dialog and viewport");
  }
}

async function write(project, operation, action, absentFields = []) {
  // Timeline's inclusive bound must fall in a later millisecond than completed fixture writes.
  const previous = Date.now();
  await wait(() => Date.now() > previous, "The clock advances past fixture writes");
  const since = new Date().toISOString();
  const requests = await captureRequests(action);
  const tool = { created: "task_add", status: "task_update", updated: "task_update",
    note: "task_note", log: "task_log", move: "task_move", archive: "task_archive", reopen: "task_reopen" }[operation] ?? operation;
  const writes = requests.filter((request) => request.url.endsWith(methodPath(tool)))
    .map((request) => readRequest(request.postData));
  assert(writes.length, "The portal submitted " + tool);
  for (const write of writes) {
    assert.deepEqual(write.author, OWNER);
    assert.match(write.request_key, /^[0-9a-f-]{36}$/);
    for (const field of absentFields) {
      assert(!Object.hasOwn(write, field), tool + " omits blank " + field);
    }
  }
  assert.equal(new Set(writes.map((write) => write.request_key)).size, 1, "Retries share a request key");
  const events = await ownerWrites(api, project, since);
  assert(events.some((event) => event.type === operation), "Owner history records " + operation);
  return events;
}

async function create(project, title, options = {}) {
  return (await api("task_add", { project, type: "task", title, author: OWNER, ...options })).id;
}

async function workAndDecisions({ width }) {
  const project = fixture.projects.BCN;
  const { root, closed, chain, decisions, milestone, wait_child } = fixture.ids.BCN;
  const state = await api("task_show", { project, task: root });
  const open = await api("task_decisions", { project, task: root, state: "open", limit: 200 });
  const files = await api("artifact_list", { project, task: root, limit: 200 });
  const branch = await api("task_decisions", { project, task: root, state: "any", limit: 200 });
  const decision = decisions[0];
  const cardSelector = ".dcard[data-task-id=" + js(decision) + "]";
  const shape = (within) => evaluate(`(()=>{const e=${query(within + " " + cardSelector)};
    return [e.className,[...e.children].map(c=>c.className),[...e.querySelectorAll(".opts [data-option]")].map(c=>c.className)]})()`);
  await navigate(url({ view: "decisions" }));
  await ready("#view " + cardSelector);
  const workspaceShape = await shape("#view");
  await screen();
  await navigate(url({ project, tab: "decisions" }));
  await ready("#view " + cardSelector);
  assert.deepEqual(await shape("#view"), workspaceShape, "The project renders the shared decision card");
  await screen();

  await navigate(url({ project, tab: "files", tproject: project, task: root, dtab: "work" }));
  await ready(TASK);
  const tabs = await evaluate(`[...document.querySelectorAll(${js(TASK + " [role=tab]")})].map(e=>
    [e.dataset.tab,e.querySelector(".tabcount")?.textContent??null])`);
  assert.deepEqual(tabs, [["work", null], ["decisions", String(branch.items.length)], ["files", String(files.items.length)],
    ["log", state.counts.logs ? String(state.counts.logs) : null], ["flow", "Running"], ["timeline", null]]);
  const [drawer] = await session.rects(MODAL);
  assert.equal(drawer.right, width);
  assert(Math.abs(drawer.width - Math.min(DRAWER_WIDTH_FRACTION * width, DRAWER_MAX_WIDTH)) <= 1);
  assert.equal(await text(BODY + " .child-progress"), state.counts.child_done + "/" + state.counts.child_total);
  await contains(BODY + " .facts-grid", "CREATED BY");
  await contains(BODY + " .facts-grid .actor", "You");
  await session.secondaryDialogReturns(() => actions("Edit fields"), closeSecondary);
  await ready(TASK + "[data-tab=work]");
  assert.equal(await count(BODY + " .facts-grid time[datetime][title]"), 1);
  const mainColumn = BODY + " .task-work > div:first-child";
  const sideColumn = BODY + " .task-work > details";
  const next = mainColumn + " .task-next";
  const question = sideColumn + " .task-question[data-task-id=" + js(decision) + "]";
  await contains(next, "Verify the light sequence.");
  const edit = TASK + " .dlg-title-controls > button";
  const composer = BODY + " .task-composer";
  for (const selector of [TITLE, STATUS, edit, ACTIONS + " button", CLOSE, tab("work"), composer + " textarea", composer + " button"]) {
    await ready(selector);
  }
  const box = async selector => (await session.rects(selector))[0];
  const title = await box(TITLE);
  const body = await box(BODY);
  assert(Math.abs((await box(next)).left - title.left) <= 1);
  assert(Math.abs((await box(tab("work"))).left - title.left) <= 1);
  assert((await box(STATUS)).top >= body.top, "Status belongs to Work");
  if (width > PHONE_VIEWPORT_WIDTH) {
    const centers = await Promise.all([edit, ACTIONS + " button", CLOSE].map(async selector => {
      const rect = await box(selector);
      return rect.top + rect.height / 2;
    }));
    assert(Math.max(...centers) - Math.min(...centers) <= 2, JSON.stringify(centers));
  } else {
    const height = await evaluate("window.visualViewport?.height ?? innerHeight");
    assert(Math.abs((await box(MODAL)).height - height) <= 2);
    assert(await evaluate("document.documentElement.scrollWidth === innerWidth"));
  }
  const composerHeight = width > PHONE_VIEWPORT_WIDTH ? DESKTOP_COMPOSER_HEIGHT : TOUCH_HEIGHT;
  for (const selector of [" textarea[name=text]", " button"]) assert(Math.abs((await box(composer + selector)).height - composerHeight) <= 1);
  await session.secondaryDialogReturns(() => click(edit), closeSecondary);
  await contains(mainColumn + " .task-prose", "Ship the beacon firmware");
  await contains(mainColumn + " .facts-grid", "Harbour engineer");
  await contains(mainColumn + " .task-notes", "No notes yet.");
  await ready(mainColumn + ' textarea[aria-label="Note"]');
  await contains(mainColumn + " .task-links [data-task-id=" + js(milestone) + "]", "Commission the lantern");
  const subtask = mainColumn + " .task-links [data-task-id=" + js(milestone) + "]";
  const [idBox, titleBox] = await session.rects(subtask + " > .id, " + subtask + " > .link-btn");
  assert.equal(titleBox.left - idBox.left, 82);
  await click(sideColumn + " > summary");
  await contains(question, decision + " for " + state.title);
  assert.equal(await count(sideColumn + " .task-question"), Math.min(5, open.items.length));
  assert.equal(await text(sideColumn + " .task-questions-more"), "View all " + open.items.length + " in Decisions");
  const creation = sideColumn + " .task-history li:last-child";
  await contains(creation, "Created");
  await contains(creation, "You");
  assert.equal(await attr(creation + " time", "datetime"), state.created_at);
  await click(sideColumn + " .task-technical summary");
  const technical = sideColumn + " .task-technical details[open] .task-facts";
  await contains(technical, project);
  await contains(technical, 'task_show {"task":"' + root + '"}');
  const [main, rail] = await session.rects(BODY + " .task-work > *");
  assert(rail.top >= main.bottom, "The Work details stack in the inspector drawer");
  const [nextBox, decisionRow] = await session.rects(next + ", " + question);
  assert(decisionRow.top >= nextBox.bottom,
    "Open decisions follow the next step");
  await screen();
  await previewsActivate();
  await ready(TASK);

  await click(ACTIONS + " button");
  const entries = ACTIONS + " [role=menuitem]";
  assert.equal(await text(entries), "Change status");
  assert(!(await text(ACTIONS)).includes("Ask a decision"));
  assert(!(await text(ACTIONS)).includes("Remove a link…"), "No Remove action for a task without links");
  await key("ArrowDown");
  assert.equal(await evaluate("document.activeElement.textContent"), "Add note");
  await key("k");
  assert.equal(await evaluate("document.activeElement.textContent"), "Change status");
  await key("End");
  assert.equal(await evaluate("document.activeElement.textContent"), "Archive branch");
  await key("Escape");
  assert.equal(await evaluate("document.activeElement.textContent"), "Actions");
  assert(!(await visible(ACTIONS + " [role=menu]")));

  await evaluate(query(tab("work")) + ".focus()");
  await key("ArrowRight");
  await ready(TASK + "[data-tab=decisions]");
  assert.equal(await attr(tab("decisions"), "aria-selected"), "true");
  assert.equal(await attr(tab("work"), "tabindex"), "-1");
  assert.equal(await attr(tab("decisions"), "aria-controls"), await attr(BODY, "id"));
  assert.equal(await evaluate("document.activeElement.dataset.tab"), "decisions");
  assert.deepEqual(await shape(TASK), workspaceShape, "The task renders the workspace and project card structure");
  await key("Home");
  await ready(TASK + "[data-tab=work]");
  await click(sideColumn + " > summary");
  await click(sideColumn + " .task-questions-more");
  await ready(TASK + "[data-tab=decisions]");
  await key("Home");
  await ready(TASK + "[data-tab=work]");
  await click(sideColumn + " > summary");
  await click(BODY + " .task-question[data-task-id=" + js(decision) + "]");
  await ready(TASK + "[data-tab=decisions]");
  assert(await evaluate("document.activeElement === " + query(TASK + " " + cardSelector + " .decision-open")));
  await session.secondaryDialogReturns(() => click(TASK + " " + cardSelector + " .decision-open"), closeSecondary);
  assert(await evaluate("document.activeElement.matches('.decision-open')"), "The decision card regains focus");
  const option = TASK + " " + cardSelector + " [data-option]";
  await click(option);
  await key("Escape");
  assert(!await exists(TASK + " .confirm") && await evaluate("document.activeElement === " + query(option)));
  await screen();

  const descendant = await api("task_show", { project, task: wait_child });
  const calls = await captureRequests(async () => {
    await selectTab("timeline");
    await contains(BODY, descendant.id + " " + descendant.title);
    await contains(BODY, "harbour-master-reply");
  });
  assert(calls.some(({ url: requestUrl, postData }) => {
    if (!requestUrl.endsWith("/api/ActivityService/timeline") || !postData) return false;
    const scope = readRequest(postData);
    return scope.task === root && scope.descendants === true;
  }), "The Timeline panel explicitly reads descendant events");
  await screen();

  await selectTab("work");
  await ready(tab("work") + '[aria-selected="true"]');
  await evaluate(`(() => {
    const banner = document.querySelector("#banner");
    window.bannerSeen = false;
    const observer = new MutationObserver(() => {
      if (banner.hidden) return;
      window.bannerSeen = true;
      observer.disconnect();
    });
    observer.observe(banner, { attributeFilter: ["hidden"] });
  })()`);
  const unavailable = await interceptRequests("*/api/ActivityService/timeline", ({ postData }) => {
    if (!postData || !readRequest(postData).descendants) return "continue";
    return { fulfill: { status: 503, headers: { "content-type": "text/plain" }, body: "Service Unavailable" } };
  });
  try {
    await selectTab("timeline");
    await wait(() => evaluate("window.bannerSeen"), "Timeline insertion reports an unreachable daemon to the shell");
    assert.equal(await exists(BODY + " .refusal"), false);
  } finally {
    await unavailable.remove();
  }
  const empty = await interceptRequests("*/api/ActivityService/timeline", ({ postData }) => {
    if (!postData || !readRequest(postData).descendants) return "continue";
    return { fulfill: { status: 200, headers: { "Content-Type": "application/json" },
      body: js({ items: [], nextCursor: null, unavailable: [] }) } };
  });
  try {
    await openTask(project, chain.at(-1), "timeline");
    await contains(BODY, "Nothing has happened on this branch yet.");
    await screen();
  } finally {
    await empty.remove();
  }

  const same = { previousStatus: "closed", newStatus: "closed", author: OWNER };
  const events = [
    { ...same, type: "status" },
    { type: "branch_reopen", author: OWNER },
    { type: "branch_archive", author: OWNER },
    { ...same, type: "reopen" },
    { ...same, type: "archive", payload: { Archive: { disposition: "completed" } } },
    { type: "updated", payload: { Update: { patch: { disposition: "rejected" } } }, author: OWNER },
    { ...same, type: "task_reopen", newStatus: "in-progress" },
    { ...same, type: "task_answer", previousStatus: "in-progress", payload: { Decision: { question: "Confirm", answer: "Yes" } } },
    { ...same, type: "updated", previousStatus: "planned" },
  ];
  const history = await interceptRequests("*/api/TaskService/taskHistory", () => ({
    fulfill: { status: 200, headers: { "Content-Type": "application/json" },
      body: js({ project, taskId: closed, events, nextCursor: null }) },
  }));
  try {
    await openTask(project, closed);
    await click(sideColumn + " > summary");
    const labels = await evaluate(`[...document.querySelectorAll(${js(TASK + " .task-history .task-transition")})]
      .map(row=>row.textContent.trim())`);
    assert.deepEqual(labels, ["Restored", "Archived", "Restored", "Archived as completed", "Disposition set to rejected",
      "Decision reopened", "Answer recorded", "○Planned→ to ✓Closed"]);
    const transition = TASK + " .task-transition:has(.chip)";
    assert.equal(await text(transition + " [aria-hidden=true].faint"), "→");
    assert.equal(await evaluate(query(transition + " .sr") + ".textContent"), " to ");
    assert.deepEqual(await evaluate(`[...document.querySelectorAll(${js(transition + " .chip-label")})].map(e=>e.innerText)`),
      ["Planned", "Closed"]);
  } finally {
    await history.remove();
  }
  assert(!(await exists(tab("log"))), "Log appears only for a top-level task");
  assert(!(await exists(tab("flow"))), "Flow requires a flow");
  await contains(BODY + " .facts-grid", "Closed as completed");
  assert.equal(await count(TASK + " .task-path nav button"), 1);
  await click(TASK + " .task-path nav button");
  await ready(TASK + "[data-task=" + js(root) + "]");
  await openTask(project, chain.at(-1));
  assert.equal(await count(TASK + " .task-path nav button"), 16);
  await contains(TASK + " .task-path", "… 1 level");
  await click(ACTIONS + " button");
  const archive = ACTIONS + " [role=menuitem]:last-child";
  assert.equal(await attr(archive, "aria-disabled"), "true");
  await contains(archive, "Only top-level tasks can be archived");
  await screen();
}

async function keptTaskCards() {
  const project = fixture.projects.BCN;
  const id = fixture.ids.BCN.decisions[0];
  const card = TASK + " .dcard[data-task-id=" + js(id) + "]";
  await openTask(project, fixture.ids.BCN.root, "decisions");
  await ready(card);
  await evaluate("window.keptTaskCard = " + query(card));
  await api("task_update", { project, task: id, title: "Updated supplier decision", author: AGENT });
  await contains(card + " h3", "Updated supplier decision");
  assert(await evaluate("window.keptTaskCard === " + query(card)), "The task refresh keeps its decision card");
  await screen();
}

async function noteAndLogViews() {
  const project = fixture.projects.BCN;
  const { spec } = fixture.ids.BCN;
  await openTask(project, spec);
  const notes = await api("timeline", { project, task: spec, event: ["note"], limit: 2 });
  assert.equal(await attr(TASK + " [data-note] time", "datetime"), notes.items[0].recorded_at);
  await named(BODY, "Read the whole entry");
  await contains(TASK + " [data-note]", "Measured the channel depth at every buoy.");
  await wait(async () => (await text(TASK + " [data-note]")).length > 1024 &&
    !(await text(TASK + " [data-note]")).includes("Read the whole entry"), "The complete note replaces its preview");
  const before = await count(TASK + " [data-note]");
  assert.equal(before, 5);
  await ready(BODY + " .task-requirements li");
  assert.equal(await evaluate("getComputedStyle(" + query(BODY + " .task-requirements") + ").listStyleType"), "decimal");
  await click(TASK + " .task-notes .task-load-older button");
  await wait(async () => await count(TASK + " [data-note]") > before, "Older notes appear");
  await screen();
  await click(tab("log"));
  await named(BODY, "Read the whole entry");
  await contains(TASK + " [data-log]", "Long survey log.");
  await wait(async () => (await text(TASK + " [data-log]")).length > 1024 &&
    !(await text(TASK + " [data-log]")).includes("Read the whole entry"), "The complete log replaces its preview");
  const beforeLog = await count(TASK + " [data-log]");
  assert.equal(beforeLog, 25);
  const logs = await api("timeline", { project, task: spec, event: ["log"], limit: 25 });
  assert.deepEqual(await evaluate(`[...document.querySelectorAll(${js(BODY + " [data-log]")})].map(e=>e.dataset.author)`),
    logs.items.map(item => item.author.kind));
  assert.equal(await count(BODY + " [data-log] .task-log-glyph svg"), logs.items.length);
  await named(BODY, "Load older entries");
  await wait(async () => await count(TASK + " [data-log]") > beforeLog, "Older log entries appear");
  await screen();
}

async function activityDuringRefresh() {
  const scope = { project: fixture.projects.BCN, task: fixture.ids.BCN.spec };
  const { title, next } = await api("task_show", scope);
  const longNext = "A long passage. ".repeat(600) + "Next end";
  for (const [name, kind, size] of [["work", "note", 5], ["log", "log", 25]]) {
    const entries = BODY + " [data-" + kind + "]";
    const older = BODY + " .task-load-older button";
    const { items } = await api("timeline", { ...scope, event: [kind], limit: size * 2 });
    assert(items.length > size);
    for (const refreshFirst of [false, true]) {
      await openTask(scope.project, scope.task, name);
      await ready(older);
      assert.equal(await count(entries), size);
      const changed = "Survey " + kind + (refreshFirst ? " refresh first" : " page first");
      let held = false;
      const operation = refreshFirst ? "timeline" : "task_history";
      const hold = await interceptRequests("*" + methodPath(operation) + "*", ({ postData }) => {
        const args = readRequest(postData);
        if (held || args.task !== scope.task || (refreshFirst && (!args.cursor || !args.event.includes(kind)))) return "continue";
        held = true;
        return "hold";
      });
      const checkText = kind === "note" && !refreshFirst;
      const edit = (value) => api("task_update", { ...scope, title: value, author: AGENT,
        ...(checkText ? { next: value === title ? next ?? null : longNext } : {}) });
      const bothPages = () => wait(async () => await count(entries) === items.length, "Two pages of " + kind);
      try {
        if (refreshFirst) await click(older);
        else await edit(changed);
        await wait(() => held, "Held " + operation);
        if (refreshFirst) {
          await edit(changed);
          await contains(TITLE, changed);
        } else {
          await click(older);
          await bothPages();
        }
        await hold.release();
        await contains(TITLE, changed);
        await bothPages();
        if (checkText) {
          const step = BODY + " .task-next";
          await ready(step);
          assert.equal(await text(step), "Next step: " + longNext);
          const note = entries + ":first-child .task-prose";
          await ready(note + " button");
          assert(items[0].cursor);
          const full = await api("task_read", { ...scope, cursor: items[0].cursor });
          await named(BODY, "Read the whole entry");
          await gone(note + " button");
          await ready(note + " .md-prose");
          assert.equal((await text(note)).trimEnd(), JSON.parse(full.text).text.trimEnd());
        }
      } finally {
        await hold.remove();
        await edit(title);
        await contains(TITLE, title);
      }
      await click(CLOSE);
      await gone(MODAL);
    }
  }
}

async function supersededActivityFailure() {
  const scope = { project: fixture.projects.BCN, task: fixture.ids.BCN.spec };
  const { title } = await api("task_show", scope);
  const edit = (value) => api("task_update", { ...scope, title: value, author: AGENT });
  const older = BODY + " .task-notes .task-load-older button";
  const notes = BODY + " [data-note]";
  for (const operation of ["timeline", "task_history"]) {
    await openTask(scope.project, scope.task);
    await ready(older);
    const size = await count(notes);
    const changed = "Superseded " + operation;
    let held = false;
    const hold = await interceptRequests("*" + methodPath(operation) + "*", ({ postData }) => {
      const args = readRequest(postData);
      if (held || args.task !== scope.task) return "continue";
      if (operation === "timeline" && (!args.cursor || !args.event.includes("note"))) return "continue";
      held = true;
      return "hold";
    });
    try {
      await evaluate("window.pendingControl = " + query(older) + "; void 0");
      if (operation === "timeline") await click(older);
      else await edit(changed);
      await wait(() => held, "Held " + operation);
      if (operation === "timeline") {
        await edit(changed);
        await contains(TITLE, changed);
      }
      await click(older);
      await wait(async () => await count(notes) === size * 2, "Second page loaded");
      await hold.release({ fulfill: { status: 500, headers: { "content-type": "text/plain" }, body: "Failed" } });
      await wait(() => evaluate("!window.pendingControl.disabled"), "First click settled");
      await contains(TITLE, changed);
      assert.equal(await exists(BODY + " .refusal"), false);
      assert.equal(await count(notes), size * 2);
      await click(older);
      await wait(async () => await count(notes) === size * 3, "Third page loaded");
    } finally {
      await hold.remove();
      await evaluate("delete window.pendingControl");
      await edit(title);
      await contains(TITLE, title);
      await click(CLOSE);
      await gone(MODAL);
    }
  }
}

async function olderNotesRefusal() {
  const scope = { project: fixture.projects.BCN, task: fixture.ids.BCN.spec };
  const { title } = await api("task_show", scope);
  const older = BODY + " .task-notes .task-load-older button";
  const edit = (value) => api("task_update", { ...scope, title: value, author: AGENT });
  for (const failRetry of [false, true]) {
    await openTask(scope.project, scope.task);
    await ready(older);
    let reads = 0;
    const hold = await interceptRequests("*/api/ActivityService/timeline*", ({ postData }) => {
      const args = readRequest(postData);
      if (args.task !== scope.task || !args.cursor || !args.event.includes("note")) return "continue";
      reads += 1;
      if (failRetry && reads === 2) return { fulfill: { status: 500, headers: { "content-type": "text/plain" }, body: "Failed" } };
      return "hold";
    });
    try {
      await click(older);
      const replacements = failRetry ? 1 : 2;
      for (let i = 1; i <= replacements; i += 1) {
        await wait(() => reads === i, "Held note page " + i);
        const changed = "Replacing note controls " + i;
        await edit(changed);
        await contains(TITLE, changed);
        await hold.release();
      }
      await ready(older + ":enabled + .refusal");
      assert.equal(reads, 2);
    } finally {
      await hold.remove();
      await edit(title);
      await contains(TITLE, title);
      await click(CLOSE);
      await gone(MODAL);
    }
  }
}

async function submitTextarea(selector, modifier) {
  await ready(selector);
  assert(await evaluate(`(()=>{
    const input=${query(selector)};
    input.focus();
    const enter=mods=>input.dispatchEvent(new KeyboardEvent("keydown",{key:"Enter",bubbles:true,cancelable:true,...mods}));
    return input===document.activeElement && enter({shiftKey:true}) && enter({ctrlKey:true,shiftKey:true}) &&
      enter({altKey:true,metaKey:true}) && !enter(${js(modifier)});
  })()`), "Only unmodified Enter or a submit shortcut commits a note or log");
}

async function notesAndLog() {
  const project = fixture.projects.BCN;
  const { root } = fixture.ids.BCN;
  await openTask(project, root);
  await type(BODY + " textarea[name=text]", "Portal note about the lantern.");
  await write(project, "note", async () => {
    await submitTextarea(BODY + " textarea[name=text]", {});
    await toast("Note added.");
    assert(await visible(MODAL));
    await session.checkToastPaint();
    await contains(TASK + " [data-note]", "Portal note about the lantern.");
  });
  await click(tab("log"));
  await type(BODY + " textarea[name=text]", "Portal log with the beacon report.");
  await named(BODY, "Pin a file");
  const pin = BODY + " select[name=artifact]";
  const option = await evaluate(`[...${query(pin)}.options].find(o=>o.text===${js(fixture.artifacts.stored.name)}).value`);
  await select(pin, option);
  await write(project, "log", async () => {
    await submitTextarea(BODY + " textarea[name=text]", { metaKey: true });
    await toast("Log entry appended.");
    await contains(TASK + " .task-evidence", "Evidence " + fixture.artifacts.stored.name);
  });
  await session.secondaryDialogReturns(() => click(TASK + " .task-evidence button"), closeSecondary);
  assert(await evaluate("document.activeElement.closest('.task-evidence') !== null"));
  await screen();
}

async function statusAndDrafts() {
  const project = fixture.projects.BCN;
  const task = await create(project, "Status changes in the task dialog");
  await navigate(url({ project, q: "Status", tproject: project, task }));
  await ready(TASK);
  assert.deepEqual(await evaluate(`[...${query(STATUS)}.options].map(option=>option.value)`),
    ["planned", "in-progress", "blocked", "paused", "closed"]);
  assert.deepEqual(await evaluate(`[...${query(STATUS)}.options].map(option=>option.ariaLabel)`),
    ["Planned", "In progress", "Blocked", "Paused", "Closed"]);
  await select(STATUS, "blocked");
  const panel = TASK + " [data-status-panel]";
  await contains(panel, "Change status from Planned to Blocked");
  await key("Escape");
  assert(await visible(TASK) && !await exists(panel), "Escape dismisses only the status panel");
  assert(await evaluate("document.activeElement === " + query(STATUS)));
  assert.equal(await value(STATUS), "planned");
  await key("Escape");
  await gone(TASK);
  await navigate(url({ project, q: "Status", tproject: project, task }));
  await ready(TASK);
  await evaluate("window.taskBefore=" + query(TASK));
  await select(STATUS, "blocked");
  const [reasonBox, buttons] = await session.rects(panel + " textarea, " + panel + " .task-buttons");
  assert(buttons.top >= reasonBox.bottom || buttons.left >= reasonBox.right);
  assert((await attr(panel + " textarea", "placeholder")).length > 0, "The reason field has a placeholder");
  assert(await evaluate("window.taskBefore === " + query(TASK)));
  assert.equal(await exists(MODAL + " [data-form]"), false);
  assert(await evaluate(query(panel) + ".closest('.task-work')!==null"));
  await named(panel, "Cancel");
  assert.equal(await value(STATUS), "planned");
  await select(STATUS, "blocked");
  await type(panel + " textarea", "Waiting for a bearing.");
  const renamed = "Status panel draft while the project refreshes";
  await api("task_update", { project, task, title: renamed, author: AGENT });
  await contains(TASK + " [data-deferred]", AGENT.agent + " changed this task");
  await contains(taskRow(task), renamed);
  assert.equal(await text(TITLE), "Status changes in the task dialog");
  assert.equal(await value(panel + " textarea"), "Waiting for a bearing.");
  await write(project, "status", async () => {
    await named(panel, "Change status");
    await toast(task + " is now Blocked.");
    await wait(async () => (await api("task_history", { project, task })).events.some((event) =>
      event.new_status === "blocked" && event.description === "Waiting for a bearing."), "Status reason in history");
  });
  await select(STATUS, "closed");
  await contains(panel, "Closed as");
  assert.equal(await value(panel + " select[name=disposition]"), "completed");
  await type(panel + " textarea", "The bearing arrived.");
  await write(project, "status", async () => {
    await named(panel, "Close task");
    await toast(task + " is now Closed.");
    await contains(BODY + " .facts-grid", "Closed as completed");
  });

  await openTask(project, fixture.ids.BCN.root);
  await select(STATUS, "closed");
  await type(panel + " textarea", "Keep this refusal draft.");
  await named(panel, "Close task");
  await contains(panel + " .refusal", "Ori did not change the status of " + fixture.ids.BCN.root + ".");
  await contains(panel + " .refusal", "open");
  const [refusal, reason] = await session.rects(panel + " .refusal, " + panel + " textarea");
  assert(reason.top >= refusal.bottom, "Refusal above the controls");
  const [label, hint] = await Promise.all([attr(panel + " textarea", "aria-label"), attr(panel + " textarea", "placeholder")]);
  assert(label.length > 0 && label !== hint, "The reason field has an accessible name that is not its placeholder");
  assert.equal(await value(panel + " textarea"), "Keep this refusal draft.");
  await named(panel, "Cancel");

  await openTask(project, task);
  const note = BODY + " textarea[name=text]";
  await type(note, "Draft while another author edits.");
  const heading = await text(TITLE);
  await api("task_update", { project, task, title: "Live title from an agent", author: AGENT });
  await contains(TASK + " [data-deferred]", AGENT.agent + " changed this task");
  assert.equal(await text(TITLE), heading);
  assert.equal(await value(note), "Draft while another author edits.");
  await named(TASK + " [data-deferred]", "Reload");
  await contains(TITLE, "Live title from an agent");
  await toast("Reloaded " + task + ". Your draft was kept.");
  assert.equal(await value(note), "Draft while another author edits.");
  await screen();
  const discard = session.expectDialog({ accept: true });
  await click(CLOSE);
  await discard.answered();
  await gone(MODAL);
}

async function historyDuringOpen() {
  const project = fixture.projects.BCN;
  const task = fixture.ids.BCN.spec;
  for (const [first, second] of [["work", "log"], ["log", "work"]]) {
    await openTask(project, task, first);
    for (const name of [second, "decisions"]) {
      await click(tab(name));
      await ready(tab(name) + '[aria-selected="true"]');
    }
    await click(CLOSE);
    await gone(MODAL);
    let held = false;
    const hold = await interceptRequests("*/api/TaskService/taskShow*", ({ postData }) => {
      if (held || readRequest(postData).task !== task) return "continue";
      held = true;
      return "hold";
    });
    try {
      await evaluate("history.back()");
      await wait(async () => held && (await route()).dtab === second, "Opening " + second);
      await ready(MODAL + " [data-dialog=loading]");
      await evaluate("history.back()");
      await wait(async () => (await route()).dtab === first, "Back to " + first);
      await hold.release();
      await ready(tab(first) + '[aria-selected="true"]');
      assert.equal(await attr(TASK, "data-tab"), (await route()).dtab);
    } finally {
      await hold.remove();
    }
    await click(CLOSE);
    await gone(MODAL);
  }
}

async function markdownAndLoading() {
  const project = fixture.projects.BCN;
  const desc = "**Bold** and *italic*\n- `code`\n- [link](https://example.test)\n\n" +
    "<img src=x onerror=alert(1)> [unsafe](javascript:alert) " + "word ".repeat(1000) + "\n\n```\n**literal**\n```";
  const task = await create(project, "Markdown preview", { desc });
  let held = false;
  const hold = await interceptRequests("*/api/TaskService/taskShow*", ({ postData }) => {
    if (readRequest(postData).task !== task) return "continue";
    held = true;
    return "hold";
  });
  try {
    await navigate(url({ project, tproject: project, task }));
    await wait(() => held, "Loading task detail");
    await ready(MODAL + " [data-dialog=loading][aria-busy=true] .skel");
    assert(await evaluate("document.activeElement === " + query(CLOSE)));
    await key("Escape");
    await gone(MODAL);
    await wait(async () => !("task" in await route()), "Escape removes the loading task from the route");
    const reads = ["task_show", "task_decisions", "task_decisions", "artifact_list", "flow_status", "task_history"];
    await session.releaseResponse(hold, "text", ...reads.map(name => methodPath(name)));
  } finally {
    await hold.remove();
  }
  assert(!await exists(MODAL));
  await openTask(project, task);
  const prose = BODY + " .task-prose";
  for (const tag of ["strong", "em", "ul li code", "a[target=_blank][rel='noopener noreferrer']"]) await ready(prose + " " + tag);
  await named(prose, "Show the full description");
  await contains(prose + " pre code", "**literal**");
  assert.equal(await count(prose + " a"), 1);
  assert.equal(await count(prose + " img"), 0);
  await contains(prose, "<img src=x onerror=alert(1)>");
  assert.deepEqual(await evaluate(`(async()=>{
    const {renderMarkdown}=await import("/admin/dom.js");
    const content=renderMarkdown("[label](https://example.test)",{allowLinks:false});
    return [content.textContent,content.querySelectorAll("a").length];
  })()`), ["label", 0]);
  await session.secondaryDialogReturns(() => click(BODY + " .task-section-head button"), closeSecondary);
  await click(CLOSE);
  await gone(MODAL);
}

async function pagedChildren() {
  const project = fixture.projects.BCN;
  const parent = await create(project, "Inspect progress beyond the first page");
  const size = 16;
  const children = [];
  for (let index = 0; index <= size; index++) {
    children.push(await create(project, "Child " + index, { parent }));
  }
  const args = { project, parent, children: true, view: "all", limit: size };
  const first = await api("task_list", args);
  const last = children.find((id) => !first.items.some((row) => row.id === id));
  assert(last && first.next_cursor);
  await api("task_update", { project, task: last, status: "closed", disposition: "completed", author: OWNER });
  const open = await api("task_list", args);
  assert(!open.items.some((row) => row.id === last));
  await openTask(project, parent);
  const meter = BODY + " .child-progress";
  assert.equal(await text(meter), "1/" + children.length);
  assert.equal(await count(BODY + " .task-links li[data-task-id]"), children.length);
  await api("task_update", { project, task: open.items[0].id, status: "closed", disposition: "rejected", author: OWNER });
  await contains(meter, "2/" + children.length);
}

async function boundedDetail() {
  const project = fixture.projects.BCN;
  const long = "A long passage. ".repeat(600);
  const task = await create(project, "Read complete fields", { next: long + "Next end", acceptance: long + "Acceptance end" });
  const scope = { project, task };
  await api("flow_start", { ...scope, author: OWNER });
  await api("flow_await", { ...scope, reason: long + "Reason end", author: OWNER });
  const detail = await api("task_show", scope);
  const flow = await api("flow_status", scope);
  assert.equal(flow.wait.key, null);
  for (const field of ["/next", "/acceptance"]) assert(detail.continuations.some(part => part.field === field));
  assert(flow.continuations.some(part => part.field === "/wait/reason"));
  await navigate(base);
  const row = ".qrow[data-task-id=" + js(task) + "]";
  await contains(row, "Waiting for a reply");
  await screen();
  await navigate(url({ view: "flows" }));
  await contains(row, "Waiting for a reply: A long passage.");
  await screen();
  await navigate(url({ project }));
  await ready(taskRow(task) + " .flow-dot[data-state=waiting]");
  assert.equal(await attr(taskRow(task), "aria-description"), "Waiting");
  await contains(".rail-budget[data-task-id=" + js(task) + "]", "Waiting for a reply");
  await screen();
  await openTask(project, task);
  await contains(BODY, "Next end");
  await contains(BODY, "Acceptance end");
  await click(tab("flow"));
  await contains(BODY, "Waiting for a reply");
  await contains(BODY, "Reason end");
  await screen();
  await api("flow_close", { ...scope, outcome: "Complete", author: OWNER });
  await api("task_archive", { ...scope, archive_disposition: "completed", author: OWNER });
  await openTask(project, task);
  assert.equal(await count(ACTIONS + " [role=menuitem]"), 1);
  assert(await exists(ACTIONS + ' [role=menuitem][data-key="R"]'));
  await click(TASK + " .task-archived button");
  await contains(form("restore"), "Read complete fields returns to active views.");
  await click(CLOSE);
}

async function traversalDrafts() {
  const project = fixture.projects.BCN;
  const task = fixture.ids.BCN.root;
  const note = BODY + " textarea[name=text]";
  const title = field("subtask", "title");
  await navigate(base);
  await click("#view .qrow[data-project=" + js(project) + "][data-task-id=" + js(task) + "]");
  await type(note, "Held note");
  await evaluate("window.heldNote = " + query(note) + "; void 0");
  await actions("Add a subtask");
  await type(title, "Dirty subtask");
  await declineTraversal(-2);
  assert.equal(await value(title), "Dirty subtask");
  assert.equal(await evaluate("window.heldNote.value"), "Held note");
  const prompts = session.prompts();
  const accept = session.expectDialog({ accept: true });
  await evaluate("history.go(-2)");
  await accept.answered();
  await gone(MODAL);
  assert.equal(session.prompts(), prompts + 1);
  await evaluate("history.forward()");
  await ready(note);
  assert.equal(await value(note), "");
  await evaluate("history.forward()");
  await ready(title);
  assert.equal(await value(title), "");

  await navigate(base);
  await ready("#view [data-view=needs] .qrow");
  const previous = await entry();
  await click('a[data-focus="view:decisions"]');
  const card = '#view [data-view=decisions] .dcard:has([data-option="1"])';
  await ready(card);
  await click('a[data-focus="view:needs"]');
  await ready("#view [data-view=needs] .qrow");
  await evaluate("history.back()");
  await click(card + ' [data-option="1"]');
  const reason = card + " textarea[name=reason]";
  await type(reason, "Keep this answer");
  await declineTraversal(1);
  assert.equal(await value(reason), "Keep this answer");
  await named(card, "Cancel");
  await gone(reason);
  const afterDecline = session.prompts();
  await evaluate("history.back()");
  await ready("#view [data-view=needs] .qrow");
  assert.equal((await entry()).id, previous.id);
  assert.equal(session.prompts(), afterDecline);
}

async function heldDraft() {
  const project = fixture.projects.BCN;
  const root = fixture.ids.BCN.root;
  const note = BODY + " textarea[name=text]";
  await navigate(base);
  await click("#view .qrow[data-project=" + js(project) + "][data-task-id=" + js(root) + "]");
  await type(note, "Held draft");
  await actions("Add a subtask");
  await ready(form("subtask"));
  await declineTraversal(-2);
  assert(await visible(form("subtask")));
  assert(await evaluate("!dispatchEvent(new Event('beforeunload',{cancelable:true}))"));
  const prompts = session.prompts();
  await evaluate("history.back()");
  await ready(note);
  assert.equal(session.prompts(), prompts);
  await click(tab("files"));
  await ready(TASK + "[data-tab=files]");
  await click(tab("work"));
  await ready(note);
  assert.equal(await value(note), "Held draft");
  const accept = session.expectDialog({ accept: true });
  await click(CLOSE);
  await accept.answered();
  await gone(MODAL);
}

async function liveFiles() {
  const project = fixture.projects.BCN;
  const name = "live-project-link";
  await navigate(url({ project, tab: "files" }));
  await ready(fileRow("#view", fixture.artifacts.stored.name));
  await api("artifact_link", { project, name, location: "https://example.test/live", author: AGENT });
  await ready(fileRow("#view", name));
  await navigate(base);
  await contains("#view .timeline-mini .timeline-verb", "linked " + name);
  assert.equal(await text("#view .timeline-mini .timeline-target"), "Project");
  await navigate(url({ project, tab: "files" }));
  await ready(fileRow("#view", name));
  const offline = await interceptRequests("*/api/ArtifactService/artifactList", () => ({
    fulfill: { status: 503, headers: { "content-type": "text/plain" }, body: "Service Unavailable" } }));
  try {
    await create(project, "Refresh while Files is offline");
    await ready("#banner");
  } finally {
    await offline.remove();
  }
}

async function retryWrites() {
  const project = fixture.projects.BCN;
  const task = await create(project, "Retry after lost replies");
  await openTask(project, task);
  async function retry(operation, send, refusal, success) {
    const keys = [];
    const replies = await interceptRequests("*" + methodPath(operation), ({ postData }) => {
      keys.push(readRequest(postData).request_key);
      if (keys.length === 1) return { fulfill: { status: 503, headers: { "content-type": "text/plain" },
        body: "Service Unavailable" } };
    });
    try {
      await send();
      await ready(refusal);
      await send();
      let sentAt = Date.now();
      await wait(async () => {
        if (keys.length >= 2) return true;
        if (Date.now() - sentAt > LOST_CLICK_RETRY_MS) {
          await send();
          sentAt = Date.now();
        }
        return false;
      }, operation + " is sent again after the refusal");
      await success();
      assert.equal(keys.length, 2);
      assert.equal(keys[1], keys[0], operation + " replays the same submission");
    } finally {
      await replies.remove();
    }
  }
  await type(BODY + " textarea[name=text]", "Retry this note");
  await retry("task_note", () => named(BODY, "Add note"), BODY + " .refusal", () => toast("Note added."));
  await actions("Add a subtask");
  await type(field("subtask", "title"), "Retry this subtask");
  await retry("task_add", () => submit("subtask"), form("subtask") + " .refusal", () => gone(form("subtask")));
  await actions("Edit fields");
  await type(field("edit", "next"), "Keep this edit");
  await api("task_update", { project, task, title: "Concurrent change", author: AGENT });
  const attempts = [];
  const edits = await interceptRequests("*/api/TaskService/taskUpdate", ({ postData }) => {
    attempts.push(readRequest(postData));
    if (attempts.length === 2) return { fulfill: { status: 503, headers: { "content-type": "text/plain" },
      body: "Service Unavailable" } };
  });
  try {
    await submit("edit");
    await ready(form("edit") + " .refusal");
    await submit("edit");
    await gone(form("edit"));
    assert.equal(attempts.length, 3);
    assert.notEqual(attempts[0].if_revision, attempts[1].if_revision);
    assert.equal(attempts[0].request_key, attempts[1].request_key);
    assert.deepEqual(attempts[2], attempts[1]);
  } finally {
    await edits.remove();
  }
}

async function editAndCreate() {
  const project = fixture.projects.BCN;
  const task = await create(project, "Edit overlap");
  await openTask(project, task);
  const edit = form("edit");
  const title = field("edit", "title");
  await actions("Edit fields");
  await contains(edit, "Set when the task was created");
  assert.equal(await exists(edit + ' [name=type]'), false);
  assert.equal(await text(edit + " output"), "Task");

  await type(field("edit", "next"), "Check the next pass.");
  await api("task_update", { project, task, title: "Disjoint agent title", author: AGENT });
  await write(project, "updated", async () => {
    await submit("edit");
    await toast("Changes saved.");
    await gone(edit);
    const current = await api("task_show", { project, task });
    assert.equal(current.title, "Disjoint agent title");
    assert.equal(current.next, "Check the next pass.");
  });

  await actions("Edit fields");
  await type(title, "My overlapping title");
  await api("task_update", { project, task, title: "Saved overlapping title", author: AGENT });
  await submit("edit");
  await contains(edit + " .form-conflict", AGENT.agent + " changed this task while you were editing.");
  assert.deepEqual(await evaluate(`[...document.querySelectorAll(${js(edit + " .form-conflict thead th")})]
    .map(e=>e.textContent)`), ["Field", "Yours", "Now saved"]);
  await contains(edit + " .form-conflict tbody", "My overlapping title");
  await contains(edit + " .form-conflict tbody", "Saved overlapping title");
  try {
    for (const width of [390,320,DESKTOP[0]]) {
      await viewport(width, PHONE_HEIGHT);
      const labels = await evaluate(`[...document.querySelectorAll(${js(edit + " .form-conflict tr > :first-child")})].map(e=>{
        const r=document.createRange();r.selectNodeContents(e);
        return [e.textContent,r.getClientRects().length,e.clientWidth];
      })`);
      assert(labels.every(([, lines])=>lines===1), js({ width, labels }));
    }
  } finally {
    await viewport(...DESKTOP);
  }
  await contains(edit, "Use saved (Ctrl+R)");
  await evaluate(query(title) + '.dispatchEvent(new KeyboardEvent("keydown",{key:"r", ctrlKey:true, bubbles:true, cancelable:true}))');
  await toast("Loaded the saved version. Your draft was discarded.");
  assert.equal(await value(title), "Saved overlapping title");
  assert.equal((await api("task_show", { project, task })).title, "Saved overlapping title");
  await type(title, "Keep my next edit");
  await api("task_update", { project, task, title: "Second competing title", author: AGENT });
  await submit("edit");
  await contains(edit + " .form-conflict", "Second competing title");
  await write(project, "updated", async () => {
    await contains(edit, "Save mine (Ctrl+O)");
    await evaluate(query(title) + '.dispatchEvent(new KeyboardEvent("keydown",{key:"o", ctrlKey:true, bubbles:true, cancelable:true}))');
    await toast("Saved over the newer version. Both versions are in history.");
    assert.equal((await api("task_show", { project, task })).title, "Keep my next edit");
  });

  await actions("Add a subtask");
  await ready(field("subtask", "type"));
  assert.equal(await value(field("subtask", "type")), "sub_task");
  await type(field("subtask", "title"), "Subtask created in the portal");
  await write(project, "created", async () => {
    await submit("subtask");
    await contains(BODY, "Subtask created in the portal");
  }, ["desc"]);
  const registered = join(directory, "Registered from M4");
  await mkdir(registered);
  await navigate(base);
  await click('#sidebar button[aria-label="Register project from the sidebar"]');
  await type(field("register", "project"), registered);
  await type(field("register", "key"), "NEW");
  await submit("register");
  await toast("Registered " + registered + ".");
  await wait(async () => (await route()).project === registered, "Registration navigates to the new project");
  assert((await api("project_list", {})).projects.includes(registered));
  await named("#view", "Create the first task");
  await ready(form("new-task"));
  assert.equal(await value(field("new-task", "type")), "task");
  assert.deepEqual(await evaluate(`[...${query(field("new-task", "type"))}.options].map(option=>option.value)`),
    ["task", "milestone", "pull_request", "sub_task", "defect", "backlog_item", "decision"]);
  assert.deepEqual(await evaluate(`[...${query(field("new-task", "status"))}.options].map(option=>option.value)`),
    ["planned", "in-progress", "blocked", "paused"]);
  assert(await exists(field("new-task", "type") + ' option[value="decision"]'));
  const options = form("new-task") + " .option-list";
  assert.equal(await visible(options), false);
  await select(field("new-task", "type"), "decision");
  assert(await visible(options));
  assert.equal(await attr(field("new-task", "status"), "disabled"), "");
  await select(field("new-task", "type"), "task");
  assert.equal(await visible(options), false);
  await type(field("new-task", "title"), "Created in the registered project");
  await write(registered, "created", async () => {
    await submit("new-task");
    await gone(form("new-task"));
    await contains("#view", "Created in the registered project");
  });
}

async function moveDone() {
  const { BCN: project, ATL: destination } = fixture.projects;
  const id = await create(project, "Close the move result", { status: "in-progress" });
  await navigate(base);
  const row = "#view .qrow[data-project=" + js(project) + "][data-task-id=" + js(id) + "]";
  await ready(row);
  const entry = await evaluate("history.state.id");
  await click(row);
  await actions("Move to another parent or project");
  await firstFocus("move", "to_project");
  await select(field("move", "to_project"), destination);
  await wait(async () => await attr(field("move", "parent"), "disabled") === null, "Destination parents loaded");
  await submit("move");
  await named(form("move"), "Copy the list");
  await toast("Copied 1 line: old ID, new ID.");
  await clipboardFailure(() => named(form("move"), "Copy the list"), id);
  await named(form("move"), "Done");
  await gone(MODAL);
  assert.equal(await evaluate("history.state.id"), entry, "Done returns to the original page entry");
  await headingFocused("Done leaves the focus on the page heading");
  assert.equal(await evaluate("history.state.pushed ?? null"), null);
}

const HELD_MS = 600;

/** The focus moves to the heading after the dialog has closed, so it can sit on the opener row for a moment first. */
const headingFocused = (message) => wait(() => evaluate("document.activeElement.matches('#view h1')"), message)
  .catch(async (error) => {
    throw Error(error.message + "; focus is on " + await evaluate("document.activeElement.tagName+'.'+document.activeElement.className"));
  });

/** A refresh held while the pointer is pressed removes the opener row after the dialog has closed: the heading takes the focus. */
async function focusAfterOpenerRemoved() {
  const { BCN: project, ATL: destination } = fixture.projects;
  const id = await create(project, "Opener removed after close", { status: "in-progress" });
  await navigate(base);
  const row = "#view .qrow[data-project=" + js(project) + "][data-task-id=" + js(id) + "]";
  await ready(row);
  await click(row);
  await ready(TASK + "[data-task=" + js(id) + "]");
  const point = await clickPoint(query(CLOSE), CLOSE);
  await mouse("mousePressed", point);
  await api("task_move", { project, task: id, to_project: destination, author: OWNER });
  await new Promise((resolve) => setTimeout(resolve, HELD_MS));
  assert(await exists(row), "The held refresh has not removed the row while the pointer is pressed");
  await mouse("mouseReleased", point);
  await gone(MODAL);
  await wait(async () => !await exists(row), "The refresh removes the moved task's row");
  await headingFocused("The page heading holds the focus once the focused row is gone");
}

const CLOSE_BUTTON = 'dialog#modal[open] button[aria-label="Close"]';
const closeRect = () => evaluate(`(()=>{const r=document.querySelector(${js(CLOSE_BUTTON)}).getBoundingClientRect();return [r.left,r.top,r.width,r.height].map((v)=>Math.round(v*100)/100)})()`);

/**
 * The Close button of a task dialog stays where it is when the dialog finishes loading, for a short and for a wrapping
 * title, and in a file dialog while its path row does not wrap: the loaded row can add ancestors and the zone chip,
 * which the loading frame cannot know.
 */
async function closeKeepsPlaceOnLoad() {
  const project = fixture.projects.BCN;
  const long = "A title long enough to wrap across several lines in every layout " + "word ".repeat(40);
  const cases = [];
  for (const title of ["Short title", long]) {
    const task = await create(project, title);
    cases.push({ label: title.slice(0, 20), read: "task_show", address: url({ project, tproject: project, task, dtab: "work" }) });
  }
  cases.push({ label: "decision", read: "task_show",
    address: url({ project, tproject: project, decision: fixture.ids.BCN.decisions[0] }) });
  const { stored } = fixture.artifacts;
  cases.push({ label: "file " + stored.name, read: "artifact_show",
    address: url({ project, tab: "files", tproject: project, artifact: stored.name, ...(stored.task === null ? {} : { atask: stored.task }) }) });
  for (const { label, read, address } of cases) {
    let held = false;
    const hold = await interceptRequests("*" + methodPath(read) + "*", () => {
      if (held) return "continue";
      held = true;
      return "hold";
    });
    try {
      await navigate(address);
      await wait(() => held, "The dialog's read is held");
      await ready(CLOSE_BUTTON);
      const loading = await closeRect();
      await hold.release();
      await wait(() => evaluate("!document.querySelector('dialog#modal[open] .dlg-loading')"), "The dialog is loaded");
      const loaded = await closeRect();
      assert.deepEqual(loaded, loading, "Close keeps its place when the dialog finishes loading: " + label);
    } finally {
      await hold.remove();
    }
  }
}

/** The Close button of a file dialog stays where it is while the text preview renders: the dialog does not move. */
async function fileCloseKeepsPlaceOnPreview() {
  const project = fixture.projects.BCN;
  const { stored } = fixture.artifacts;
  let held = false;
  const preview = await interceptRequests("*/artifacts/download*", () => {
    if (held) return "continue";
    held = true;
    return "hold";
  });
  try {
    await navigate(url({ project, tab: "files", tproject: project, artifact: stored.name, ...(stored.task === null ? {} : { atask: stored.task }) }));
    await wait(() => held, "The preview read is held");
    await ready(CLOSE_BUTTON);
    await contains(ARTIFACT, "Loading preview");
    const loading = await closeRect();
    await preview.release();
    await ready(ARTIFACT + " .file-preview-body");
    assert.deepEqual(await closeRect(), loading, "Close does not move when the preview renders");
  } finally {
    await preview.remove();
  }
}

/** Nothing is focused when a refresh's read starts; focus moves to a row during the read and that refresh removes the row: the page heading takes it. */
async function focusMovedDuringRead() {
  const project = fixture.projects.BCN;
  const dropped = await create(project, "Focus moves to this row during the read", { status: "in-progress" });
  const row = (id) => "#view .qrow[data-project=" + js(project) + "][data-task-id=" + js(id) + "]";
  await navigate(base);
  await ready(row(dropped));
  await evaluate("document.activeElement.blur()");
  let armed = false;
  let held = false;
  // The Needs you view's own read of the in-progress tasks, after the overview's reads.
  const read = await interceptRequests("*/api/TaskService/taskList*", ({ postData }) => {
    if (!armed || held || readRequest(postData).status !== "in-progress") return "continue";
    held = true;
    return "hold";
  });
  try {
    armed = true;
    await api("task_update", { project, task: dropped, status: "planned", author: OWNER });
    await wait(() => held, "The refresh's read is held");
    await evaluate(query(row(dropped)) + ".focus()");
    await read.release();
    await wait(async () => !await exists(row(dropped)), "The refresh removes the row that holds the focus");
    await headingFocused("The page heading holds the focus once the focused row is gone");
  } finally {
    await read.remove();
  }
}

async function moveAndArchive() {
  const { BCN: project, ATL: destination } = fixture.projects;
  const parent = await create(project, "Parent for the local move");
  const transfer = await create(project, "Portal move with history");
  const child = await create(project, "Descendant moved with its parent", { parent: transfer });
  const file = "transfer-evidence.txt";
  await api("artifact_add", { project, task: child, name: file, filename: file, bytes_base64: Buffer.from("Transfer evidence").toString("base64"), author: AGENT });
  const args = { project, task: child, name: file, versions: true };
  const before = (await api("artifact_show", args)).versions[0];
  await openTask(project, transfer);
  await actions("Move to another parent or project");
  await contains(form("move"), "and its 1 descendant");
  await select(field("move", "parent"), parent);
  await write(project, "move", async () => {
    await submit("move");
    await toast(transfer + " moved.");
    assert.equal((await api("task_show", { project, task: transfer })).parent, parent);
  });
  await actions("Move to another parent or project");
  await select(field("move", "to_project"), destination);
  await contains(form("move"), "2 tasks get new IDs in ATL.");
  await wait(async () => await attr(field("move", "parent"), "disabled") === null, "Destination parents loaded");
  const [parentField, warning] = await session.rects(form("move") + " .field:has([name=parent]), " + form("move") + " .form-callout");
  assert.equal(warning.top - parentField.bottom, 12);
  let mapping;
  await write(destination, "move", async () => {
    await submit("move");
    await contains(TITLE, "Moved 2 tasks to ATL");
    assert(await evaluate("document.activeElement.matches('.form-mapping-foot .you')"));
    const rows = form("move") + " .form-mapping tbody tr";
    assert(await exists(rows + " td.faint[aria-hidden=true]"));
    mapping = await evaluate(`[...document.querySelectorAll(${js(rows)})].map(e=>
      [e.cells[0].textContent,e.cells[2].textContent,e.cells[3].textContent])`);
    assert.deepEqual(mapping.map(([old, , title]) => [old, title]), [
      [transfer, "Portal move with history"], [child, "Descendant moved with its parent"],
    ]);
    assert(mapping.every(([old, id]) => old !== id && id.startsWith("ATL-")));
    await named(form("move"), "Copy the list");
    assert.equal(await evaluate("navigator.clipboard.readText()"), mapping.map(([old, id]) => old + ", " + id).join("\n"));
    await toast("Copied 2 lines: old ID, new ID.");
  });
  const [rootNew, childNew] = mapping.map(([, id]) => id);
  await named(form("move"), rootNew);
  await ready(TASK + "[data-task=" + js(rootNew) + "]");
  assert(!(await api("task_list", { project, view: "all", limit: 256 })).items.some((row) => row.id === transfer));
  assert.equal((await api("task_show", { project: destination, task: childNew })).parent, rootNew);
  await navigate(url({ project: destination, tab: "files", tproject: destination, artifact: file, atask: childNew }));
  await ready(ARTIFACT);
  await contains(ARTIFACT + " .facts-grid .actor", before.author.agent);
  assert.equal(await attr(ARTIFACT + " .facts-grid time", "datetime"), before.recorded_at);
  await screen();

  const root = await create(project, "Archive and restore a working branch", { status: "in-progress" });
  const working = await create(project, "Running work in the archive branch", { parent: root });
  await api("flow_budget_adopt", { project, task: root, used: 0, cap: 4, author: OWNER });
  await api("flow_start", { project, task: working, author: OWNER });
  await api("flow_pass_reserve", { project, task: working, key: "archive-pass", assignment: "Verify archive blockers.", author: OWNER });
  async function openArchive() {
    await openTask(project, root);
    await actions("Archive branch");
    await firstFocus("archive", "archive_disposition");
  }
  await openArchive();
  assert(await evaluate(query(form("archive") + " .form-archive-blockers[role=alert]") + ".nextElementSibling.contains(" + query(field("archive", "archive_disposition")) + ")"));
  await contains(form("archive"), "Finish archive-pass on " + working + " before archiving.");
  await contains(form("archive"), "Flows in this branch are not closed: " + working + " (running)");
  assert.equal(await attr(form("archive") + " [type=submit]", "disabled"), "");
  await openTask(project, working);
  await actions("Move to another parent or project");
  await select(field("move", "to_project"), destination);
  await wait(async () => await attr(field("move", "parent"), "disabled") === null, "Destination parents loaded");
  await submit("move");
  await contains(form("move") + " .refusal", "Ori did not move " + working + ".");
  await contains(form("move") + " .refusal", "active pass crosses subtree boundary");
  await contains(form("move") + " .refusal", "Reload the current data");
  assert.equal(await value(field("move", "to_project")), destination, "Refusal keeps the move form");
  const discard = session.expectDialog({ accept: true });
  await click(CLOSE);
  await discard.answered();
  await gone(form("move"));
  await api("flow_pass_finish", { project, task: working, key: "archive-pass", outcome: "Pass finished.", author: OWNER });
  await openArchive();
  assert(!(await text(form("archive"))).includes("A pass is still in progress."));
  await contains(form("archive"), "Flows in this branch are not closed:");
  assert.equal(await attr(form("archive") + " [type=submit]", "disabled"), "");
  await click(CLOSE);
  await api("flow_close", { project, task: working, outcome: "Ready to archive.", author: OWNER });
  await openArchive();
  await contains(form("archive"), "No passes in progress and no open flows in this branch.");
  assert.equal(await attr(form("archive") + " [type=submit]", "disabled"), null);
  const reason = "The branch is finished for now.";
  await type(field("archive", "reason"), reason);
  await submit("archive");
  const refusal = form("archive") + " .refusal";
  await contains(refusal, "Ori did not archive " + root + ".");
  await contains(refusal, "unfinished descendants");
  await contains(refusal, "Fix: Close the unfinished descendants first.");
  assert.equal(await value(field("archive", "reason")), reason, "The refusal keeps the archive draft");
  const discardArchive = session.expectDialog({ accept: true });
  await click(CLOSE);
  await discardArchive.answered();
  await gone(form("archive"));

  await openTask(project, working);
  await select(STATUS, "closed");
  const statusPanel = TASK + " [data-status-panel]";
  assert.equal(await value(statusPanel + " select[name=disposition]"), "completed");
  assert.equal(await value(statusPanel + " textarea"), "");
  await write(project, "status", async () => {
    await named(statusPanel, "Close task");
    await toast(working + " is now Closed.");
    await contains(BODY + " .facts-grid", "Closed as completed");
  }, ["reason"]);

  await openArchive();
  const archived = await write(project, "archive", async () => {
    await submit("archive");
    await toast(root + " archived as completed.");
    await contains(BODY + " .task-archived", "Archived as completed by You");
  }, ["reason"]);
  assert.equal(await attr(BODY + " .task-archived span:has(.actor) time:last-child", "datetime") !== null, true);
  assert.equal(await evaluate(`[...document.querySelectorAll(${js(BODY + " .task-archived time")})].at(-1).dateTime`),
    archived.find((event) => event.type === "archive").recorded_at);
  await navigate(url({ project, filter: "archived" }));
  await ready(taskRow(root));
  await click(taskRow(root) + " .disc");
  await ready(taskRow(working));
  await screen();
  await openTask(project, working);
  assert.equal(await attr(STATUS, "disabled"), "");
  assert(!(await visible(BODY + " textarea")) && !(await exists(BODY + " [data-unlink-panel]")));
  assert.equal(await text(TASK + " .task-archived button"), root, "Archived descendants offer a link to the root");
  assert(!await exists(TASK + " [data-action=R]"), "Only an archived root can be restored");
  await click(ACTIONS + " button");
  assert.equal(await count(ACTIONS + " [role=menuitem]"), 1);
  await named(ACTIONS, "Open " + root + " to restore this branch", "[role=menuitem]");
  await ready(TASK + "[data-task=" + js(root) + "]");
  assert.equal(await text(TASK + " .task-archived button"), "Restore branch");
  assert.equal(await count(ACTIONS + " [role=menuitem]"), 1);
  assert.equal(await text(ACTIONS + " [data-key=R]"), "Restore branch");
  await key("R");
  await firstFocus("restore", "reason");
  await contains(form("restore"), "and its 1 descendant");
  await contains(form("restore"), "In progress");
  await contains(form("restore"), "archived as completed");
  await contains(form("restore") + " .form-intro", "The archive stays in the history.");
  assert(!await exists(form("restore") + " .form-archive-blockers"));
  await type(field("restore", "reason"), "Resume the original branch.");
  await write(project, "reopen", async () => {
    await submit("restore");
    await toast(root + " restored.");
    assert.equal((await api("task_show", { project, task: root })).status, "in-progress");
    const history = await api("task_history", { project, task: root });
    assert.equal(history.events.find((event) => event.type === "reopen").reason, "Resume the original branch.");
    await wait(async () => await value(STATUS) === "in-progress", "The restored status is displayed");
  });
  await wait(() => evaluate("document.activeElement === " + query(TASK + ' [data-focus="task-actions"]')),
    "Restoring from the archived banner focuses Actions");

  await api("task_archive", { project, task: root, archive_disposition: "completed", author: OWNER });
  await openTask(project, root);
  assert.equal(await text(TASK + " .task-archived button"), "Restore branch");
  assert.equal(await count(ACTIONS + " [role=menuitem]"), 1);
  await evaluate(query(TASK + " .task-archived button") + ".focus()");
  await key("Enter");
  await ready(form("restore"));
  await write(project, "reopen", async () => {
    await submit("restore");
    await toast(root + " restored.");
    assert.equal((await api("task_show", { project, task: root })).status, "in-progress");
    await wait(async () => await value(STATUS) === "in-progress", "The restored status is displayed");
  }, ["reason"]);
  await wait(() => evaluate("document.activeElement === " + query(TASK + ' [data-focus="task-actions"]')),
    "Keyboard restore from the archived banner focuses Actions");
}

async function links() {
  const project = fixture.projects.BCN;
  const source = await create(project, "Portal finding with links", { type: "defect", severity: "medium", blocking: true });
  const targets = await Promise.all(["Block target", "Duplicate target", "Related task"].map((title) => create(project, title)));
  await openTask(project, source);
  for (const [i, relation] of ["block", "duplicate", "relate"].entries()) {
    await actions("Link to another task");
    await firstFocus("link", "relation");
    await select(field("link", "relation"), relation);
    await type(field("link", "targets"), targets[i]);
    await write(project, "task_link", async () => {
      await submit("link");
      await contains(BODY + " .task-links:has(.task-relation)", targets[i]);
      assert((await api("task_links", { project, task: source })).items.some((edge) =>
        edge.relation === relation && [edge.source, edge.target].includes(targets[i])));
    });
  }
  await navigate(url({ project, q: "Portal finding with links" }));
  await contains(taskRow(source) + " .tag", "Blocks " + targets[0]);
  await openTask(project, source);
  const remove = TASK + ' button[aria-label=' + js("Remove link blocks " + targets[0]) + "]";
  await key("u");
  await ready(form("unlink"));
  await key("Escape");
  await gone(form("unlink"));
  const link = TASK + " .task-links li:has(.task-relation):first-child";
  const [relationBox, peerBox, chipBox] = await session.rects(link + " > :is(.task-relation,.link-btn,.chip)");
  assert.equal(relationBox.width, 92);
  assert.equal(chipBox.left - peerBox.right, 10);
  assert.equal(await evaluate("getComputedStyle(" + query(link + " > .link-btn") + ").flexGrow"), "1");
  await click(remove);
  await contains(TASK + " [data-unlink-panel]", "Remove the link blocks " + targets[0]);
  assert.equal(await evaluate("innerWidth"), DESKTOP_VIEWPORT_WIDTH);
  const confirm = TASK + " [data-unlink-panel]";
  await key("Escape");
  assert(!await exists(confirm) && await evaluate("document.activeElement === " + query(remove)));
  await click(remove);
  const [question, cancel, submitLink] = await session.rects(confirm + " > span, " + confirm + " button");
  for (const control of [cancel, submitLink]) assert(Math.abs(control.top + control.bottom - question.top - question.bottom) <= 1);
  await api("task_update", { project, task: source, title: "Renamed finding during link confirmation", author: AGENT });
  await contains(TASK + " [data-deferred]", AGENT.agent + " changed this task");
  assert.equal(await text(TITLE), "Portal finding with links");
  await named(TASK + " [data-unlink-panel]", "Cancel");
  assert((await api("task_links", { project, task: source })).items.some((edge) => edge.relation === "block"));
  await contains(TITLE, "Renamed finding during link confirmation");
  await gone(TASK + " [data-deferred]");
  await click(remove);
  await write(project, "task_unlink", async () => {
    await named(TASK + " [data-unlink-panel]", "Remove link");
    await toast("Removed the link blocks " + targets[0] + " from " + source + ".");
    await gone(remove);
  });
  await actions("Remove a link…");
  await ready(form("unlink"));
  const option = form("unlink") + " label:has(input)";
  assert.equal(await count(option), 2);
  const related = await evaluate(`[...document.querySelectorAll(${js(option)})].find(e=>e.textContent.includes(${js(targets[2])})).firstElementChild.value`);
  await click(field("unlink", "link") + "[value=" + js(related) + "]");
  await write(project, "task_unlink", async () => {
    await submit("unlink");
    await toast("Removed the link relates to " + targets[2] + " from " + source + ".");
    const current = await api("task_links", { project, task: source });
    assert.deepEqual(current.items.map((edge) => edge.relation), ["duplicate"]);
  });
  await screen();
}

async function checkFileGrid(scope) {
  const rows = await evaluate(`(()=>{
    const table=document.querySelector(${js(scope + " .file-table")});
    const header=table.querySelector('.file-header');
    const columns=[...header.children].map(e=>e.getBoundingClientRect());
    return [...table.querySelectorAll('.file-row')].map(row=>{
      const source=row.querySelector('.file-info .id');
      const cells=[...row.children].slice(0,columns.length);
      const aligned=cells.every((e,i)=>{
        const r=e.getBoundingClientRect();
        return i===columns.length-1?Math.abs(r.right-columns[i].right)<=1:Math.abs(r.left-columns[i].left)<=1;
      });
      const box=row.getBoundingClientRect();
      const readable=[...source.getClientRects()].every(r=>r.left>=box.left-1 && r.right<=box.right+1);
      const info=source.parentElement,actor=info.querySelector('.actor'),natural=actor.style.width;
      actor.style.width='max-content';const intrinsic=actor.getBoundingClientRect().width;actor.style.width=natural;
      const oneLine=info.getBoundingClientRect().height<=parseFloat(getComputedStyle(info).lineHeight)+1;
      const actorFits=Math.abs(actor.getBoundingClientRect().width-intrinsic)<=1;
      const ellipsis=source.scrollWidth<=source.clientWidth||getComputedStyle(source).textOverflow==='ellipsis';
      if(!oneLine||!actorFits||!ellipsis)return {name:row.dataset.file,aligned:false,readable:false,fits:false,oneLine,actorFits,ellipsis};
      return {name:row.dataset.file,aligned:!header.checkVisibility()||aligned,
        readable:readable && source.parentElement.scrollWidth<=source.parentElement.clientWidth+1,
        fits:row.scrollWidth<=row.clientWidth+1 && box.right<=innerWidth};
    });
  })()`);
  for (const row of rows) assert(row.aligned && row.readable && row.fits, scope + " " + js(row));
  const cut = await evaluate(`(()=>{
    const sources=[...document.querySelectorAll(${js(scope + " .file-table .file-row .file-info .id")})];
    const source=sources.sort((a,b)=>b.textContent.length-a.textContent.length)[0],info=source.parentElement;
    const kept=info.style.width;info.style.width='120px';
    const result={text:source.textContent,cut:source.scrollWidth>source.clientWidth,ellipsis:getComputedStyle(source).textOverflow==='ellipsis'};
    info.style.width=kept;
    return result;
  })()`);
  assert(cut.cut && cut.ellipsis, scope + " the longest source line is cut with an ellipsis: " + js(cut));
}

async function fileViews({ width }) {
  const project = fixture.projects.BCN;
  const { stored, path, url: linked, project: projectFile } = fixture.artifacts;
  const expected = (await api("artifact_list", { project, limit: 200 })).items;
  const linkedPath = expected.find((file) => file.name === path.name && file.task_id === path.task).location;
  await navigate(url({ project, tab: "files" }));
  await ready(fileRow("#view", stored.name));
  assert.deepEqual(await evaluate(`[...document.querySelectorAll("#view [data-file]")].map(e=>e.dataset.file).sort()`),
    expected.map((file) => file.name).sort(), "The project lists every artifact");
  for (const file of expected) {
    const row = fileRow("#view", file.name);
    assert.equal(await text(row + " .file-owner"), file.task_id ?? "Project");
    assert.equal(await text(row + " .file-kind"), file.source === "stored" ? "Stored" : "Linked");
    assert.equal(await text(row + " [data-revision]"), "r" + file.revision);
  }
  assert.equal(await attr(fileRow("#view", path.name) + " .file-info .id", "title"), linkedPath);
  assert(!(await exists('#view [data-component=file-list] input')), "Project Files is read-only");
  assert(await exists("#view .project-files .file-table .panel"));
  await contains("#view .file-read-only", "Files are read-only here.");
  assert.equal(await count("#view .file-header > span"), 6);
  if (width >= TABLET_VIEWPORT_WIDTH) assert(await evaluate("document.querySelector('#view .file-header').checkVisibility()"), "Tablet Files keeps the column header");
  await checkFileGrid("#view");
  if (width > PHONE_VIEWPORT_WIDTH) {
    const projectRow = fileRow("#view", stored.name);
    await click(projectRow + " [data-revision]");
    await click(projectRow + " summary");
    const revisions = await wait(async () => {
      const rows = await session.rects(projectRow + " .file-revision");
      return rows.length === 2 && rows;
    }, "Two project file revisions rendered");
    assert.equal(revisions[1].top, revisions[0].bottom);
    assert(revisions[0].height >= 18);
    await click(projectRow + " summary");
  }
  await screen();

  await openTask(project, stored.task, "files");
  assert(!(await exists(BODY + " input, " + BODY + " form")), "Task Files has no upload or link inputs");
  await contains(fileRow(BODY, path.name), "Linked");
  assert.equal(await count(BODY + " .file-header > span"), 5);
  await checkFileGrid(BODY);
  assert.equal(await attr(fileRow(BODY, path.name) + " .file-info .id", "title"), linkedPath);
  await click(fileRow(BODY, linked.name) + " [data-revision]");
  await contains(fileRow(BODY, linked.name), "Open link");
  const storedRow = fileRow(BODY, stored.name);
  await contains(BODY, "Files are read-only here.");
  await click(storedRow + " [data-revision]");
  await contains(storedRow, "2 revisions");
  const color = (selector) => evaluate("getComputedStyle(" + query(selector) + ").color");
  assert.equal(await color(fileRow(BODY, linked.name) + " .file-actions a"), await color("body"));
  assert.equal(await color(storedRow + " .file-actions a"), await color("body"));
  assert.equal(await count(storedRow + " .file-actions a"), 1);
  assert.equal(await text(storedRow + " .file-actions a"), "Download");
  const [name, downloadAction] = await session.rects(
    storedRow + " .file-name, " + storedRow + " .file-actions a");
  assert(downloadAction.top >= name.bottom, "Download stays below the file name");
  await click(storedRow + " summary");
  assert.equal(await wait(async () => await count(storedRow + " .file-revision") === 2, "Two revisions loaded"), true);
  assert.equal(await count(storedRow + " .file-revision time[datetime][title]"), 2);
  assert.match(await text(storedRow + " .file-revision code"), /^sha256:[a-f0-9]{8}…$/);
  await session.secondaryDialogReturns(() => click(storedRow + " .file-name"), closeSecondary);
  assert(await evaluate("document.activeElement.matches('.file-name')"));
  await screen();

  for (const file of [stored, projectFile]) {
    const params = { project, tab: "files", tproject: project, artifact: file.name,
      ...(file.task === null ? {} : { atask: file.task }) };
    await navigate(url(params));
    await readyBelowPreview(ARTIFACT + "[data-artifact=" + js(file.name) + "]");
    assert.equal(await count(ARTIFACT + " .file-actions a"), 1);
    assert.equal(await text(ARTIFACT + " .dlg-foot .file-actions a"), "Save copy");
    assert.equal(await text(TITLE), file.name);
    await contains(ARTIFACT, "SOURCE");
    await contains(ARTIFACT, "SIZE");
    assert(!(await text(ARTIFACT + " .facts-grid")).includes("Location"));
    await contains(ARTIFACT, "OWNER");
    await contains(ARTIFACT, file.task === null ? "Project" : "On " + file.task);
    assert(!(await text(ARTIFACT)).includes("Current revision"), "Closed disclosure hides revision metadata");
    await click(ARTIFACT + " summary");
    const metadata = await api("artifact_show", { project, name: file.name, versions: true,
      ...(file.task === null ? {} : { task: file.task }) });
    await contains(ARTIFACT + " details[open]", "r" + metadata.revision);
    await contains(ARTIFACT + " details[open]", metadata.sha256);
    assert.equal(await text(ARTIFACT + " .file-digest code"), metadata.sha256);
    assert.deepEqual(await evaluate(`[...document.querySelectorAll(${js(ARTIFACT + " details tbody a")})]
      .map(e=>Object.fromEntries(new URL(e.href).searchParams))`),
    metadata.versions.map((version) => ({ project, name: file.name, revision: String(version.revision),
      ...(file.task === null ? {} : { task: file.task }) })), "Every revision has its own download URL");
    if (file.task === null) assert.equal((await route()).atask, undefined);
    await contains(ARTIFACT + " summary", "Revisions and checksums " + metadata.versions.length);
    const currentSize = ARTIFACT + " .dlg-body > .facts-grid .file-size";
    assert.equal(await text(currentSize), metadata.size.toLocaleString("en-GB") + " B");
    assert.equal(await attr(currentSize, "title"), metadata.size.toLocaleString("en-GB") + " bytes");
    assert.equal(await attr(ARTIFACT + " .facts-grid time", "datetime"), metadata.versions[0].recorded_at);
    await screen();
  }
}

async function previews() {
  const project = fixture.projects.BCN;
  const store = (name, bytes, revision) => api("artifact_add", { project, name, filename: name,
    bytes_base64: Buffer.from(bytes).toString("base64"), author: OWNER, if_revision: revision });
  const open = async name => {
    await navigate(url({ project, tab: "files", tproject: project, artifact: name }));
    await ready(ARTIFACT + "[data-artifact=" + js(name) + "] .dlg-foot a[download]");
  };
  const preview = ARTIFACT + " .file-preview";
  const download = ARTIFACT + " .file-actions a[download]";
  const markdown = "preview.md";
  await store(markdown, "**See** [report](https://example.test)\n1. first\n2. second\n```\nraw\n```");
  await open(markdown);
  await contains(preview + " pre code", "raw");
  await contains(preview + " strong", "See");
  assert.equal(await count(preview + " ol li"), 2);
  assert.equal(await attr(preview + " a", "target"), "_blank");
  await screen();
  const limit = 65536;
  const prefix = "a".repeat(limit - 1);
  await store("split.txt", prefix + "€tail");
  await open("split.txt");
  await contains(preview + "-head", "Truncated");
  assert.equal(await text(preview + " pre"), prefix);
  assert.equal(await evaluate(`performance.getEntriesByType("resource").find(e=>e.name.includes("/artifacts/download?") &&
    new URL(e.name).searchParams.get("name")==="split.txt")?.responseStatus`), 206);
  await store("invalid.log", Buffer.concat([Buffer.from([65, 255]), Buffer.from(prefix)]));
  await store("incomplete.txt", Buffer.from([65, 226]));
  for (const name of ["invalid.log", "incomplete.txt"]) {
    await open(name);
    await contains(preview, "Preview unavailable");
    await ready(download);
  }
  await store("unsupported.bin", Buffer.from([0, 1]));
  await open("unsupported.bin");
  assert(!await exists(preview));
  const pattern = "*/admin/api/artifacts/download*";
  const fail = await interceptRequests(pattern, () => ({ fulfill: { status: 503, headers: {}, body: "" } }));
  try {
    await open(markdown);
    await contains(preview, "Preview unavailable");
    await ready(download);
  } finally {
    await fail.remove();
  }
  const name = "updates.txt";
  const first = await store(name, "Earlier text");
  let held = false;
  const hold = await interceptRequests(pattern, ({ url }) => {
    if (new URL(url).searchParams.get("revision") !== String(first.revision)) return "continue";
    held = true;
    return "hold";
  });
  try {
    await open(name);
    await wait(() => held, "First preview is pending");
    await store(name, "Current text", first.revision);
    await contains(preview + " pre", "Current text");
    await session.releaseResponse(hold, "arrayBuffer", "/admin/api/artifacts/download");
  } finally {
    await hold.remove();
  }
  assert.equal(await text(preview + " pre"), "Current text");
  await click(CLOSE);
  await gone(MODAL);
}

async function clipboardFailure(action, expected) {
  await evaluate("Object.defineProperty(navigator,'clipboard',{configurable:true,value:undefined});true");
  try {
    await action();
    await contains(TOASTS + " .copy-by-hand", expected);
  } finally {
    await evaluate("delete navigator.clipboard");
  }
}

async function fileActions() {
  const project = fixture.projects.BCN;
  const { stored, path, url: linked } = fixture.artifacts;
  await openTask(project, stored.task, "files");
  const linkedPath = await api("artifact_show", { project, name: path.name, task: path.task });
  await click(fileRow(BODY, path.name) + " [data-revision]");
  await named(fileRow(BODY, path.name), "Copy path");
  assert.equal(await evaluate("navigator.clipboard.readText()"), linkedPath.location);
  await toast("Copied: " + linkedPath.location);
  await clipboardFailure(() => named(fileRow(BODY, path.name), "Copy path"), linkedPath.location);
  const artifact = await api("artifact_show", { project, name: stored.name, task: stored.task, versions: true });
  const destination = join(directory, "downloads");
  await mkdir(destination);
  await cdp("Browser.setDownloadBehavior", { behavior: "allow", downloadPath: destination });
  await click(fileRow(BODY, stored.name) + " [data-revision]");
  const download = namedControl(fileRow(BODY, stored.name) + " .file-actions", "Download", "a");
  const params = new URLSearchParams({ project, name: stored.name, revision: String(artifact.revision), task: stored.task });
  assert.equal(await evaluate(download + ".getAttribute('href')"), "/admin/api/artifacts/download?" + params);
  assert.equal(await evaluate(download + ".getAttribute('download')"), "");
  await press(download, "Download");
  const bytes = await wait(async () => {
    try {
      const data = await readFile(join(destination, stored.name));
      return data.length === artifact.size ? data : null;
    } catch (error) {
      if (error.code !== "ENOENT") throw error;
      return null;
    }
  }, "Stored download reaches " + artifact.size + " bytes");
  assert.equal(createHash("sha256").update(bytes).digest("hex"), artifact.sha256);
  await toast("Download started: " + stored.name);
  await click(fileRow(BODY, linked.name) + " [data-revision]");
  const anchor = fileRow(BODY, linked.name) + ' a[target="_blank"]';
  const target = await api("artifact_show", { project, task: linked.task, name: linked.name });
  assert.equal(await attr(anchor, "href"), target.url);
  assert.equal(await attr(anchor, "rel"), "noopener");
  const opened = await session.newTab(() => click(anchor));
  await opened.discard();

  await click(fileRow(BODY, stored.name) + " .file-name");
  await readyBelowPreview(ARTIFACT);
  await click(ARTIFACT + " summary");
  for (const version of artifact.versions) {
    const link = await evaluate(`[...document.querySelectorAll(${js(ARTIFACT + " details a")})]
      .find(a=>a.textContent===${js("Download r" + version.revision)}).href`);
    const response = await fetch(link);
    assert(response.ok, "The selected revision downloads");
    assert.equal(createHash("sha256").update(Buffer.from(await response.arrayBuffer())).digest("hex"), version.sha256);
  }
  await reload();
  await ready(ARTIFACT);
  assert.equal((await route()).atask, stored.task);
  await click(ARTIFACT + " .facts-grid button");
  await ready(TASK);
  assert.equal((await route()).task, stored.task);
  assert.equal((await route()).artifact, undefined);
  await evaluate("history.back()");
  await ready(ARTIFACT);
  await evaluate("history.forward()");
  await ready(TASK);
  const projectFile = fixture.artifacts.project;
  await navigate(url({ project, tab: "files", tproject: project, artifact: projectFile.name }));
  await readyBelowPreview(ARTIFACT);
  await click(ARTIFACT + " summary");
  const projectDownload = await attr(ARTIFACT + " details tbody a", "href");
  const projectBytes = await fetch(new URL(projectDownload, base));
  const projectMetadata = await api("artifact_show", { project, name: projectFile.name });
  assert(projectBytes.ok, "The project-owned artifact downloads without a task parameter");
  assert.equal(createHash("sha256").update(Buffer.from(await projectBytes.arrayBuffer())).digest("hex"), projectMetadata.sha256);
  await screen();
}

async function flowViews() {
  const project = fixture.projects.BCN;
  const { root, pass_child, wait_child, paused, closed_flow, open_pass, wait_key } = fixture.ids.BCN;
  async function flow(id, state, fragments) {
    await openTask(project, id, "flow");
    assert.equal(await attr(BODY + " .task-flow-head .fstate", "data-state"), state);
    for (const fragment of fragments) await contains(BODY, fragment);
    assert(!(await exists(BODY + " form, " + BODY + " textarea, " + BODY + " input")), "Flow body has no write controls");
    assert.deepEqual(await evaluate(`[...document.querySelectorAll(${js(BODY + " button")})].map(e=>e.textContent.split(" ")[0])`),
      id === pass_child || id === wait_child ? [root] : []);
    await screen();
  }
  await flow(root, "running", ["since", "rounds used, 1 in progress", "Flow timeline", "round-1",
    "1 pass in progress on tasks below this one"]);
  assert.doesNotMatch(await text(BODY), /\d+\/(\d+|∞) rounds/, "Flow detail does not use the list form");
  assert.match(await text(BODY + " .budget-text"), /^\d+ (of \d+ )?rounds used, 1 in progress\. /);
  assert(await evaluate(`getComputedStyle(${query(BODY + " .meter .open")}).backgroundImage.includes("repeating-linear-gradient")`),
    "The in-progress budget segment is hatched");
  assert(parseFloat(await evaluate(`getComputedStyle(${query(BODY + " .meter .open")}).width`)) > 0);
  assert.equal(await count(BODY + " .task-flow-head time[datetime][title]"), 1);
  const firstPass = BODY + ' .flow-step[data-phase="flow_pass_finish"]:not(:has(~ .flow-step[data-phase="flow_pass_finish"]))';
  await contains(firstPass, "Review sequence 3.");
  await contains(firstPass, "Sequence 3 accepted.");
  await contains(firstPass + " .task-pass-detail", "harbour-reviewer");
  assert.equal(await count(firstPass + " time[datetime][title]"), 2);
  await flow(pass_child, "running", ["Passes here count against the budget of " + root, "Live", open_pass]);
  assert.equal(await count(BODY + " .flow-step[data-live]"), 1);
  await click(BODY + " button");
  await ready(TASK + "[data-tab=flow][data-task=" + js(root) + "]");
  await flow(wait_child, "waiting", [wait_key, "Harbour master confirms the characteristic."]);
  assert.equal(await count(BODY + " .flow-step[data-wait]"), 1);
  await flow(paused, "paused", ["LATEST CHECKPOINT", "Pier sections 1-4 surveyed."]);
  await flow(closed_flow, "closed", ["FINAL OUTCOME", "Fog signal tested and accepted.", "Flow timeline"]);
}

async function histories() {
  const project = fixture.projects.ATL2;
  const task = fixture.ids.ATL2.root;
  await navigate(url({ view: "decisions" }));
  await ready("#view [data-view=decisions] .dcard");
  const previous = await entry();
  await click('a[data-focus="view:needs"]');
  const row = "#view .qrow[data-project=" + js(project) + "][data-task-id=" + js(task) + "]";
  await ready(row);
  const page = await entry();
  await click(row);
  await ready(TASK + "[data-tab=work]");
  const work = await entry();
  await click(tab("files"));
  await ready(TASK + "[data-tab=files]");
  const files = await entry();
  await click(tab("timeline"));
  await ready(BODY + " [data-event-id]");
  const timeline = await entry();
  await key("Escape");
  await gone(MODAL);
  assert.equal((await entry()).id, page.id);
  await evaluate("history.back()");
  await ready("#view [data-view=decisions] .dcard");
  assert.equal((await entry()).id, previous.id);
  for (const [target, selector] of [[page, row], [work, TASK + "[data-tab=work]"],
    [files, TASK + "[data-tab=files]"], [timeline, BODY + " [data-event-id]"]]) {
    await evaluate("history.forward()");
    await ready(selector);
    assert.equal((await entry()).id, target.id);
  }
  await navigate(base);
  await ready(row);
  await previewsActivate();
  await click(row);
  await ready(TASK + "[data-task=" + js(task) + "]");
  assert.equal((await route()).tproject, project);
  await contains(TITLE, "Rebuild the outer breakwater");
  await click(tab("files"));
  await ready(TASK + "[data-tab=files]");
  await reload();
  await ready(TASK + "[data-tab=files]");
  await contains(TITLE, "Rebuild the outer breakwater");
  await evaluate("history.back()");
  await ready(TASK + "[data-tab=work]");
  await evaluate("history.forward()");
  await ready(TASK + "[data-tab=files]");
  assert.equal((await route()).tproject, project);
  await contains(TITLE, "Rebuild the outer breakwater");
  await session.secondaryDialogReturns(() => actions("Edit fields"), closeSecondary);
  assert.equal(await evaluate("document.activeElement.textContent"), "Actions");

  await actions("Edit fields");
  await type(field("edit", "title"), "Discard guard");
  await declineTraversal(-1);
  assert.equal(await value(field("edit", "title")), "Discard guard");
  const accept = session.expectDialog({ accept: true });
  await evaluate("history.back()");
  await accept.answered();
  await ready(TASK + "[data-tab=files]");
  await gone(form("edit"));
  await click(CLOSE);
  await gone(MODAL);
  await screen();

  await navigate(base);
  await click(row);
  await ready(TASK);
  await actions("Edit fields");
  await ready(form("edit"));
  await evaluate("history.back()");
  await ready(TASK);
  await evaluate("history.back()");
  await gone(MODAL);
  await evaluate("history.forward()");
  await ready(TASK + "[data-tab=work]");
  await screen();
}

async function scopedShortcuts() {
  const project = fixture.projects.BCN;
  const root = fixture.ids.BCN.root;
  const focus = (selector) => evaluate(query(selector) + ".focus()");
  for (const [params, control, attribute] of [
    [{ view:"tasks", wstatus:"blocked" }, ".workspace-open-project", "wstatus"],
    [{ project, pstatus:"blocked" }, ".row", "pstatus"],
    [{ view:"flows", fstate:"waiting" }, ".qrow", "fstate"],
    [{ view:"timeline", period:"7d" }, ".timeline-filters button", "period"],
    [{ view:"decisions", scope:"answered" }, ".decision-open", "scope"],
  ]) {
    await navigate(url(params));
    await ready(control);
    await focus(control);
    await key("x");
    await wait(async () => (await route())[attribute] !== params[attribute], "Clear " + attribute);
    assert(!await visible(MODAL));
  }
  await navigate(url({ project, pstatus:"blocked", tproject:project, task:root, dtab:"timeline" }));
  const toggle = BODY + " .timeline-filters button";
  await ready(toggle);
  await click(toggle);
  await key("x");
  assert.equal((await route()).form, undefined);
  assert.equal((await route()).pstatus, "blocked");
  assert(await evaluate(query(BODY + " .timeline-filters .btn:last-child") + ".disabled"));
  await click(tab("work"));
  await key("a");
  await key("x");
  await ready(form("archive"));
  assert.equal((await route()).pstatus, "blocked");
  assert(await evaluate("document.querySelector('.drawer-context[inert] .task-dialog')?.dataset.task===" + js(root)));
  await key("Escape");
  await ready(TASK);
  await key("R");
  assert.equal((await route()).form, undefined);
  await click(tab("files"));
  await evaluate(`window.downloads=[];document.addEventListener("click",e=>{
    if(!e.target.matches("a[download]"))return;
    e.preventDefault();window.downloads.push(e.target.href);
  })`);
  const { stored, url: external } = fixture.artifacts;
  const externalFile = fileRow(BODY, external.name) + " .file-name";
  await ready(externalFile);
  await focus(externalFile);
  await key("s");
  assert.equal(await attr(TASK,"data-tab"),"files");
  assert.deepEqual(await evaluate("window.downloads"),[]);
  const row = fileRow(BODY, stored.name);
  await focus(row + " .file-name");
  await key("s");
  const href = await attr(row + " .file-actions a[download]", "href");
  assert.deepEqual(await evaluate("window.downloads"),[new URL(href,base).href]);
  await click(row + " [data-revision]");
  await click(row + " summary");
  const previous = row + " .file-revision:last-child a[download]";
  await ready(previous);
  await focus(previous);
  await key("s");
  const historical = await attr(previous,"href");
  assert.notEqual(historical,href);
  assert.deepEqual(await evaluate("window.downloads"),[href,historical].map(link=>new URL(link,base).href));
  await navigate(url({ view:"decisions", scope:"answered" }));
  const target = ".decision-answer + button";
  await ready(target);
  await focus(target);
  const selected = await evaluate(`(()=>{const e=document.activeElement.closest(".dcard");return [e.dataset.project,e.dataset.taskId]})()`);
  const calls = await captureRequests(async () => {
    await key("R");
    await ready(".dcard [data-reopen-review]");
    await click(".dcard [data-reopen-review] button[type=submit]");
    await toast("Reopened " + selected[1]);
  });
  const requests = calls.filter(r => r.url.endsWith("/taskReopen")).map(r => readRequest(r.postData));
  assert.deepEqual(requests.map(r=>[r.project,r.task]),[selected]);
  assert(requests[0].if_revision > 0);
  assert(!(await route()).form);
  assert(await evaluate("document.activeElement !== document.body"));
}

async function decisionTabs() {
  const project = fixture.projects.BCN;
  const id = await create(project, "Which harbour?", { type: "decision", options: ["Odessa", "Izmail"] });
  const scope = { project, task: id, author: OWNER };
  await api("task_log", { ...scope, text: "Journal of measurements" });
  await api("flow_start", scope);
  await api("artifact_link", { ...scope, location: "https://example.test/harbour", name: "Measurement instructions" });
  const drawer = MODAL + " [data-dialog=decision]";
  await navigate(url({ project, tproject: project, decision: id }));
  await ready(drawer + " .dcard");
  assert.equal(await count(drawer + " [role=tab]"), 6);
  const choose = (name) => click(drawer + " [role=tab][data-tab=" + name + "]");
  await choose("log");
  await contains(drawer + " .task-log", "Journal of measurements");
  await choose("flow");
  await ready(drawer + " .flow-summary");
  await choose("timeline");
  await ready(drawer + " .timeline-event");
  await choose("decisions");
  await click(drawer + " [data-option='1']");
  const reason = drawer + " .confirm textarea";
  const draft = "Outstanding currents";
  await type(reason, draft);
  await choose("work");
  assert.equal(await value(reason), draft);
  await choose("files");
  assert.equal((await route()).dtab, "files");
  const opener = drawer + " .file-name";
  await click(opener);
  await ready(ARTIFACT);
  await key("Escape");
  await ready(opener);
  assert(await evaluate(query(opener) + "===document.activeElement"));
  await choose("work");
  assert.equal(await value(reason), draft);
  await key("Escape");
  await gone(reason);
}

async function decisionWork() {
  const project = fixture.projects.BCN;
  const id = await create(project, "Original question", { type: "decision" });
  const task = await create(project, "Measure winds", { type: "sub_task", parent:id });
  await api("task_note", { project, task:id, author:OWNER, text:"Navigation note" });
  await api("task_answer", { project, task:id, author:OWNER, answer:"Yes" });
  const other = await create(project, "Another question", { type: "decision", parent:id });
  const drawer = MODAL + " [data-dialog=decision]";
  await navigate(url({ project, tproject:project, decision:id }));
  await ready(drawer + " .dcard");
  await contains(drawer + " .task-notes", "Navigation note");
  await contains(drawer + " .task-links", task);
  for (const [shortcut, name] of [["n","subtask"],["l","link"]]) {
    await evaluate(query(drawer + " h2") + ".focus()");
    await key(shortcut);
    await ready(form(name));
    await key("Escape");
    await ready(drawer);
  }
  await evaluate(query(drawer + " h2") + ".focus()");
  await key("k");
  assert(!await visible(form("link")), "k no longer opens the link form");
  await click(drawer + " [data-tab=decisions]");
  await ready(drawer + " .dcard[data-task-id=" + js(other) + "]");
  assert.equal(await count(drawer + " .dcard"),2);
  const childCard = drawer + " .dcard[data-task-id=" + js(other) + "]";
  await evaluate(query(childCard + " .decision-open") + ".focus()");
  const calls = await captureRequests(() => key("R"));
  assert.equal(calls.filter(r=>r.url.endsWith(methodPath("task_reopen"))).length, 0, "No reopen of the containing decision");
  assert.equal((await api("task_show", { project, task:id })).resolution, "answered", "A nested question consumes R without reopening its parent");
}

async function linkDirection() {
  const project = fixture.projects.BCN;
  const task = await create(project, "Primary");
  const child = await create(project, "Duplicate", { parent:task, type:"sub_task" });
  await api("task_link", { project, task:child, relation:"duplicate", targets:[task], author:OWNER });
  await openTask(project, task);
  const label = BODY + " .task-relation";
  await ready(label);
  assert.equal(await text(label), "Duplicated by");
  await openTask(project, child);
  assert.equal(await text(label), "Duplicates");
}

async function inspectorRefresh() {
  const project = fixture.projects.BCN;
  const task = await create(project, "Work refresh");
  const child = await create(project, "Related child", {parent:task,type:"sub_task"});
  const decision = await create(project, "Related question", {parent:task,type:"decision"});
  const nested = await create(project, "Question work", {parent:decision,type:"sub_task"});
  const subtask = id => ".task-links[data-list=items] [data-task-id=" + js(id) + "] button";
  let revision = 0;
  for (const [id, controls] of [
    [task, [".task-path a", subtask(child), ".task-section-head .link-btn", ".task-question"]],
    [child, [".task-path a", ".task-path button"]],
    [decision, [".task-path a", ".task-path button", subtask(nested), ".task-section-head .link-btn"]],
  ]) {
    if (id === decision) await navigate(url({project, tproject:project, decision}));
    else await openTask(project, id);
    await ready(MODAL + " .task-path");
    for (const control of controls) {
      const target = query(MODAL + " " + control);
      await evaluate(`(()=>{const el=${target};if (el.closest("details")) el.closest("details").open=true;el.focus()})()`);
      const note = "Live update " + ++revision;
      await api("task_note",{project,task:id,text:note,author:AGENT});
      await contains(MODAL + " [data-note]", note);
      assert(await evaluate("document.activeElement===" + target), id + " retains " + control);
    }
  }

  await openTask(project, task);
  const summary = BODY + " .task-technical summary";
  await evaluate(`for (const d of document.querySelectorAll(".task-work details")) d.open=true;
    ${query(summary)}.focus()`);
  await api("task_note",{project,task,text:"Refresh technical details",author:AGENT});
  await contains(BODY + " [data-note]", "Refresh technical details");
  assert(await evaluate("document.activeElement===" + query(summary) + "&&document.activeElement.parentElement.open"));
  await evaluate(query(BODY + " .task-question")+".focus()");
  await api("task_answer",{project,task:decision,answer:"Answered remotely",author:AGENT});
  await gone(BODY + " .task-question");
  assert(await evaluate("document.activeElement.matches('h3')&&document.activeElement.innerText.includes('Open decisions')"));

  const common = "[site](https://example.test) " + "word ".repeat(1000);
  const long = await create(project, "Expand prose", { desc: common + "First suffix" });
  await openTask(project, long);
  const prose = BODY + " .task-prose";
  await click(prose + " button");
  await contains(prose, "First suffix");
  await evaluate(query(prose + " a")+".focus()");
  await api("task_note",{project,task:long,text:"Refresh expanded description",author:AGENT});
  await contains(BODY + " [data-note]", "Refresh expanded description");
  assert(await evaluate("document.activeElement===" + query(prose + " a")));
  assert((await text(prose)).includes("First suffix"));
  await api("task_update",{project,task:long,desc:common + "Revised suffix",author:AGENT});
  await contains(prose, "Revised suffix");
  assert(!(await text(prose)).includes("First suffix"));

  const link = {project,task,relation:"relate",author:AGENT};
  await api("task_link",{...link,targets:[child,decision]});
  await openTask(project, task);
  for (const peer of [child,decision]) {
    const remove = MODAL + " [data-edge][data-task-id=" + js(peer) + "] .task-remove";
    await ready(remove);
    await evaluate(query(remove)+".focus()");
    await api("task_unlink",{...link,targets:[peer]});
    await gone(remove);
    assert(await evaluate("document.activeElement.matches('[data-links] h3')"));
    await key("x");
    assert(!(await route()).form && !await visible("[data-unlink-panel]"), "Removed edge cannot target Archive or another edge");
  }
}

async function pendingEdits() {
  const project = fixture.projects.BCN;
  const task = await create(project, "Pending edits");
  for (const [action, operation, selector] of [
    ["Note", "task_note", BODY + " textarea[name=text]"],
    ["Log", "task_log", BODY + " textarea[name=text]"],
    ["Status", "task_update", TASK + " [data-status-panel] textarea"],
    ["Edit", "task_update", field("edit", "title")],
  ]) {
    const saved = "Submitted " + action;
    let requests = 0;
    const hold = await interceptRequests("*" + methodPath(operation), () => { requests++; return "hold"; });
    try {
      await openTask(project, task, action === "Log" ? "log" : "work");
      if (action === "Edit") await actions("Edit fields");
      if (action === "Status") await select(STATUS, "blocked");
      await type(selector, saved);
      if (action === "Note" || action === "Log") await key("Enter");
      else await evaluate(query(selector) + ".form.requestSubmit()");
      await wait(() => requests > 0, "Submitted " + operation);
      await cdp("Input.insertText", {text:" UNSENT"});
      assert.equal(await value(selector), saved);
      assert(await evaluate(query(selector)+".readOnly"));
      await hold.release();
      if (action === "Edit") await gone(form("edit"));
      else await wait(() => evaluate("!" + query(selector) + "?.readOnly"), action + " unlocked");
      assert.equal(requests, 1);
    } finally {
      await hold.remove();
    }
    if (action === "Edit") await contains(TITLE,saved);
    else if (action === "Status") await wait(async () => await value(STATUS) === "blocked", "Status committed");
    else await contains(BODY, saved);
  }
}

async function hierarchyLinks() {
  const project = fixture.projects.BCN;
  const task = await create(project, "Root with two links");
  const child = await create(project, "Linked subtask", { parent: task, type: "sub_task" });
  const decision = await create(project, "Linked question?", { parent: task, type: "decision" });
  await api("task_link", { project, task, relation: "relate", targets: [child, decision], author: OWNER });
  await openTask(project, task);
  const linked = (peer) => MODAL + " .task-links li:has(.task-relation)[data-task-id=" + js(peer) + "]";
  const focus = (selector) => evaluate(query(selector) + ".focus()");
  const confirm = MODAL + " [data-unlink-panel]";
  assert.equal(await count(BODY + " .task-links li[data-task-id=" + js(child) + "]"), 2);
  assert.equal(await count(linked(decision)), 1);
  await screen();
  await focus(linked(child) + " .link-btn");
  await key("k");
  assert(!await visible(form("link")), "List navigation owns k even on its first item");
  await key("j");
  await key("k");
  await focus(linked(child) + " .task-remove");
  await api("task_update", { project, task, title: "Links after refresh", author: AGENT });
  await contains(TITLE, "Links after refresh");
  assert(await evaluate("document.activeElement===" + query(linked(child) + " .task-remove")), "Refresh preserves the selected edge and action");
  await key("x");
  await ready(confirm);
  await key("x");
  await key("R");
  assert(await visible(confirm) && !(await route()).form, "Confirmation consumes shortcuts over the root");
  await key("Escape");
  assert.equal((await api("task_links", { project, task })).items.length, 2);
  for (const peer of [child, decision]) {
    await click(linked(peer) + " .link-btn");
    await ready(MODAL + (peer === child ? " [data-task=" : " [data-decision=") + js(peer) + "]");
    assert.equal(await count(linked(task)), 1, peer + " shows the incoming link");
    await focus(linked(task) + " .task-remove");
    await key("x");
    const changes = await write(project, "task_unlink", async () => {
      await named(confirm, "Remove link");
      await toast("Removed the link");
      await gone(confirm);
      await gone(linked(task));
    });
    assert.deepEqual(changes.filter((item) => item.type === "task_unlink").map((item) => item.task_id).sort(),
      [task, peer].sort(), "One unlink event at each end");
    assert.equal((await api("task_show", { project, task: peer })).parent, task);
    await openTask(project, task);
    assert.equal(await count(linked(peer)), 0);
  }
}

const TAB_STRIP = TASK + " [role=tablist]";

const hitsCentre = (selector) => evaluate(`(()=>{
  const e=${query(selector)},box=e.getBoundingClientRect();
  return e.contains(document.elementFromPoint(box.left+box.width/2,box.top+box.height/2));
})()`);

const tabFadeState = () => evaluate(`(()=>{${RESOLVE_STYLE_SOURCE}
  const tokenFade=parseFloat(resolveStyle("width","var(--tab-fade)")),touch=parseFloat(resolveStyle("width","var(--ctrl-h-touch)"));
  const strip=${query(TAB_STRIP)},edge=strip.getBoundingClientRect(),fade=parseFloat(getComputedStyle(strip).getPropertyValue("--tab-fade"));
  const earlier=strip.parentElement.hasAttribute("data-earlier"),later=strip.parentElement.hasAttribute("data-later");
  const cut=strip.scrollLeft>1||strip.scrollWidth-strip.clientWidth-strip.scrollLeft>1;
  const focused=document.activeElement.closest("[role=tab]")??strip.querySelector("[aria-selected=true]"),box=focused.getBoundingClientRect();
  return {fade,tokenFade,touch,earlier,later,mask:getComputedStyle(strip).maskImage!=="none",scrollbar:strip.offsetHeight-strip.clientHeight,
    earlierExpected:strip.scrollLeft>1,laterExpected:strip.scrollWidth-strip.clientWidth-strip.scrollLeft>1,cut,
    free:box.left>=edge.left+(earlier?fade:0)-1&&box.right<=edge.right-(later?fade:0)+1,
    height:strip.querySelector("[role=tab]").getBoundingClientRect().height}})()`);

async function checkTabFade(what, scrolled = false) {
  const state = await tabFadeState();
  assert.equal(state.fade, state.tokenFade, what);
  assert.equal(state.earlier, state.earlierExpected, "data-earlier " + what);
  assert.equal(state.later, state.laterExpected, "data-later " + what);
  assert.equal(state.mask, state.cut, "Mask exactly when cut " + what);
  assert(scrolled || state.free, "Tab inside the area free of fade " + what + js(state));
  assert.equal(state.scrollbar, 0, "No scrollbar " + what);
  return state;
}

/** A long title stays inside the drawer head; at phone widths the controls, the close button and the path keep their places. */
async function drawerHead(project, task, title, width, height) {
  await openTask(project, task);
  assert.equal(await text(TITLE), title);
  await evaluate(`const identity=${query(TASK + " .task-identity")};identity.scrollTop=identity.scrollHeight`);
  assert(await evaluate(`${query(TITLE)}.getBoundingClientRect().bottom <= identity.getBoundingClientRect().bottom+1`));
  assert(await hitsCentre(CLOSE) && await hitsCentre(tab("work")));
  if (width <= PHONE_VIEWPORT_WIDTH) {
    const head = await evaluate(`(()=>{const r=(s)=>{const b=document.querySelector(${js(TASK)}+" "+s).getBoundingClientRect();
      return {left:b.left,right:b.right,top:b.top,bottom:b.bottom,width:b.width,height:b.height}};
      return {title:r(".dlg-title"),controls:r(".dlg-title-controls"),close:r(".close-x"),identity:r(".task-identity"),
        buttons:[...document.querySelectorAll(${js(TASK)}+" .dlg-title-controls .btn")].filter(b=>b.checkVisibility()).map(b=>{const x=b.getBoundingClientRect();
          const hit=b.contains(document.elementFromPoint(x.left+x.width/2,x.top+x.height/2));return {width:x.width,height:x.height,hit}})}})()`);
    const near = (a, b, what) => assert(Math.abs(a - b) <= 1, what + " at " + width + js(head));
    near(head.controls.top, head.title.top, "Controls on the first line");
    near(head.close.top, head.title.top, "Close on the first line");
    near(head.close.right, head.title.right, "Close at the right edge");
    assert(head.close.width >= 40 && head.close.height >= 40, "Close is 40px at " + width);
    for (const button of head.buttons) assert(button.width >= 40 && button.height >= 40 && button.hit, "Action is 40px and hit-tested at " + width + js(button));
    assert(head.identity.top >= head.controls.bottom + 8 - 1, "Path below the controls at " + width + js(head));
    near(head.identity.left, head.title.left, "Identity left");
    near(head.identity.width, head.title.width, "Identity width");
  }
  assert((await session.rects(BODY))[0].height >= height * 0.45);
  await key("Escape");
  await gone(TASK);
}

/** The day heading of the timeline tab stays at the top of the scrolled body. */
async function drawerStickyDay(project, root, width) {
  await openTask(project, root, "timeline");
  await ready(BODY + " .timeline-event");
  await evaluate(query(BODY) + ".scrollTop=" + STICKY_DAY_SCROLL);
  assert(await evaluate(`(()=>{const b=${query(BODY)}.getBoundingClientRect();
    const d=document.elementFromPoint(b.left+120,b.top+10).closest(".timeline-day-heading");
    return d!==null && Math.abs(d.getBoundingClientRect().top-b.top)<=1;})()`), "Sticky day at " + width);
}

/** The tab strip shows its fade only where tabs are cut, keeps the selected tab visible and scrolls by touch. */
async function drawerTabStrip(width) {
  const { height: phone, touch } = await checkTabFade("at " + width);
  assert(width <= PHONE_VIEWPORT_WIDTH ? Math.abs(phone - touch) <= 1 : phone < touch, "Tab height at " + width + ": " + phone);
  if (width > PHONE_DEVICE_WIDTH) return;
  assert((await tabFadeState()).earlier, "The Timeline tab is revealed with earlier tabs cut at " + width);
  await cdp("Emulation.setTouchEmulationEnabled", { enabled:true, maxTouchPoints:1 });
  try {
    const [box] = await session.rects(TAB_STRIP);
    const before = await evaluate(query(TAB_STRIP) + ".scrollLeft");
    await cdp("Input.synthesizeScrollGesture", { x:box.left + box.width / 2, y:box.top + box.height / 2,
      xDistance:600, gestureSourceType:"touch" });
    await wait(async () => await evaluate(query(TAB_STRIP) + ".scrollLeft") < before, "Touch scroll moved the strip at " + width);
    await checkTabFade("after touch scroll at " + width, true);
    const [first] = await session.rects(tab("work"));
    await cdp("Input.dispatchTouchEvent", { type:"touchStart", touchPoints:[{ x:first.left + first.width / 2, y:first.top + first.height / 2 }] });
    await cdp("Input.dispatchTouchEvent", { type:"touchEnd", touchPoints:[] });
    await wait(async () => (await attr(TASK,"data-tab")) === "work", "Tap on a tab at the edge selects it");
  } finally {
    await cdp("Emulation.setTouchEmulationEnabled", { enabled:false });
  }
  await key("End");
  await wait(async () => (await attr(TASK,"data-tab")) === "timeline", "Return to Timeline");
}

/** Arrow keys and Tab move through the tabs and the controls without hiding the focused element. */
async function drawerTabKeys(width) {
  await evaluate(query(tab("timeline")) + ".focus()");
  for (let i = 0; i < 12; i++) {
    await key(i < 6 ? "ArrowLeft" : "ArrowRight");
    const current = TASK + " [role=tab][aria-selected=true]";
    await checkTabFade("after arrow " + i + " at " + width);
    assert(await evaluate("document.activeElement===" + query(current)) && await hitsCentre(current), "Selected tab visible at " + width);
  }
  await key("Home");
  await evaluate("window.focusins=0;document.addEventListener('focusin',()=>window.focusins++)");
  for (const modifiers of [0, 8]) {
    for (let i = 0; i < 12; i++) {
      await pressKey(cdp, "Tab", modifiers);
      const missed = await evaluate(`(()=>{const e=document.activeElement,r=e.getBoundingClientRect();
        if(e===document.body||e.contains(document.elementFromPoint(r.left+r.width/2,r.top+r.height/2)))return null;
        return [e.outerHTML.slice(0,155),r.top,r.bottom]})()`);
      assert.equal(missed, null, js({ width, modifiers, i, missed }));
      if (await evaluate("Boolean(document.activeElement.closest('[role=tab]'))")) await checkTabFade("after Tab " + js({ modifiers, i, width }));
    }
  }
  assert((await evaluate("window.focusins")) > 0, "Focus events reached the document at " + width);
}

async function drawerBounds() {
  const project = fixture.projects.BCN;
  const title = "Very long task title ".repeat(80).trim();
  const task = await create(project, title);
  const root = fixture.ids.BCN.root;
  await cdp("Emulation.setFocusEmulationEnabled", { enabled:true });
  try {
    for (const [width, height] of [[1440,844],[820,1180],[390,844],[320,520]]) {
      await viewport(width, height);
      await drawerHead(project, task, title, width, height);
      await drawerStickyDay(project, root, width);
      await drawerTabStrip(width);
      await drawerTabKeys(width);
    }
  } finally {
    await cdp("Emulation.setFocusEmulationEnabled", { enabled:false });
    await viewport(...DESKTOP);
  }
}

/** Subtask rows at 520px and below: the title takes the row less the ID column, the chip wraps to a second line. */
async function narrowSubtaskRows() {
  const project = fixture.projects.BCN;
  const parent = await create(project, "Narrow subtask parent");
  const long = await create(project, "A subtask title long enough to wrap onto several lines in the narrow drawer ".repeat(3).trim(), { parent });
  await narrowRows(project, parent, TASK + " .task-links li[data-task-id=" + js(long) + "]", ".id", "ID");
}

/** Link rows and subtask rows share the layout: the title takes the row less the leading column, the chip wraps below the title's first line. */
async function narrowRows(project, parent, row, columnSelector, columnName) {
  try {
    for (const width of [TOUCH_VIEWPORT_WIDTH + 1, TOUCH_VIEWPORT_WIDTH, 390, 320]) {
      await viewport(width, PHONE_HEIGHT);
      await openTask(project, parent);
      await ready(row);
      const m = await evaluate(`(()=>{const li=document.querySelector(${js(row)}),box=(e)=>{const b=e.getBoundingClientRect();return {left:b.left,right:b.right,top:b.top,bottom:b.bottom,width:b.width}};
        const style=getComputedStyle(li),btn=li.querySelector(".link-btn"),chip=li.querySelector(".chip");
        return {content:li.clientWidth-parseFloat(style.paddingLeft)-parseFloat(style.paddingRight),column:box(li.querySelector(${js(columnSelector)})),btn:box(btn),chip:box(chip),
          line:parseFloat(getComputedStyle(btn).lineHeight),overflow:li.scrollWidth-li.clientWidth,gap:parseFloat(style.columnGap)}})()`);
      assert(Number.isFinite(m.line), "The title has a computed line height at " + width + js(m));
      if (width <= TOUCH_VIEWPORT_WIDTH) {
        assert(Math.abs(m.btn.width - (m.content - m.column.width - m.gap)) <= 1, "Title takes the row less the " + columnName + " column at " + width + js(m));
        assert(m.chip.top >= m.btn.top + m.line - 1, "Chip below the title's first line at " + width + js(m));
      }
      assert(m.overflow <= 0, "No overflow at " + width + js(m));
    }
  } finally {
    await viewport(...DESKTOP);
  }
}

/** At desktop widths the Esc button inside the Actions menu stays small; at phone widths every control has the touch height (book W13). */
async function menuHeadingButton() {
  const project = fixture.projects.BCN;
  const task = await create(project, "Menu heading owner");
  try {
    for (const width of [1440, 390]) {
      await viewport(width, PHONE_HEIGHT);
      await openTask(project, task);
      await click(ACTIONS + " button");
      await ready(ACTIONS + " [role=menu] .menu-heading .btn");
      const height = await evaluate(`document.querySelector(${js(ACTIONS + " [role=menu] .menu-heading .btn")}).getBoundingClientRect().height`);
      if (width > PHONE_VIEWPORT_WIDTH) assert(height <= 30, "Esc in the menu heading is a small button at " + width + ": " + height);
      else assert(height >= TOUCH_HEIGHT, "Esc in the menu heading has the touch height at " + width + ": " + height);
      await key("Escape");
    }
  } finally {
    await viewport(...DESKTOP);
  }
}

/** Link rows at 520px and below: the title takes the row less the relation column, the chip wraps to a second line. */
async function narrowLinkRows() {
  const project = fixture.projects.BCN;
  const parent = await create(project, "Narrow link owner");
  const long = await create(project, "A linked task title long enough to wrap onto several lines in the narrow drawer ".repeat(3).trim());
  await api("task_link", { project, task: parent, relation: "relate", targets: [long], author: OWNER });
  await narrowRows(project, parent, TASK + " .task-links li:has(.task-relation)[data-task-id=" + js(long) + "]", ".task-relation", "relation");
}

async function flowMarkers() {
  const project = fixture.projects.BCN;
  const durations = FLOW_PULSE_MS;
  const channels = (rgb) => rgb.match(/\d+/g).map(Number);
  const contrast = (a, b) => contrastRatio(channels(a), channels(b));
  await viewport(...DESKTOP);
  for (const [params, selectors] of [
    [{}, [".queue .fstate", ".rail-sec .fstate"]],
    [{view:"flows", fstate:"all"}, [".workspace-page .fstate"]],
    [{view:"tasks"}, [".workspace-tasks-panel .flow-info"]],
    [{project}, [".tree-panel .flow-info", ".rail-sec .fstate"]],
    [{project,tproject:project,task:fixture.ids.BCN.root,dtab:"flow"}, [".task-flow-head .fstate"]],
  ]) {
    await navigate(url(params));
    for (const selector of selectors) {
      await ready(selector);
      for (const scheme of ["light", "dark"]) {
        for (const motion of ["no-preference","reduce"]) {
          await cdp("Emulation.setEmulatedMedia", { features:[
            { name:"prefers-color-scheme", value:scheme }, { name:"prefers-reduced-motion", value:motion },
          ] });
          const observed = await evaluate(`(()=>{${RESOLVE_STYLE_SOURCE}
          const tokens={ring:resolveStyle("boxShadow","inset 0 0 0 1px var(--line)"),background:resolveStyle("backgroundColor","var(--raised)"),
            dotSize:parseFloat(resolveStyle("width","var(--dot-size)")),ink:resolveStyle("color","var(--ink)"),closed:resolveStyle("color","var(--muted)"),dot:{}};
          for(const state of ${js(FLOW_STATES)}) tokens.dot[state]=resolveStyle("color","var(--dot-"+state+")");
          return {tokens,samples:[...document.querySelectorAll(${js(selector)})].filter(p=>p.checkVisibility()).map(p=>{
            const row=p.closest(".row"),owner=row??p;
            const dots=owner.querySelectorAll(".flow-dot"),d=dots[0];
            const style=getComputedStyle(d),b=d.getBoundingClientRect(),a=d.getAnimations()[0];
            const snapshots=[];
            if(a) {
              a.pause();
              for(const fraction of [.1,.4,.7]) {
                a.currentTime=a.effect.getTiming().duration*fraction;
                snapshots.push(d.dataset.state==="running"?style.boxShadow:style.opacity);
              }
              a.play();
            }
            const after=d.getBoundingClientRect();
            const pillStyle=p.matches(".fstate")?getComputedStyle(p):null;
            return {state:row ? d.dataset.state : p.dataset.state,marker:d.dataset.state,colour:style.color,count:dots.length,
              pill:pillStyle&&{background:pillStyle.backgroundColor,ring:pillStyle.boxShadow,ink:pillStyle.color},
              position:row?p.previousElementSibling.matches(".id")&&p.contains(d)&&!row.querySelector(".fstate"):d.parentElement===p,
              ring:style.backgroundColor==="rgba(0, 0, 0, 0)"&&style.borderTopWidth==="2px",
              duration:a?.effect.getTiming().duration??0,snapshots,
              stable:b.width===tokens.dotSize&&b.height===tokens.dotSize&&b.x===after.x&&b.y===after.y};
          })};})()`);
          const { tokens, samples } = observed;
          assert(samples.length, selector);
          if (params.fstate === "all") assert.deepEqual(new Set(samples.map(s=>s.state)),new Set(FLOW_STATES.filter(state => state !== "inactive")));
          for (const sample of samples) {
            const { state, marker, colour, count, position, ring, duration, snapshots, stable, pill } = sample;
            assert.equal(marker, state);
            assert.equal(colour, tokens.dot[state], js({ selector, scheme, state }));
            if (pill) {
              assert.equal(pill.background, tokens.background, "Pill background " + js({ selector, scheme, state }));
              assert.equal(pill.ring, tokens.ring, "Pill ring " + js({ selector, scheme, state }));
              assert.equal(pill.ink, state === "closed" ? tokens.closed : tokens.ink, "Pill label " + js({ selector, scheme, state }));
              assert(contrast(pill.ink, pill.background) >= 4.5, "Pill label contrast " + js({ selector, scheme, state }));
              assert(contrast(colour, pill.background) >= 3, "Pill dot contrast " + js({ selector, scheme, state }));
            }
            assert.equal(count, 1);
            assert(position && stable, js(sample));
            assert.equal(ring, state === "waiting");
            assert.equal(duration, motion === "reduce" || state === "inactive" ? 0 : durations[state], js(sample));
            assert.equal(new Set(snapshots).size, duration ? 3 : 0);
          }
        }
      }
    }
  }
  const task = await create(project, "Live flow marker");
  const scope = { project, task, author:OWNER };
  await navigate(url({project}));
  const selector = taskRow(task);
  await ready(selector);
  await ready(selector + " .flow-dot[data-state=inactive]");
  assert.equal(await attr(selector, "aria-description"), "No flow");
  assert.deepEqual((await evaluate(`[...document.querySelectorAll("label")].find((l) => l.querySelector(".sr")?.textContent === "Flow")
    .querySelector("select").textContent.trim().split(/(?=[A-Z])/)`)).sort(),
  ["Any flow", "Running", "Waiting", "Paused", "Closed"].sort(), "Flow words carry no Flow prefix (the order is the served one)");
  await api("flow_start", scope);
  await ready(selector + " .flow-dot[data-state=running]");
  assert.equal(await attr(selector, "aria-description"), "Running");
  await api("flow_await", { ...scope, reason:"Check", wait_key:"approval-key-".repeat(5) });
  await ready(selector + " .flow-dot[data-state=waiting]");
  await navigate(url({ project, tproject: project, task, dtab: "flow" }));
  await ready(".task-flow-wait");
  for (const scheme of ["light", "dark"]) {
    await cdp("Emulation.setEmulatedMedia", { features:[{ name:"prefers-color-scheme", value:scheme }] });
    const { banner, expected } = await evaluate(`(()=>{${RESOLVE_STYLE_SOURCE}
      const s=getComputedStyle(document.querySelector(".task-flow-wait"));
      return {banner:{background:s.backgroundColor,ink:s.color},
        expected:{background:resolveStyle("backgroundColor","var(--you-soft)"),ink:resolveStyle("color","var(--you)")}}})()`);
    assert.deepEqual(banner, expected, "Flow wait banner in " + scheme);
    assert(contrast(banner.ink, banner.background) >= 4.5, "Flow wait banner contrast in " + scheme);
  }
  const description = "Waiting · await: " + "approval-key-".repeat(5);
  for (const params of [{project}, {view:"tasks", wq:"Live flow marker"}]) {
    await navigate(url(params));
    await ready(selector);
    assert.equal(await attr(selector, "aria-description"), description);
    const info = selector + " .flow-info", tooltip = ".flow-hint:popover-open";
    const point = async () => evaluate(`(()=>{const b=${query(info)};b.scrollIntoView({block:"center"});
      const r=b.getBoundingClientRect();return {x:r.x+r.width/2,y:r.y+r.height/2}})()`);
    const check = async () => {
      await contains(tooltip, description);
      assert.equal(await count(tooltip), 1);
      assert(await evaluate(`(()=>{const r=${query(tooltip)}.getBoundingClientRect();
        return r.x>=0&&r.y>=0&&r.bottom<=innerHeight&&r.right<=innerWidth&&!document.querySelector("dialog[open]")})()`));
    };
    await cdp("Input.dispatchMouseEvent",{type:"mouseMoved",...await point()});
    await check();
    await cdp("Input.dispatchMouseEvent",{type:"mouseMoved",x:1,y:1});
    await gone(tooltip);
    await click(info);
    await check();
    await key("Escape");
    await gone(tooltip);
    await key("Home");
    await key("End");
    await ready(tooltip);
    assert.equal(await text(tooltip), await evaluate("document.activeElement.ariaDescription"));
    if (params.project) {
      await key("ArrowUp");
      await ready(tooltip);
      await evaluate("scrollBy(0,-560)");
      await gone(tooltip);
      await key("Home");
      await ready(tooltip);
    }
    await viewport(320, 720);
    await evaluate("new Promise(resolve=>requestAnimationFrame(()=>requestAnimationFrame(()=>resolve(true))))");
    assert(await evaluate(`(()=>{const hint=${query(tooltip)},button=document.activeElement.querySelector('.flow-info');
      const b=button.getBoundingClientRect();
      if(b.bottom<0||b.top>innerHeight)return !hint;
      const h=hint.getBoundingClientRect();
      return h.left>=0&&h.right<=innerWidth&&h.top>=0&&h.bottom<=innerHeight&&
        (Math.abs(h.bottom-b.top)<1||Math.abs(h.top-b.bottom)<1);})()`));
    await key("Escape");
    await gone(tooltip);
    await cdp("Emulation.setTouchEmulationEnabled",{enabled:true,maxTouchPoints:1});
    try {
      const position = await point();
      assert(await evaluate(`(()=>{const e=${query(info)},a=getComputedStyle(e,"::after");return e.offsetWidth===24&&parseFloat(a.width)>=40&&parseFloat(a.height)>=40})()`));
      await cdp("Input.dispatchTouchEvent",{type:"touchStart",touchPoints:[position]});
      await cdp("Input.dispatchTouchEvent",{type:"touchEnd",touchPoints:[]});
      await check();
      await click("#view h1");
      await gone(tooltip);
    } finally {
      await cdp("Emulation.setTouchEmulationEnabled",{enabled:false});
      await viewport(...DESKTOP);
    }
  }
  await api("flow_close", { ...scope, outcome:"Ready" });
  await ready(selector + " .flow-dot[data-state=closed]");
  assert.equal(await count(selector + " .flow-dot"), 1);
}

async function scrollWaitKey() {
  const project = fixture.projects.BCN;
  const task = await create(project, "Waiting for a long key");
  const waitKey = "long-wait-key-".repeat(150) + "end-of-key";
  await api("flow_start", {project,task,author:AGENT});
  await api("flow_await", {project,task,author:AGENT,reason:"Wait",wait_key:waitKey});
  const info = taskRow(task) + " .flow-info";
  const tip = ".flow-hint:popover-open";
  const pos = async selector => evaluate(`(()=>{const r=${query(selector)}.getBoundingClientRect();
    return {x:r.left+r.width/2,y:r.top+r.height/2}})()`);
  for (const params of [{project},{view:"tasks"}]) {
    for (const [width,height] of [[320,390],[1440,844]]) {
      await viewport(width, height);
      await navigate(url(params));
      await ready(info);
      await evaluate(query(info)+".scrollIntoView({block:'center'})");
      const end = () => evaluate(`(()=>{const h=${query(tip)};return h&&h.scrollTop+h.clientHeight>=h.scrollHeight-1})()`);
      const bounds = async () => {
        await contains(tip,waitKey);
        assert(await evaluate(`(()=>{const h=${query(tip)},b=h.getBoundingClientRect();
          return b.left>=0&&b.right<=innerWidth&&b.top>=0&&b.bottom<=innerHeight&&
            h.scrollWidth<=h.clientWidth&&h.scrollHeight>h.clientHeight})()`),"Wait key fits in a scrollable viewport at " + width);
      };
      // A first hover was once lost under load without a known cause; a resting pointer reopens the hint after a refresh, so enter again.
      let enteredAt = 0;
      await wait(async () => {
        if ((await text(tip))?.includes(waitKey)) return true;
        if (Date.now() - enteredAt > LOST_CLICK_RETRY_MS) {
          enteredAt = Date.now();
          await cdp("Input.dispatchMouseEvent",{type:"mouseMoved",x:0,y:0});
          await cdp("Input.dispatchMouseEvent",{type:"mouseMoved",...await pos(info)});
        }
        return false;
      }, "Hovering the info button opens the wait key hint");
      await bounds();
      const center = await pos(tip);
      await cdp("Input.dispatchMouseEvent",{type:"mouseMoved",...center});
      await cdp("Input.dispatchMouseEvent",{type:"mouseWheel",...center,deltaX:0,deltaY:3000});
      await wait(end,"Mouse wheel reaches the last line of a long wait key");
      await key("Escape");
      await gone(tip);
      await click(info);
      await bounds();
      assert.equal(await evaluate(query(tip)+".scrollTop"),0);
      for(let i=0; i<12 && !await end(); i++) await key("PageDown");
      assert(await end(),"PageDown reaches the last line");
      await key("PageUp");
      assert(!await end(),"PageUp moves toward the top of the key");
      await key("Escape");
      await gone(tip);
      assert(await evaluate("document.activeElement==="+query(taskRow(task))));
      if (width !== 320) continue;
      await cdp("Emulation.setTouchEmulationEnabled",{enabled:true});
      const touch = (type,point) => cdp("Input.dispatchTouchEvent",{type,touchPoints:point?[point]:[]});
      try {
        await touch("touchStart",await pos(info));
        await touch("touchEnd",null);
        await bounds();
        const {x,y}=await pos(tip);
        await touch("touchStart",{x,y:y+50});
        for (let dy=30;dy>=-50;dy-=20) await touch("touchMove",{x,y:y+dy});
        await touch("touchEnd",null);
        await wait(()=>evaluate(query(tip)+".scrollTop>0"),"Touch scrolls the wait key");
        await key("Escape");
        await gone(tip);
      } finally {
        await cdp("Emulation.setTouchEmulationEnabled",{enabled:false});
      }
      assert(!await visible(MODAL) && !(await route()).task);
    }
  }
}

async function waitKeyLayouts() {
  const project = fixture.projects.BCN;
  const task = await create(project, "Reschedule work");
  const key = "manual-approval-" + "a".repeat(60);
  await api("flow_start", { project, task, author: AGENT });
  await api("flow_await", { project, task, author: AGENT, reason: "Waiting for approval", wait_key: key });
  const row = (id) => '.qrow[data-list=items][data-task-id="' + id + '"]';
  const failures = [];
  try {
  for (const scheme of ["light", "dark"]) {
    await cdp("Emulation.setEmulatedMedia", { features: [{ name: "prefers-color-scheme", value: scheme }] });
    for (const view of ["flows", "needs", "timeline", "drawer"]) {
      if (view === "drawer") await openTask(project, task, "flow");
      else await navigate(url({ view }));
      const selector = view === "drawer" ? ".task-flow-wait" : view === "timeline" ? ".timeline-event-body" : row(task);
      await contains(view === "timeline" ? "#view" : selector, key);
      for (const width of [320, 390, 1180]) {
        await viewport(width, PHONE_HEIGHT);
        const region = view === "drawer" ? ".dlg-body" : "#view";
        const overflow = await evaluate(`[document.documentElement,...document.querySelectorAll(${js(region + ", " + selector)})]
          .filter(e => e.scrollWidth > e.clientWidth + 1).map(e => [e.className, e.clientWidth, e.scrollWidth])`);
        if (overflow.length) failures.push({ scheme, view, width, overflow });
        if (view === "flows" || view === "needs") {
          const pill = await evaluate(`(()=>{const p=document.querySelector(${js(row(task) + " .fstate")}),t=p.firstElementChild.nextElementSibling??p.lastElementChild;
            return {height:p.getBoundingClientRect().height,ellipsis:getComputedStyle(t).textOverflow,cut:t.scrollWidth>t.clientWidth,title:p.title}})()`);
          if (pill.height > MAX_PILL_HEIGHT || pill.ellipsis !== "ellipsis" || !pill.cut || pill.title !== "await: " + key) failures.push({ scheme, view, width, pill });
          for (const id of [task, fixture.ids.BCN.wait_child]) {
            const title = await evaluate(query(row(id) + " .t") + ".offsetWidth");
            if (title < MIN_ROW_TITLE_WIDTH) failures.push({ scheme, view, width, id, title });
          }
        }
      }
    }
  }
  } finally {
    await viewport(...DESKTOP);
  }
  assert.deepEqual(failures, []);
}

let failure;
try {
  seeded = await startFixture(ori, directory, []);
  fixture = seeded.fixture;
  base = "http://127.0.0.1:" + fixture.port + "/";
  api = adminApi(fixture.port);
  await session.start();
  await cdp("Browser.grantPermissions", { origin: new URL(base).origin, permissions: ["clipboardReadWrite", "clipboardSanitizedWrite"] });
  const project = fixture.projects.BCN;
  const tagged = await create(project, "Tag editor", { tags: ["auth"] });
  await openTask(project, tagged);
  assert.equal(await text(BODY + " .task-tag"), "#auth");
  await actions("Edit fields");
  const input = form("edit") + " .tag-input input";
  await type(input, "#API");
  await key("Enter");
  await type(input, "Auth");
  await submit("edit");
  await gone(form("edit"));
  assert.deepEqual((await api("task_show", { project, task: tagged })).tags, ["api", "auth"]);
  await click(BODY + " .task-tag[data-task-tag=api]");
  await gone(MODAL);
  await ready(taskRow(tagged));
  assert.equal((await route()).ptag, "api");
  await forEachLayout(async (layout) => {
    await workAndDecisions(layout);
    await noteAndLogViews();
    await fileViews(layout);
    await flowViews();
    await closeKeepsPlaceOnLoad();
    await fileCloseKeepsPlaceOnPreview();
  }, { phone: true });
  await heldDraft();
  await activityDuringRefresh();
  await supersededActivityFailure();
  await olderNotesRefusal();
  await traversalDrafts();
  await liveFiles();
  await retryWrites();
  await keptTaskCards();
  await notesAndLog();
  await statusAndDrafts();
  await editAndCreate();
  await moveDone();
  await focusAfterOpenerRemoved();
  await focusMovedDuringRead();
  await moveAndArchive();
  await links();
  await fileActions();
  await histories();
  await historyDuringOpen();
  await boundedDetail();
  await pagedChildren();
  await markdownAndLoading();
  await previews();
  await drawerBounds();
  await narrowSubtaskRows();
  await narrowLinkRows();
  await menuHeadingButton();
  await decisionWork();
  await linkDirection();
  await hierarchyLinks();
  await inspectorRefresh();
  await pendingEdits();
  await decisionTabs();
  await scopedShortcuts();
  await waitKeyLayouts();
  await flowMarkers();
  await scrollWaitKey();
  assert.deepEqual(session.errors, [], "No browser errors");
  console.log("Verified task dialogs, forms, read-only files and flows, and modal history.");
} catch (error) {
  failure = error;
  throw error;
} finally {
  try {
    if (seeded !== undefined) await session.close(failure).finally(() => seeded.stop());
  } finally {
    await rm(directory, { recursive: true, force: true });
  }
}
