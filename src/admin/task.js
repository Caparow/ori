// Task dialog, including the Work, Decisions, Files, Log, Flow and Timeline tabs.
import { statusOptions, actor, ancestorPath, budgetMeter, dialogHead, disclosure, el, flowBadge, fullBudgetText, ico, menu, renderMarkdown, needsInput,
  operationError, plural, severityTag, bindSubmitShortcut, statusChip, submissionKey, tabs, time, waitLabel, zoneLabel } from "/admin/dom.js";
import { decisionCard, keepCards } from "/admin/decision.js";
import { fileList } from "/admin/files.js";
import { timelinePanel } from "/admin/timeline.js";

export const TASK_TABS = Object.freeze(["work", "decisions", "files", "log", "flow", "timeline"]);
const LABELS = Object.freeze({ work: "Work", decisions: "Decisions", files: "Files", log: "Log", flow: "Flow", timeline: "Timeline" });
const TASK_SHOW = "task_show";
const TASK_HISTORY = "task_history";
const TASK_DECISIONS = "task_decisions";
const TASK_UPDATE = "task_update";
const TIMELINE = "timeline";
const NOTES_PER_PAGE = 5;
const LOG_PER_PAGE = 25;
const MAX_ACTIVITY_RETRIES = 1;
const WORK_DECISIONS_LIMIT = 5;
const NOTE = "note";
const LOG = "log";
const ARCHIVE = "archive";
const CLOSED = "closed";
const DECISION = "decision";
const FLOW_LINES = Object.freeze({
  running: "An agent is working on this task across sessions.",
  waiting: "Paused until the reply below arrives.",
  paused: "Paused with a handoff for the next session.",
  closed: "This flow is finished.",
});
const OUTGOING = Object.freeze({ block: "blocks", duplicate: "duplicates", relate: "relates to" });
const INCOMING = Object.freeze({ block: "blocked by", duplicate: "duplicated by", relate: "relates to" });

function button(label, onClick, className) {
  return el("button", { type: "button", class: className, onClick }, label);
}

function stamp(ui, value) {
  return value ? time(value, ui.clock, { format: "relative" }) : null;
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

function composer(ui, operation, refusal, onSuccess) {
  const errors = el("div", { class: "task-errors" });
  const form = el("form", { class: "task-form" }, errors);
  bindSubmitShortcut(form);
  const draft = ui.drafts.track(form);
  const key = submissionKey(form);
  let submit;
  const write = async (event, args) => {
    event.preventDefault();
    if (form.getAttribute("aria-busy") === "true") return;
    form.setAttribute("aria-busy", "true");
    submit.setAttribute("aria-disabled", "true");
    errors.replaceChildren();
    try {
      await ui.api.call(operation, { ...args, author: { kind: "owner" },
        request_key: key.forRequest(operation, args) });
    } catch (error) {
      if (!ui.api.isError(error, null)) throw error;
      errors.replaceChildren(operationError(refusal, error));
      return;
    } finally {
      form.removeAttribute("aria-busy");
      submit.removeAttribute("aria-disabled");
    }
    if (!form.isConnected) return;
    key.clear();
    draft.clear();
    onSuccess();
  };
  return {
    form, draft,
    connect(control, args) {
      submit = control;
      form.addEventListener("submit", (event) => {
        const values = args();
        if (values !== null) return write(event, values);
        event.preventDefault();
      });
    },
  };
}

function statusPanel(ui, scope, status, to, restoreSelect) {
  const close = () => {
    panel.form.remove();
    restoreSelect();
  };
  const panel = composer(ui, TASK_UPDATE, "Ori did not " + (to === CLOSED ? "close " : "change the status of ") + scope.task + ".", () => {
    close();
    ui.toast(scope.task + " is now " + ui.vocabulary.status[to] + ".");
  });
  const reason = el("textarea", { name: "reason", rows: 2, placeholder: to === "blocked" ? "What is it waiting for?" : "Optional" });
  const disposition = to === CLOSED ? el("select", { name: "disposition", class: "ctrl-select" },
    ui.vocabulary.closeDispositions.map((value) => el("option", { value }, value))) : null;
  const submit = el("button", { type: "submit", class: "btn primary" }, to === CLOSED ? "Close task" : "Change status");
  panel.form.dataset.statusPanel = "";
  panel.form.prepend(el("div", {}, "Change status from ", el("b", {}, ui.vocabulary.status[status]),
    " to ", el("b", {}, ui.vocabulary.status[to])));
  const cancel = button("Cancel", () => { panel.draft.discard(); close(); }, "btn");
  cancel.dataset.panelCancel = "";
  panel.form.append(el("label", {}, "Reason (recorded in history and shown in queues)", reason),
  disposition === null ? el("span", { hidden: true }) : el("label", {}, "Closed as ", disposition),
  el("div", { class: "task-buttons" }, cancel, submit));
  panel.connect(submit, () => {
    const why = reason.value.trim();
    return { ...scope, status: to, ...(why ? { reason: why } : {}),
      ...(disposition === null ? {} : { disposition: disposition.value }) };
  });
  return { ...panel, reason };
}

function textComposer(ui, scope, kind, files) {
  const log = kind === LOG;
  const toast = log ? "Log entry appended." : "Note added.";
  const input = el("textarea", { name: "text", rows: log ? 2 : 1, required: true,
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
    pinField.hidden = true;
    pin.setAttribute("aria-expanded", "false");
    ui.toast(toast);
  });
  const submit = el("button", { type: "submit", class: log ? "btn primary" : "btn" }, log ? "Append" : "Add note");
  append.form.append(el("div", { class: log ? "task-composer multiline" : "task-composer" }, input, el("div", {}, submit, log ? pin : null)), pinField);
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

function activity(ui, scope, kind, initial, total, onPaint) {
  const log = kind === LOG;
  const root = el("div", { class: log ? "task-log-entries panel" : "task-notes" });
  let snapshot = initial;
  let pages = 1;
  function paint(page) {
    snapshot = page;
    const entries = page.items.map((item) => {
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
    const remaining = Math.max(1, total() - entries.length);
    root.replaceChildren(el("ul", {}, entries),
      el("div", { class: "task-load-older" }, page.cursor === null
        ? (entries.length ? null : el("p", { class: "muted" }, log ? "No log entries yet." : "No notes yet."))
        : button(log ? "Load older entries" : "Show " + remaining + " older " + plural(remaining, "note", "notes"),
          loadOlder, log ? "btn small" : "link-btn")));
    onPaint();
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
  const { task, flow, passes } = snapshot;
  const own = task.parent === null;
  const budget = flow.budget;
  const open = flow.open_passes;
  const elsewhere = own && budget !== null ? budget.open - open.length : 0;
  const reservation = (pass) => passes.find((entry) =>
    entry.type === "flow_pass_reserve" && entry.key === pass.key && entry.round === pass.round);
  const finished = passes.filter((entry) => entry.type === "flow_pass_finish");
  const bar = budget !== null && budget.cap > 0 ? budgetMeter(budget, ui.clock, { size: "full" }) : null;
  const passRow = (pass, entry, inProgress) => el("li", {}, el("span", { class: "id" }, pass.key), pass.assignment,
    inProgress ? flowBadge("running", "In progress") : stamp(ui, entry.recorded_at),
    el("span", { class: "task-pass-detail" }, actor(entry?.author), " ",
      inProgress && entry?.recorded_at ? ["since ", stamp(ui, entry.recorded_at)] : pass.outcome));
  return el("div", { class: "task-flow" },
    el("div", { class: "task-flow-head" }, flowBadge(flow.state), el("span", { class: "muted" }, FLOW_LINES[flow.state]),
      flow.since ? el("span", { class: "faint" }, "· since ", stamp(ui, flow.since)) : null),
    flow.wait === null ? null : el("div", { class: "task-flow-wait" },
      el("b", {}, waitLabel(flow.wait, true)),
      el("p", {}, flow.wait.reason), el("p", { class: "muted" },
        flow.wait.key === null ? "The flow resumes when a reply is given over MCP or the CLI." :
          "The flow resumes when a reply for this key is given over MCP or the CLI.")),
    flow.state === CLOSED ? section("Outcome", null, el("div", { class: "task-prose" }, renderMarkdown(flow.outcome))) : null,
    section(flow.state === CLOSED ? "Last handoff" : "Handoff", null, el("div", { class: "task-prose" }, renderMarkdown(flow.checkpoint || "No handoff recorded."))),
    budget === null && !own ? null : section("Budget", budget === null ? null : own ?
      "shared by this task and everything under it" : "of the top-level task",
    !own && budget !== null ? el("p", {}, "Passes here count against the budget of ",
      button(task.root.id + " " + task.root.title, () => openTask(task.root.id, "flow"), "link-btn"), ".") : null,
    bar === null ? el("p", { class: "muted" }, budget === null ? "No budget is set on this flow." :
      fullBudgetText(budget, ui.clock)) : [bar.meter, bar.text]),
    section("Passes in progress", "on this task",
      open.length ? el("ul", { class: "task-passes" }, open.map((pass) => passRow(pass, reservation(pass), true))) :
        el("p", { class: "muted" }, "None on this task."),
      elsewhere > 0 ? el("p", { class: "muted" }, elsewhere, plural(elsewhere, " pass", " passes"),
        " in progress on tasks below this one ", plural(elsewhere, "counts", "count"),
        " against the budget. Open those tasks to see them.") : null),
    section("Finished passes", "newest first",
      finished.length ? el("ul", { class: "task-passes" }, finished.map((pass) => passRow(pass, pass, false))) :
        el("p", { class: "muted" }, "No finished passes yet.")),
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
    task.counts.links ? readList(ui, "task_links", scope) : [],
    ui.api.call(TASK_HISTORY, scope),
    task.counts.notes ? readActivities(ui, scope, NOTE, notePages) : { items: [], cursor: null },
    task.counts.logs ? readActivities(ui, scope, LOG, logPages) : { items: [], cursor: null },
  ]);
  await completeFields(ui, scope, task, ["/title", "/next", "/acceptance", "/requirements", "/assignee", "/pr_url", "/evidence", "/root/title"]);
  await completeFields(ui, scope, flow, ["/wait/key", "/wait/reason", "/checkpoint", "/outcome", "/open_passes"]);
  const peers = new Map(await Promise.all([...new Set(edges.map((edge) => edge.source === task.id ? edge.target : edge.source))]
    .map(async (id) => [id, await ui.api.call(TASK_SHOW, { project, task: id })])));
  const [archived, passes] = await Promise.all([
    task.archived && task.parent === null
      ? ui.api.call(TIMELINE, { ...scope, event: [ARCHIVE], limit: 1 }).then((page) => page.items[0]) : null,
    flow.state === "absent" ? [] : readList(ui, TIMELINE, { ...scope, event: ["flow_pass_reserve", "flow_pass_finish"] }),
  ]);
  for (const pass of passes) {
    if (pass.truncated) Object.assign(pass, JSON.parse(await readText(ui, scope, pass.cursor)));
  }
  return { task, readOnly: head.archived, questions, openQuestions, files, flow, children, edges, peers, statusHistory: statusHistory.events,
    notes, log, archived, passes };
}

export async function openTaskDialog(ui, host, ref, isActive = () => true) {
  const scope = { project: ref.project, task: ref.id };
  const initial = await ui.api.call(TASK_SHOW, scope);
  if (initial.type === "decision") {
    if (isActive()) {
      const route = ui.router.route();
      ui.router.go({ ...route, dialog: Object.freeze({ kind: "decision", project: ref.project, id: ref.id }) }, { replace: true });
    }
    return null;
  }
  const load = (task, notePages, logPages) => readTask(ui, scope, { ...task, root: { ...task.root } }, notePages, logPages);
  let snapshot = await load(initial, 1, 1);
  const openTask = (id, tab) => ui.dialogs.openTask({ project: ref.project, id }, tab);
  const formContext = Object.freeze({ ...scope, path: null });
  const close = () => ui.dialogs.close();
  const root = el("div", { "data-dialog": "task", "data-task": ref.id, class: "dlg-frame task-dialog" });
  const sub = el("div", { class: "task-sub" });
  const head = dialogHead(snapshot.task.title, sub, close, { focusTitle: true });
  const path = el("div", { class: "task-path" });
  const status = el("select", { "aria-label": "Status", name: "status", class: "ctrl-select" },
    statusOptions(ui.vocabulary).map(([value, label]) => el("option", { value }, label)));
  const actions = el("div", { class: "task-actions" });
  const archived = el("div", {});
  const deferred = el("div", {});
  const statusArea = el("div", {});
  const bar = el("div", { class: "task-tabs" });
  const body = el("div", { class: "dlg-body", role: "tabpanel" });
  const zone = zoneLabel(ui.clock);
  const title = head.querySelector("h2");
  const edit = button([ico("edit"), "Edit"], () => ui.dialogs.openForm("edit", formContext), "btn");
  title.after(el("div", { class: "dlg-title-controls" }, status, edit, actions));
  head.prepend(path);
  head.append(archived, deferred, statusArea);
  root.append(head, bar, body);
  const draftsByTab = new Map();
  const held = el("div", { hidden: true });
  root.append(held);
  let selected = null;
  let requested = ref.tab;
  let active = null;
  let menuState = null;
  let statusDraft = null;

  function updateZone() {
    zone.hidden = !root.querySelector("time") ||
      (root.isConnected && ![...root.querySelectorAll("time")].some((item) => item.checkVisibility()));
  }
  root.addEventListener("toggle", updateZone, true);

  const choose = (key) => {
    if (key === selected) return;
    const route = ui.router.route();
    ui.router.go({ ...route, dialog: { ...route.dialog, tab: key } }, { replace: false });
  };

  function paintHead() {
    const { task, readOnly } = snapshot;
    title.textContent = task.title;
    path.replaceChildren(ui.projects.name(ref.project), ...task.ancestors.length ? [
      el("span", { class: "faint" }, "/"),
      ancestorPath(task.ancestors, task.ancestors_omitted, (item) => openTask(item.id)),
    ] : []);
    if (readOnly) edit.remove();
    else if (!edit.parentNode) actions.before(edit);
    status.disabled = readOnly;
    status.title = readOnly ? "Archived branches are read-only. Restore the branch to change its status." : "";
    if (statusDraft === null) status.value = task.status;
    const archiveEvent = snapshot.archived;
    sub.replaceChildren(el("span", { class: "id" }, ref.id), el("span", {}, ui.vocabulary.kinds[task.type]),
      el("span", {}, task.needs_input ? needsInput() : null),
      el("span", {}, "Created by ", actor(task.author), " ", stamp(ui, task.created_at)),
      archiveEvent ? el("span", {}, "Archived as ", archiveEvent.disposition, " by ",
        actor(archiveEvent.author), " ", stamp(ui, archiveEvent.recorded_at)) :
        readOnly ? el("span", {}, "In archived branch ", button(task.root.id, () => openTask(task.root.id), "link-btn")) :
          task.disposition ? el("span", {}, "Closed as ", task.disposition) : el("span", { hidden: true }), zone);
    const archivedFocused = archived.contains(root.ownerDocument.activeElement);
    const actionsFocused = actions.contains(root.ownerDocument.activeElement);
    archived.replaceChildren(...readOnly ? [el("div", { class: "task-archived" },
      el("span", {}, "This branch is archived, so it is read-only.",
        task.parent === null ? null : " Restore " + task.root.id + " to change it."),
      task.parent === null ? button("Restore branch", () => ui.dialogs.openForm("restore", formContext), "btn small") : null)] : []);
    const state = JSON.stringify([readOnly, task.parent, task.root.id, Boolean(snapshot.edges.length)]);
    if (menuState !== state) {
      menuState = state;
      const trigger = el("button", { class: "btn", type: "button", "data-focus": "task-actions" }, "Actions", ico("chevronDown"));
      const item = (label, select, disabled = null) => ({
        label, disabled, onSelect() { trigger.focus(); select(); },
      });
      const form = (label, kind, disabled) => item(label, () => ui.dialogs.openForm(kind, formContext), disabled);
      const entries = readOnly ? (
        task.parent === null ? [] :
          [item("Open " + task.root.id + " to restore this branch", () => openTask(task.root.id))]
      ) : [
        form("Edit fields", "edit", null), form("Add a subtask", "subtask", null), form("Link to another task", "link", null),
        ...snapshot.edges.length ? [form("Remove a link…", "unlink", null)] : [],
        "separator", form("Move to another parent or project", "move", null),
        form("Archive branch", ARCHIVE, task.parent === null ? null : "Only top-level tasks can be archived"),
      ];
      actions.hidden = entries.length === 0;
      actions.replaceChildren(...entries.length ? [menu(trigger, entries)] : []);
      if (actionsFocused) (entries.length ? trigger : archived.querySelector("button") ?? head.querySelector(".close-x") ?? title).focus();
    }
    if (archivedFocused) (archived.querySelector("button") ?? actions.querySelector('[data-focus="task-actions"]') ?? head.querySelector(".close-x") ?? title).focus();
  }
  status.addEventListener("change", () => {
    const value = status.value;
    if (statusDraft !== null) {
      statusDraft.draft.discard();
      statusArea.replaceChildren();
      statusDraft = null;
    }
    if (value === snapshot.task.status) return;
    statusDraft = statusPanel(ui, scope, snapshot.task.status, value, () => {
      statusDraft = null;
      status.value = snapshot.task.status;
      status.focus();
    });
    statusArea.replaceChildren(statusDraft.form);
    statusDraft.reason.focus();
  });

  function makeWork() {
    const main = el("div", {});
    const rail = el("div", {});
    const fields = el("div", {});
    const notes = activity(ui, scope, NOTE, snapshot.notes, () => snapshot.task.counts.notes, updateZone);
    const noteCount = el("small", {});
    const writeNote = textComposer(ui, scope, NOTE, []);
    const links = el("div", {});
    const children = el("div", {});
    const grid = el("div", { class: "task-work" }, main, rail);
    main.append(fields,
      el("section", { class: "task-section" }, el("h3", {}, "Notes", noteCount), notes.root,
        snapshot.readOnly ? null : writeNote.form),
      links, children);
    let confirming = null;

    function linkRow(edge, peer) {
      const relation = (edge.source === ref.id ? OUTGOING : INCOMING)[edge.relation];
      const open = () => peer.type === DECISION ? ui.dialogs.openDecision({ project: ref.project, id: peer.id }) : openTask(peer.id);
      const row = el("li", { "data-task-id": peer.id },
        el("span", { class: "task-relation" }, relation),
        button([el("span", { class: "id" }, peer.id), " ", peer.title], open, "link-btn"),
        statusChip(ui.vocabulary, peer));
      if (snapshot.readOnly || peer.archived) return row;
      const remove = button("Remove", () => {
        if (confirming !== null) confirming.cancel();
        const controls = [...row.children];
        const removeText = relation + " " + peer.id;
        const panel = composer(ui, "task_unlink", "Ori did not remove the link from " + ref.id + ".", () => {
          confirming = null;
          row.remove();
          ui.toast("Removed the link " + removeText + " from " + ref.id + ".");
        });
        const cancel = () => {
          panel.draft.discard();
          row.replaceChildren(...controls);
          confirming = null;
          remove.focus();
        };
        confirming = { cancel };
        const submit = el("button", { type: "submit", class: "btn small danger" }, "Remove link");
        panel.form.dataset.unlinkPanel = "";
        const cancelButton = button("Cancel", cancel, "btn small");
        cancelButton.dataset.panelCancel = "";
        panel.form.append(el("span", {}, "Remove the link ", el("b", {}, relation + " " + peer.id),
          "? " + peer.id + " itself is not changed."),
        cancelButton, submit);
        panel.connect(submit, () => ({ project: ref.project, task: edge.source, relation: edge.relation, targets: [edge.target] }));
        row.replaceChildren(panel.form);
        panel.form.dispatchEvent(new root.ownerDocument.defaultView.Event("input", { bubbles: true }));
        panel.form.querySelector("button").focus();
      }, "task-remove");
      remove.setAttribute("aria-label", "Remove link " + relation + " " + peer.id);
      row.append(remove);
      return row;
    }

    function paint() {
      const { task, edges, peers, statusHistory, readOnly } = snapshot;
      if (readOnly && writeNote.form.isConnected && !ui.drafts.dirty(writeNote.form)) writeNote.form.remove();
      if (!readOnly && !writeNote.form.isConnected) notes.root.after(writeNote.form);
      const desc = task.continuations.find((part) => part.field === "/desc");
      const data = facts([
        ["Assignee", task.assignee], ["Acceptance", task.acceptance],
        ["Pull request", task.pr_url && (/^https?:/i.test(task.pr_url) ?
          el("a", { class: "link-btn", href: task.pr_url, target: "_blank", rel: "noopener" }, task.pr_url) : task.pr_url)],
        ["Severity", task.severity && severityTag(task.severity, task.severity)],
        ["Evidence", task.evidence],
        ["Blocking", task.blocking ? "Yes, blocks completion of its parent" : null],
      ]);
      fields.replaceChildren(...[
        task.next ? el("div", { class: "task-next" }, el("b", {}, "Next step"), el("p", {}, task.next)) : null,
        section("Description", null, el("div", { class: "task-prose" }, task.desc ?
          expandable(ui, scope, task.desc, desc?.cursor ?? null, (extra) => desc.encoding === "json" ? JSON.parse(extra) :
            task.desc + extra, "Show the full description") : el("span", { class: "muted" }, "No description."))),
        task.requirements?.length ? section("Requirements", task.requirements.length + ", in order",
          el("ol", { class: "task-requirements" }, task.requirements.map((entry) => el("li", {}, entry)))) : null,
        data.childElementCount ? section("Details", null, data) : null,
      ].filter(Boolean));
      noteCount.textContent = String(task.counts.notes);

      const subtasks = snapshot.children.filter((child) => child.type !== DECISION);
      const open = snapshot.openQuestions;
      const seen = new Set([...subtasks, ...open].map((item) => item.id));
      if (confirming === null) {
        const items = edges.flatMap((edge) => {
          const id = edge.source === ref.id ? edge.target : edge.source;
          if (seen.has(id)) return [];
          seen.add(id);
          return [linkRow(edge, peers.get(id))];
        });
        links.replaceChildren(...items.length ? [section("Links", null,
          el("ul", { class: "task-links", "data-list": "items" }, items))] : []);
      }
      children.replaceChildren(...subtasks.length || !readOnly ? [el("section", { class: "task-section" },
        el("div", { class: "task-section-head" }, el("h3", {}, "Subtasks", el("small", {}, subtasks.length)),
          readOnly ? null : button([ico("plus"), "Subtask"], () => ui.dialogs.openForm("subtask", formContext), "btn small")),
        el("ul", { class: "task-links", "data-list": "items" }, subtasks.map((child) =>
          el("li", { "data-task-id": child.id }, el("span", { class: "id" }, child.id),
            button(child.title, () => openTask(child.id), "link-btn"), statusChip(ui.vocabulary, child)))))] : []);
      const openDecisionsTab = () => { choose("decisions"); bar.querySelector('[aria-selected="true"]')?.focus(); };
      const related = open.slice(0, WORK_DECISIONS_LIMIT).map((row) => el("button", { type: "button", class: "task-question",
        "data-task-id": row.id, "data-preview": "decision", onClick: () => {
          choose("decisions");
          const card = body.querySelector('.dcard[data-task-id="' + row.id + '"]');
          if (!card) return;
          card.scrollIntoView({ block: "nearest" });
          card.querySelector(".decision-open").focus();
        } },
      el("span", {}, row.title), el("span", { class: "muted" }, row.id, row.parent_title ? " for " + row.parent_title : null,
        row.created_at ? [", ", stamp(ui, row.created_at)] : null)));
      const moreDecisions = open.length > WORK_DECISIONS_LIMIT
        ? el("button", { type: "button", class: "link-btn task-questions-more", onClick: openDecisionsTab },
          "View all " + open.length + " in Decisions") : null;
      const historyRows = statusHistory.map((event) => {
        const label = historyLabel(ui.vocabulary, task.type, event);
        if (label === null) return null;
        const reason = event.reason || event.description || event.patch?.reason;
        return el("li", {}, el("div", {}, actor(event.author), " ", stamp(ui, event.recorded_at)),
          el("div", { class: "task-transition" }, label),
          reason ? el("p", { class: "muted" }, "“" + reason + "”") : null);
      });
      rail.replaceChildren(
        section("Open decisions", open.length + " in this branch", el("div", { "data-list": "items" },
          related.length ? related : el("p", { class: "muted" }, "None.")), moreDecisions),
        section("History", null, el("ul", { class: "task-history" },
          historyRows,
          el("li", {}, actor(task.author), " ", stamp(ui, task.created_at), el("div", {}, "Created")))),
        el("div", { class: "task-technical" }, disclosure("Technical details", facts([
          ["Revision", String(task.revision)], ["Project path", el("code", {}, ref.project)],
          ["MCP", el("code", {}, "task_show " + JSON.stringify({ task: ref.id }))],
        ]))));
    }
    return { el: grid, paint, activity: notes, refresh() {}, dispose() {} };
  }

  function makeTab(key) {
    if (key === "work") return makeWork();
    if (key === "decisions") {
      const container = el("div", { class: "panel", "data-list": "items" });
      const empty = el("p", { class: "task-empty muted" }, "No decisions in this branch.");
      let cards = new Map();
      return { el: el("div", {}, container, empty), paint() {
        cards = keepCards(container, cards, snapshot.questions, (row) =>
          decisionCard(ui, row, { context: false, open: true, onConflict: null }));
        empty.hidden = cards.size !== 0;
      }, refresh() {}, dispose() {} };
    }
    if (key === "log") {
      const entries = activity(ui, scope, LOG, snapshot.log, () => snapshot.task.counts.logs, updateZone);
      const writer = textComposer(ui, scope, LOG, snapshot.files);
      const log = el("div", { class: "task-log" },
        el("p", { class: "muted" }, "The log belongs to this top-level task. Entries are append-only: correct a mistake with a new entry."),
        snapshot.readOnly ? null : writer.form, entries.root);
      return { el: log, activity: entries, paint() {
        if (snapshot.readOnly && writer.form.isConnected && !ui.drafts.dirty(writer.form)) writer.form.remove();
        if (!snapshot.readOnly && !writer.form.isConnected) entries.root.before(writer.form);
        if (!ui.drafts.dirty(writer.form)) writer.setFiles(snapshot.files);
      }, refresh() {}, dispose() {} };
    }
    if (key === "timeline") {
      const panel = timelinePanel(ui, Object.freeze({ ...scope, descendants: true }));
      return { el: panel.el, paint() {}, refresh: panel.refresh, dispose: panel.dispose };
    }
    if (key === "files") {
      const files = fileList(ui, { ...scope, items: () => snapshot.files });
      return { ...files, paint() {} };
    }
    const content = el("div", {});
    return { el: content, paint() {
      content.replaceChildren(flowContent(ui, snapshot, openTask));
    }, refresh() {}, dispose() {} };
  }

  function paintTabs() {
    const { task, files, openQuestions, flow } = snapshot;
    const available = TASK_TABS.filter((key) => (key !== "log" || task.parent === null) &&
      (key !== "flow" || flow.state !== "absent"));
    const count = { decisions: openQuestions.length, files: files.length, log: task.counts.logs };
    const next = available.includes(requested) ? requested : "work";
    const specs = available.map((key) => ({ key, label: LABELS[key], count: count[key] || null, controls: "task-tabpanel-" + key }));
    const focused = bar.contains(root.ownerDocument.activeElement);
    if (JSON.stringify(specs) !== bar.dataset.specs || next !== selected) {
      bar.dataset.specs = JSON.stringify(specs);
      bar.replaceChildren(tabs("task", specs, next, choose));
      if (focused) bar.querySelector('[aria-selected="true"]').focus();
    }
    if (next !== selected) {
      if (active !== null) {
        if (ui.drafts.dirty(active.el)) {
          held.append(active.el);
          draftsByTab.set(selected, active);
        } else {
          active.dispose();
          active.el.remove();
        }
      }
      selected = next;
      root.dataset.tab = selected;
      body.id = "task-tabpanel-" + selected;
      body.setAttribute("aria-labelledby", "task-tab-" + selected);
      active = draftsByTab.get(selected) ?? makeTab(selected);
      draftsByTab.delete(selected);
      body.append(active.el);
      body.scrollTop = 0;
    }
  }

  function paint() {
    paintHead();
    paintTabs();
    active.paint();
    updateZone();
  }
  paint();
  host.show(root, { size: "wide" });
  ui.live.refreshPanel(active);
  return {
    update(route) {
      if (requested !== route.dialog.tab) {
        requested = route.dialog.tab;
        const previous = active;
        paintTabs();
        active.paint();
        if (active !== previous) ui.live.refreshPanel(active);
        updateZone();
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
          next = await load(task, tab === "work" ? pages : 1, tab === "log" ? pages : 1);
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
      if (active === currentTab && active.activity !== undefined) active.activity.paint(tab === "log" ? next.log : next.notes);
      deferred.replaceChildren();
      if (change.reload) {
        if (focusDraft) (root.querySelector('[data-status-panel] textarea, .task-form textarea') ?? title).focus();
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
