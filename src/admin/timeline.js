// Timeline views, event rows and recent changes.
import { actor, dayKey, disclosure, el, ico, inputWithClear, operationError, projectReadErrors, renderMarkdown, statusChip, time, zoneLabel } from "/admin/dom.js";

const TIMELINE = "timeline";
const CREATED = "created";
const DECISION = "decision";
const STRUCTURE = "structure";
const STATUS = "status";
const NOTE = "note";
const LOG = "log";
const ANY = "any";
const CUSTOM = "custom";
const CURSOR_STALE = "cursor_stale";
const NOT_FOUND = "not_found";
const PAGE_LIMIT = 50;
const HOUR_MS = 3600000;
const FULL_TASK_ID = /^([A-Z0-9]+)-[A-Z]+-\d+$/;
const CHIPS = Object.freeze({
  status: "Status", note: "Notes", log: "Logs", decision: "Decisions", artifact: "Files",
  flow: "Flows", structure: "Created, moved, archived",
});
const TASK_DELAY = 150;
const PERIODS = Object.freeze({ any: "Any time", "24h": "Last 24 hours", "7d": "Last 7 days", custom: "Custom range…" });
const HOURS = Object.freeze({ "24h": 24, "7d": 168 });
const VERBS = Object.freeze({
  created: "created", note: "added a note to", log: "logged progress on", task_answer: "answered",
  task_reopen: "reopened the decision", archive: "archived", branch_archive: "archived",
  reopen: "restored", branch_reopen: "restored", move: "moved", updated: "edited",
  artifact_add: "stored a new revision of", artifact_replace: "stored a new revision of",
  artifact_link: "linked", artifact_remove: "removed", task_link: "linked", task_unlink: "unlinked",
  flow_start: "started a flow on", flow_pause: "paused the flow on", flow_await: "is waiting for a reply on",
  flow_resume: "resumed the flow on", flow_close: "closed the flow on", flow_retired: "retired the flow on",
  flow_budget_adopt: "set a budget on", flow_pass_reserve: "started pass", flow_pass_finish: "finished pass",
  import: "imported",
});
const LOAD_OLDER = "Load older";
const SHOW_EVERY_TYPE = "Show every type";
const EMPTY_WORKSPACE = "No events yet. Changes appear here as you and your agents work.";
const EMPTY_PROJECT = "Nothing has happened in this project yet.";
const EMPTY_BRANCH = "Nothing has happened on this branch yet.";

function categoryIcon(key) {
  return ico("tl" + key[0].toUpperCase() + key.slice(1));
}

function category(item) {
  const type = item.type;
  if (type === CREATED) return item.task_type === DECISION ? DECISION : STRUCTURE;
  if (type.startsWith("artifact_")) return "artifact";
  if (type.startsWith("flow_")) return "flow";
  if (type === "task_answer" || type === "task_reopen") return DECISION;
  return type === STATUS || type === NOTE || type === LOG ? type : STRUCTURE;
}

function statusTransition(ui, item) {
  return el("span", { class: "timeline-transition timeline-verb" },
    [item.previous_status, item.new_status].flatMap((status, i) => status ? [
      i && item.previous_status
        ? [el("span", { class: "faint", "aria-hidden": "true" }, "→"), el("span", { class: "sr" }, " to ")]
        : null,
      statusChip(ui.vocabulary, { status, type: item.task_type, resolution: null }, { fit: true }),
    ] : []));
}

function eventVerb(item) {
  const verb = VERBS[item.type];
  if (item.type === CREATED && item.task_type === DECISION) return "asked";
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
      return el("div", {}, item.wait_key ? [el("span", { class: "id" }, item.wait_key), ": "] : null, item.reason);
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

function eventDetails(item) {
  const fields = {
    Event: item.event_id,
    Revision: item.revision ?? item.artifact_change?.revision ?? item.artifact_change?.previous_revision,
    Recorded: item.recorded_at ?? item.recorded_date,
    Session: item.author?.session,
  };
  const details = disclosure([ico("chevronRight"), "Details"], el("dl", {}, Object.entries(fields).flatMap(([label, value]) =>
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
  if (!item.task_id) return el("span", { class: "timeline-target" }, "Project files");
  return el("button", {
    type: "button", class: "timeline-target", "data-focus": "timeline-event:" + item.event_id,
    onClick: () => item.task_type === DECISION
      ? ui.dialogs.openDecision({ project: item.project, id: item.task_id })
      : ui.dialogs.openTask({ project: item.project, id: item.task_id }),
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
        let cursor = item.cursor;
        let json = "";
        do {
          const page = await ui.api.call("task_read", { project: item.project, task: item.task_id, cursor });
          json += page.text;
          cursor = page.next_cursor;
        } while (cursor !== null);
        const full = eventBody(ui, JSON.parse(json), false);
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
  return renderEvent(ui, item, mini, ui.router.route().project === null);
}

function renderEvent(ui, item, mini, showProject) {
  const group = category(item);
  const verb = item.type === STATUS ? statusTransition(ui, item) : el("span", { class: "muted timeline-verb" }, eventVerb(item));
  const attributes = { "data-list": "preview", "data-project": item.project,
    "data-task-id": item.task_id, "data-event-id": item.event_id, "data-event-type": item.type, "data-category": group, "data-author-kind": item.author?.kind };
  if (mini) {
    const filters = {
      ...item.task_id ? { tl_task: item.task_id, tl_project: item.project } : {},
      ...item.type === LOG ? { types: Object.keys(CHIPS).join(",") } : {},
    };
    const href = ui.router.href({ view: TIMELINE, project: null, tab: null, dialog: null, form: null, search: null,
      filters });
    const body = eventBody(ui, item, mini);
    const target = item.task_id ? el("span", { class: "id" }, item.task_id) : eventTarget(ui, item);
    const line = item.type === STATUS
      ? [actor(item.author), el("span", { class: "sr" }, " changed"), " ", target,
        el("span", { class: "faint", "aria-hidden": "true" }, ":"),
        el("span", { class: "sr" }, item.previous_status ? " from" : " to"), " ", verb]
      : [actor(item.author), " ", verb, " ", target];
    return el("a", { ...attributes, href, class: "timeline-mini", "data-preview": "event" },
      eventTime(ui, item), el("div", {}, el("div", { class: "timeline-mini-line" }, line),
        body ? el("div", { class: "timeline-event-body" }, body) : null));
  }
  const content = eventBody(ui, item, mini);
  const body = el("div", { class: "timeline-event-body" }, content);
  if (item.truncated && item.cursor) expandEvent(ui, item, body);
  return el("article", { ...attributes, class: "timeline-event" },
    eventTime(ui, item), el("span", { class: "timeline-glyph", "aria-hidden": "true" }, categoryIcon(group)),
    el("div", {},
      el("div", { class: "timeline-line" }, actor(item.author), " ", verb,
        " ", showProject ? el("span", { class: "timeline-subject" }, eventTarget(ui, item),
          " ", el("span", { class: "timeline-project" }, ui.projects.name(item.project))) : eventTarget(ui, item)),
      content || item.truncated ? body : null, eventDetails(item)));
}

export function recentList(ui, items) {
  return el("div", { "data-component": "recent-list", "data-list": "preview" },
    items.map((item) => eventRow(ui, item, { mini: true })));
}

function settings(filters) {
  return {
    types: new Set(Object.keys(CHIPS).filter((key) => filters.types === undefined ? key !== LOG : filters.types.split(",").includes(key))),
    period: Object.hasOwn(PERIODS, filters.period) ? filters.period : ANY,
    since: filters.since ?? "", until: filters.until ?? "", task: filters.tl_task ?? "",
    project: filters.tl_project ?? null,
  };
}

function encodeTypes(types) {
  const ordered = Object.keys(CHIPS).filter((key) => types.has(key));
  return ordered.length === Object.keys(CHIPS).length - 1 && !types.has(LOG) ? undefined : ordered.join(",");
}

function filteredTimeline(types) {
  return encodeTypes(types) !== undefined;
}

function eventTypes(ui, types) {
  return ui.vocabulary.timelineTypes.filter((type) => type === CREATED
    ? types.has(DECISION) || types.has(STRUCTURE)
    : types.has(category({ type })));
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
  if (!id || scope.task !== null) return { id: scope.task, project: scope.project, choices: [], issue: null };
  const match = FULL_TASK_ID.exec(id);
  if (match === null) return { id, issue: "partial", choices: [] };
  const paths = scope.project === null
    ? projects.filter((row) => ui.projects.key(row.project) === match[1] && !row.error).map((row) => row.project)
    : [scope.project];
  const hits = await Promise.all(paths.map(async (project) => {
    try {
      await ui.api.call("task_show", { project, task: id });
      return project;
    } catch (error) {
      if (!ui.api.isError(error, NOT_FOUND)) throw error;
      return null;
    }
  }));
  const choices = hits.filter((project) => project !== null);
  if (!choices.length) return { id, issue: "unknown", choices };
  const project = choices.includes(filters.project) ? filters.project : choices.length === 1 ? choices[0] : null;
  return { id, project, choices, issue: project === null ? "choose" : null };
}

function timelineArguments(ui, scope, filters, task, dates) {
  const types = eventTypes(ui, filters.types);
  return {
    ...task.project === null ? { all: true } : { project: task.project },
    ...task.id === null ? {} : { task: task.id },
    ...scope.task === null ? {} : { descendants: true },
    ...dates,
    ...filteredTimeline(filters.types) && types.length ? { event: types } : {},
    limit: PAGE_LIMIT,
  };
}

function renderDays(ui, rows, showProject) {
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
    days.at(-1).append(renderEvent(ui, item, false, showProject));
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
  const panel = el("div", { class: "panel timeline-panel", "data-component": "timeline-panel",
    "data-project": scope.task === null ? scope.project : null }, errorBox, filters, notice, results, list, footer);
  let rows = [];
  let cursor = null;
  let count = 1;
  let loaded = 0;
  let more = false;
  let stale = false;
  let anchor = null;
  let seenSettings = getSettings();
  const chipButtons = Object.entries(CHIPS).map(([key, label]) => el("button", {
    type: "button", class: "filter-chip", "data-focus": "timeline-type:" + key,
    onClick: () => {
      const types = new Set(getSettings().types);
      if (types.has(key)) types.delete(key);
      else types.add(key);
      changeFilters({ types: encodeTypes(types) }, false, "timeline-type:" + key);
    },
  }, categoryIcon(key), label));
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
  const range = el("span", { class: "timeline-range" }, el("label", {}, "From", since), el("label", {}, "To", until));
  filters.append(...chipButtons);
  if (scope.task === null) {
    filters.append(el("span", { class: "timeline-filter-space" }), el("label", {}, "Task", taskField.wrap),
      el("label", {}, "Period", period), range);
  }

  function controls() {
    const selected = getSettings();
    Object.keys(CHIPS).forEach((key, index) => chipButtons[index].setAttribute("aria-pressed", String(selected.types.has(key))));
    if (taskInput.value !== selected.task) taskInput.value = selected.task;
    taskField.sync();
    period.value = selected.period;
    range.hidden = selected.period !== CUSTOM;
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
    if (resolved.choices.length < 2) return null;
    return el("div", { class: "timeline-project-choice" },
      el("span", {}, el("span", { class: "id" }, resolved.id), " exists in ", resolved.choices.length, " projects with the key ",
        resolved.id.split("-")[0], ". Show events from"),
      el("div", { class: "seg", role: "group", "aria-label": "Project" }, resolved.choices.map((project) => el("button", {
        type: "button", "aria-pressed": String(project === resolved.project), "data-focus": "timeline-project:" + project,
        onClick: () => changeFilters({ tl_project: project }, false, "timeline-project:" + project),
      }, ui.projects.name(project), el("span", { class: "faint id" }, project)))));
  }

  function loadOlder() {
    more = true;
    count += 1;
    remember(count);
    reload();
  }

  function restart() {
    rows = [];
    cursor = null;
    count = 1;
    loaded = 0;
    more = false;
    stale = false;
    remember(count);
    reload();
  }

  function render(resolved, selected, dates) {
    const active = panel.ownerDocument.activeElement;
    const focused = panel.contains(active) ? active.dataset.focus : null;
    const opened = new Set([...list.querySelectorAll("details[open]")].map((node) => node.closest("[data-event-id]").dataset.eventId));
    const visible = rows.filter((row) => selected.types.has(category(row)));
    const choice = taskNotice(resolved);
    notice.replaceChildren(...(choice ? [choice] : []));
    let empty = null;
    if (dates === null) empty = "Enter a valid date range with From before To.";
    else if (resolved.issue === "choose") empty = "Choose a project above to see the events of " + resolved.id + ".";
    else if (resolved.issue === null && !visible.length) {
      const filtered = filteredTimeline(selected.types) || selected.period !== ANY || Boolean(selected.task.trim());
      empty = filtered ? ["No events match these filters. ", filteredTimeline(selected.types)
        ? el("button", { type: "button", class: "link-btn",
          onClick: () => changeFilters({ types: Object.keys(CHIPS).join(",") }, false, null) }, SHOW_EVERY_TYPE) : null]
        : scope.task !== null ? EMPTY_BRANCH : scope.project !== null ? EMPTY_PROJECT : EMPTY_WORKSPACE;
    }
    results.replaceChildren(...(empty === null ? [] : [el("p", { class: "timeline-empty muted" }, empty)]));
    list.replaceChildren(...renderDays(ui, visible, scope.project === null));
    for (const node of list.querySelectorAll("[data-event-id]")) {
      if (opened.has(node.dataset.eventId)) node.querySelector("details").open = true;
    }
    if (stale) {
      footer.replaceChildren(el("div", { class: "timeline-stale", role: "status" },
        el("span", {}, "The history changed while you were loading older events, so the next page cannot follow on."),
        el("button", { type: "button", class: "btn small", onClick: restart }, "Restart from newest")));
    } else if (cursor !== null) {
      footer.replaceChildren(el("div", { class: "timeline-footer" }, el("button", {
        type: "button", class: "btn small", "data-focus": "timeline-load-older",
        onClick: (event) => { event.currentTarget.disabled = true; loadOlder(); },
      }, LOAD_OLDER)));
    } else if (rows.length) {
      footer.replaceChildren(el("div", { class: "timeline-footer muted" }, "Start of the history."));
    } else {
      footer.replaceChildren();
    }
    if (focused) focusControl(panel, focused);
  }

  return {
    panel,
    update() {
      controls();
      view.clearTimeout(timer);
      timer = null;
      if (!typing) return reload();
      timer = view.setTimeout(() => {
        timer = null;
        reload();
      }, TASK_DELAY);
    },
    dispose() {
      view.clearTimeout(timer);
    },
    async refresh(projects, canApply, pages) {
      if (timer !== null) return;
      const selected = getSettings();
      errorBox.replaceChildren();
      try {
        await read(projects, canApply, pages, selected);
      } catch (error) {
        if (!ui.api.isError(error, null) || ui.api.isUnreachable(error)) throw error;
        if (canApply() && selected === getSettings()) errorBox.replaceChildren(operationError("Ori could not read the timeline.", error),
          el("button", { type: "button", class: "btn small", onClick: reload }, "Retry"));
      }
    },
  };

  async function read(projects, canApply, pages, selected) {
    if (selected !== seenSettings) {
      seenSettings = selected;
      cursor = null;
      loaded = 0;
      stale = false;
      more = false;
      count = pages;
    } else if (loaded === 0 && !more && !stale) {
      count = pages;
    }
    const append = more && cursor !== null && count === loaded + 1;
    if (!append) anchor = ui.clock.now();
    const dates = bounds(ui.clock, selected, anchor);
    const task = await resolveTask(ui, scope, selected, projects);
    const current = () => canApply() && selected === getSettings();
    if (!current()) return;
    if (task.issue === "partial") {
      results.replaceChildren();
      notice.replaceChildren(taskNotice(task));
      footer.replaceChildren();
      return;
    }
    if (task.issue !== null || dates === null) {
      rows = [];
      cursor = null;
      render(task, selected, dates);
      return;
    }
    if (stale) return;
    const args = timelineArguments(ui, scope, selected, task, dates);
    const nextRows = append ? [...rows] : [];
    let nextCursor = append ? cursor : null;
    let nextLoaded = append ? loaded : 0;
    try {
      do {
        const page = await ui.api.call(TIMELINE, nextCursor === null ? args : { ...args, cursor: nextCursor });
        if (!current()) return;
        nextRows.push(...page.items);
        nextCursor = page.next_cursor;
        nextLoaded += 1;
      } while (nextCursor !== null && nextLoaded < count);
    } catch (error) {
      if (!ui.api.isError(error, CURSOR_STALE)) throw error;
      if (!current()) return;
      stale = true;
      more = false;
      count = loaded || 1;
      remember(count);
      render(task, selected, dates);
      return;
    }
    rows = nextRows;
    cursor = nextCursor;
    loaded = nextLoaded;
    count = loaded;
    more = false;
    render(task, selected, dates);
  }
}

function focusControl(root, key) {
  const control = [...root.querySelectorAll("[data-focus]")].find((node) => node.dataset.focus === key);
  if (control) control.focus({ preventScroll: true });
}

function sameSettings(incoming, selected) {
  return incoming.task === selected.task && incoming.project === selected.project && incoming.period === selected.period &&
    incoming.since === selected.since && incoming.until === selected.until &&
    encodeTypes(incoming.types) === encodeTypes(selected.types);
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
  let selected = settings(route.filters);
  let pages = 1;
  let first = true;
  let projects = [];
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
    el("div", { class: "page-head" }, el("div", {}, el("h1", {}, "Timeline"),
      el("div", { class: "sub" }, el("span", {}, "Changes across all projects, newest first"), zoneLabel(ui.clock)))),
    readErrors, content.panel));

  return {
    update(next) {
      const incoming = settings(next.filters);
      if (sameSettings(incoming, selected)) return true;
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
      projects = change.overview.status.projects;
      await content.refresh(projects, change.canApply, pages);
      if (!change.canApply()) return;
      readErrors.replaceChildren(...projectReadErrors(ui, projects, () => projects));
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
  let selected = settings(filters);
  let pages = 1;
  let disposed = false;
  const content = timelineContent(ui, scope, () => selected, (patch, replace, key) => {
    if (routed) {
      const route = ui.router.route();
      ui.router.go({ ...route, filters: applyFilters(route.filters, patch) }, { replace });
    } else {
      filters = applyFilters(filters, patch);
      update(filters);
    }
    if (key !== null) focusControl(content.panel, key);
  }, reload, (count) => { pages = count; });

  function update(next) {
    const incoming = settings(next);
    if (sameSettings(incoming, selected)) return;
    selected = incoming;
    pages = 1;
    content.update();
  }

  function reload() {
    ui.live.refreshPanel(panel);
  }

  const panel = {
    el: content.panel,
    update(next) {
      if (routed) update(next.filters);
      return true;
    },
    async refresh(change) {
      const current = () => !disposed && content.panel.isConnected && change.canApply();
      await content.refresh([], current, pages);
    },
    dispose() {
      disposed = true;
      content.dispose();
    },
  };
  return panel;
}
