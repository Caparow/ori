// Task dialog, including the Work, Decisions, Files, Log, Flow and Timeline tabs.
import { tagButtons } from "/admin/tags.js";
import { blockShortcuts, listKeys, arrangeChildren, awaitText, statusOptions, factsGrid, tabVisibility, childProgress, actor, ancestorPath, budgetMeter, button, dialogHead, flowStateWord, disclosure, el, flowPill, fullBudgetText, ico, menu, renderMarkdown, needsInput, operationError, plural, relativeTime, severityTag, statusChip, tabs, time, waitLabel, WORK_TAB, zoneLabel } from "/admin/dom.js";
import { CURSOR_STALE, completeFields, readContinuation, readLeadingPages, readListPages, readPages } from "/admin/paging.js";
import { decisionList, decisionCard, decisionDetail, decisionInspector, keepCards } from "/admin/decision_card.js";
import { composer, linkKey, linkSection } from "/admin/forms.js";
import { fileList } from "/admin/files.js";
import { timelinePanel } from "/admin/timeline.js";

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
const SECTION_LIMIT = 16;
const CHILDREN_LIMIT = 25;
const MAX_EMPTY_PAGES = 15;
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
    return [statusChip(vocabulary, { type, status: from, disposition: event.previous_disposition }, { fit: true }),
      el("span", { class: "faint", "aria-hidden": "true" }, "→"), el("span", { class: "sr" }, " to "),
      statusChip(vocabulary, { type, status: to, disposition: event.patch?.disposition }, { fit: true })];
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

function expandable(ui, scope, text, cursor, decode, label) {
  const content = el("div", { tabindex: "-1" }, renderMarkdown(text));
  if (cursor === null) return content;
  const more = button(label, async () => {
    more.disabled = true;
    message.replaceChildren();
    try {
      const full = await readContinuation(ui.api, scope, cursor);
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
  const status = el("select", { "aria-label": "Status", name: "status", class: "ctrl-select", "data-write": true,
    "data-focus": "task-status" },
    statusOptions(ui.vocabulary).map(([value, label]) => el("option", { value, "aria-label": label }, ui.vocabulary.statusGlyphs[value] + " " + label)));
  const disposition = el("select", { "aria-label": "Closed as", name: "disposition", class: "ctrl-select" },
    ui.vocabulary.closeDispositions.map((value) => el("option", { value }, "as " + value)));
  const reason = el("textarea", { name: "reason", rows: 1, "aria-label": "Reason for change (recorded in history and shown in queues)" });
  const submit = el("button", { type: "submit", class: "btn you", "data-write": true, "data-return-focus": status.dataset.focus });
  const panel = composer(ui, TASK_UPDATE, "Ori did not change the status of " + scope.task + ".", (receipt) => {
    ui.toast(scope.task + " is now " + label(receipt) + ".");
    reset();
  });
  function label(task) {
    const key = ui.vocabulary.displayStatus(task);
    return ui.vocabulary.closures[key] ?? ui.vocabulary.status[key];
  }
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
  panel.form.addEventListener("keydown", (event) => {
    if (panel.form.hasAttribute("data-status-panel")) blockShortcuts(event);
  });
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
    change.textContent = "Change status from " + label(current) + " to " +
      label({ status: status.value, disposition: disposition.value }) + (closing ? ". Closed as " + disposition.value : "");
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
  const pinStatus = el("div", { class: "task-pin-status", role: "status" });
  const pinField = el("label", { class: "task-pin", hidden: true }, "Evidence for this entry", picker);
  const pin = button("Pin a file", () => {
    if (pinField.hidden) {
      selectPin(candidates[Number(picker.value)]);
      append.draft.markDirty();
      picker.focus();
    } else selectPin(null);
  }, "btn small");
  pin.setAttribute("aria-expanded", "false");
  const append = composer(ui, log ? "task_log" : "task_note", "Ori did not add the " + (log ? "log entry." : "note."), () => {
    input.value = "";
    input.classList.remove("multiline");
    selectPin(null);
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
  if (log) append.form.append(pin, pinField, pinStatus);
  let candidates = [];
  let selected = null;
  let checking = 0;
  picker.addEventListener("change", () => selectPin(candidates[Number(picker.value)]));

  function selectPin(file) {
    selected = file;
    pinField.hidden = !selected;
    pin.textContent = selected ? "Remove pin" : "Pin a file";
    pin.setAttribute("aria-expanded", String(Boolean(selected)));
    setFiles(candidates);
  }
  async function verifyPin(file, request) {
    const label = file.task_id + " · " + file.name + " · r" + file.revision;
    pinStatus.textContent = "Checking " + label + "…";
    submit.disabled = true;
    try {
      await ui.api.call("artifact_show", { project: scope.project, task: file.task_id, name: file.name, revision: file.revision });
      if (checking !== request) return;
      pinStatus.textContent = "Keeping " + label + ". Choose a current file to replace this pin.";
      submit.disabled = false;
    } catch (error) {
      if (!ui.api.isError(error, null)) throw error;
      if (checking !== request) return;
      pinStatus.replaceChildren(label + " is unavailable. Remove the pin or choose another file. ",
        button("Retry", () => verifyPin(file, ++checking), "btn small"));
    }
  }
  function setFiles(items) {
    if (!log) return;
    checking += 1;
    candidates = items;
    const index = selected ? items.findIndex(item => item.name === selected.name &&
      item.task_id === selected.task_id && item.revision === selected.revision) : 0;
    picker.replaceChildren(...items.map((item, i) => el("option", { value: i }, item.name +
      (items.filter((file) => file.name === item.name).length > 1 ? " · " + item.task_id : ""))));
    picker.selectedIndex = index;
    pin.disabled = !items.length && !selected;
    pin.title = pin.disabled ? "No files in this branch to pin" : "";
    pinStatus.replaceChildren();
    submit.disabled = false;
    if (index < 0) verifyPin(selected, checking);
  }
  setFiles(files);
  append.connect(submit, () => {
    const text = input.value.trim();
    if (!text) return null;
    return { ...scope, text, ...selected ?
      { artifact: selected.name, artifact_owner: selected.task_id, artifact_revision: selected.revision } : {} };
  });
  return { ...append, setFiles };
}

function activity(ui, scope, kind, initial) {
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
        log && at !== undefined ? time(at, ui.clock, { format: "day" }) : relativeTime(ui.clock, at));
      const pin = item.artifact;
      const content = el("div", {}, by, el("div", { class: "task-prose" }, text),
        pin ? el("div", { class: "task-evidence muted" }, "Evidence ",
          el("button", { type: "button", class: "link-btn", title: "Pinned at revision " + pin.revision,
            onClick: () => ui.dialogs.openArtifact({ project: scope.project, task: pin.task_id ?? null, name: pin.name, revision: pin.revision }) },
          pin.name)) : null);
      return log ? el("li", { "data-log": "", "data-event-id": item.event_id, "data-author": item.author?.kind === "agent" ? "agent" : "owner" }, item.recorded_at ? time(item.recorded_at, ui.clock, { format: "clock" }) : "—",
        el("span", { "aria-hidden": "true", class: "task-log-glyph" }, ico("tlLog")), content) :
        el("li", { "data-note": "", "data-event-id": item.event_id }, content);
    });
    entries = new Map(page.items.map((item, i) => [item.event_id, rows[i]]));
    refreshSection(list, rows);
    const more = button(log ? "Load older entries" : "Load older notes",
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
        if (!ui.api.isError(error, CURSOR_STALE)) throw error;
        page = await readActivities(ui, scope, kind, requestedPages);
      }
      let retries = 0;
      while (snapshot !== before && root.isConnected && pages < requestedPages) {
        if (retries === MAX_ACTIVITY_RETRIES) return refuse({
          code: CURSOR_STALE, message: "The task changed during loading.", fix: "Try again.",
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

function flowContent(ui, snapshot, openTask, older) {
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
      el("div", { class: "task-pass-detail" }, actor(event.author), " ", relativeTime(ui.clock, event.recorded_at))));
  }
  return el("div", { class: "task-flow" },
    el("div", { class: "panel flow-summary" },
      el("div", { class: "task-flow-head" }, flowPill(ui.vocabulary.flows, flow), el("span", { class: "id", "data-revision": flow.revision }, "r" + flow.revision),
        flow.since ? el("span", { class: "faint" }, "since ", relativeTime(ui.clock, flow.since)) : null,
        bar?.meter ? el("div", { class: "flow-limit" }, bar.meter) : null),
      flow.state === CLOSED ? section("Final outcome", null, renderMarkdown(flow.outcome)) :
        el("div", { class: "flow-handoff" }, section("Latest checkpoint", null, renderMarkdown(flow.checkpoint || "No checkpoint.")),
          section("Next handoff", null, renderMarkdown(flow.next || "No handoff recorded."))),
      budget === null ? own ? el("p", { class: "muted" }, "No budget is set on this flow.") : null :
        el("p", { class: "flow-budget muted" }, own ? "Shared branch budget · " :
          ["Passes here count against the budget of ", el("button", { type: "button", class: "link-btn", "data-focus": "budget:" + task.root.id,
            onClick: () => openTask(task.root.id, FLOW_TAB) }, task.root.id + " " + task.root.title), ". "],
        bar?.text ?? fullBudgetText(budget, ui.clock))),
    flow.wait === null ? null : el("div", { class: "task-flow-wait" },
      el("b", {}, flow.wait.key === null ? waitLabel(flow.wait, true) : el("span", { class: "id wait-key" }, awaitText(flow.wait.key))), el("p", {}, flow.wait.reason)),
    elsewhere > 0 ? el("p", { class: "muted" }, elsewhere, plural(elsewhere, " pass", " passes"),
      " in progress on tasks below this one ", plural(elsewhere, "counts", "count"),
      " against the budget. Open those tasks to see them.") : null,
    el("section", { class: "task-section" },
      el("div", { class: "task-section-head" }, el("h3", {}, "Flow timeline", el("small", {}, events.length, older ? "+" : null, plural(events.length, " step", " steps"))),
        el("span", { class: "id" }, open.length, plural(open.length, " open pass", " open passes"))),
      el("ol", { class: "flow-history panel" }, [...events].reverse().map(step)), older),
    el("p", { class: "task-read-only muted" },
      "Flows are read-only in the portal. Agents start, pause, resume and close them over MCP or the CLI."));
}

async function readHistory(ui, scope, task, count, limit) {
  return readLeadingPages(ui.api, async cursor => {
    const { events, next_cursor } = await ui.api.call(TASK_HISTORY, { ...scope, limit: SECTION_LIMIT,
      ...(cursor === null ? {} : { cursor }) });
    const items = [];
    for (let event of events) {
      const whole = event.continuations?.find(part => part.field === "");
      if (whole) event = JSON.parse(await readContinuation(ui.api, scope, whole.cursor));
      const label = historyLabel(ui.vocabulary, task.type, event);
      if (label === null) continue;
      const field = event.reason ? "/reason" : event.description ? "/description" : "/patch/reason";
      await completeFields(ui.api, scope, event, [field]);
      items.push({ event, label });
    }
    return { items, next_cursor, unavailable: [] };
  }, limit, (pages, rows) => pages < count || rows.length === 0);
}

async function readTask(ui, scope, task, notePages, logPages, previous) {
  const project = scope.project;
  const decision = task.type === DECISION;
  const branch = task.branch_counts;
  const sections = {};
  async function sectionRows(key, enabled, read) {
    if (!enabled) return [];
    const depth = previous?.[key]?.pages;
    const page = depth ? await read(depth, depth) : await read(1, MAX_EMPTY_PAGES);
    sections[key] = { pages: page.pages, cursor: page.cursor, read };
    return page.items;
  }
  const list = (operation, args) => pages => readListPages(ui.api, operation, { ...args, limit: SECTION_LIMIT }, pages, () => true);
  const [questions, openQuestions, files, flow, children, edges, statusHistory, notes, log] = await Promise.all([
    sectionRows("questions", branch.decisions > (decision ? 1 : 0), list(TASK_DECISIONS, { ...scope, state: "any" })),
    decision || branch.open_decisions === 0 ? [] :
      readListPages(ui.api, TASK_DECISIONS, { ...scope, state: "open", limit: WORK_DECISIONS_LIMIT }, 1, () => true).then(page => page.items),
    branch.artifacts === 0 ? [] : readPages(ui.api, "artifact_list", scope),
    ui.api.call("flow_status", scope),
    sectionRows("children", task.counts.children, (count, limit) => readListPages(ui.api, "task_list",
      { project, parent: scope.task, children: true, view: "all", limit: CHILDREN_LIMIT }, limit,
      (pages, rows) => pages < count || rows.every(child => child.type === DECISION))),
    sectionRows("edges", task.counts.links, list("task_links", scope)),
    sectionRows("statusHistory", !decision, (pages, limit) => readHistory(ui, scope, task, pages, limit)),
    task.counts.notes ? readActivities(ui, scope, NOTE, notePages) : { items: [], cursor: null },
    task.counts.logs ? readActivities(ui, scope, LOG, logPages) : { items: [], cursor: null },
  ]);
  const ownDecision = decision ? await decisionDetail(ui, { project, id: scope.task }, task) : null;
  await completeFields(ui.api, scope, task, ["/title", "/next", "/acceptance", "/requirements", "/assignee", "/pr_url", "/evidence", "/root/title"]);
  await completeFields(ui.api, scope, flow, ["/wait/key", "/wait/reason", "/checkpoint", "/next", "/outcome", "/open_passes"]);
  const events = await sectionRows("events", flow.state !== "absent", async pages => {
    const page = await list(TIMELINE, { ...scope, groups: ["flows"] })(pages);
    for (const event of page.items) {
      if (event.truncated) Object.assign(event, JSON.parse(await readContinuation(ui.api, scope, event.cursor)));
    }
    return page;
  });
  return { task, readOnly: task.archived, questions, ownDecision, openQuestions, files, flow, children, edges, statusHistory,
    notes, log, events, sections };
}

export async function openTaskDialog(ui, host, ref, isActive) {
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
  const load = (task, notePages, logPages, previous) => readTask(ui, scope, { ...task, root: { ...task.root } }, notePages, logPages, previous);
  let snapshot = await load(initial, 1, 1, null);
  const openTask = (id, tab) => ui.dialogs.openTask({ project: ref.project, id }, tab);
  const formContext = Object.freeze({ ...scope, path: null });
  const close = () => ui.dialogs.close();
  const root = el("div", { "data-dialog": ref.kind, [decision ? "data-decision" : "data-task"]: ref.id,
    class: "dlg-frame task-dialog" + (decision ? " decision-dialog" : "") });
  const head = dialogHead(snapshot.task.title, null, close, { focusTitle: true });
  const path = el("div", { class: "task-path" });
  const controls = el("div", { class: "dlg-title-controls" + (decision ? " decision-bar" : "") });
  const visibility = tabVisibility(root.ownerDocument.defaultView);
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
  const question = () => snapshot.ownDecision;
  const inspector = decision ? decisionInspector(ui, question(), (row) => {
    if (row === question()) return;
    snapshot.ownDecision = row;
    if (row.revision > snapshot.task.revision) deferred.replaceChildren();
    Object.assign(snapshot.task, { title: row.title, revision: row.revision, archived: row.archived });
    snapshot.readOnly = row.archived;
    paintHead();
  }) : null;
  head.append(deferred);
  root.append(head, bar, body);
  const draftsByTab = new Map();
  const held = el("div", { hidden: true });
  root.append(held);
  let selected = null;
  let requested = ref.tab;
  let descriptionExpanded = false;
  let active = null;
  const tabKey = (tab) => decision && tab === DECISIONS_TAB ? WORK_TAB : tab;
  const mounted = key => tabKey(selected) === key ? active : draftsByTab.get(key);
  const depth = key => mounted(key)?.activity?.pages() ?? 1;
  let dismissedUnlink = false;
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
    const project = el("a", { "data-focus": "project:" + ref.project, href: ui.router.href(ui.router.projectPage(ref.project)) }, ui.projects.name(ref.project));
    refreshSection(path, [decision && !task.ancestors.length
      ? el("span", { class: "decision-breadcrumb" }, project, " / Project decisions") : project,
    ...task.ancestors.length ? [
      el("span", { class: "faint" }, "/"),
      ancestorPath(task.ancestors.map(({ id }) => ({ id, title: id })), task.ancestors_omitted, (item) => openTask(item.id)),
    ] : [], el("span", { class: "faint" }, "/"), el("span", { class: "id" }, ref.id),
    statusChip(ui.vocabulary, decision ? { ...task, resolution: question().resolution } : task, { fit: true }), ...task.needs_input ? [needsInput()] : [], zone]);
    const archiveEvent = task.archive;
    const archivedFocused = archived.contains(root.ownerDocument.activeElement);
    archived.replaceChildren(...readOnly ? [el("div", { class: "task-archived" },
      el("span", {}, archiveEvent ? ["Archived as ", archiveEvent.disposition,
        archiveEvent.author ? [" by ", actor(archiveEvent.author)] : null,
        archiveEvent.recorded_at ? [" ", relativeTime(ui.clock, archiveEvent.recorded_at)] : null, ". "] : null,
      "This branch is archived, so it is read-only.",
      task.parent === null ? null : [" Restore ", button(task.root.id, () => openTask(task.root.id), "link-btn"), " to change it."]),
      !decision && task.parent === null ? el("button", { type: "button", class: "btn small", "data-write": true, onClick: () => shortcuts.get("R")() }, "Restore branch") : null)] : []);
    paintActions();
    if (archivedFocused) (archived.querySelector("button") ?? actions.querySelector('[data-focus="task-actions"]')).focus();
  }

  function paintActions() {
    const { task, readOnly } = snapshot;
    const hasLinks = snapshot.edges.length > 0 || snapshot.sections.edges?.cursor != null;
    const answered = decision && question().resolution === "answered";
    const state = JSON.stringify([readOnly, task.parent, task.root.id, hasLinks, answered]);
    if (menuState !== state) {
      const actionsFocused = controls.contains(root.ownerDocument.activeElement);
      const actionKey = root.ownerDocument.activeElement.dataset.action;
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
        ...hasLinks ? [form("u", TASK_ACTIONS.u, "unlink", reason)] : [],
        form("m", TASK_ACTIONS.m, "move", reason),
        ...decision ? [] : [form("x", TASK_ACTIONS.x, ARCHIVE, task.parent === null ? null : "Only top-level tasks can be archived")],
      ];
      const direct = { e: "Edit", m: "Move", x: "Archive", R: decision ? "Reopen" : "Restore" };
      const enabled = entries.filter((entry) => entry.key && !entry.disabled);
      shortcuts = new Map(enabled.map((entry) => [entry.key, entry.onSelect]));
      shortcuts.set("a", () => trigger.click());
      const buttons = enabled.filter((entry) => direct[entry.key]).map(({ key, label, select }) => el("button", {
        type: "button", class: key === "x" ? "btn danger" : key === "R" ? "btn you" : "btn", "data-write": true,
        title: label + " (" + key + ")", "data-action": key, "data-focus": "task-action:" + key,
        onClick: select,
      }, direct[key]));
      actions.replaceChildren(menu(trigger, entries, "Actions · " + ref.id + " (" + ui.projects.name(ref.project) + ")", () => snapshot.task.title));
      controls.replaceChildren(...buttons, actions);
      if (actionsFocused) (buttons.find((node) => node.dataset.action === actionKey) ?? trigger).focus();
    }
  }

  function inlineBlocked() {
    const { form, dialog } = ui.router.route();
    return dismissedUnlink || form === "unlink" && dialog?.kind === ref.kind && dialog.project === ref.project && dialog.id === ref.id;
  }

  function unlinked(receipt) {
    const [edge] = receipt.items;
    if (receipt.project !== ref.project || receipt.items.length !== 1 || (edge.source !== ref.id && edge.target !== ref.id)) {
      throw new Error("Unexpected link removal receipt");
    }
    const key = linkKey(ref.project, edge);
    snapshot.edges = snapshot.edges.filter(link => linkKey(ref.project, link.edge) !== key);
    // Pages and full reads begun before the write must replay against the new link set.
    const sections = { ...snapshot.sections };
    if (sections.edges) sections.edges = { ...sections.edges };
    snapshot.sections = sections;
    mounted(WORK_TAB)?.removeLink(key);
    paintActions();
  }

  function more(key, label) {
    const page = snapshot.sections[key];
    if (!page || page.cursor === null) return null;
    const control = button(label, async () => {
      if (control.disabled) return;
      const tab = selected;
      const doc = control.ownerDocument;
      const focused = doc.activeElement === control;
      control.disabled = true;
      const requested = page.pages + 1;
      try {
        for (let attempt = 0; attempt <= MAX_ACTIVITY_RETRIES; attempt += 1) {
          const current = snapshot.sections[key];
          if (!current || current.cursor === null || current.pages >= requested) return;
          const next = await current.read(requested, requested + MAX_EMPTY_PAGES - 1);
          if (!root.isConnected) return;
          if (current !== snapshot.sections[key]) continue;
          snapshot[key] = next.items;
          snapshot.sections = { ...snapshot.sections, [key]: { read: current.read, pages: next.pages, cursor: next.cursor } };
          if (key === "edges") paintActions();
          if (selected !== tab) return;
          // Disabling a focused button leaves focus on the document until another control takes it.
          const restore = body.contains(control) && root.closest("dialog[open]") &&
            (doc.activeElement === control || focused && doc.activeElement === doc.body);
          active.paint();
          if (restore) (body.querySelector('[data-focus="more:' + key + '"]') ?? title).focus({ preventScroll: true });
          return;
        }
        throw { code: CURSOR_STALE, message: "The task changed during loading.", fix: "Try again." };
      } catch (error) {
        if (error.code !== CURSOR_STALE && !ui.api.isError(error, null)) throw error;
        if (control.isConnected) failure.replaceChildren(operationError("Ori did not load more records.", error));
      } finally {
        control.disabled = false;
      }
    }, "btn small");
    control.dataset.focus = "more:" + key;
    const failure = el("div", {});
    return el("div", { class: "more-row" }, control, failure);
  }

  function makeWork() {
    const main = el("div", {});
    const rail = el("div", {});
    const fields = el("div", {});
    const details = el("div", {});
    const status = decision ? null : statusPanel(ui, scope, snapshot.task);
    const notes = activity(ui, scope, NOTE, snapshot.notes);
    const noteCount = el("small", {});
    const writeNote = textComposer(ui, scope, NOTE, []);
    const links = linkSection(ui, ref, el("button", { type: "button", class: "link-btn", "data-write": true,
      onClick: () => ui.dialogs.openForm("link", formContext) }, ico("plus"), "Link"), inlineBlocked, unlinked);
    const children = el("div", {});
    const childTitle = el("h3", {});
    const childHead = el("div", { class: "task-section-head" }, childTitle);
    const childSection = el("section", { class: "task-section" }, childHead);
    const addChild = el("button", { type: "button", class: "link-btn", "data-write": true, "data-focus": "add-subtask",
      onClick: () => ui.dialogs.openForm("subtask", formContext) }, ico("plus"), "Add subtask");
    const grid = el("div", { class: "task-work" });
    const moreLinks = el("div", {});
    const noteSection = el("section", { class: "task-section" }, el("h3", {}, "Notes", noteCount),
      snapshot.readOnly ? null : writeNote.form, notes.root);
    const revision = el("span", {});
    const technical = el("div", { class: "task-technical" }, disclosure("Technical details", facts([
      ["Revision", revision], ["Project path", el("code", {}, ref.project)],
      ["MCP", el("code", {}, "task_show " + JSON.stringify({ task: ref.id }))],
    ])));
    const previews = disclosure("Open decisions, history and technical details", rail);
    const branch = decision ? branchDecisions() : null;
    main.append(archived, ...decision ? [inspector.el, branch.el] : [details, status.form, fields], children, links.root, moreLinks, noteSection);
    grid.append(main, decision ? inspector.history : previews);

    function paintTask({ task, readOnly }) {
      const desc = descriptionExpanded ? null : task.continuations?.find((part) => part.field === "/desc");
      status.paint(task, readOnly);
      refreshSection(details, [factsGrid([
        ["Type", ui.vocabulary.kinds[task.type]], ["Assignee", task.assignee || "Unassigned"],
        ["Revision", el("span", { class: "id", "data-revision": task.revision }, "r" + task.revision)],
        ["Tags", tagButtons(task.tags, tag => ui.router.go({ ...ui.router.projectPage(scope.project),
          filters: { ptag: tag } }, { replace: false }))],
        ["Created by", [actor(task.author), " ", relativeTime(ui.clock, task.created_at)]],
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
          expandable(ui, scope, task.desc, desc ? desc.cursor : null, (extra) => {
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
      const loadLinks = more("edges", "Load more links");
      arrangeChildren(moreLinks, loadLinks ? [loadLinks] : []);
      const loadChildren = more("children", "Load more subtasks");
      childTitle.replaceChildren("Subtasks", childProgress(task.counts) ?? el("small", {}, subtasks.length));
      refreshSection(childHead, readOnly ? [childTitle] : [childTitle, addChild]);
      const list = listKeys(el("ul", { class: "task-links", "data-list": "items" }, subtasks.map((child) =>
        el("li", { "data-task-id": child.id }, el("span", { class: "id" }, child.id),
          el("button", { type: "button", class: "link-btn", "data-focus": "child:" + child.id, onClick: () => openTask(child.id) }, child.title), statusChip(ui.vocabulary, child)))), ".link-btn", "li");
      refreshSection(childSection, loadChildren ? [childHead, list, loadChildren] : [childHead, list]);
      refreshSection(children, subtasks.length || loadChildren || !readOnly ? [childSection] : []);
      if (decision) {
        inspector.update(question());
        const work = selected === WORK_TAB;
        branch.el.hidden = work;
        if (!work) branch.paint();
        children.hidden = moreLinks.hidden = noteSection.hidden = !work;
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
        row.created_at ? [", ", relativeTime(ui.clock, row.created_at)] : null)));
      const moreDecisions = task.branch_counts.open_decisions > open.length
        ? el("button", { type: "button", class: "link-btn task-questions-more", "data-focus": "preview-all", onClick: openDecisionsTab },
          "View all " + task.branch_counts.open_decisions + " in Decisions") : null;
      const historyRows = statusHistory.map(({ event, label }) => {
        const reason = event.reason || event.description || event.patch?.reason;
        return el("li", {}, el("div", {}, actor(event.author), " ", relativeTime(ui.clock, event.recorded_at)),
          el("div", { class: "task-transition" }, label),
          reason ? el("p", { class: "muted" }, "“" + reason + "”") : null);
      });
      revision.textContent = String(task.revision);
      refreshSection(rail, [
        section("Open decisions", task.branch_counts.open_decisions + " in this branch", listKeys(el("div", { "data-list": "items" },
          related.length ? related : el("p", { class: "muted" }, "None.")), ".task-question", null), moreDecisions),
        section("History", null, el("ul", { class: "task-history" },
          historyRows,
          snapshot.sections.statusHistory.cursor === null
            ? el("li", {}, actor(task.author), " ", relativeTime(ui.clock, task.created_at), el("div", {}, "Created")) : null),
          more("statusHistory", "Load older history")),
        technical]);
    }
    return { el: grid, paint, activity: notes, unlinkBusy: links.busy, removeLink(key) {
      links.removed(key, snapshot.edges, snapshot.readOnly);
      if (decision && selected !== WORK_TAB) links.root.hidden = true;
    }, refresh() {}, dispose() {} };
  }

  function branchDecisions() {
    const container = decisionList();
    const empty = el("p", { class: "task-empty muted" }, "No decisions in this branch.");
    let cards = new Map();
    const scopeLabel = el("p", { class: "task-scope muted" });
    const footer = el("div", {});
    return { el: el("div", {}, scopeLabel, container, empty, footer), paint() {
      const attached = snapshot.questions.filter((row) => row.parent === ref.id).length;
      const loadMore = more("questions", "Load more decisions");
      arrangeChildren(footer, loadMore ? [loadMore] : []);
      scopeLabel.textContent = snapshot.task.branch_counts.decisions + " in this branch · " + attached + (loadMore ? "+" : "") + " attached directly · " +
        snapshot.task.branch_counts.open_decisions + " open";
      const rows = snapshot.questions.filter(row => row.id !== ref.id);
      cards = keepCards(container, cards, rows, (row) =>
        decisionCard(ui, row, { context: false, open: true }));
      container.hidden = cards.size === 0;
      empty.hidden = snapshot.task.branch_counts.decisions !== 0;
    }, refresh() {}, dispose() {} };
  }

  function makeTab(key) {
    if (key === WORK_TAB || decision && key === DECISIONS_TAB) return makeWork();
    if (key === DECISIONS_TAB) return branchDecisions();
    if (key === LOG) {
      const entries = activity(ui, scope, LOG, snapshot.log);
      const writer = textComposer(ui, scope, LOG, snapshot.files);
      const log = el("div", { class: "task-log" },
        snapshot.readOnly ? null : writer.form, entries.root,
        el("p", { class: "task-read-only muted" }, "The log belongs to this top-level task. Entries are append-only: correct a mistake with a new entry."));
      return { el: log, activity: entries, paint() {
        if (snapshot.readOnly && writer.form.isConnected && !ui.drafts.dirty(writer.form)) writer.form.remove();
        if (!snapshot.readOnly && !writer.form.isConnected) entries.root.before(writer.form);
        writer.setFiles(snapshot.files);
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
      refreshSection(content, [flowContent(ui, snapshot, openTask, more("events", "Load older flow steps"))]);
    }, refresh() {}, dispose() {} };
  }

  function paintTabs() {
    const { task, files, flow } = snapshot;
    const available = TASK_TABS.filter((key) => (key !== LOG || task.parent === null) &&
      (key !== FLOW_TAB || flow.state !== "absent"));
    const count = { decisions: task.branch_counts.decisions, files: files.length, log: task.counts.logs, flow: flow.state === "absent" ? null : flowStateWord(ui.vocabulary.flows, flow.state) };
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
  host.show(root, { size: decision ? DECISION : "wide", onAttach: visibility.reveal });
  ui.live.refreshPanel(active);
  return {
    unlinked,
    unlinkBusy: () => dismissedUnlink || Boolean(mounted(WORK_TAB)?.unlinkBusy()),
    setDismissedUnlink(value) { dismissedUnlink = value; },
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
        if (!ui.api.isNotFound(error)) throw error;
        await ui.dialogs.missingTask(root);
        return;
      }
      if (!change.canApply()) return;
      let next;
      for (;;) {
        const notes = depth(WORK_TAB);
        const log = depth(LOG);
        const previous = snapshot.sections;
        const superseded = () => notes !== depth(WORK_TAB) || log !== depth(LOG) || previous !== snapshot.sections;
        try {
          next = await load(task, notes, log, previous);
          if (descriptionExpanded) await completeFields(ui.api, scope, next.task, ["/desc"]);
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
      for (const [key, view] of draftsByTab) {
        if (view.activity !== undefined) view.activity.paint(key === LOG ? next.log : next.notes);
      }
      if (active.activity !== undefined) active.activity.paint(selected === LOG ? next.log : next.notes);
      deferred.replaceChildren();
      if (change.reload) {
        if (focusDraft) (body.querySelector('.confirm textarea, [data-status-panel] textarea, .task-form textarea[name=text]') ?? title).focus();
        ui.toast("Reloaded " + ref.id + "." + (ui.drafts.dirty(root) ? " Your draft was kept." : ""));
      }
      await active.refresh(change);
    },
    async defer(reload) {
      // The drawer may be holding an unsent Log entry while Files changes independently of the task revision.
      if (selected === FILES_TAB || mounted(LOG)) {
        const files = await readPages(ui.api, "artifact_list", scope);
        if (!root.isConnected || !ui.drafts.dirty(root)) return;
        snapshot.files = files;
        paintTabs();
        if (selected === FILES_TAB) ui.live.refreshPanel(active);
        else if (selected === LOG) active.paint();
      }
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
