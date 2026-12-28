// Timeline views, event rows and recent changes.
import { bindShortcut, listKeys, actor, button, dayKey, disclosure, el, focusControl, ico, INPUT_DEBOUNCE_MS, inputWithClear, operationError, pageHead, relativeTime, renderMarkdown, time, VIEW_TITLES, zoneLabel } from "/admin/dom.js";
import { CURSOR_STALE, pageRequest, readContinuation } from "/admin/paging.js";
import { listReadErrors, reconcileProjects } from "/admin/read_errors.js";

export const TIMELINE_FILTERS = Object.freeze(["types", "period", "since", "until", "tl_task", "tl_project"]);
const TIMELINE = "timeline";
const CREATED = "created";
const DECISION = "decision";
const STRUCTURE = "structure";
const STATUS = "status";
const NOTE = "note";
const LOG = "log";
const ANY = "any";
const CUSTOM = "custom";
const PAGE_LIMIT = 50;
const HOUR_MS = 3600000;
const FULL_TASK_ID = /^[A-Z0-9]+-[A-Z]+-\d+$/;
// Keep existing filter URLs, focus keys and CSS selectors.
const FILTER_KEYS = Object.freeze({ status: "status", notes: "note", logs: "log", decisions: "decision", files: "artifact", flows: "flow", lifecycle: "structure" });
const TAGS = Object.freeze({ status: "Status", note: "Note", log: "Log", decision: "Decision", artifact: "File", flow: "Flow", structure: "Lifecycle" });
const PERIODS = Object.freeze({ any: "Any time", "24h": "Last 24 hours", "7d": "Last 7 days", custom: "Custom range…" });
const HOURS = Object.freeze({ "24h": 24, "7d": 168 });
const LOAD_OLDER = "Load older";
const SHOW_EVERY_TYPE = "Show every type";
const EMPTY_WORKSPACE = "No events yet. Changes appear here as you and your agents work.";
const EMPTY_PROJECT = "Nothing has happened in this project yet.";
const EMPTY_BRANCH = "Nothing has happened on this branch yet.";

function categoryIcon(key) {
  return ico("tl" + key[0].toUpperCase() + key.slice(1));
}

function filterKey(group) {
  return FILTER_KEYS[group.key];
}

function category(ui, item) {
  const { createdGroups, timelineGroups } = ui.vocabulary;
  const key = item.type === CREATED ? createdGroups[item.task_type === DECISION ? "decision" : "other"]
    : timelineGroups.find(group => group.events.includes(item.type)).key;
  return FILTER_KEYS[key];
}

export function statusWord(words, key) {
  if (!Object.hasOwn(words, key)) throw new RangeError("Unknown status: " + key);
  return words[key];
}

export function statusSentence(ui, item) {
  const { status, closures, displayStatus, eventVerbs } = ui.vocabulary;
  if (item.new_status == null) return eventVerbs.status;
  const word = (value, disposition) => {
    const key = displayStatus({ type: "task", status: value, disposition });
    return statusWord(Object.hasOwn(closures, key) ? closures : status, key);
  };
  const to = word(item.new_status, item.patch?.disposition);
  const from = item.previous_status && word(item.previous_status, item.previous_disposition);
  return from ? "changed status from " + from + " to " + to + " on" : "changed status to " + to + " on";
}

function tagVerb(item) {
  const added = item.tags_added ?? [];
  const removed = item.tags_removed ?? [];
  if (!added.length && !removed.length) return null;
  if (Object.keys(item.patch).length) return "edited";
  const preview = (tags, prefix, limit) => tags.slice(0, limit).map(tag => prefix + "#" + tag).join(", ") +
    (tags.length > limit ? " +" + (tags.length - limit) + " more" : "");
  if (added.length && removed.length) {
    return "updated tags (" + preview(added, "+", 2) + ", " + preview(removed, "-", 2) + ") on";
  }
  const tags = added.length ? added : removed;
  return (added.length ? "added " : "removed ") + (tags.length === 1 ? "tag " : "tags ") +
    preview(tags, "", 3) + (added.length ? " on" : " from");
}

function eventVerb(ui, item) {
  if (item.type === "updated") {
    const edit = tagVerb(item);
    if (edit) return edit;
  }
  const { eventVerbs, decisionEventVerbs, ownerEventVerbs } = ui.vocabulary;
  const verb = (item.author?.kind === "owner" ? ownerEventVerbs[item.type] : undefined)
    ?? (item.task_type === DECISION ? decisionEventVerbs[item.type] : undefined)
    ?? eventVerbs[item.type];
  if (item.artifact_change) return [verb + " ", el("span", { class: "id" }, item.artifact_change.name), item.type === "artifact_remove" ? " from" : " on"];
  if (item.type === "flow_pass_reserve" || item.type === "flow_pass_finish") return [verb + " ", el("span", { class: "id" }, item.key), " on"];
  return verb;
}

function eventBody(ui, item, mini) {
  const quoted = (value) => value ? el("div", { class: "timeline-quote" }, value) : null;
  switch (item.type) {
    case NOTE:
    case LOG:
      return el("div", { class: "timeline-quote" }, renderMarkdown(item.text, { allowLinks: !mini }));
    case STATUS:
      return quoted(item.reason);
    case "task_answer":
      return el("div", {}, el("b", {}, item.answer), quoted(item.reason));
    case "flow_await":
      return el("div", {}, item.wait_key ? [el("span", { class: "id wait-key" }, item.wait_key), ": "] : null, item.reason);
    case "flow_pass_reserve":
      return el("div", {}, item.assignment);
    case "flow_pass_finish":
    case "flow_close":
      return el("div", {}, item.outcome);
    case "flow_pause":
      return item.checkpoint ? el("div", {}, item.checkpoint) : null;
    case "flow_budget_adopt":
      return el("div", {}, item.cap == null ? null : item.cap + " rounds",
        item.deadline ? [item.cap == null ? "Due " : ", due ", time(item.deadline, ui.clock, { format: "date" })] : null);
    case "archive":
    case "branch_archive":
      return item.disposition ? el("div", {}, "Archived as ", item.disposition) : null;
    default:
      return null;
  }
}

function eventDetails(ui, item) {
  const fields = {
    Event: item.event_id,
    Project: item.project,
    Revision: item.revision == null ? null : "r" + item.revision,
    Recorded: item.recorded_at ?? item.recorded_date,
    Session: item.author?.session,
    "Previous status": item.previous_status,
    "Previous disposition": item.previous_disposition,
    "New status": item.new_status,
    "Tags added": item.tags_added?.map(tag => "#" + tag).join(" ") || null,
    "Tags removed": item.tags_removed?.map(tag => "#" + tag).join(" ") || null,
  };
  const project = ui.projects.name(item.project);
  const details = disclosure([ico("chevronRight"), el("span", { class: "timeline-project", title: "Ledger details for " + project },
    el("span", { class: "timeline-project-name" }, project),
    fields.Revision === null ? null : el("span", { class: "timeline-revision" }, " · " + fields.Revision))], el("dl", {}, Object.entries(fields).flatMap(([label, value]) =>
    value == null ? [] : [el("dt", {}, label), el("dd", {}, value)])));
  details.firstElementChild.dataset.focus = "timeline-details:" + item.event_id;
  return details;
}

function eventTime(ui, item) {
  return item.recorded_at
    ? time(item.recorded_at, ui.clock, { format: "clock" })
    : el("span", { class: "timeline-missing-time faint", title: "Imported without a time of day" }, "—");
}

function eventTarget(ui, item) {
  if (!item.task_id) return el("span", { class: "timeline-target" }, "Project");
  return el("button", {
    type: "button", class: "timeline-target", "data-focus": "timeline-event:" + item.event_id,
    onClick: () => ui.dialogs.openTask({ project: item.project, id: item.task_id, type: item.task_type }),
  }, el("span", { class: "id" }, item.task_id), item.task_title ? [" ", item.task_title] : null);
}

function expandEvent(ui, item, body) {
  const errors = el("div", {});
  const button = el("button", { type: "button", class: "link-btn", "data-focus": "timeline-expand:" + item.event_id,
    onClick: async () => {
      if (button.hasAttribute("aria-disabled")) return;
      button.setAttribute("aria-disabled", "true");
      errors.replaceChildren();
      try {
        const full = eventBody(ui, JSON.parse(await readContinuation(ui.api, { project: item.project, task: item.task_id }, item.cursor)), false);
        const focused = button === button.ownerDocument.activeElement;
        body.replaceChildren(...(full === null ? [] : [full]));
        if (focused) {
          body.setAttribute("tabindex", "-1");
          body.focus({ preventScroll: true });
        }
      } catch (error) {
        if (!ui.api.isError(error, null)) throw error;
        errors.replaceChildren(operationError("Ori could not read the whole entry.", error));
      } finally {
        button.removeAttribute("aria-disabled");
      }
    },
  }, "Read the whole entry");
  body.append(button, errors);
}

export function eventRow(ui, item, { mini }) {
  const group = category(ui, item);
  const verb = el("span", { class: "muted timeline-verb" }, item.type === STATUS ? statusSentence(ui, item) : eventVerb(ui, item));
  const attributes = { "data-list": "preview", "data-project": item.project,
    "data-task-id": item.task_id, "data-event-id": item.event_id, "data-event-type": item.type, "data-category": group, "data-author-kind": item.author?.kind };
  if (mini) {
    const filters = {
      ...item.task_id ? { tl_task: item.task_id, tl_project: item.project } : {},
      ...item.type === LOG ? { types: ui.vocabulary.timelineGroups.map(filterKey).join(",") } : {},
    };
    const href = ui.router.href(ui.router.page(TIMELINE, null, null, filters));
    const target = item.task_id ? el("span", { class: "id" }, item.task_id) : eventTarget(ui, item);
    const line = [actor(item.author), " ", verb, " ", target];
    return el("a", { ...attributes, href, "data-focus": "recent:" + JSON.stringify([item.project, item.event_id]), class: "timeline-mini", "data-preview": "event" },
      el("div", { class: "timeline-mini-line" }, line),
      el("div", { class: "timeline-mini-meta" }, ui.projects.name(item.project), " · ",
        relativeTime(ui.clock, item.recorded_at) ?? eventTime(ui, item)));
  }
  const content = eventBody(ui, item, mini);
  const body = el("div", { class: "timeline-event-body" }, content);
  if (item.truncated && item.cursor) expandEvent(ui, item, body);
  return el("article", { ...attributes, class: "timeline-event" },
    eventTime(ui, item), el("span", { class: "timeline-glyph", "aria-hidden": "true" }),
    el("div", {},
      el("div", { class: "timeline-line" }, el("span", { class: "timeline-tag" }, TAGS[group]), actor(item.author), " ", verb,
        " ", eventTarget(ui, item)),
      content || item.truncated ? body : null, eventDetails(ui, item)));
}

export function recentList(ui, items) {
  return el("div", { "data-component": "recent-list", "data-list": "preview" },
    items.map((item) => eventRow(ui, item, { mini: true })));
}

function settings(ui, filters) {
  return {
    types: new Set(ui.vocabulary.timelineGroups.filter(group => filters.types === undefined
      ? group.default : filters.types.split(",").includes(filterKey(group))).map(filterKey)),
    period: Object.hasOwn(PERIODS, filters.period) ? filters.period : ANY,
    since: filters.since ?? "", until: filters.until ?? "", task: filters.tl_task ?? "",
    project: filters.tl_project ?? null,
  };
}

function encodeTypes(ui, types) {
  const groups = ui.vocabulary.timelineGroups;
  if (groups.every(group => group.default === types.has(filterKey(group)))) return undefined;
  return groups.map(filterKey).filter(key => types.has(key)).join(",");
}

function filteredTimeline(ui, types) {
  return encodeTypes(ui, types) !== undefined;
}

function filterDate(clock, value) {
  if (!value) return null;
  try {
    return clock.date(value);
  } catch (error) {
    if (!(error instanceof RangeError)) throw error;
    return null;
  }
}

function asLocal(clock, value) {
  const date = filterDate(clock, value);
  if (date === null) return "";
  return clock.date(date.getTime() - date.getTimezoneOffset() * 60000).toISOString().slice(0, 16);
}

function bounds(clock, filters, anchor) {
  if (filters.period === CUSTOM) {
    const since = filterDate(clock, filters.since)?.toISOString();
    const until = filterDate(clock, filters.until)?.toISOString();
    if ((filters.since && !since) || (filters.until && !until)) return null;
    if (since && until && since >= until) return null;
    return { ...since ? { since } : {}, ...until ? { until } : {} };
  }
  return filters.period === ANY ? {} : {
    since: clock.date(anchor - HOURS[filters.period] * HOUR_MS).toISOString(),
  };
}

async function resolveTask(ui, scope, filters, projects) {
  const id = filters.task.trim().toUpperCase();
  if (!id || scope.task !== null) return { id: scope.task, project: scope.project, choices: [], issue: null, unavailable: [] };
  if (!FULL_TASK_ID.test(id)) return { id, issue: "partial", choices: [], unavailable: [] };
  const { projects: choices, unavailable } = await ui.api.call("task_projects", {
    task: id, ...scope.project === null ? { all: true } : { project: scope.project },
  });
  const chosen = scope.project === null ? filters.project : null;
  if (chosen !== null && !choices.includes(chosen)) {
    const entry = projects.find((row) => row.project === chosen);
    let issue = "missing";
    if (!entry) issue = "unregistered";
    else if (entry.error || unavailable.some((row) => row.project === chosen)) issue = "unreadable";
    return { id, project: chosen, choices, issue, unavailable };
  }
  if (!choices.length) return { id, issue: "unknown", choices, unavailable };
  const project = chosen ?? (choices.length === 1 ? choices[0] : null);
  return { id, project, choices, issue: project === null ? "choose" : null, unavailable };
}

function timelineArguments(ui, scope, filters, task, dates) {
  const groups = ui.vocabulary.timelineGroups.filter(group => filters.types.has(filterKey(group))).map(group => group.key);
  return {
    ...task.project === null ? { all: true } : { project: task.project },
    ...task.id === null ? {} : { task: task.id },
    ...scope.task === null ? {} : { descendants: true },
    ...dates,
    ...filteredTimeline(ui, filters.types) ? { groups } : {},
    limit: PAGE_LIMIT,
  };
}

function renderDays(ui, rows, more) {
  const days = [];
  let previous = null;
  for (const item of rows) {
    const date = item.recorded_at ?? item.recorded_date;
    const key = date ? dayKey(ui.clock.date(date), ui.clock.zone) : "";
    if (key !== previous) {
      days.push(el("section", { class: "timeline-day" },
        el("h2", { class: "timeline-day-heading" }, date ? time(date, ui.clock, { format: "day" }) : "Undated")));
      previous = key;
    }
    days.at(-1).append(eventRow(ui, item, { mini: false }));
  }
  for (const day of days) {
    const count = day.childElementCount - 1;
    const partial = more && day === days.at(-1);
    day.firstElementChild.append(el("span", { class: "count-neutral" }, count, partial ? "+" : null,
      count === 1 && !partial ? " event" : " events"));
  }
  return days;
}

function timelineContent(ui, scope, getSettings, changeFilters, reload, remember) {
  const list = el("div", { class: "timeline-days" });
  const notice = el("div", {});
  const errorBox = el("div", {});
  const results = el("div", {});
  const footer = el("div", {});
  const filters = el("div", { class: "timeline-filters" });
  const panel = el("div", { class: "timeline-panel", "data-component": "timeline-panel",
    "data-project": scope.task === null ? scope.project : null }, errorBox, filters, notice, results, list, footer);
  const empty = settings => ({ settings, rows: [], cursor: null, loaded: 0, anchor: null, unavailable: [] });
  let state = empty(getSettings());
  const request = pageRequest(reload, remember);
  let stale = false;
  const chipButton = (key, label) => el("button", {
    type: "button", class: "filter-chip", title: key === STRUCTURE ? "Created, moved, archived, restored" : label,
    "data-focus": "timeline-type:" + key,
    onClick: () => {
      const types = new Set(getSettings().types);
      if (types.has(key)) types.delete(key);
      else types.add(key);
      changeFilters({ types: encodeTypes(ui, types) }, false, "timeline-type:" + key);
    },
  }, categoryIcon(key), label);
  const chipButtons = ui.vocabulary.timelineGroups.map(group => chipButton(filterKey(group), group.label));
  const view = panel.ownerDocument.defaultView;
  let timer = null;
  let typing = false;
  const taskInput = el("input", { type: "text", size: 9, placeholder: "Task ID", autocomplete: "off",
    "aria-label": "Task ID", "data-focus": "timeline-task",
    onInput() {
      typing = taskInput.value !== "";
      changeTask();
      typing = false;
    },
  });
  function changeTask() {
    changeFilters({ tl_task: taskInput.value || undefined, tl_project: undefined }, true, null);
  }
  const taskField = inputWithClear(taskInput, changeTask);
  const period = el("select", { class: "ctrl-select", "data-focus": "timeline-period",
    onChange: () => changeFilters({ period: period.value === ANY ? undefined : period.value,
      since: undefined, until: undefined }, false, "timeline-period"),
  }, Object.entries(PERIODS).map(([value, label]) => el("option", { value }, label)));
  const localInput = (key) => {
    const input = el("input", { type: "datetime-local", class: "ctrl-input", "data-focus": "timeline-" + key,
      onChange: () => changeFilters({ [key]: filterDate(ui.clock, input.value)?.toISOString() }, true, null),
    });
    return input;
  };
  const since = localInput("since");
  const until = localInput("until");
  const range = el("span", { class: "timeline-range" }, el("label", {}, "From", since), el("label", {}, "To (exclusive)", until));
  filters.append(...chipButtons);
  if (scope.task === null) {
    filters.append(el("span", { class: "timeline-filter-space" }), el("label", {}, el("span", { class: "sr" }, "Period"), period),
      el("label", {}, el("span", { class: "sr" }, "Task"), taskField.wrap), range);
  }

  const resetFilters = () => changeFilters({ types: undefined, period: undefined, tl_task: undefined, tl_project: undefined,
    since: undefined, until: undefined }, false, "timeline-type:status");
  const reset = el("button", { class: "btn", type: "button", "data-clear-filters": true, title: "Reset filters (x)",
    onClick: resetFilters }, "Reset");
  filters.append(reset);
  listKeys(panel, "button.timeline-target, .timeline-event:not([data-task-id]) summary", ".timeline-event");
  function shortcut(key) {
    if (key !== "x") return false;
    if (!reset.disabled) resetFilters();
    return true;
  }
  if (scope.task !== null) bindShortcut(panel, "x", () => shortcut("x"));

  function controls() {
    const selected = getSettings();
    ui.vocabulary.timelineGroups.map(filterKey).forEach((key, index) => chipButtons[index].setAttribute("aria-pressed", String(selected.types.has(key))));
    if (taskInput.value !== selected.task) taskInput.value = selected.task;
    taskField.sync();
    period.value = selected.period;
    range.hidden = selected.period !== CUSTOM;
    reset.disabled = !filteredTimeline(ui, selected.types) && selected.period === ANY && !selected.task;
    since.value = asLocal(ui.clock, selected.since);
    until.value = asLocal(ui.clock, selected.until);
  }
  controls();

  function taskNotice(resolved) {
    if (resolved.issue === "partial") return el("div", { class: "timeline-project-choice hint" }, "Type a full task ID, like BCN-T-1.");
    if (resolved.issue === "unknown") {
      return el("div", { class: "timeline-project-choice" }, el("span", {}, "No task ", el("span", { class: "id" }, resolved.id),
        scope.project === null ? " in any project." : " in this project."));
    }
    let message;
    if (resolved.issue === "unregistered") message = [el("span", { class: "id" }, resolved.project), " is not a registered project."];
    else if (resolved.issue === "unreadable") message = ui.projects.name(resolved.project) + " could not be read.";
    else if (resolved.issue === "missing") message = "No task " + resolved.id + " in " + ui.projects.name(resolved.project) + ".";
    else if (resolved.choices.length < 2) return null;
    else message = [el("span", { class: "id" }, resolved.id), " exists in ", resolved.choices.length, " projects with the key ",
      resolved.id.split("-")[0], ". Show events from"];
    return el("div", { class: "timeline-project-choice" },
      el("span", {}, message),
      resolved.choices.length ? el("div", { class: "seg", role: "group", "aria-label": "Project" }, resolved.choices.map((project) => el("button", {
        type: "button", "aria-pressed": String(project === resolved.project), "data-focus": "timeline-project:" + project,
        onClick: () => changeFilters({ tl_project: project }, false, "timeline-project:" + project),
      }, ui.projects.name(project), el("span", { class: "faint id" }, project)))) : null);
  }

  const older = el("button", {
    type: "button", class: "btn small", "data-focus": "timeline-load-older", onClick: loadOlder,
  }, LOAD_OLDER);

  function loadOlder() {
    older.disabled = true;
    request.loadMore();
  }

  function restart() {
    state = empty(getSettings());
    request.reset();
    stale = false;
    list.replaceChildren();
    results.replaceChildren();
    footer.replaceChildren();
    remember(1);
    reload();
  }

  function render(resolved, selected, dates) {
    const { rows, cursor } = state;
    const active = panel.ownerDocument.activeElement;
    const focused = panel.contains(active) ? active.dataset.focus : null;
    const opened = new Set([...list.querySelectorAll("details[open]")].map((node) => node.closest("[data-event-id]").dataset.eventId));
    const choice = taskNotice(resolved);
    notice.replaceChildren(...(choice ? [choice] : []));
    let empty = null;
    if (dates === null) empty = "Enter a valid date range with From before To.";
    else if (resolved.issue !== null && resolved.choices.length) empty = "Choose a project above to see the events of " + resolved.id + ".";
    else if (resolved.issue === null && !rows.length) {
      const filtered = filteredTimeline(ui, selected.types) || selected.period !== ANY || Boolean(selected.task.trim());
      empty = filtered ? ["No events match these filters. ", filteredTimeline(ui, selected.types)
        ? el("button", { type: "button", class: "link-btn",
          onClick: () => changeFilters({ types: ui.vocabulary.timelineGroups.map(filterKey).join(",") }, false, null) }, SHOW_EVERY_TYPE) : null]
        : scope.task !== null ? EMPTY_BRANCH : scope.project !== null ? EMPTY_PROJECT : EMPTY_WORKSPACE;
    }
    results.replaceChildren();
    if (empty !== null) results.append(el("p", { class: "timeline-empty muted" }, empty));
    list.replaceChildren(...renderDays(ui, rows, cursor !== null));
    for (const node of list.querySelectorAll("[data-event-id]")) {
      if (opened.has(node.dataset.eventId)) node.querySelector("details").open = true;
    }
    if (stale) {
      footer.replaceChildren(el("div", { class: "timeline-stale", role: "status" },
        el("span", {}, "The history changed while you were loading older events, so the next page cannot follow on."),
        button("Restart from newest", restart, "btn small")));
    } else if (cursor !== null) {
      footer.replaceChildren(el("div", { class: "timeline-footer" }, older));
    } else if (rows.length) {
      footer.replaceChildren(el("div", { class: "timeline-footer muted" }, "Start of the history."));
    } else {
      footer.replaceChildren();
    }
    if (focused) focusControl(panel, focused);
  }

  return {
    panel, shortcut,
    get unavailable() { return state.unavailable; },
    update() {
      controls();
      view.clearTimeout(timer);
      timer = null;
      if (!typing) return reload();
      timer = view.setTimeout(() => {
        timer = null;
        reload();
      }, INPUT_DEBOUNCE_MS);
    },
    dispose() {
      view.clearTimeout(timer);
    },
    async refresh(projects, canApply, pages, changed) {
      if (timer !== null) return;
      const draft = getSettings();
      const current = () => canApply() && draft === getSettings();
      const requested = request.pending && state.cursor !== null;
      errorBox.replaceChildren();
      try {
        const task = await resolveTask(ui, scope, draft, projects);
        if (!current()) return;
        const partial = task.issue === "partial" && bounds(ui.clock, draft, ui.clock.now()) !== null;
        const append = requested && (draft === state.settings || partial);
        if (partial && !append) {
          if (!state.loaded) results.replaceChildren();
          notice.replaceChildren(taskNotice(task));
          return;
        }
        const selected = partial ? state.settings : draft;
        const resolved = partial ? await resolveTask(ui, scope, selected, projects) : task;
        if (!current()) return;
        return await read(current, pages, selected, append, changed, resolved, task);
      } catch (error) {
        if (!ui.api.isError(error, null) || ui.api.isUnreachable(error)) throw error;
        if (current()) errorBox.replaceChildren(operationError("Ori could not read the timeline.", error),
          button("Retry", reload, "btn small"));
      } finally {
        older.disabled = false;
      }
    },
  };

  async function read(current, pages, selected, append, changed, task, draftTask) {
    const loaded = selected === state.settings ? state.loaded : 0;
    const count = append ? loaded + 1 : loaded || pages;
    const next = append && !changed ? { ...state, rows: [...state.rows] } : { ...empty(selected), anchor: ui.clock.now() };
    const dates = bounds(ui.clock, selected, next.anchor);
    if (task.issue !== null || dates === null) {
      request.reset();
      state = { ...empty(selected), unavailable: task.unavailable };
      stale = false;
      render(task, selected, dates);
      return;
    }
    if (stale && selected === state.settings) return;
    const args = timelineArguments(ui, scope, selected, task, dates);
    if (task.unavailable.length) next.unavailable = reconcileProjects(next.unavailable, task.unavailable);
    try {
      do {
        const page = await ui.api.call(TIMELINE, next.cursor === null ? args : { ...args, cursor: next.cursor });
        if (!current()) return;
        next.rows.push(...page.items);
        next.unavailable = reconcileProjects(next.unavailable, page.unavailable);
        next.cursor = page.next_cursor;
        next.loaded += 1;
      } while (next.cursor !== null && next.loaded < count);
    } catch (error) {
      if (!ui.api.isError(error, CURSOR_STALE)) throw error;
      if (!current()) return;
      stale = true;
      render(draftTask, selected, dates);
      return;
    }
    if (selected !== state.settings) request.reset();
    state = next;
    stale = false;
    if (append) request.accept(state.loaded);
    render(draftTask, selected, dates);
    return true;
  }
}

function sameSettings(ui, incoming, selected) {
  return incoming.task === selected.task && incoming.project === selected.project && incoming.period === selected.period &&
    incoming.since === selected.since && incoming.until === selected.until &&
    encodeTypes(ui, incoming.types) === encodeTypes(ui, selected.types);
}

function applyFilters(current, patch) {
  const filters = { ...current };
  for (const [key, value] of Object.entries(patch)) {
    if (value === undefined) delete filters[key];
    else filters[key] = value;
  }
  return filters;
}

export function mountTimeline(ui, root, route) {
  let selected = settings(ui, route.filters);
  let pages = 1;
  let first = true;
  let invalidated = false;
  const warnings = listReadErrors(ui.readErrors);
  const focus = { key: null };
  const readErrors = el("div", { class: "timeline-read-errors" });
  const content = timelineContent(ui, { project: null, task: null }, () => selected, (patch, replace, key) => {
    const current = ui.router.route();
    const filters = applyFilters(current.filters, patch);
    if (ui.router.go({ ...current, filters }, { replace })) {
      if (replace) {
        pages = 1;
        ui.router.remember({ pages });
      }
      if (key !== null) {
        focus.key = key;
        focusControl(root, key);
      }
    }
  }, () => ui.live.reloadView(), (count) => {
    pages = count;
    ui.router.remember({ pages });
  });
  root.replaceChildren(el("section", { class: "timeline-page", "data-view": TIMELINE },
    pageHead(VIEW_TITLES.timeline, el("div", { class: "sub" }, el("span", {}, "Chronological ledger across projects (Logs opt-in)"), zoneLabel(ui.clock)), null),
    readErrors, content.panel));

  return {
    shortcut: content.shortcut,
    update(next) {
      const incoming = settings(ui, next.filters);
      if (sameSettings(ui, incoming, selected)) return true;
      selected = incoming;
      pages = ui.router.memory()?.pages ?? 1;
      content.update();
      return true;
    },
    async refresh(change) {
      if (first) {
        first = false;
        pages = ui.router.memory()?.pages ?? 1;
      }
      const overview = change.overview.status.projects;
      // A failed replacement leaves the old cursor visible, but Retry still needs the new head.
      if (change.invalidated) invalidated = true;
      const applied = await content.refresh(overview, change.canApply, pages, invalidated);
      if (applied) invalidated = false;
      if (!change.canApply()) return;
      const projects = reconcileProjects(overview, content.unavailable);
      readErrors.replaceChildren(...warnings(projects, applied));
      if (focus.key !== null) {
        focusControl(root, focus.key);
        focus.key = null;
      }
    },
    dispose() {
      content.dispose();
      root.replaceChildren();
    },
  };
}

export function timelinePanel(ui, scope) {
  const routed = scope.task === null;
  let filters = routed ? ui.router.route().filters : {};
  let selected = settings(ui, filters);
  let pages = routed ? ui.router.memory()?.pages ?? 1 : 1;
  let disposed = false;
  const content = timelineContent(ui, scope, () => selected, (patch, replace, key) => {
    if (routed) {
      const route = ui.router.route();
      if (ui.router.go({ ...route, filters: applyFilters(route.filters, patch) }, { replace }) && replace) {
        pages = 1;
        ui.router.remember({ pages });
      }
    } else {
      filters = applyFilters(filters, patch);
      update(filters);
    }
    if (key !== null) focusControl(content.panel, key);
  }, reload, (count) => {
    pages = count;
    if (routed) ui.router.remember({ pages });
  });

  function update(next) {
    const incoming = settings(ui, next);
    if (sameSettings(ui, incoming, selected)) return;
    selected = incoming;
    pages = routed ? ui.router.memory()?.pages ?? 1 : 1;
    content.update();
  }

  function reload() {
    ui.live.refreshPanel(panel);
  }

  const panel = {
    el: content.panel, shortcut: content.shortcut,
    update(next) {
      if (routed) update(next.filters);
      return true;
    },
    async refresh(change) {
      const current = () => !disposed && content.panel.isConnected && change.canApply();
      await content.refresh([], current, pages, change.projects !== undefined);
    },
    dispose() {
      disposed = true;
      content.dispose();
    },
  };
  return panel;
}
