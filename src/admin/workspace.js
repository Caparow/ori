// Workspace views share the shell's project and flow overview.
import { budgetSummary, el, flowBadge, ico, inputWithClear, needsInput, plural, projectReadErrors, queueRow, stateCounts, statusOptions, time, waitLabel, zoneLabel } from "/admin/dom.js";
import { maxIdWidth, readExpansion, treeRows, writeExpansion } from "/admin/tree.js";

const TASKS = "tasks";
const FLOWS = "flows";
const PROJECTS = "projects";
const OPEN = "open";
const ALL = "all";
const CLOSED = "closed";
const ACTIVE = "active";
const DECISION = "decision";
const PAGE_LIMIT = 50;
const STALE_RESTARTS = 3;
const CURSOR_STALE = "cursor_stale";
const DEBOUNCE_MS = 150;
const PHONE_QUERY = "(max-width: 760px)";
const FILTER_PLACEHOLDER = "Filter by ID, title, description, requirements or notes";
const PHONE_PLACEHOLDER = "Filter by ID, title or notes";
const TASK_VIEWS = Object.freeze({ open: "current", all: "all", archived: "archived" });
const TASK_LABELS = Object.freeze({ open: "Open", all: "All", archived: "Archived" });
const FLOW_LABELS = Object.freeze({
  active: "Active", waiting: "Waiting", running: "Running", paused: "Paused", closed: "Closed", all: "All",
});
const FLOW_ORDER = Object.freeze({ waiting: 0, running: 1, paused: 2, closed: 3 });
const PROJECT_LABELS = Object.freeze({ open: "With open work", all: "All registered" });
const NO_MATCHES = "No task in any project matches these filters.";
const SHOWN = " shown";
const LOAD_MORE = "Load more";
const CLEAR_FILTERS = "Clear filters";
const FOCUS_PREFIX = "workspace:";

function workspacePage(ui, root, view, title, sub, actions, ...contents) {
  root.replaceChildren(el("section", { class: "workspace-page", "data-view": view },
    el("div", { class: "page-head" }, el("div", {}, el("h1", {}, title),
      el("div", { class: "sub" }, sub, zoneLabel(ui.clock))), actions), contents));
}

function choice(value, labels, initial) {
  return Object.hasOwn(labels, value) ? value : initial;
}

function segments(labels, current, label, focus, choose, counts) {
  return el("div", { class: "seg", role: "group", "aria-label": label },
    Object.entries(labels).map(([value, text]) => el("button", {
      type: "button", "aria-pressed": String(value === current), "data-focus": focus + value,
      onClick: () => choose(value),
    }, text, counts === null ? null : el("span", { class: "tabcount" }, counts[value]))));
}

function navigateFilter(ui, key, value, initial) {
  const route = ui.router.route();
  const filters = { ...route.filters };
  if (value === initial) delete filters[key];
  else filters[key] = value;
  return ui.router.go({ ...route, filters }, { replace: false });
}

function focusControl(root, key) {
  const control = [...root.querySelectorAll("[data-focus]")].find((node) => node.dataset.focus === key);
  if (control) control.focus({ preventScroll: true });
}

function projectHref(ui, project) {
  return ui.router.href({ view: "project", project, tab: TASKS, filters: {}, dialog: null, form: null, search: null });
}

function projectMark(ui, project) {
  const key = ui.projects.key(project);
  return el("span", { class: "mark", "aria-hidden": "true" }, key === null ? "··" : key.slice(0, 2));
}

function taskFilters(ui, route) {
  const f = route.filters;
  return {
    view: choice(f.wfilter, TASK_LABELS, OPEN),
    text: f.wq ?? "",
    type: f.wtype === DECISION ? "" : choice(f.wtype, ui.vocabulary.kinds, ""),
    status: choice(f.wstatus, ui.vocabulary.status, ""),
    flow: choice(f.wflow, FLOW_ORDER, ""),
    roots: f.wroot === "1",
  };
}

function treeContext(filters) {
  return !filters.roots && Boolean(filters.type || filters.status || filters.flow);
}

async function taskPages(ui, filters, count) {
  const text = filters.text.trim();
  const args = {
    all: true, view: TASK_VIEWS[filters.view], exclude_decisions: true, limit: PAGE_LIMIT,
    ...text ? { text } : {},
    ...filters.type ? { type: filters.type } : {},
    ...filters.status ? { status: filters.status } : {},
    ...filters.flow ? { flow_state: filters.flow } : {},
    ...filters.roots ? { root: true } : {},
    ...treeContext(filters) ? { tree_context: true } : {},
  };
  for (let restart = 0; ; restart += 1) {
    const rows = new Map();
    let pages = 0;
    let cursor = null;
    try {
      do {
        const page = await ui.api.call("task_list", cursor === null ? args : { ...args, cursor });
        for (const row of page.items) {
          const key = row.project + "\n" + row.id;
          if (!rows.has(key) || !row.context) rows.set(key, row);
        }
        cursor = page.next_cursor;
        pages += 1;
      } while (cursor !== null && pages < count);
      return { rows: [...rows.values()], pages, cursor };
    } catch (error) {
      if (!ui.api.isError(error, CURSOR_STALE) || restart === STALE_RESTARTS) throw error;
    }
  }
}

export function mountTasks(ui, root, route) {
  const win = root.ownerDocument.defaultView;
  const phone = win.matchMedia(PHONE_QUERY);
  let filters = taskFilters(ui, route);
  let pages = 1;
  let selection = null;
  let remembered = null;
  let first = true;
  let projects = [];
  let typing = false;
  let disposed = false;
  let requestGen = 0;
  let debounceTimer = 0;
  const expandedByProject = new Map();
  const overridesByProject = new Map();

  function cancelDebounce() {
    if (debounceTimer) {
      win.clearTimeout(debounceTimer);
      debounceTimer = 0;
    }
  }

  function invalidate() {
    cancelDebounce();
    requestGen += 1;
  }

  const input = el("input", {
    type: "text",
    value: filters.text,
    autocomplete: "off",
    placeholder: phone.matches ? PHONE_PLACEHOLDER : FILTER_PLACEHOLDER,
    "aria-label": "Filter tasks in all projects",
    "data-focus": "workspace-task-text",
    onInput: () => {
      const current = ui.router.route();
      const next = { ...current.filters };
      if (input.value) next.wq = input.value;
      else delete next.wq;
      typing = true;
      try {
        ui.router.go({ ...current, filters: next }, { replace: true });
      } finally {
        typing = false;
      }
    },
  });
  const syncPlaceholder = () => {
    input.placeholder = phone.matches ? PHONE_PLACEHOLDER : FILTER_PLACEHOLDER;
  };
  phone.addEventListener("change", syncPlaceholder);
  const clearText = () => {
    const current = ui.router.route();
    const next = { ...current.filters };
    delete next.wq;
    invalidate();
    ui.router.go({ ...current, filters: next }, { replace: true });
  };
  const inputWrap = inputWithClear(input, clearText, { searchIcon: true });

  const changeFilter = (key, value, initial) => {
    invalidate();
    if (navigateFilter(ui, key, value, initial)) {
      focusControl(root, FOCUS_PREFIX + key + ":" + (key === "wfilter" ? value : ""));
    }
  };
  const show = segments(TASK_LABELS, filters.view, "Show", FOCUS_PREFIX + "wfilter:",
    (value) => { if (value !== filters.view) changeFilter("wfilter", value, OPEN); }, null);
  const type = Object.fromEntries(Object.entries(ui.vocabulary.kinds).filter(([key]) => key !== DECISION));
  const flow = { running: "Flow running", waiting: FLOW_LABELS.waiting, paused: "Flow paused", closed: "Flow closed" };
  const clear = () => {
    const current = ui.router.route();
    const next = { ...current.filters };
    for (const key of ["wq", "wtype", "wstatus", "wflow", "wroot"]) delete next[key];
    if (Object.keys(next).length === Object.keys(current.filters).length) return;
    invalidate();
    if (ui.router.go({ ...current, filters: next }, { replace: false })) focusControl(root, "workspace-task-text");
  };
  const clearButton = () => el("button", { type: "button", class: "link-btn", onClick: clear }, CLEAR_FILTERS);
  const clearControl = clearButton();
  const advanced = el("div", { class: "workspace-task-filters" },
    select("Type", "wtype", "Any type", type, filters.type),
    select("Status", "wstatus", "Any status", Object.fromEntries(statusOptions(ui.vocabulary)), filters.status),
    select("Flow", "wflow", "Any flow", flow, filters.flow),
    el("button", { type: "button", class: "filter-chip", "data-focus": FOCUS_PREFIX + "wroot:",
      "aria-pressed": String(filters.roots), onClick: () => changeFilter("wroot", filters.roots ? "" : "1", ""),
    }, "Top-level only"), clearControl);
  const groups = el("div", {});
  const footer = el("div", { class: "more-row", hidden: true });
  const load = el("button", { type: "button", class: "btn small", "data-focus": "workspace-load-more",
    onClick: () => {
      load.disabled = true;
      pages += 1;
      ui.router.remember({ pages });
      ui.live.reloadView().finally(() => { load.disabled = false; });
    },
  }, LOAD_MORE);
  const note = el("span", {});
  const subtitle = el("span", {}, "Every project's tree, in the same order as on its project page");
  const panel = el("div", { class: "panel workspace-tasks-panel" },
    el("div", { class: "tree-tools" }, inputWrap.wrap, show),
    advanced,
    el("div", { class: "tree-cols", "aria-hidden": "true" }, el("span", {}), el("span", { class: "col-task" }, "Task"),
      el("span", {}), el("span", { class: "col-status" }, "Status")),
    groups,
    footer);
  workspacePage(ui, root, TASKS, "All tasks", subtitle, null, panel);
  showClear();

  function select(label, key, any, labels, current) {
    const control = el("select", { class: "ctrl-select", "data-focus": FOCUS_PREFIX + key + ":", onChange: () => changeFilter(key, control.value, "") },
      Object.entries({ "": any, ...labels }).map(([value, text]) => el("option", { value, selected: value === current }, text)));
    return el("label", {}, label, control);
  }

  function showClear() {
    clearControl.hidden = !(filters.text || filters.type || filters.status || filters.flow || filters.roots);
  }

  function forcedOpen() {
    return Boolean(filters.text.trim()) || treeContext(filters);
  }

  function rememberExpansion() {
    ui.router.remember({ expanded: [...expandedByProject].flatMap(([project, ids]) =>
      [...ids].map((id) => ({ project, id }))) });
  }

  function onActivate(project, expanded, row, action) {
    if (action === "open") {
      ui.dialogs.openTask({ project, id: row.id });
    } else if (action === "select") {
      selection = { project, id: row.id };
      ui.router.remember({ selection });
    } else {
      const overrides = overridesByProject.get(project);
      overrides.set(row.id, expanded.has(row.id));
      if (!forcedOpen()) {
        const saved = readExpansion(ui.storage);
        writeExpansion(ui.storage, project, { ...saved[project], [row.id]: expanded.has(row.id) });
        rememberExpansion();
      }
    }
  }

  function render(loaded, flows) {
    const active = groups.contains(root.ownerDocument.activeElement) ? root.ownerDocument.activeElement.dataset.focus : null;
    const idCol = maxIdWidth(loaded.rows);
    if (idCol) panel.style.setProperty("--id-col", idCol);
    else panel.style.removeProperty("--id-col");
    const byProject = new Map();
    for (const row of loaded.rows) {
      if (!byProject.has(row.project)) byProject.set(row.project, []);
      byProject.get(row.project).push(row);
    }
    const filtered = forcedOpen();
    const saved = filtered ? {} : readExpansion(ui.storage);
    const flowByTask = new Map(flows.map((flow) => [flow.project + "\n" + flow.task_id, flow]));
    let matches = 0;
    expandedByProject.clear();
    const parts = projects.flatMap((entry) => {
      const project = entry.project;
      const rows = byProject.get(project) ?? [];
      if (!entry.error && !rows.length) return [];
      const name = ui.projects.name(project);
      const count = rows.filter((row) => !row.context).length;
      const header = el("div", { class: "workspace-group-head" }, projectMark(ui, project), el("b", {}, name),
        entry.error ? null : el("span", { class: "faint" }, count + SHOWN),
        el("a", { class: "link-btn workspace-open-project", href: projectHref(ui, project),
          "data-focus": "workspace-open-project:" + project }, "Open project"));
      if (entry.error) return [el("section", { class: "workspace-task-group", "data-project": project }, header,
        el("div", { class: "workspace-read-error" }, projectReadErrors(ui, [entry], () => projects)))];

      matches += count;
      const savedForProject = saved[project] ?? {};
      const overrides = overridesByProject.get(project) ?? new Map();
      if (remembered !== null) {
        const ids = new Set(remembered.filter((ref) => ref.project === project).map((ref) => ref.id));
        for (const row of rows) if (row.has_children) overrides.set(row.id, ids.has(row.id));
      }
      overridesByProject.set(project, overrides);
      const expanded = new Set(rows.filter((row) => row.has_children && !filters.roots &&
        (overrides.get(row.id) ?? (filtered || (savedForProject[row.id] ?? row.status !== CLOSED)))).map((row) => row.id));
      expandedByProject.set(project, expanded);
      const tree = treeRows(ui, rows.map((row) => ({
        ...row, has_children: !filters.roots && row.has_children, parent: filters.roots ? null : row.parent,
        desc: filters.roots && row.next ? [row.next, row.desc].filter(Boolean).join(" · ") : row.desc,
        flow: flowByTask.get(project + "\n" + row.id) ?? null,
      })), {
        project, expanded, selection: selection && selection.project === project ? selection.id : null,
        onActivate: (row, action) => onActivate(project, expanded, row, action),
      });
      return [el("section", { class: "workspace-task-group", "data-project": project }, header,
        el("div", { class: "tree", role: "tree", "aria-label": name + " tasks" }, tree))];
    });
    const more = loaded.cursor !== null;
    if (!matches && !more) parts.push(el("div", { class: "empty-tree" }, NO_MATCHES, " ", clearButton()));
    groups.replaceChildren(...parts);
    footer.hidden = !more && !matches;
    note.replaceChildren(matches + SHOWN + (more ? "." : ", all loaded."),
      el("span", { class: "kbd-hint" }, " Use ",
        el("span", { class: "kbd" }, "↑"), " ", el("span", { class: "kbd" }, "↓"), " to move, ",
        el("span", { class: "kbd" }, "←"), " ", el("span", { class: "kbd" }, "→"), " to collapse or expand, ",
        el("span", { class: "kbd" }, "Enter"), " to open."));
    footer.replaceChildren(...(more ? [load, note] : [note]));
    if (active) focusControl(root, active);
  }

  return {
    update(next) {
      const incoming = taskFilters(ui, next);
      if (Object.keys(incoming).some((key) => key !== "text" && incoming[key] !== filters[key])) {
        invalidate();
        return false;
      }
      if (incoming.text === filters.text) return true;
      filters = incoming;
      if (input.value !== filters.text) {
        input.value = filters.text;
        inputWrap.sync();
      }
      const memory = ui.router.memory();
      pages = typing ? 1 : memory?.pages ?? 1;
      remembered = forcedOpen() ? null : memory?.expanded ?? null;
      if (!typing) selection = memory?.selection ?? null;
      overridesByProject.clear();
      if (typing) ui.router.remember({ pages });
      showClear();
      invalidate();
      if (typing) {
        debounceTimer = win.setTimeout(() => {
          debounceTimer = 0;
          if (!disposed) ui.live.reloadView();
        }, DEBOUNCE_MS);
      } else {
        ui.live.reloadView();
      }
      return true;
    },
    async refresh(change) {
      if (first) {
        first = false;
        const memory = ui.router.memory();
        pages = memory?.pages ?? 1;
        selection = memory?.selection ?? null;
        remembered = forcedOpen() ? null : memory?.expanded ?? null;
      }
      cancelDebounce();
      const gen = requestGen;
      const request = { ...filters };
      const loaded = await taskPages(ui, request, pages);
      if (disposed || gen !== requestGen || !change.canApply()) return;
      pages = loaded.pages;
      projects = change.overview.status.projects;
      if (forcedOpen()) overridesByProject.clear();
      render(loaded, change.overview.flows);
      remembered = null;
    },
    dispose() {
      disposed = true;
      invalidate();
      phone.removeEventListener("change", syncPlaceholder);
      root.replaceChildren();
    },
  };
}

function overviewView(ui, root, route, key, labels, initial, render) {
  let current = choice(route.filters[key], labels, initial);
  let refocus = false;
  return {
    update(next) {
      const value = choice(next.filters[key], labels, initial);
      if (value !== current) {
        current = value;
        refocus = true;
        ui.live.reloadView();
      }
      return true;
    },
    async refresh(change) {
      const active = root.contains(root.ownerDocument.activeElement) ? root.ownerDocument.activeElement.dataset.focus : null;
      const focus = FOCUS_PREFIX + key + ":";
      render(current, change.overview, focus, (value) => {
        if (value !== current) navigateFilter(ui, key, value, initial);
      });
      if (refocus) focusControl(root, focus + current);
      else if (active) focusControl(root, active);
      refocus = false;
    },
    dispose() {
      root.replaceChildren();
    },
  };
}

function compareFlows(a, b) {
  const order = FLOW_ORDER[a.state] - FLOW_ORDER[b.state];
  if (order || a.since === b.since) return order;
  if (a.since === null) return 1;
  if (b.since === null) return -1;
  return b.since.localeCompare(a.since);
}

function flowRow(ui, flow) {
  const { project, task_id: id, state, checkpoint, outcome, wait, budget, budget_root: budgetRoot } = flow;
  const detail = state === "waiting"
    ? [el("span", { class: "muted" }, waitLabel(wait, true)), ": ", wait.reason]
    : state === CLOSED ? outcome && ["Outcome: ", outcome] : checkpoint && ["Handoff: ", checkpoint];
  const row = queueRow({
    project, id, title: flow.title, chip: null, list: "items",
    context: [ui.projects.name(project), ...flow.ancestors.map((ancestor) => ancestor.title)].join(" / "),
    reason: detail ? el("span", {}, detail) : null,
    side: [flowBadge(state), flow.since ? el("span", {}, "since ", time(flow.since, ui.clock, { format: "relative" })) : null],
    onActivate: () => ui.dialogs.openTask({ project, id }, "flow"),
  });
  row.dataset.focus = "workspace-flow:" + project + "#" + id;
  if (budget) {
    row.append(el("span", { class: "workspace-flow-budget" }, budgetSummary(budget, ui.clock)));
  } else if (budgetRoot) {
    row.append(el("span", { class: "workspace-flow-budget" }, "Counts against the budget of ", budgetRoot));
  }
  return row;
}

export function mountFlows(ui, root, route) {
  let projects = [];
  return overviewView(ui, root, route, "fstate", FLOW_LABELS, ACTIVE, (current, overview, focus, choose) => {
    projects = overview.status.projects;
    const all = overview.flows;
    const counts = { active: 0, waiting: 0, running: 0, paused: 0, closed: 0, all: all.length };
    for (const flow of all) {
      counts[flow.state] += 1;
      if (flow.state !== CLOSED) counts.active += 1;
    }
    const rows = all.filter((flow) => current === ALL || (current === ACTIVE ? flow.state !== CLOSED : flow.state === current))
      .sort(compareFlows).map((flow) => flowRow(ui, flow));
    workspacePage(ui, root, FLOWS, "All flows", el("span", {}, "Agent work that runs across sessions, read-only here"),
      segments(FLOW_LABELS, current, "State", focus, choose, counts),
      projectReadErrors(ui, projects, () => projects),
      el("div", { class: "panel", "data-list": "items" }, rows.length ? rows
        : el("p", { class: "workspace-empty muted" }, "No flows in this state."),
      rows.length ? el("div", { class: "more-row" }, rows.length + SHOWN + ", all loaded.") : null));
  });
}

function projectRow(ui, row, flowCount, projects) {
  const project = row.project;
  const key = ui.projects.key(project);
  const counts = row.error ? "" : stateCounts(ui.vocabulary, row.states);
  const decisions = row.open_decisions;
  return el("div", { class: "workspace-project-row", "data-project": project },
    el("a", { class: "workspace-project-link", href: projectHref(ui, project), "data-focus": "workspace-project:" + project },
      projectMark(ui, project),
      el("span", { class: "workspace-project-name" }, el("b", {}, ui.projects.name(project)),
        el("span", { class: "id", title: project }, project), key === null ? null : el("span", { class: "faint" }, "Key " + key)),
      row.error ? null : el("span", { class: "workspace-project-side" },
        decisions > 0 ? needsInput(decisions + plural(decisions, " open decision", " open decisions")) : null,
        el("span", {}, row.last_activity_at
          ? ["Last change ", time(row.last_activity_at, ui.clock, { format: "relative" })]
          : "No changes yet")),
      row.error ? null : el("span", { class: "workspace-project-counts" }, counts || "No tasks yet",
        flowCount ? "; " + flowCount + plural(flowCount, " active flow", " active flows") : null)),
    el("div", { class: "workspace-read-error" }, projectReadErrors(ui, [row], projects)));
}

export function mountProjects(ui, root, route) {
  let projects = [];
  return overviewView(ui, root, route, "pfilter", PROJECT_LABELS, OPEN, (current, overview, focus, choose) => {
    projects = overview.status.projects;
    const active = new Map();
    for (const flow of overview.flows) {
      if (flow.state !== CLOSED) active.set(flow.project, (active.get(flow.project) ?? 0) + 1);
    }
    const openRows = projects.filter((row) => row.open_tasks > 0 || row.error);
    const rows = (current === ALL ? projects : openRows)
      .map((row) => projectRow(ui, row, active.get(row.project) ?? 0, () => projects));
    workspacePage(ui, root, PROJECTS, "All projects", el("span", {}, projects.length + " registered"),
      el("div", { class: "workspace-project-actions" },
        segments(PROJECT_LABELS, current, "Show", focus, choose, { open: openRows.length, all: projects.length }),
        el("button", { type: "button", class: "btn primary", "data-focus": "workspace-register",
          onClick: () => ui.dialogs.openForm("register", { project: null, task: null, path: null }) }, ico("plus"), el("span", {}, "Register a project"))),
      el("div", { class: "panel", "data-list": "items" }, rows));
  });
}
