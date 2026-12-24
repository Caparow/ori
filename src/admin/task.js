// Task dialog, including the Work, Decisions, Files, Log, Flow and Timeline tabs.
import { arrangeChildren, statusOptions, factsGrid, tabVisibility, childProgress, actor, ancestorPath, budgetMeter, dialogHead, flowStateWord, disclosure, el, flowPill, fullBudgetText, ico, menu, renderMarkdown, needsInput,
  operationError, plural, severityTag, statusChip, tabs, time, waitLabel, WORK_TAB, zoneLabel } from "/admin/dom.js";
import { decisionCard, decisionDetail, decisionInspector, keepCards } from "/admin/decision.js";
import { composer, linkSection, readLinks } from "/admin/forms.js";
import { fileList } from "/admin/files.js";
import { eventTypes, timelinePanel } from "/admin/timeline.js";

export const TASK_TABS = Object.freeze(["work", "decisions", "files", "log", "flow", "timeline"]);
const LABELS = Object.freeze({ work: "Work", decisions: "Decisions", files: "Files", log: "Log", flow: "Flow", timeline: "Timeline" });
const FLOW_PHASES = Object.freeze({ flow_start: "Started", flow_resume: "Resumed",
  flow_budget_adopt: "Budget", flow_retired: "Retired", flow_pass_reserve: "Pass", flow_pass_finish: "Finished" });
const FLOW_PHASE_STATES = Object.freeze({ flow_pause: "paused", flow_await: "waiting", flow_close: "closed" });
/** The one wording of each task action: the actions menu, the key list and the forms read it. */
export const TASK_ACTIONS = Object.freeze({
  s: "Change status", e: "Edit fields", c: "Add note", L: "Append log", n: "Add a subtask", l: "Link to another task",
  u: "Remove a link…", m: "Move to another parent or project", x: "Archive branch", w: "Write an answer",
  reopen: "Reopen decision", restore: "Restore branch",
});
const TASK_SHOW = "task_show";
const TASK_HISTORY = "task_history";
const TASK_DECISIONS = "task_decisions";
const TASK_UPDATE = "task_update";
const TIMELINE = "timeline";
const DEFAULT_DISPOSITION = "completed";
const NOTES_PER_PAGE = 5;
const LOG_PER_PAGE = 25;
const MAX_ACTIVITY_RETRIES = 1;
const WORK_DECISIONS_LIMIT = 5;
const NOTE = "note";
const LOG = "log";
const DECISIONS_TAB = "decisions";
const FILES_TAB = "files";
const FLOW_TAB = "flow";
const ARCHIVE = "archive";
const CLOSED = "closed";
const DECISION = "decision";
function button(label, onClick, className) {
  return el("button", { type: "button", class: className, onClick }, label);
}

function stamp(ui, value) {
  return value ? time(value, ui.clock, { format: "relative" }) : null;
}

function refreshSection(container, nodes) {
  const doc = container.ownerDocument;
  const focused = container.contains(doc.activeElement);
  arrangeChildren(container, nodes);
  if (focused && !container.contains(doc.activeElement)) {
    const target = container.querySelector("h3") ?? container;
    target.tabIndex = -1;
    target.focus();
  }
}

function section(heading, sub, ...children) {
  return el("section", { class: "task-section" }, el("h3", {}, heading, sub === null ? null : el("small", {}, sub)), children);
}

function historyLabel(vocabulary, type, event) {
  switch (event.type) {
    case ARCHIVE:
    case "branch_archive":
      return event.disposition ? "Archived as " + event.disposition : "Archived";
    case "reopen":
    case "branch_reopen":
      return "Restored";
    case "task_answer":
      return "Answer recorded";
    case "task_reopen":
      return "Decision reopened";
  }
  const { previous_status: from, new_status: to } = event;
  if (from && to && from !== to) {
    return [statusChip(vocabulary, { type, status: from }, { fit: true }),
      el("span", { class: "faint", "aria-hidden": "true" }, "→"), el("span", { class: "sr" }, " to "),
      statusChip(vocabulary, { type, status: to }, { fit: true })];
  }
  const disposition = event.disposition ?? event.patch?.disposition;
  if (disposition) return "Disposition set to " + disposition;
  if (event.patch?.disposition === null) return "Disposition cleared";
  return null;
}

function facts(entries) {
  return el("dl", { class: "task-facts" },
    entries.filter(([, value]) => Boolean(value)).map(([key, value]) => [el("dt", {}, key), el("dd", {}, value)]));
}

async function readList(ui, operation, args) {
  const items = [];
  let cursor = null;
  do {
    const page = await ui.api.call(operation, { ...args, ...(cursor === null ? {} : { cursor }) });
    items.push(...page.items);
    cursor = page.next_cursor;
  } while (cursor !== null);
  return items;
}

async function readText(ui, scope, cursor) {
  let text = "";
  do {
    const page = await ui.api.call("task_read", { ...scope, cursor });
    if (typeof page.text !== "string" || page.next_cursor === cursor) throw new Error("Invalid task_read continuation");
    text += page.text;
    cursor = page.next_cursor;
  } while (cursor !== null);
  return text;
}

async function completeFields(ui, scope, record, fields) {
  for (const part of record.continuations ?? []) {
    if (!fields.includes(part.field)) continue;
    const path = part.field.slice(1).split("/");
    const key = path.pop();
    const owner = path.reduce((value, name) => value[name], record);
    const text = await readText(ui, scope, part.cursor);
    owner[key] = part.encoding === "json" ? JSON.parse(text) : owner[key] + text;
  }
}

function expandable(ui, scope, text, cursor, decode, label) {
  const content = el("div", { tabindex: "-1" }, renderMarkdown(text));
  if (cursor === null) return content;
  const more = button(label, async () => {
    more.disabled = true;
    message.replaceChildren();
    try {
      const full = await readText(ui, scope, cursor);
      content.replaceChildren(renderMarkdown(decode(full)));
      more.remove();
      content.focus();
    } catch (error) {
      if (!ui.api.isError(error, null)) throw error;
      message.replaceChildren(operationError("Ori did not read the full text.", error));
      more.disabled = false;
    }
  }, "link-btn");
  more.dataset.focus = label;
  const message = el("span", {});
  content.append("… ", more, message);
  return content;
}

async function readActivities(ui, scope, event, pages) {
  const items = [];
  let cursor = null;
  for (let i = 0; i < pages; i += 1) {
    const page = await ui.api.call(TIMELINE, { ...scope, event: [event], limit: event === LOG ? LOG_PER_PAGE : NOTES_PER_PAGE,
      ...(cursor === null ? {} : { cursor }) });
    items.push(...page.items);
    cursor = page.next_cursor;
    if (cursor === null) break;
  }
  return { items, cursor };
}

function statusPanel(ui, scope, initial) {
  let current = initial;
  let locked = false;
  const status = el("select", { "aria-label": "Status", name: "status", class: "ctrl-select", "data-write": true },
    statusOptions(ui.vocabulary).map(([value, label]) => el("option", { value, "aria-label": label }, ui.vocabulary.statusGlyphs[value] + " " + label)));
  const disposition = el("select", { "aria-label": "Closed as", name: "disposition", class: "ctrl-select" },
    ui.vocabulary.closeDispositions.map((value) => el("option", { value }, "as " + value)));
  const reason = el("textarea", { name: "reason", rows: 1, "aria-label": "Reason for change (recorded in history and shown in queues)" });
  const submit = el("button", { type: "submit", class: "btn you", "data-write": true });
  const panel = composer(ui, TASK_UPDATE, "Ori did not change the status of " + scope.task + ".", () => {
    ui.toast(scope.task + " is now " + ui.vocabulary.status[status.value] + ".");
    reset();
  });
  function reset() {
    reason.value = "";
    panel.form.querySelector(".task-errors").replaceChildren();
    status.value = current.status;
    disposition.value = current.disposition ?? DEFAULT_DISPOSITION;
    update();
    status.focus();
  }
  const cancel = button("Cancel", () => { panel.draft.discard(); reset(); }, "btn");
  const change = el("span", { class: "sr" });
  panel.form.classList.add("task-status");
  panel.form.append(el("label", {}, "Status ", status), disposition, change, reason,
    el("div", { class: "task-buttons" }, cancel, submit));
  function update() {
    const closing = status.value === CLOSED;
    const changed = status.value !== current.status || closing && disposition.value !== (current.disposition ?? DEFAULT_DISPOSITION);
    const editing = changed || reason.value !== "";
    panel.form.toggleAttribute("data-status-panel", editing);
    cancel.toggleAttribute("data-panel-cancel", editing);
    cancel.hidden = !editing;
    disposition.hidden = !closing;
    reason.placeholder = status.value === "blocked" ? "What is it waiting for?" : "Reason for change (optional)";
    change.textContent = "Change status from " + ui.vocabulary.status[current.status] + " to " +
      ui.vocabulary.status[status.value] + (closing ? ". Closed as " + disposition.value : "");
    submit.disabled = locked || !changed;
    submit.textContent = changed ? closing ? "Close task" : "Change status" : "Update";
  }
  panel.form.addEventListener("input", update);
  panel.form.addEventListener("change", update);
  panel.connect(submit, () => {
    const why = reason.value.trim();
    return submit.disabled ? null : { ...scope, status: status.value, ...(why ? { reason: why } : {}),
      ...(disposition.hidden ? {} : { disposition: disposition.value }) };
  });
  return { form: panel.form, paint(task, readOnly) {
    current = task;
    panel.form.hidden = readOnly && !ui.drafts.dirty(panel.form);
    locked = readOnly;
    status.disabled = readOnly;
    if (!ui.drafts.dirty(panel.form)) {
      status.value = task.status;
      disposition.value = task.disposition ?? DEFAULT_DISPOSITION;
    }
    update();
  } };
}

function textComposer(ui, scope, kind, files) {
  const log = kind === LOG;
  const toast = log ? "Log entry appended." : "Note added.";
  const input = el("textarea", { name: "text", rows: 1, required: true, "data-write": true,
    placeholder: log ? "Log progress on " + scope.task : "Add a note",
    "aria-label": log ? "Log entry" : "Note" });
  const picker = el("select", { name: "artifact", class: "ctrl-select" });
  const pinField = el("label", { class: "task-pin", hidden: true }, "Evidence for this entry", picker);
  const pin = button("Pin a file", () => {
    pinField.hidden = !pinField.hidden;
    pin.setAttribute("aria-expanded", String(!pinField.hidden));
    if (!pinField.hidden) picker.focus();
  }, "btn small");
  pin.setAttribute("aria-expanded", "false");
  const append = composer(ui, log ? "task_log" : "task_note", "Ori did not add the " + (log ? "log entry." : "note."), () => {
    input.value = "";
    input.classList.remove("multiline");
    pinField.hidden = true;
    pin.setAttribute("aria-expanded", "false");
    ui.toast(toast);
  });
  const submit = el("button", { type: "submit", class: "btn you", "data-write": true }, log ? "Append" : "Add note");
  input.addEventListener("keydown", (event) => {
    if (event.key !== "Enter" || event.isComposing || event.shiftKey || event.ctrlKey || event.metaKey || event.altKey) return;
    event.preventDefault();
    if (!event.repeat && input.value.trim()) append.form.requestSubmit();
  });
  input.addEventListener("input", () => input.classList.toggle("multiline", input.value.includes("\n")));
  append.form.append(el("div", { class: "task-composer" }, input, submit));
  if (log) append.form.append(pin, pinField);
  let candidates;
  function setFiles(items) {
    const selected = candidates?.[Number(picker.value)];
    candidates = items;
    picker.replaceChildren(...items.map((item, i) => el("option", { value: i }, item.name +
      (items.filter((file) => file.name === item.name).length > 1 ? " · " + item.task_id : ""))));
    const index = selected === undefined ? 0 :
      items.findIndex((item) => item.name === selected.name && item.task_id === selected.task_id && item.revision === selected.revision);
    picker.value = String(index);
    pin.disabled = !items.length;
    pin.title = items.length ? "" : "No files in this branch to pin";
  }
  setFiles(files);
  append.connect(submit, () => {
    const text = input.value.trim();
    if (!text) return null;
    const file = pinField.hidden ? undefined : candidates[Number(picker.value)];
    return { ...scope, text, ...(file === undefined ? {} :
      { artifact: file.name, artifact_owner: file.task_id, artifact_revision: file.revision }) };
  });
  return { ...append, setFiles };
}

function activity(ui, scope, kind, initial, total) {
  const log = kind === LOG;
  const root = el("div", { class: log ? "task-log-entries panel" : "task-notes" });
  const list = el("ul", {});
  const footer = el("div", { class: "task-load-older" });
  root.append(list, footer);
  let entries = new Map();
  let snapshot = initial;
  let pages = 1;
  function paint(page) {
    snapshot = page;
    const rows = page.items.map((item) => {
      if (entries.has(item.event_id)) return entries.get(item.event_id);
      const at = item.recorded_at ?? item.recorded_date;
      const text = expandable(ui, scope, item.text, item.cursor ?? null, (json) => JSON.parse(json).text,
        "Read the whole entry");
      const by = el("div", { class: "task-activity-by" }, actor(item.author), " ",
        log && at !== undefined ? time(at, ui.clock, { format: "day" }) : stamp(ui, at));
      const pin = item.artifact;
      const content = el("div", {}, by, el("div", { class: "task-prose" }, text),
        pin ? el("div", { class: "task-evidence muted" }, "Evidence ",
          el("button", { type: "button", class: "link-btn", title: "Pinned at revision " + pin.revision,
            onClick: () => ui.dialogs.openArtifact({ project: scope.project, task: pin.task_id ?? null, name: pin.name }) },
          pin.name)) : null);
      return log ? el("li", { "data-log": "", "data-author": item.author?.kind === "agent" ? "agent" : "owner" }, item.recorded_at ? time(item.recorded_at, ui.clock, { format: "clock" }) : "—",
        el("span", { "aria-hidden": "true", class: "task-log-glyph" }, ico("tlLog")), content) :
        el("li", { "data-note": "" }, content);
    });
    entries = new Map(page.items.map((item, i) => [item.event_id, rows[i]]));
    refreshSection(list, rows);
    const remaining = Math.max(1, total() - rows.length);
    const more = button(log ? "Load older entries" : "Show " + remaining + " older " + plural(remaining, "note", "notes"),
      loadOlder, log ? "btn small" : "link-btn");
    more.dataset.focus = "older:" + kind;
    refreshSection(footer, page.cursor !== null ? [more] :
      rows.length ? [] : [el("p", { class: "muted" }, log ? "No log entries yet." : "No notes yet.")]);
  }
  function refuse(error) {
    root.querySelector(".task-load-older button")?.after(
      operationError("Ori did not load older " + (log ? "entries." : "notes."), error));
  }
  async function loadOlder(event) {
    const control = event.currentTarget;
    root.querySelector(".task-load-older .refusal")?.remove();
    control.disabled = true;
    let before = snapshot;
    const requestedPages = pages + 1;
    try {
      let page;
      try {
        const next = await ui.api.call(TIMELINE, { ...scope, event: [kind], limit: log ? LOG_PER_PAGE : NOTES_PER_PAGE, cursor: before.cursor });
        page = { items: [...before.items, ...next.items], cursor: next.next_cursor };
      } catch (error) {
        if (!ui.api.isError(error, "cursor_stale")) throw error;
        page = await readActivities(ui, scope, kind, requestedPages);
      }
      let retries = 0;
      while (snapshot !== before && root.isConnected && pages < requestedPages) {
        if (retries === MAX_ACTIVITY_RETRIES) return refuse({
          code: "cursor_stale", message: "The task changed during loading.", fix: "Try again.",
        });
        retries += 1;
        before = snapshot;
        page = await readActivities(ui, scope, kind, requestedPages);
      }
      if (!root.isConnected || pages >= requestedPages) return;
      pages = requestedPages;
      paint(page);
      root.querySelector(".task-load-older button")?.focus();
    } catch (error) {
      if (!ui.api.isError(error, null)) throw error;
      if (!root.isConnected || pages >= requestedPages) return;
      refuse(error);
    } finally {
      control.disabled = false;
    }
  }
  paint(initial);
  return { root, paint, pages: () => pages };
}

function flowContent(ui, snapshot, openTask) {
  const { task, flow, events } = snapshot;
  const own = task.parent === null;
  const budget = flow.budget;
  const open = flow.open_passes;
  const elsewhere = own && budget !== null ? budget.open - open.length : 0;
  const bar = budget !== null && budget.cap > 0 ? budgetMeter(budget, ui.clock, { size: "full" }) : null;
  if (bar) {
    bar.meter.style.setProperty("--blocks", Math.min(budget.cap, 12));
    bar.meter.dataset.state = flow.state;
  }
  function step(event) {
    const live = event.type === "flow_pass_reserve" && open.some((pass) => pass.key === event.key && pass.round === event.round);
    const waiting = event.type === "flow_await" && flow.wait !== null && event.wait_key === flow.wait.key &&
      event === events.find((entry) => entry.type === "flow_await");
    const title = event.assignment || event.reason || event.checkpoint || event.outcome || ui.vocabulary.events[event.type];
    const detail = event.type === "flow_pass_finish" ? event.outcome : event.result || event.next;
    return el("li", { class: "flow-step", "data-live": live, "data-wait": waiting, "data-phase": event.type },
      el("span", { class: "flow-stamp" }, event.round ? "R" + event.round : null,
        event.recorded_at ? time(event.recorded_at, ui.clock, { format: "clock" }) : null),
      el("span", { class: "flow-spine", "aria-hidden": "true" }),
      el("div", {}, el("div", { class: "flow-line" },
        el("span", { class: "flow-phase" }, live ? "Live" : FLOW_PHASES[event.type] ?? ui.vocabulary.flows[FLOW_PHASE_STATES[event.type]]),
        el("b", {}, title), el("span", { class: "id" }, event.key ?? event.wait_key)),
      detail && detail !== title ? el("div", { class: "flow-quote" }, renderMarkdown(detail)) : null,
      el("div", { class: "task-pass-detail" }, actor(event.author), " ", stamp(ui, event.recorded_at))));
  }
  return el("div", { class: "task-flow" },
    el("div", { class: "panel flow-summary" },
      el("div", { class: "task-flow-head" }, flowPill(ui.vocabulary.flows, flow), el("span", { class: "id", "data-revision": flow.revision }, "r" + flow.revision),
        flow.since ? el("span", { class: "faint" }, "since ", stamp(ui, flow.since)) : null,
        bar?.meter ? el("div", { class: "flow-limit" }, bar.meter) : null),
      flow.state === CLOSED ? section("Final outcome", null, renderMarkdown(flow.outcome)) :
        el("div", { class: "flow-handoff" }, section("Latest checkpoint", null, renderMarkdown(flow.checkpoint || "No checkpoint.")),
          section("Next handoff", null, renderMarkdown(flow.next || "No handoff recorded.")))),
    budget === null ? own ? el("p", { class: "muted" }, "No budget is set on this flow.") : null :
      el("p", { class: "flow-budget muted" }, own ? "Shared branch budget · " :
        ["Passes here count against the budget of ", el("button", { type: "button", class: "link-btn", "data-focus": "budget:" + task.root.id,
          onClick: () => openTask(task.root.id, FLOW_TAB) }, task.root.id + " " + task.root.title), ". "],
      bar?.text ?? fullBudgetText(budget, ui.clock)),
    flow.wait === null ? null : el("div", { class: "task-flow-wait" },
      el("b", {}, waitLabel(flow.wait, true)), el("p", {}, flow.wait.reason)),
    elsewhere > 0 ? el("p", { class: "muted" }, elsewhere, plural(elsewhere, " pass", " passes"),
      " in progress on tasks below this one ", plural(elsewhere, "counts", "count"),
      " against the budget. Open those tasks to see them.") : null,
    el("section", { class: "task-section" },
      el("div", { class: "task-section-head" }, el("h3", {}, "Flow timeline", el("small", {}, events.length, plural(events.length, " step", " steps"))),
        el("span", { class: "id" }, open.length, plural(open.length, " open pass", " open passes"))),
      el("ol", { class: "flow-history panel" }, [...events].reverse().map(step))),
    el("p", { class: "task-read-only muted" },
      "Flows are read-only in the portal. Agents start, pause, resume and close them over MCP or the CLI."));
}

async function readTask(ui, scope, task, notePages, logPages) {
  const project = scope.project;
  const [head, questions, openQuestions, files, flow, children, edges, statusHistory, notes, log] = await Promise.all([
    task.historical && task.parent !== null ? ui.api.call(TASK_SHOW, { project, task: task.root.id }) : task,
    readList(ui, TASK_DECISIONS, { ...scope, state: "any" }),
    readList(ui, TASK_DECISIONS, { ...scope, state: "open" }),
    readList(ui, "artifact_list", scope),
    ui.api.call("flow_status", scope),
    task.counts.children ? readList(ui, "task_list", { project, parent: scope.task, children: true, view: "all" }) : [],
    task.counts.links ? readLinks(ui, scope) : [],
    ui.api.call(TASK_HISTORY, scope),
    task.counts.notes ? readActivities(ui, scope, NOTE, notePages) : { items: [], cursor: null },
    task.counts.logs ? readActivities(ui, scope, LOG, logPages) : { items: [], cursor: null },
  ]);
  if (task.type === DECISION) {
    const { row } = await decisionDetail(ui, { project, id: scope.task }, task, questions.find((entry) => entry.id === scope.task));
    const index = questions.findIndex((entry) => entry.id === scope.task);
    if (index < 0) throw ui.api.notFound("No decision " + scope.task);
    questions.splice(index, 1);
    questions.unshift(row);
  }
  await completeFields(ui, scope, task, ["/title", "/next", "/acceptance", "/requirements", "/assignee", "/pr_url", "/evidence", "/root/title"]);
  await completeFields(ui, scope, flow, ["/wait/key", "/wait/reason", "/checkpoint", "/next", "/outcome", "/open_passes"]);
  const [archived, events] = await Promise.all([
    task.archived && task.parent === null
      ? ui.api.call(TIMELINE, { ...scope, event: [ARCHIVE], limit: 1 }).then((page) => page.items[0]) : null,
    flow.state === "absent" ? [] : readList(ui, TIMELINE, { ...scope, event: eventTypes(ui, new Set(["flow"])) }),
  ]);
  for (const event of events) {
    if (event.truncated) Object.assign(event, JSON.parse(await readText(ui, scope, event.cursor)));
  }
  return { task, readOnly: head.archived, questions, openQuestions, files, flow, children, edges, statusHistory: statusHistory.events,
    notes, log, archived, events };
}

export async function openTaskDialog(ui, host, ref, isActive = () => true) {
  const scope = { project: ref.project, task: ref.id };
  const initial = await ui.api.call(TASK_SHOW, scope);
  const decision = ref.kind === DECISION;
  if (decision && initial.type !== DECISION) throw ui.api.notFound("No decision " + ref.id);
  if (!decision && initial.type === DECISION) {
    if (isActive()) {
      const route = ui.router.route();
      ui.router.go({ ...route, dialog: Object.freeze({ kind: DECISION, project: ref.project, id: ref.id, tab: ref.tab }) }, { replace: true });
    }
    return null;
  }
  const load = (task, notePages, logPages) => readTask(ui, scope, { ...task, root: { ...task.root } }, notePages, logPages);
  let snapshot = await load(initial, 1, 1);
  const openTask = (id, tab) => ui.dialogs.openTask({ project: ref.project, id }, tab);
  const formContext = Object.freeze({ ...scope, path: null });
  const close = () => ui.dialogs.close();
  const root = el("div", { "data-dialog": ref.kind, [decision ? "data-decision" : "data-task"]: ref.id,
    class: "dlg-frame task-dialog" + (decision ? " decision-dialog" : "") });
  const head = dialogHead(snapshot.task.title, null, close, { focusTitle: true });
  const path = el("div", { class: "task-path" });
  const controls = el("div", { class: "dlg-title-controls" + (decision ? " decision-bar" : "") });
  const visibility = tabVisibility();
  const actions = el("div", { class: "task-actions" });
  const archived = el("div", {});
  const deferred = el("div", {});
  const bar = el("div", { class: "task-tabs" });
  const body = el("div", { class: "dlg-body", role: "tabpanel" });
  const zone = zoneLabel(ui.clock);
  const title = head.querySelector("h2");
  const closeButton = head.querySelector(".close-x");
  const identity = el("div", { class: "task-identity" }, path, title);
  head.querySelector(".dlg-title").replaceChildren(identity, controls, closeButton);
  const question = () => snapshot.questions[0];
  const inspector = decision ? decisionInspector(ui, question(), (row) => {
    snapshot.questions[0] = row;
    paintHead();
  }) : null;
  if (decision) head.append(inspector.error);
  head.append(deferred);
  root.append(head, bar, body);
  const draftsByTab = new Map();
  const held = el("div", { hidden: true });
  root.append(held);
  let selected = null;
  let requested = ref.tab;
  let descriptionExpanded = false;
  let active = null;
  let menuState = null;
  let shortcuts = new Map();

  const times = new root.ownerDocument.defaultView.MutationObserver(() => {
    const visible = [...body.querySelectorAll("time")].some((item) => item.checkVisibility());
    if (zone.hidden === visible) zone.hidden = !visible;
  });
  times.observe(body, { childList: true, subtree: true, attributes: true, attributeFilter: ["open", "hidden"] });

  const choose = (key) => {
    if (key === selected) return;
    const route = ui.router.route();
    ui.router.go({ ...route, dialog: { ...route.dialog, tab: key } }, { replace: false });
  };

  function paintHead() {
    const { task, readOnly } = snapshot;
    title.textContent = task.title;
    const project = el("a", { "data-focus": "project:" + ref.project, href: ui.router.href({ view: "project", project: ref.project, tab: "tasks", filters: {},
      dialog: null, form: null, search: null }) }, ui.projects.name(ref.project));
    refreshSection(path, [decision && !task.ancestors.length
      ? el("span", { class: "decision-breadcrumb" }, project, " / Project decisions") : project,
    ...task.ancestors.length ? [
      el("span", { class: "faint" }, "/"),
      ancestorPath(task.ancestors.map(({ id }) => ({ id, title: id })), task.ancestors_omitted, (item) => openTask(item.id)),
    ] : [], el("span", { class: "faint" }, "/"), el("span", { class: "id" }, ref.id),
    statusChip(ui.vocabulary, decision ? { ...task, resolution: question().resolution } : task, { fit: true }), ...task.needs_input ? [needsInput()] : [], zone]);
    const archiveEvent = snapshot.archived;
    const archivedFocused = archived.contains(root.ownerDocument.activeElement);
    const actionsFocused = controls.contains(root.ownerDocument.activeElement);
    const actionKey = root.ownerDocument.activeElement.dataset.action;
    archived.replaceChildren(...readOnly ? [el("div", { class: "task-archived" },
      el("span", {}, archiveEvent ? ["Archived as ", archiveEvent.disposition, " by ",
        actor(archiveEvent.author), " ", stamp(ui, archiveEvent.recorded_at), ". "] : null,
      "This branch is archived, so it is read-only.",
      task.parent === null ? null : [" Restore ", button(task.root.id, () => openTask(task.root.id), "link-btn"), " to change it."]),
      !decision && task.parent === null ? el("button", { type: "button", class: "btn small", "data-write": true, onClick: () => shortcuts.get("R")() }, "Restore branch") : null)] : []);
    const answered = decision && question().resolution === "answered";
    const state = JSON.stringify([readOnly, task.parent, task.root.id, Boolean(snapshot.edges.length), answered]);
    if (menuState !== state) {
      menuState = state;
      const trigger = el("button", { class: "btn", type: "button", "data-write": true, "data-focus": "task-actions", title: "Actions (a)" }, "Actions");
      const item = (key, label, select, disabled = null) => ({
        key, label, disabled, select, onSelect() { trigger.focus(); select(); },
      });
      const form = (key, label, kind, disabled) => item(key, label, () => ui.dialogs.openForm(kind, formContext), disabled);
      const focusWriter = (tab) => {
        choose(tab);
        body.querySelector('textarea[name="text"]').focus();
      };
      const reason = readOnly ? "Archived branch is read-only" : null;
      const entries = readOnly && !decision ? (
        task.parent === null ? [form("R", TASK_ACTIONS.restore, "restore", null)] :
          [item(null, "Open " + task.root.id + " to restore this branch", () => openTask(task.root.id))]
      ) : [
        ...decision ? [
          answered ? item("R", TASK_ACTIONS.reopen, () => inspector.reopen(), reason)
            : item("w", TASK_ACTIONS.w, () => { choose(WORK_TAB); inspector.write(); }, reason),
        ] : [item("s", TASK_ACTIONS.s, () => { choose(WORK_TAB); body.querySelector("select[name=status]").focus(); })],
        item("c", TASK_ACTIONS.c, () => focusWriter(WORK_TAB), reason),
        ...task.parent === null ? [item("L", TASK_ACTIONS.L, () => focusWriter(LOG), reason)] : [],
        form("e", decision ? "Edit question & options" : TASK_ACTIONS.e, "edit", reason ?? (answered ? "Reopen the decision before editing" : null)),
        form("n", TASK_ACTIONS.n, "subtask", reason), form("l", TASK_ACTIONS.l, "link", reason),
        ...snapshot.edges.length ? [form("u", TASK_ACTIONS.u, "unlink", reason)] : [],
        form("m", TASK_ACTIONS.m, "move", reason),
        ...decision ? [] : [form("x", TASK_ACTIONS.x, ARCHIVE, task.parent === null ? null : "Only top-level tasks can be archived")],
      ];
      const direct = { e: "Edit", m: "Move", x: "Archive", R: decision ? "Reopen" : "Restore" };
      const enabled = entries.filter((entry) => entry.key && !entry.disabled);
      shortcuts = new Map(enabled.map((entry) => [entry.key, entry.onSelect]));
      shortcuts.set("a", () => trigger.click());
      const buttons = enabled.filter((entry) => direct[entry.key]).map(({ key, label, select }) => el("button", {
        type: "button", class: key === "x" ? "btn danger" : key === "R" ? "btn you" : "btn", "data-write": true,
        title: label + " (" + key + ")", "data-action": key,
        onClick: select,
      }, direct[key]));
      actions.replaceChildren(menu(trigger, entries, "Actions · " + ref.id + " (" + ui.projects.name(ref.project) + ")", () => snapshot.task.title));
      controls.replaceChildren(...buttons, actions);
      if (actionsFocused) (buttons.find((node) => node.dataset.action === actionKey) ?? trigger).focus();
    }
    if (archivedFocused) (archived.querySelector("button") ?? actions.querySelector('[data-focus="task-actions"]')).focus();
  }

  function makeWork() {
    const main = el("div", {});
    const rail = el("div", {});
    const fields = el("div", {});
    const details = el("div", {});
    const status = decision ? null : statusPanel(ui, scope, snapshot.task);
    const notes = activity(ui, scope, NOTE, snapshot.notes, () => snapshot.task.counts.notes);
    const noteCount = el("small", {});
    const writeNote = textComposer(ui, scope, NOTE, []);
    const links = linkSection(ui, ref, el("button", { type: "button", class: "link-btn", "data-write": true, onClick: () => ui.dialogs.openForm("link", formContext) }, ico("plus"), "Link"));
    const children = el("div", {});
    const grid = el("div", { class: "task-work" });
    const noteSection = el("section", { class: "task-section" }, el("h3", {}, "Notes", noteCount),
      snapshot.readOnly ? null : writeNote.form, notes.root);
    const revision = el("span", {});
    const technical = el("div", { class: "task-technical" }, disclosure("Technical details", facts([
      ["Revision", revision], ["Project path", el("code", {}, ref.project)],
      ["MCP", el("code", {}, "task_show " + JSON.stringify({ task: ref.id }))],
    ])));
    const previews = disclosure("Open decisions, history and technical details", rail);
    const branch = decision ? branchDecisions() : null;
    main.append(archived, ...decision ? [inspector.el, branch.el] : [details, status.form, fields], children, links.root, noteSection);
    grid.append(main, decision ? inspector.history : previews);

    function paintTask({ task, readOnly }) {
      const desc = descriptionExpanded ? null : task.continuations.find((part) => part.field === "/desc");
      status.paint(task, readOnly);
      refreshSection(details, [factsGrid([
        ["Type", ui.vocabulary.kinds[task.type]], ["Assignee", task.assignee || "Unassigned"],
        ["Revision", el("span", { class: "id", "data-revision": task.revision }, "r" + task.revision)],
        ["Created by", [actor(task.author), " ", stamp(ui, task.created_at)]],
        ["Position", task.position], ["Git revision", task.working_revision],
        ["Severity", task.severity && severityTag(task.severity, task.severity)],
        ["Blocking", task.blocking ? "Yes, blocks completion of its parent" : null],
        ["Disposition", task.disposition && "Closed as " + task.disposition],
        ["Pull request", task.pr_url && (/^https?:/i.test(task.pr_url) ?
          el("a", { class: "link-btn", "data-focus": "pr:" + task.pr_url, href: task.pr_url, target: "_blank", rel: "noopener" }, task.pr_url) : task.pr_url)],
      ])]);
      const sections = [
        task.next ? el("div", { class: "task-next" }, el("b", {}, "Next step: "), task.next) : null,
        section("Description", null, el("div", { class: "task-prose" }, task.desc ?
          expandable(ui, scope, task.desc, desc?.cursor ?? null, (extra) => {
            if (snapshot.task === task) descriptionExpanded = true;
            return desc.encoding === "json" ? JSON.parse(extra) : task.desc + extra;
          }, "Show the full description") : el("span", { class: "muted" }, "No description."))),
        task.requirements?.length ? section("Requirements", task.requirements.length + ", in order",
          el("ol", { class: "task-requirements" }, task.requirements.map((entry) => el("li", {}, entry)))) : null,
        task.acceptance ? section("Acceptance", null, renderMarkdown(task.acceptance)) : null,
        task.evidence ? section("Evidence", null, renderMarkdown(task.evidence)) : null,
      ].filter(Boolean);
      const previous = [...fields.children];
      refreshSection(fields, sections.map(node => previous.find(old => old.isEqualNode(node) && !node.querySelector("button")) ?? node));
    }

    function paint() {
      const { task, edges, statusHistory, readOnly } = snapshot;
      if (readOnly && writeNote.form.isConnected && !ui.drafts.dirty(writeNote.form)) writeNote.form.remove();
      if (!readOnly && !writeNote.form.isConnected) notes.root.before(writeNote.form);
      noteCount.textContent = String(task.counts.notes);

      const subtasks = snapshot.children.filter((child) => child.type !== DECISION);
      const open = snapshot.openQuestions;
      links.paint(edges, readOnly);
      refreshSection(children, subtasks.length || !readOnly ? [el("section", { class: "task-section" },
        el("div", { class: "task-section-head" }, el("h3", {}, "Subtasks", childProgress(task.counts) ?? el("small", {}, subtasks.length)),
          readOnly ? null : el("button", { type: "button", class: "link-btn", "data-write": true, "data-focus": "add-subtask",
            onClick: () => ui.dialogs.openForm("subtask", formContext) }, ico("plus"), "Add subtask")),
        el("ul", { class: "task-links", "data-list": "items" }, subtasks.map((child) =>
          el("li", { "data-task-id": child.id }, el("span", { class: "id" }, child.id),
            el("button", { type: "button", class: "link-btn", "data-focus": "child:" + child.id, onClick: () => openTask(child.id) }, child.title), statusChip(ui.vocabulary, child)))))] : []);
      if (decision) {
        inspector.update(question());
        const work = selected === WORK_TAB;
        branch.el.hidden = work;
        if (!work) branch.paint();
        children.hidden = noteSection.hidden = !work;
        links.root.hidden = !work || readOnly && !edges.length;
        return;
      }
      paintTask(snapshot);
      const openDecisionsTab = () => { choose(DECISIONS_TAB); bar.querySelector('[aria-selected="true"]')?.focus(); };
      const related = open.slice(0, WORK_DECISIONS_LIMIT).map((row) => el("button", { type: "button", class: "task-question",
        "data-task-id": row.id, "data-focus": "preview:" + row.id, "data-preview": "decision", onClick: () => {
          choose(DECISIONS_TAB);
          const card = body.querySelector('.dcard[data-task-id="' + row.id + '"]');
          if (!card) return;
          card.scrollIntoView({ block: "nearest" });
          card.querySelector(".decision-open").focus();
        } },
      el("span", {}, row.title), el("span", { class: "muted" }, row.id, row.parent_title ? " for " + row.parent_title : null,
        row.created_at ? [", ", stamp(ui, row.created_at)] : null)));
      const moreDecisions = open.length > WORK_DECISIONS_LIMIT
        ? el("button", { type: "button", class: "link-btn task-questions-more", "data-focus": "preview-all", onClick: openDecisionsTab },
          "View all " + open.length + " in Decisions") : null;
      const historyRows = statusHistory.map((event) => {
        const label = historyLabel(ui.vocabulary, task.type, event);
        if (label === null) return null;
        const reason = event.reason || event.description || event.patch?.reason;
        return el("li", {}, el("div", {}, actor(event.author), " ", stamp(ui, event.recorded_at)),
          el("div", { class: "task-transition" }, label),
          reason ? el("p", { class: "muted" }, "“" + reason + "”") : null);
      });
      revision.textContent = String(task.revision);
      refreshSection(rail, [
        section("Open decisions", open.length + " in this branch", el("div", { "data-list": "items" },
          related.length ? related : el("p", { class: "muted" }, "None.")), moreDecisions),
        section("History", null, el("ul", { class: "task-history" },
          historyRows,
          el("li", {}, actor(task.author), " ", stamp(ui, task.created_at), el("div", {}, "Created")))),
        technical]);
    }
    return { el: grid, paint, activity: notes, refresh() {}, dispose() {} };
  }

  function branchDecisions() {
    const container = el("div", { class: "panel", "data-list": "items" });
    const empty = el("p", { class: "task-empty muted" }, "No decisions in this branch.");
    let cards = new Map();
    const scopeLabel = el("p", { class: "task-scope muted" });
    return { el: el("div", {}, scopeLabel, container, empty), paint() {
      const attached = snapshot.questions.filter((row) => row.parent === ref.id).length;
      scopeLabel.textContent = snapshot.questions.length + " in this branch · " + attached + " attached directly · " +
        snapshot.openQuestions.length + " open";
      const rows = decision ? snapshot.questions.slice(1) : snapshot.questions;
      cards = keepCards(container, cards, rows, (row) =>
        decisionCard(ui, row, { context: false, open: true, onConflict: null }));
      container.hidden = cards.size === 0;
      empty.hidden = snapshot.questions.length !== 0;
    }, refresh() {}, dispose() {} };
  }

  function makeTab(key) {
    if (key === WORK_TAB || decision && key === DECISIONS_TAB) return makeWork();
    if (key === DECISIONS_TAB) return branchDecisions();
    if (key === LOG) {
      const entries = activity(ui, scope, LOG, snapshot.log, () => snapshot.task.counts.logs);
      const writer = textComposer(ui, scope, LOG, snapshot.files);
      const log = el("div", { class: "task-log" },
        snapshot.readOnly ? null : writer.form, entries.root,
        el("p", { class: "task-read-only muted" }, "The log belongs to this top-level task. Entries are append-only: correct a mistake with a new entry."));
      return { el: log, activity: entries, paint() {
        if (snapshot.readOnly && writer.form.isConnected && !ui.drafts.dirty(writer.form)) writer.form.remove();
        if (!snapshot.readOnly && !writer.form.isConnected) entries.root.before(writer.form);
        if (!ui.drafts.dirty(writer.form)) writer.setFiles(snapshot.files);
      }, refresh() {}, dispose() {} };
    }
    if (key === TIMELINE) {
      const panel = timelinePanel(ui, Object.freeze({ ...scope, descendants: true }));
      return { el: el("div", {}, el("p", { class: "task-scope muted" }, ref.id + " and its subtasks"), panel.el),
        paint() {}, refresh: panel.refresh, dispose: panel.dispose };
    }
    if (key === FILES_TAB) {
      const files = fileList(ui, { ...scope, items: () => snapshot.files });
      return { ...files, paint() {} };
    }
    const content = el("div", {});
    return { el: content, paint() {
      refreshSection(content, [flowContent(ui, snapshot, openTask)]);
    }, refresh() {}, dispose() {} };
  }

  function paintTabs() {
    const { task, files, questions, flow } = snapshot;
    const available = TASK_TABS.filter((key) => (key !== LOG || task.parent === null) &&
      (key !== FLOW_TAB || flow.state !== "absent"));
    const count = { decisions: questions.length, files: files.length, log: task.counts.logs, flow: flow.state === "absent" ? null : flowStateWord(ui.vocabulary.flows, flow.state) };
    const next = available.includes(requested) ? requested : WORK_TAB;
    const specs = available.map((key) => ({ key, label: LABELS[key], count: count[key] || null, controls: "task-tabpanel-" + key }));
    const focused = bar.contains(root.ownerDocument.activeElement);
    if (JSON.stringify(specs) !== bar.dataset.specs || next !== selected) {
      bar.dataset.specs = JSON.stringify(specs);
      const strip = tabs("task", specs, next, choose);
      bar.replaceChildren(strip);
      visibility.observe(bar);
      if (focused) bar.querySelector('[aria-selected="true"]').focus();
    }
    if (next !== selected) {
      const tabKey = (tab) => decision && tab === DECISIONS_TAB ? WORK_TAB : tab;
      if (active !== null && tabKey(selected) !== tabKey(next)) {
        if (ui.drafts.dirty(active.el)) {
          held.append(active.el);
          draftsByTab.set(tabKey(selected), active);
        } else {
          active.dispose();
          active.el.remove();
        }
      }
      const reuse = tabKey(selected) === tabKey(next);
      selected = next;
      root.dataset.tab = selected;
      body.id = "task-tabpanel-" + selected;
      body.setAttribute("aria-labelledby", "task-tab-" + selected);
      if (!reuse) {
        active = draftsByTab.get(tabKey(selected)) ?? makeTab(selected);
        draftsByTab.delete(tabKey(selected));
        body.append(active.el);
      }
      body.scrollTop = 0;
    }
  }

  function paint() {
    paintHead();
    paintTabs();
    active.paint();
  }
  paint();
  host.show(root, { size: decision ? DECISION : "wide" });
  ui.live.refreshPanel(active);
  return {
    dispose() {
      times.disconnect();
      visibility.disconnect();
      active.dispose();
      for (const tab of draftsByTab.values()) tab.dispose();
    },
    shortcut(key) {
      if (!shortcuts.has(key)) return key === "R";
      shortcuts.get(key)();
      return true;
    },
    update(route) {
      if (requested !== route.dialog.tab) {
        requested = route.dialog.tab;
        const previous = active;
        paintTabs();
        active.paint();
        if (active !== previous) ui.live.refreshPanel(active);
      }
      return true;
    },
    async refresh(change) {
      if (change.initial) return;
      let task;
      try {
        task = await ui.api.call(TASK_SHOW, scope);
      } catch (error) {
        if (ui.api.isError(error, null) && !change.canApply()) return;
        if (!ui.api.isError(error, "not_found")) throw error;
        await ui.dialogs.missingTask(root);
        return;
      }
      if (!change.canApply()) return;
      const tab = selected;
      const currentTab = active;
      const activity = currentTab.activity;
      let next;
      for (;;) {
        const pages = activity === undefined ? 1 : activity.pages();
        const superseded = () => active === currentTab && activity !== undefined && pages !== activity.pages();
        try {
          next = await load(task, tab === WORK_TAB ? pages : 1, tab === LOG ? pages : 1);
          if (descriptionExpanded) await completeFields(ui, scope, next.task, ["/desc"]);
        } catch (error) {
          if (!ui.api.isError(error, null)) throw error;
          if (!change.canApply()) return;
          if (superseded()) continue;
          throw error;
        }
        if (!change.canApply()) return;
        if (!superseded()) break;
      }
      snapshot = next;
      const focusDraft = change.reload && deferred.contains(root.ownerDocument.activeElement);
      paint();
      if (active === currentTab && active.activity !== undefined) active.activity.paint(tab === LOG ? next.log : next.notes);
      deferred.replaceChildren();
      if (change.reload) {
        if (focusDraft) (body.querySelector('.confirm textarea, [data-status-panel] textarea, .task-form textarea[name=text]') ?? title).focus();
        ui.toast("Reloaded " + ref.id + "." + (ui.drafts.dirty(root) ? " Your draft was kept." : ""));
      }
      await active.refresh(change);
    },
    async defer(reload) {
      const { events: [latest] } = await ui.api.call(TASK_HISTORY, { ...scope, limit: 1 });
      if (!root.isConnected || !ui.drafts.dirty(root) || latest === undefined || latest.revision <= snapshot.task.revision) return;
      if (deferred.firstElementChild === null) {
        deferred.replaceChildren(el("div", { class: "task-deferred", role: "status", "data-deferred": true },
          el("span", {}, el("b", {}, actor(latest.author), " changed this task"), " while you were typing. Your draft is kept."),
          button("Reload", reload, "btn small")));
      } else deferred.querySelector(".actor").replaceWith(actor(latest.author));
    },
  };
}
