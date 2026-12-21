// Portal M4: task details, inline drafts, task forms, file actions and modal navigation.
import assert from "node:assert/strict";
import { createHash } from "node:crypto";
import { mkdir, mkdtemp, readFile, realpath, rm } from "node:fs/promises";
import { tmpdir } from "node:os";
import { join, resolve } from "node:path";
import { adminApi, readRequest, methodPath, ownerWrites, portalSession, startFixture } from "./support/portal.mjs";

const ori = resolve(process.argv[2] || "./result/bin/ori");
const directory = await realpath(await mkdtemp(join(tmpdir(), "ori-admin-dialog-")));
const session = portalSession(directory);
const { cdp, evaluate, wait, navigate, reload, forEachLayout, checkScreen, previewsActivate,
  interceptRequests, captureRequests, entry, declineTraversal } = session;
const MODAL = "dialog#modal[open]";
const TASK = MODAL + " [data-dialog=task]";
const ARTIFACT = MODAL + " [data-dialog=artifact]";
const CLOSE = MODAL + " .close-x";
const BODY = TASK + " .dlg-body";
const TITLE = MODAL + " #modal-title";
const STATUS = TASK + " select[name=status]";
const ACTIONS = TASK + " .task-actions";
const TOASTS = "#toasts";
const OWNER = Object.freeze({ kind: "owner" });
const AGENT = Object.freeze({ kind: "agent", agent: "Portal surveyor", session: "dialog-suite" });
const js = JSON.stringify;
const query = (selector) => "document.querySelector(" + js(selector) + ")";
const exists = (selector) => evaluate("Boolean(" + query(selector) + ")");
const visible = (selector) => evaluate("Boolean(" + query(selector) + "?.checkVisibility())");
const ready = (selector) => wait(() => visible(selector), selector);
const gone = (selector) => wait(async () => !await visible(selector), selector + " is hidden");
const value = (selector) => evaluate(query(selector) + "?.value ?? null");
const attr = (selector, name) => evaluate(query(selector) + "?.getAttribute(" + js(name) + ") ?? null");
const text = (selector) => evaluate(query(selector) + "?.innerText ?? null");
const count = (selector) => evaluate("document.querySelectorAll(" + js(selector) + ").length");
const contains = (selector, fragment) => wait(async () => (await text(selector))?.includes(fragment),
  selector + " contains " + fragment);
const route = () => evaluate("Object.fromEntries(new URL(location.href).searchParams)");
const tab = (name) => TASK + " [role=tab][data-tab=" + name + "]";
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

async function press(expression, label) {
  const point = await wait(() => evaluate(`(()=>{
    const e=${expression};
    if(!e?.checkVisibility()||e.disabled)return null;
    e.scrollIntoView({block:"center",inline:"nearest"});
    const r=e.getBoundingClientRect(),x=r.left+r.width/2,y=r.top+r.height/2;
    return e.contains(document.elementFromPoint(x,y))?{x,y}:null;
  })()`), "Clickable " + label);
  for (const type of ["mousePressed", "mouseReleased"]) {
    await cdp("Input.dispatchMouseEvent", { type, ...point, button: "left", clickCount: 1 });
  }
}

const click = (selector) => press(query(selector), selector);
const namedControl = (within, name, selector) =>
  `[...document.querySelectorAll(${js(within + " " + selector)})]
    .find(e=>e.checkVisibility()&&e.innerText.trim()===${js(name)})`;
const named = (within, name, selector = "button") => press(namedControl(within, name, selector), name);

async function key(keyName, code) {
  const text = keyName === "Enter" ? "\r" : undefined;
  await cdp("Input.dispatchKeyEvent", { type: "keyDown", key: keyName, code: keyName, windowsVirtualKeyCode: code, text });
  await cdp("Input.dispatchKeyEvent", { type: "keyUp", key: keyName, code: keyName, windowsVirtualKeyCode: code });
}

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
    const overflow = await evaluate(`(() => {
      const dialog = ${query(MODAL)};
      const right = Math.min(document.documentElement.clientWidth,
        dialog.getBoundingClientRect().left + dialog.clientLeft + dialog.clientWidth);
      const clipped = [...dialog.querySelectorAll("*")].filter((node) => node.checkVisibility() &&
        [...node.getClientRects()].some((box) => box.width > 0 && box.right > right + 0.5))
        .map((node) => node.tagName.toLowerCase() + (node.className ? "." + node.className : ""));
      return { scroll: Math.max(0, dialog.scrollWidth - dialog.clientWidth), clipped };
    })()`);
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
  assert.deepEqual(tabs, [["work", null], ["decisions", String(open.items.length)], ["files", String(files.items.length)],
    ["log", state.counts.logs ? String(state.counts.logs) : null], ["flow", null], ["timeline", null]]);
  await contains(TASK + " .dlg-sub", "Created by You");
  await session.secondaryDialogReturns(() => actions("Edit fields"), () => click(CLOSE));
  await ready(TASK + "[data-tab=work]");
  assert.equal(await count(TASK + " .dlg-sub time[datetime][title]"), 1);
  const mainColumn = BODY + " .task-work > div:first-child";
  const sideColumn = BODY + " .task-work > div:last-child";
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
  for (const selector of [tab("work"), next]) assert(Math.abs((await box(selector)).left - title.left) <= 1);
  if (width > 760) {
    const centers = await Promise.all([TITLE, STATUS, edit, ACTIONS + " button", CLOSE].map(async selector => {
      const rect = await box(selector);
      return rect.top + rect.height / 2;
    }));
    assert(Math.max(...centers) - Math.min(...centers) <= 2, JSON.stringify(centers));
  } else {
    const height = await evaluate("window.visualViewport?.height ?? innerHeight");
    assert(Math.abs((await box(MODAL)).height - height) <= 2);
    assert(await evaluate("document.documentElement.scrollWidth === innerWidth"));
  }
  for (const selector of [" textarea[name=text]", " button"]) assert(Math.abs((await box(composer + selector)).height - 32) <= 1);
  await session.secondaryDialogReturns(() => click(edit), () => click(CLOSE));
  await contains(mainColumn + " .task-prose", "Ship the beacon firmware");
  await contains(mainColumn + " .task-facts", "Harbour engineer");
  await contains(mainColumn + " .task-notes", "No notes yet.");
  await ready(mainColumn + ' textarea[aria-label="Note"]');
  await contains(mainColumn + " .task-links [data-task-id=" + js(milestone) + "]", "Commission the lantern");
  const subtask = mainColumn + " .task-links [data-task-id=" + js(milestone) + "]";
  const [idBox, titleBox] = await session.rects(subtask + " > .id, " + subtask + " > .link-btn");
  assert.equal(titleBox.left - idBox.left, 82);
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
  const [main, rail] = await session.rects(BODY + " .task-work > div");
  assert(width > 1100 ? rail.left > main.right : rail.top >= main.bottom, "The Work side column follows the mock breakpoint");
  const [nextBox, decisionRow] = await session.rects(next + ", " + question);
  assert(width > 1100 ? decisionRow.left > nextBox.right : decisionRow.top >= nextBox.bottom,
    "Open decisions appear beside the next step on desktop and below it on smaller screens");
  await screen();
  await previewsActivate();
  await ready(TASK);

  await click(ACTIONS + " button");
  const entries = ACTIONS + " [role=menuitem]";
  assert.equal(await text(entries), "Edit fields");
  assert(!(await text(ACTIONS)).includes("Ask a decision"));
  assert(!(await text(ACTIONS)).includes("Remove a link…"), "No Remove action for a task without links");
  await key("ArrowDown", 40);
  assert.equal(await evaluate("document.activeElement.textContent"), "Add a subtask");
  await key("End", 35);
  assert.equal(await evaluate("document.activeElement.textContent"), "Archive branch");
  await key("Escape", 27);
  assert.equal(await evaluate("document.activeElement.textContent"), "Actions");
  assert(!(await visible(ACTIONS + " [role=menu]")));

  await evaluate(query(tab("work")) + ".focus()");
  await key("ArrowRight", 39);
  await ready(TASK + "[data-tab=decisions]");
  assert.equal(await attr(tab("decisions"), "aria-selected"), "true");
  assert.equal(await attr(tab("work"), "tabindex"), "-1");
  assert.equal(await attr(tab("decisions"), "aria-controls"), await attr(BODY, "id"));
  assert.equal(await evaluate("document.activeElement.dataset.tab"), "decisions");
  assert.deepEqual(await shape(TASK), workspaceShape, "The task renders the workspace and project card structure");
  await key("Home", 36);
  await ready(TASK + "[data-tab=work]");
  await click(sideColumn + " .task-questions-more");
  await ready(TASK + "[data-tab=decisions]");
  await key("Home", 36);
  await ready(TASK + "[data-tab=work]");
  await click(BODY + " .task-question[data-task-id=" + js(decision) + "]");
  await ready(TASK + "[data-tab=decisions]");
  assert(await evaluate("document.activeElement === " + query(TASK + " " + cardSelector + " .decision-open")));
  await session.secondaryDialogReturns(() => click(TASK + " " + cardSelector + " .decision-open"), () => click(CLOSE));
  assert(await evaluate("document.activeElement.matches('.decision-open')"), "The decision card regains focus");
  const option = TASK + " " + cardSelector + " [data-option]";
  await click(option);
  await key("Escape", 27);
  assert(!await exists(TASK + " .confirm") && await evaluate("document.activeElement === " + query(option)));
  await screen();

  const descendant = await api("task_show", { project, task: wait_child });
  const calls = await captureRequests(async () => {
    await click(tab("timeline"));
    await contains(BODY, descendant.id + " " + descendant.title);
    await contains(BODY, "harbour-master-reply");
  });
  assert(calls.some(({ url: requestUrl, postData }) => {
    if (!requestUrl.endsWith("/api/ActivityService/timeline") || !postData) return false;
    const scope = readRequest(postData);
    return scope.task === root && scope.descendants === true;
  }), "The Timeline panel explicitly reads descendant events");
  await screen();

  await click(tab("work"));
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
    await click(tab("timeline"));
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
    const labels = await evaluate(`[...document.querySelectorAll(${js(TASK + " .task-history .task-transition")})]
      .map(row=>row.textContent.trim())`);
    assert.deepEqual(labels, ["Restored", "Archived", "Restored", "Archived as completed", "Disposition set to rejected",
      "Decision reopened", "Answer recorded", "Planned→ to Closed"]);
    const transition = TASK + " .task-transition:has(.chip)";
    assert.equal(await text(transition + " [aria-hidden=true].faint"), "→");
    assert.equal(await evaluate(query(transition + " .sr") + ".textContent"), " to ");
    assert.deepEqual(await evaluate(`[...document.querySelectorAll(${js(transition + " .chip")})].map(e=>e.innerText)`),
      ["Planned", "Closed"]);
  } finally {
    await history.remove();
  }
  assert(!(await exists(tab("log"))), "Log appears only for a top-level task");
  assert(!(await exists(tab("flow"))), "Flow requires a flow");
  await contains(TASK + " .dlg-sub", "Closed as completed");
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
          const step = BODY + " .task-next p";
          await ready(step);
          assert.equal(await text(step), longNext);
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
    return input===document.activeElement && enter({}) && enter({ctrlKey:true,shiftKey:true}) &&
      enter({altKey:true,metaKey:true}) && !enter({${modifier}:true});
  })()`));
}

async function notesAndLog() {
  const project = fixture.projects.BCN;
  const { root } = fixture.ids.BCN;
  await openTask(project, root);
  await type(BODY + " textarea[name=text]", "Portal note about the lantern.");
  await write(project, "note", async () => {
    await submitTextarea(BODY + " textarea[name=text]", "ctrlKey");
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
    await submitTextarea(BODY + " textarea[name=text]", "metaKey");
    await toast("Log entry appended.");
    await contains(TASK + " .task-evidence", "Evidence " + fixture.artifacts.stored.name);
  });
  await session.secondaryDialogReturns(() => click(TASK + " .task-evidence button"), () => click(CLOSE));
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
  await select(STATUS, "blocked");
  const panel = TASK + " [data-status-panel]";
  await contains(panel, "Change status from Planned to Blocked");
  await key("Escape", 27);
  assert(await visible(TASK) && !await exists(panel), "Escape dismisses only the status panel");
  assert(await evaluate("document.activeElement === " + query(STATUS)));
  assert.equal(await value(STATUS), "planned");
  await key("Escape", 27);
  await gone(TASK);
  await navigate(url({ project, q: "Status", tproject: project, task }));
  await ready(TASK);
  await evaluate("window.taskBefore=" + query(TASK));
  await select(STATUS, "blocked");
  const [reasonBox, buttons] = await session.rects(panel + " label, " + panel + " .task-buttons");
  assert.equal(buttons.top - reasonBox.bottom, 8);
  assert.equal(await evaluate("getComputedStyle(" + query(panel) + ").padding"), "12px");
  assert.equal(await attr(panel + " textarea", "placeholder"), "What is it waiting for?");
  assert(await evaluate("window.taskBefore === " + query(TASK)));
  assert.equal(await exists(MODAL + " [data-form]"), false);
  assert(await evaluate(query(panel) + ".closest('.dlg-head')!==null"));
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
  assert.equal(await value(panel + " select"), "completed");
  await type(panel + " textarea", "The bearing arrived.");
  await write(project, "status", async () => {
    await named(panel, "Close task");
    await toast(task + " is now Closed.");
    await contains(TASK + " .dlg-sub", "Closed as completed");
  });

  await openTask(project, fixture.ids.BCN.root);
  await select(STATUS, "closed");
  await type(panel + " textarea", "Keep this refusal draft.");
  await named(panel, "Close task");
  await contains(panel + " .refusal", "Ori did not close " + fixture.ids.BCN.root + ".");
  await contains(panel + " .refusal", "open");
  assert(await exists(panel + " > div:first-child + .task-errors:has(.refusal) + label textarea"));
  const [refusal, label, reason, closed] = await session.rects(panel + " .refusal, " + panel + " > label, " + panel + " textarea");
  assert.equal(label.top - refusal.bottom, 8);
  assert.equal(closed.top - label.bottom, 8);
  const [labelStyle, labelGap] = await evaluate(`(() => {
    const label = ${query(panel + " > label")};
    const style = getComputedStyle(label);
    const range = document.createRange();
    range.selectNodeContents(label.firstChild);
    const gap = Math.round(${query(panel + " textarea")}.getBoundingClientRect().top - range.getBoundingClientRect().bottom);
    return [[style.display, style.rowGap], gap];
  })()`);
  assert.deepEqual(labelStyle, ["grid", "5px"]);
  assert(labelGap >= 4, "Grid label separates the label text from the textarea (gap " + labelGap + "px)");
  assert.deepEqual(await evaluate(`(() => {
    const style = getComputedStyle(${query(panel + " textarea")});
    return [style.marginTop, style.padding, style.display];
  })()`), ["0px", "7px 9px", "block"]);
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
    await key("Escape", 27);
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
  await session.secondaryDialogReturns(() => click(BODY + " .task-section-head button"), () => click(CLOSE));
  await click(CLOSE);
  await gone(MODAL);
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
  await ready(taskRow(task) + " .flowdot");
  assert.equal(await attr(taskRow(task) + " .flowdot", "title"), "Waiting for a reply");
  await contains(".project-flows " + row, "Waiting for a reply");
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
  assert.equal(await exists(ACTIONS + " button"), false, "Archived root task omits Actions when only the banner restores it");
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
  assert.equal(await text("#view .timeline-mini .timeline-target"), "Project files");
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
  await named(edit, "Use the saved version");
  await toast("Loaded the saved version. Your draft was discarded.");
  assert.equal(await value(title), "Saved overlapping title");
  assert.equal((await api("task_show", { project, task })).title, "Saved overlapping title");
  await type(title, "Keep my next edit");
  await api("task_update", { project, task, title: "Second competing title", author: AGENT });
  await submit("edit");
  await contains(edit + " .form-conflict", "Second competing title");
  await write(project, "updated", async () => {
    await named(edit, "Save mine over it");
    await toast("Saved over the newer version. Both versions are in history.");
    assert.equal((await api("task_show", { project, task })).title, "Keep my next edit");
  });

  await actions("Add a subtask");
  await type(field("subtask", "title"), "Subtask created in the portal");
  await write(project, "created", async () => {
    await submit("subtask");
    await contains(BODY, "Subtask created in the portal");
  }, ["desc"]);
  const registered = join(directory, "Registered from M4");
  await mkdir(registered);
  await navigate(base);
  await click('#sidebar button[aria-label="Register a project from the sidebar"]');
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
    ["task", "milestone", "pull_request", "sub_task", "defect", "backlog_item"]);
  assert.deepEqual(await evaluate(`[...${query(field("new-task", "status"))}.options].map(option=>option.value)`),
    ["planned", "in-progress", "blocked", "paused"]);
  assert(!(await exists(field("new-task", "type") + ' option[value="decision"]')));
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
  assert(await evaluate("document.activeElement.matches('#view h1')"));
  assert.equal(await evaluate("history.state.pushed ?? null"), null);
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
    assert(await evaluate("document.activeElement.matches('.form-mapping-foot .primary')"));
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
  await contains(ARTIFACT + " .dlg-sub", "Updated by " + before.author.agent);
  assert.equal(await attr(ARTIFACT + " .dlg-sub time", "datetime"), before.recorded_at);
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
  assert.equal(await value(statusPanel + " select"), "completed");
  assert.equal(await value(statusPanel + " textarea"), "");
  await write(project, "status", async () => {
    await named(statusPanel, "Close task");
    await toast(working + " is now Closed.");
    await contains(TASK + " .dlg-sub", "Closed as completed");
  }, ["reason"]);

  await openArchive();
  const archived = await write(project, "archive", async () => {
    await submit("archive");
    await toast(root + " archived as completed.");
    await contains(TASK + " .dlg-sub", "Archived as completed by You");
  }, ["reason"]);
  assert.equal(await attr(TASK + " .dlg-sub span:has(.actor) time:last-child", "datetime") !== null, true);
  assert.equal(await evaluate(`[...document.querySelectorAll(${js(TASK + " .dlg-sub time")})].at(-1).dateTime`),
    archived.find((event) => event.type === "archive").recorded_at);
  await navigate(url({ project, filter: "archived" }));
  await ready(taskRow(root));
  await click(taskRow(root) + " .disc");
  await ready(taskRow(working));
  await screen();
  await openTask(project, working);
  assert.equal(await attr(STATUS, "disabled"), "");
  assert(!(await exists(BODY + " textarea, " + BODY + " [data-unlink-panel]")));
  assert(!(await exists(TASK + " .task-archived button")), "Archived descendant banner has no Restore button");
  await click(ACTIONS + " button");
  assert.equal(await count(ACTIONS + " [role=menuitem]"), 1);
  await named(ACTIONS, "Open " + root + " to restore this branch", "[role=menuitem]");
  await ready(TASK + "[data-task=" + js(root) + "]");
  assert.equal(await text(TASK + " .task-archived button"), "Restore branch");
  assert.equal(await exists(ACTIONS + " button"), false, "Archived root task does not duplicate Restore branch in Actions");
  assert.equal(await exists(ACTIONS + " [role=menuitem]"), false, "Archived root task renders no Actions menu");
  await click(TASK + " .task-archived button");
  await firstFocus("restore", "reason");
  await contains(form("restore"), "and its 1 descendant");
  await contains(form("restore"), "In progress");
  await contains(form("restore"), "archived as completed");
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
  assert.equal(await exists(ACTIONS + " button"), false, "Archived root task does not duplicate Restore branch in Actions");
  await evaluate(query(TASK + " .task-archived button") + ".focus()");
  await key("Enter", 13);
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
      await contains(BODY + " .task-links", targets[i]);
      assert((await api("task_links", { project, task: source })).items.some((edge) =>
        edge.relation === relation && [edge.source, edge.target].includes(targets[i])));
    });
  }
  await navigate(url({ project, q: "Portal finding with links" }));
  await contains(taskRow(source) + " .tag", "Blocks " + targets[0]);
  await openTask(project, source);
  const remove = TASK + ' button[aria-label=' + js("Remove link blocks " + targets[0]) + "]";
  const link = TASK + " .task-links li:has(.task-relation):first-child";
  const [relationBox, peerBox, chipBox] = await session.rects(link + " > :is(.task-relation,.link-btn,.chip)");
  assert.equal(relationBox.width, 92);
  assert.equal(chipBox.left - peerBox.right, 10);
  assert.equal(await evaluate("getComputedStyle(" + query(link + " > .link-btn") + ").flexGrow"), "1");
  await click(remove);
  await contains(TASK + " [data-unlink-panel]", "Remove the link blocks " + targets[0]);
  assert.equal(await evaluate("innerWidth"), 1440);
  const confirm = TASK + " [data-unlink-panel]";
  await key("Escape", 27);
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
    await contains(fileRow("#view", file.name), file.task_id ? "On " + file.task_id : "Project file");
  }
  assert.equal(await attr(fileRow("#view", path.name) + " .file-info .id", "title"), linkedPath);
  assert(!(await exists('#view [data-component=file-list] input')), "Project Files is read-only");
  assert(await exists("#view .project-files.panel"));
  assert(!(await exists("#view .file-read-only")));
  if (width > 760) {
    const projectRow = fileRow("#view", stored.name);
    await click(projectRow + " summary");
    const revisions = await wait(async () => {
      const rows = await session.rects(projectRow + " .file-revision");
      return rows.length === 2 && rows;
    }, "Two project file revisions rendered");
    assert.equal(revisions[1].top - revisions[0].top, 18);
    await click(projectRow + " summary");
  }
  await screen();

  await openTask(project, stored.task, "files");
  assert(!(await exists(BODY + " input, " + BODY + " form")), "Task Files has no upload or link inputs");
  await contains(fileRow(BODY, path.name), "linked path");
  assert.equal(await attr(fileRow(BODY, path.name) + " .file-info .id", "title"), linkedPath);
  await contains(fileRow(BODY, linked.name), "Open link");
  const storedRow = fileRow(BODY, stored.name);
  await contains(BODY, "Files are read-only here.");
  await contains(storedRow, "2 revisions");
  const color = (selector) => evaluate("getComputedStyle(" + query(selector) + ").color");
  assert.equal(await color(fileRow(BODY, linked.name) + " .file-actions a"), await color("body"));
  assert.equal(await color(storedRow + " .file-actions a"), await color("body"));
  assert.equal(await count(storedRow + " .file-actions a"), 1);
  assert.equal(await text(storedRow + " .file-actions a"), "Download");
  const [name, downloadAction] = await session.rects(
    storedRow + " .file-name, " + storedRow + " .file-actions a");
  assert(downloadAction.left >= name.right &&
    downloadAction.top < name.bottom && downloadAction.bottom > name.top,
  "Download sits to the right of the file name");
  await click(storedRow + " summary");
  assert.equal(await wait(async () => await count(storedRow + " .file-revision") === 2, "Two revisions loaded"), true);
  assert.equal(await count(storedRow + " .file-revision time[datetime][title]"), 2);
  assert.match(await text(storedRow + " .file-revision code"), /^sha256 [a-f0-9]{12}…$/);
  await session.secondaryDialogReturns(() => click(storedRow + " .file-name"), () => click(CLOSE));
  assert(await evaluate("document.activeElement.matches('.file-name')"));
  await screen();

  for (const file of [stored, projectFile]) {
    const params = { project, tab: "files", tproject: project, artifact: file.name,
      ...(file.task === null ? {} : { atask: file.task }) };
    await navigate(url(params));
    await ready(ARTIFACT + "[data-artifact=" + js(file.name) + "]");
    assert.equal(await count(ARTIFACT + " .file-actions a"), 1);
    assert.equal(await text(ARTIFACT + " .file-actions a"), "Download");
    assert.equal(await text(TITLE), file.name);
    await contains(ARTIFACT, "Kind");
    await contains(ARTIFACT, "Size");
    assert(!(await text(ARTIFACT + " .file-facts")).includes("Location"));
    await contains(ARTIFACT, "Owner");
    await contains(ARTIFACT, file.task === null ? "Project files" : "On " + file.task);
    assert(!(await text(ARTIFACT)).includes("Current revision"), "Closed disclosure hides revision metadata");
    await click(ARTIFACT + " summary");
    const metadata = await api("artifact_show", { project, name: file.name, versions: true,
      ...(file.task === null ? {} : { task: file.task }) });
    await contains(ARTIFACT + " details[open]", "r" + metadata.revision);
    await contains(ARTIFACT + " details[open]", metadata.sha256);
    assert.deepEqual(await evaluate(`[...document.querySelectorAll(${js(ARTIFACT + " details tbody a")})]
      .map(e=>Object.fromEntries(new URL(e.href).searchParams))`),
    metadata.versions.map((version) => ({ project, name: file.name, revision: String(version.revision),
      ...(file.task === null ? {} : { task: file.task }) })), "Every revision has its own download URL");
    if (file.task === null) assert.equal((await route()).atask, undefined);
    await contains(ARTIFACT + " summary", "Revisions and checksums " + metadata.versions.length);
    const currentSize = ARTIFACT + " .dlg-body > .file-facts .file-size";
    assert.equal(await text(currentSize), metadata.size.toLocaleString("en-GB") + " B");
    assert.equal(await attr(currentSize, "title"), metadata.size.toLocaleString("en-GB") + " bytes");
    assert.equal(await attr(ARTIFACT + " .dlg-sub time", "datetime"), metadata.versions[0].recorded_at);
    await screen();
  }
}

async function previews() {
  const project = fixture.projects.BCN;
  const store = (name, bytes, revision) => api("artifact_add", { project, name, filename: name,
    bytes_base64: Buffer.from(bytes).toString("base64"), author: OWNER, if_revision: revision });
  const open = async name => {
    await navigate(url({ project, tab: "files", tproject: project, artifact: name }));
    await ready(ARTIFACT + "[data-artifact=" + js(name) + "] a[download]");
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
  await named(fileRow(BODY, path.name), "Copy path");
  assert.equal(await evaluate("navigator.clipboard.readText()"), linkedPath.location);
  await toast("Copied: " + linkedPath.location);
  await clipboardFailure(() => named(fileRow(BODY, path.name), "Copy path"), linkedPath.location);
  const artifact = await api("artifact_show", { project, name: stored.name, task: stored.task, versions: true });
  const destination = join(directory, "downloads");
  await mkdir(destination);
  await cdp("Browser.setDownloadBehavior", { behavior: "allow", downloadPath: destination });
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
  const anchor = fileRow(BODY, linked.name) + ' a[target="_blank"]';
  const target = await api("artifact_show", { project, task: linked.task, name: linked.name });
  assert.equal(await attr(anchor, "href"), target.url);
  assert.equal(await attr(anchor, "rel"), "noopener");
  const opened = await session.newTab(() => click(anchor));
  await opened.discard();

  await click(fileRow(BODY, stored.name) + " .file-name");
  await ready(ARTIFACT);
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
  await click(ARTIFACT + " .file-facts button");
  await ready(TASK);
  assert.equal((await route()).task, stored.task);
  assert.equal((await route()).artifact, undefined);
  await evaluate("history.back()");
  await ready(ARTIFACT);
  await evaluate("history.forward()");
  await ready(TASK);
  const projectFile = fixture.artifacts.project;
  await navigate(url({ project, tab: "files", tproject: project, artifact: projectFile.name }));
  await ready(ARTIFACT);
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
  await flow(root, "running", ["since", "rounds used, 1 in progress", "Finished passes", "round-1",
    "1 pass in progress on tasks below this one"]);
  assert(await evaluate(`getComputedStyle(${query(BODY + " .meter .open")}).backgroundImage.includes("repeating-linear-gradient")`),
    "The in-progress budget segment is hatched");
  assert(parseFloat(await evaluate(`getComputedStyle(${query(BODY + " .meter .open")}).width`)) > 0);
  assert.equal(await count(BODY + " .task-flow-head time[datetime][title]"), 1);
  const finished = BODY + ' .task-passes li:has(.id)';
  const firstPass = finished + ":first-child";
  await contains(firstPass, "Review sequence 3.");
  await contains(firstPass + " .task-pass-detail", "Sequence 3 accepted.");
  await contains(firstPass + " .task-pass-detail", "harbour-reviewer");
  assert.equal(await count(firstPass + " time[datetime][title]"), 1);
  await flow(pass_child, "running", ["Passes here count against the budget of " + root, "Passes in progress", open_pass]);
  await click(BODY + " button");
  await ready(TASK + "[data-tab=flow][data-task=" + js(root) + "]");
  await flow(wait_child, "waiting", [wait_key, "Harbour master confirms the characteristic."]);
  await flow(paused, "paused", ["Handoff", "Pier sections 1-4 surveyed."]);
  await flow(closed_flow, "closed", ["Outcome", "Fog signal tested and accepted.", "Last handoff"]);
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
  await key("Escape", 27);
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
  await session.secondaryDialogReturns(() => actions("Edit fields"), () => click(CLOSE));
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

let failure;
try {
  seeded = await startFixture(ori, directory, []);
  fixture = seeded.fixture;
  base = "http://127.0.0.1:" + fixture.port + "/";
  api = adminApi(fixture.port);
  await session.start();
  await cdp("Browser.grantPermissions", { origin: new URL(base).origin, permissions: ["clipboardReadWrite", "clipboardSanitizedWrite"] });
  await forEachLayout(async (layout) => {
    await workAndDecisions(layout);
    await noteAndLogViews();
    await fileViews(layout);
    await flowViews();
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
  await moveAndArchive();
  await links();
  await fileActions();
  await histories();
  await historyDuringOpen();
  await boundedDetail();
  await markdownAndLoading();
  await previews();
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
