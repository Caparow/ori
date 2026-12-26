// Workspace views share the shell's project and flow overview.
import { routeTags, toggleTag, budgetSummary, el, flowPill, focusControl, ico, INPUT_DEBOUNCE_MS, inputWithClear, pageHead, plural, projectReadErrors, readLeadingPages, queueRow, relativeTime, unavailableMark, unavailableProjects, collapsesReadErrors, stateCounts, statusOptions, waitLabel, VIEW_TITLES, zoneLabel } from "/admin/dom.js";
import { treeTagFilter, watchTreeTags, phoneTags, maxIdWidth, readExpansion, treeRows, writeExpansion } from "/admin/tree.js";

const TASKS = "tasks";
const FLOWS = "flows";
const PROJECTS = "projects";
const OPEN = "open";
const ALL = "all";
const CLOSED = "closed";
const ACTIVE = "active";
const DECISION = "decision";
const PAGE_LIMIT = 50;
const FILTER_PLACEHOLDER = "Filter by ID, title, description, requirements, tags or notes";
const TASK_VIEWS = Object.freeze({ open: "current", all: "all", archived: "archived" });
const TASK_LABELS = Object.freeze({ open: "Open", all: "All", archived: "Archived" });
/** The flow segments: the served state words between the two aggregates. */
function flowLabels(words) {
  return Object.freeze({ active: "Active", waiting: words.waiting, running: words.running, paused: words.paused, closed: words.closed, all: "All" });
}
const FLOW_ORDER = Object.freeze({ waiting: 0, running: 1, paused: 2, closed: 3 });
const PROJECT_LABELS = Object.freeze({ open: "With open work", all: "All registered" });
const NO_MATCHES = "No task in any project matches these filters.";
const NO_TASKS = "No tasks in this segment";
const NO_TASKS_HINT = "Switch the archive segment or create a new task.";
const SHOWN = " shown";
const COLLAPSED_KEY = "workspace.collapsed";
const GROUP_ID_PREFIX = "workspace-group-";
const EXPANDED_GLYPH = "▾";
const COLLAPSED_GLYPH = "▸";
const LOAD_MORE = "Load more";
const CLEAR_FILTERS = "Clear filters";
const FOCUS_PREFIX = "workspace:";

function workspacePage(ui, root, view, title, sub, actions, ...contents) {
  root.replaceChildren(el("section", { class: "workspace-page", "data-view": view },
    pageHead(title, el("div", { class: "sub" }, sub, zoneLabel(ui.clock)), actions), contents));
}

function choice(value, labels, initial) {
  return Object.hasOwn(labels, value) ? value : initial;
}

function segments(labels, current, label, focus, choose, counts, reset) {
  return el("div", { class: "seg", role: "group", "aria-label": label },
    Object.entries(labels).map(([value, text]) => el("button", {
      type: "button", "aria-pressed": String(value === current), "data-focus": focus + value, "data-clear-filters": value === reset && value !== current,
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

function projectHref(ui, project) {
  return ui.router.href(ui.router.projectPage(project));
}

function projectMark(ui, project) {
  return el("span", { class: "mark", "aria-hidden": "true" }, ui.projects.mark(project));
}

function taskFilters(ui, route) {
  const f = route.filters;
  return {
    view: choice(f.wfilter, TASK_LABELS, OPEN),
    text: f.wq ?? "",
    type: f.wtype === DECISION ? "" : choice(f.wtype, ui.vocabulary.kinds, ""),
    status: choice(f.wstatus, ui.vocabulary.status, ""),
    flow: choice(f.wflow, FLOW_ORDER, ""),
    tags: routeTags(f.wtag),
    roots: f.wroot === "1",
  };
}

function readCollapsed(storage) {
  const value = storage.read(COLLAPSED_KEY);
  return new Set(Array.isArray(value) && value.every((path) => typeof path === "string") ? value : []);
}

function groupCountText(filters, count, incomplete) {
  if (filters.text.trim() || incomplete) return count + SHOWN;
  if (filters.type || filters.status || filters.flow || filters.tags.length || filters.roots) return count + " matching";
  return count === 1 ? "1 task" : count + " tasks";
}

function treeContext(filters) {
  return !filters.roots && Boolean(filters.type || filters.status || filters.flow || filters.tags.length);
}

async function taskPages(ui, filters, count) {
  const text = filters.text.trim();
  const args = {
    all: true, view: TASK_VIEWS[filters.view], exclude_decisions: true, limit: PAGE_LIMIT,
    ...text ? { text } : {},
    ...filters.type ? { type: filters.type } : {},
    ...filters.status ? { status: filters.status } : {},
    ...filters.flow ? { flow_state: filters.flow } : {},
    ...filters.tags.length ? { tag: filters.tags } : {},
    ...filters.roots ? { root: true } : {},
    ...treeContext(filters) ? { tree_context: true } : {},
  };
  const { items, cursor, pages } = await readLeadingPages(ui.api,
    (from) => ui.api.call("task_list", from === null ? args : { ...args, cursor: from }), count, () => true);
  const rows = new Map();
  for (const row of items) {
    const key = row.project + "\n" + row.id;
    if (!rows.has(key) || !row.context) rows.set(key, row);
  }
  return { rows: [...rows.values()], pages, cursor };
}

export function mountTasks(ui, root, route) {
  const win = root.ownerDocument.defaultView;
  const unwatchTags = watchTreeTags(root);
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
    placeholder: "Filter tasks…",
    "aria-description": FILTER_PLACEHOLDER,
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
    if (navigateFilter(ui, key, value, initial) && !tagFilter.isOpen()) {
      focusControl(root, FOCUS_PREFIX + key + ":" + (key === "wfilter" ? value : ""));
    }
  };
  const show = segments(TASK_LABELS, filters.view, "Show", FOCUS_PREFIX + "wfilter:",
    (value) => { if (value !== filters.view) changeFilter("wfilter", value, OPEN); }, null, null);
  const type = Object.fromEntries(Object.entries(ui.vocabulary.kinds).filter(([key]) => key !== DECISION));
  const flow = Object.fromEntries(Object.entries(ui.vocabulary.flows).filter(([key]) => key !== "absent"));
  const clear = () => {
    const current = ui.router.route();
    const next = { ...current.filters };
    for (const key of ["wfilter", "wq", "wtype", "wstatus", "wflow", "wtag", "wroot"]) delete next[key];
    if (Object.keys(next).length === Object.keys(current.filters).length) return;
    invalidate();
    if (ui.router.go({ ...current, filters: next }, { replace: false })) focusControl(root, "workspace-task-text");
  };
  const clearButton = () => el("button", { type: "button", class: "link-btn", "data-clear-filters": true, onClick: clear }, CLEAR_FILTERS);
  const clearControl = clearButton();
  const tagFilter = treeTagFilter(ui, { all: true, view: TASK_VIEWS[filters.view] }, filters.tags, FOCUS_PREFIX + "wtag:",
    tags => changeFilter("wtag", tags.join(","), ""));
  const advanced = el("div", { class: "workspace-task-filters" },
    select("Status", "wstatus", "All statuses", Object.fromEntries(statusOptions(ui.vocabulary)), filters.status),
    select("Type", "wtype", "All types", type, filters.type),
    select("Flow", "wflow", "Any flow", flow, filters.flow),
    tagFilter.nodes,
    el("button", { type: "button", class: "filter-chip", "data-focus": FOCUS_PREFIX + "wroot:",
      "aria-pressed": String(filters.roots), onClick: () => changeFilter("wroot", filters.roots ? "" : "1", ""),
    }, "Top-level only"), clearControl);
  const groups = el("div", {});
  const treeErrors = el("div", { class: "tree-read-errors" });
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
  const panel = el("div", { class: "workspace-tasks-panel" },
    el("div", { class: "tree-tools" }, inputWrap.wrap, show, advanced),
    treeErrors,
    el("div", { class: "panel" }, groups, footer));
  workspacePage(ui, root, TASKS, VIEW_TITLES.tasks, el("span", {}, "Hierarchical task ledger across all readable projects"),
    el("button", { type: "button", class: "btn you", "data-write": true, onClick: () =>
      ui.dialogs.openForm("new-task", { project: null, task: null, path: null }) }, "+ New task"), panel);
  showClear();

  function select(label, key, any, labels, current) {
    const control = el("select", { class: "ctrl-select", "data-focus": FOCUS_PREFIX + key + ":", onChange: () => changeFilter(key, control.value, "") },
      Object.entries({ "": any, ...labels }).map(([value, text]) => el("option", { value, selected: value === current }, text)));
    return el("label", {}, el("span", { class: "sr" }, label), control);
  }

  function showClear() {
    clearControl.hidden = !(filters.view !== OPEN || filters.text || filters.type || filters.status || filters.flow || filters.tags.length || filters.roots);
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

  function groupHead(project, name, lead, count, link) {
    return el("div", { class: "workspace-group-head" }, lead, projectMark(ui, project), el("b", {}, name), count, link);
  }

  function openProject(project) {
    return el("a", { class: "link-btn workspace-open-project", href: projectHref(ui, project), title: project,
      "data-focus": "workspace-open-project:" + project }, "Open project");
  }

  /** The group's disclosure button: flips the tree, the button and the stored state in place. */
  function groupToggle(project, name, treeId, tree) {
    const button = el("button", { type: "button", class: "disc", "aria-controls": treeId, "data-focus": "workspace-group:" + project,
      onClick: () => {
        const collapsed = readCollapsed(ui.storage);
        if (tree.hidden) collapsed.delete(project);
        else collapsed.add(project);
        ui.storage.write(COLLAPSED_KEY, [...collapsed]);
        showGroup(button, name, tree, !tree.hidden);
      },
    });
    return button;
  }

  function showGroup(button, name, tree, collapsed) {
    tree.hidden = collapsed;
    button.setAttribute("aria-expanded", String(!collapsed));
    button.setAttribute("aria-label", (collapsed ? "Expand " : "Collapse ") + name);
    button.textContent = collapsed ? COLLAPSED_GLYPH : EXPANDED_GLYPH;
  }

  function render(loaded) {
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
    const collapsedGroups = readCollapsed(ui.storage);
    const lastLoaded = loaded.rows.at(-1)?.project;
    let matches = 0;
    expandedByProject.clear();
    const collapsed = collapsesReadErrors(projects);
    treeErrors.replaceChildren(...(collapsed ? projectReadErrors(ui, projects, () => projects) : []));
    const parts = projects.flatMap((entry, index) => {
      const project = entry.project;
      const rows = byProject.get(project) ?? [];
      if (!entry.error && !rows.length) return [];
      const name = ui.projects.name(project);
      const count = rows.filter((row) => !row.context).length;
      if (entry.error && collapsed) return [];
      if (entry.error) return [el("section", { class: "workspace-task-group", "data-project": project, "aria-label": name },
        groupHead(project, name, el("span", { class: "disc leaf", "aria-hidden": "true" }, "!"),
          el("span", { class: "workspace-group-count", "data-error": "true" }, "Unreadable"), openProject(project)),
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
      const treeEl = el("div", { class: "tree", role: "tree", id: GROUP_ID_PREFIX + index, "aria-label": name + " tasks" },
        treeRows(ui, rows.map((row) => ({
          ...row, has_children: !filters.roots && row.has_children, parent: filters.roots ? null : row.parent,
        })), {
          project, expanded, selection: selection && selection.project === project ? selection.id : null,
          phone: phoneTags(win).matches,
          tagFilterOpen: tagFilter.isOpen,
          onTagClick: tag => changeFilter("wtag", toggleTag(filters.tags, tag).join(","), ""),
          onActivate: (row, action) => onActivate(project, expanded, row, action),
        }));
      const toggle = groupToggle(project, name, treeEl.id, treeEl);
      showGroup(toggle, name, treeEl, collapsedGroups.has(project));
      const incomplete = loaded.cursor !== null && (filters.roots || project === lastLoaded);
      return [el("section", { class: "workspace-task-group", "data-project": project, "aria-label": name },
        groupHead(project, name, toggle, el("span", { class: "workspace-group-count" }, groupCountText(filters, count, incomplete)),
          openProject(project)), treeEl)];
    });
    const more = loaded.cursor !== null;
    if (!matches && !more) {
      parts.push(el("div", { class: "empty-tree" }, !(filters.text || filters.type || filters.status || filters.flow || filters.tags.length || filters.roots) ?
        [el("div", { class: "empty-title" }, NO_TASKS), el("div", { class: "empty-hint" }, NO_TASKS_HINT)] : [NO_MATCHES, " ", clearButton()]));
    }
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
      if (Object.keys(incoming).some((key) => key !== "text" && key !== "tags" && String(incoming[key]) !== String(filters[key]))) {
        invalidate();
        return false;
      }
      if (incoming.text === filters.text && incoming.tags.join() === filters.tags.join()) return true;
      filters = incoming;
      tagFilter.sync(filters.tags);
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
        }, INPUT_DEBOUNCE_MS);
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
      render(loaded);
      remembered = null;
    },
    dispose() {
      unwatchTags();
      disposed = true;
      invalidate();
      root.replaceChildren();
    },
  };
}

/** The page head is drawn once at mount and kept by every refresh, as the Needs you page keeps its own; render returns the rest. */
function overviewView(ui, root, route, head, key, labels, initial, render) {
  let current = choice(route.filters[key], labels, initial);
  let refocus = false;
  const pageHeading = pageHead(head.title, el("div", { class: "sub" }, head.sub, zoneLabel(ui.clock)), head.actions);
  const page = el("section", { class: "workspace-page", "data-view": head.view }, pageHeading);
  root.replaceChildren(page);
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
      if (!change.canApply()) return;
      const active = root.contains(root.ownerDocument.activeElement) ? root.ownerDocument.activeElement.dataset.focus : null;
      const focus = FOCUS_PREFIX + key + ":";
      page.replaceChildren(pageHeading, ...render(current, change.overview, focus, (value) => {
        if (value !== current) navigateFilter(ui, key, value, initial);
      }));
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
  const { project, task_id: id, state, checkpoint, outcome, wait } = flow;
  const detail = state === "waiting"
    ? [el("span", { class: "muted" }, waitLabel(wait, true)), ": ", wait.reason]
    : state === CLOSED ? outcome && ["Outcome: ", outcome] : checkpoint && ["Handoff: ", checkpoint];
  const row = queueRow({
    project, id, title: flow.title, chip: null, list: "items", flow: null,
    context: [el("span", { class: "workspace-flow-project" }, ui.projects.name(project)), detail ? " " : null,
      detail ? el("span", { class: "workspace-flow-detail" }, detail) : null], reason: null,
    side: flowPill(ui.vocabulary.flows, flow),
    onActivate: () => ui.dialogs.openTask({ project, id }, "flow"),
  });
  const since = relativeTime(ui.clock, flow.since);
  if (since) row.title = "Since " + since.title;
  row.dataset.focus = "workspace-flow:" + project + "#" + id;
  const summary = row.querySelector(".workspace-flow-detail");
  if (summary) summary.title = summary.textContent;
  row.append(el("span", { class: "workspace-flow-budget" }, budgetSummary(flow, ui.clock)));
  return row;
}

export function mountFlows(ui, root, route) {
  let projects = [];
  const labels = flowLabels(ui.vocabulary.flows);
  const head = { view: FLOWS, title: VIEW_TITLES.flows, sub: el("span", {}, "Multi-session agent workstreams, checkpoints, and round budgets"), actions: null };
  return overviewView(ui, root, route, head, "fstate", labels, ACTIVE, (current, overview, focus, choose) => {
    projects = overview.status.projects;
    const all = overview.flows;
    const counts = { active: 0, waiting: 0, running: 0, paused: 0, closed: 0, all: all.length };
    for (const flow of all) {
      counts[flow.state] += 1;
      if (flow.state !== CLOSED) counts.active += 1;
    }
    const rows = all.filter((flow) => current === ALL || (current === ACTIVE ? flow.state !== CLOSED : flow.state === current))
      .sort(compareFlows).map((flow) => flowRow(ui, flow));
    return [
      el("div", { class: "flow-read-errors" }, projectReadErrors(ui, projects, () => projects)),
      segments(labels, current, "State", focus, choose, counts, ACTIVE),
      el("div", { class: "flow-unavailable" }, unavailableMark(projects)),
      el("div", { class: "panel", "data-list": "items" }, rows.length ? rows
        : el("p", { class: "workspace-empty muted" }, "No flows in this state."),
      rows.length ? el("div", { class: "more-row" }, rows.length + SHOWN + ", all loaded.") : null)];
  });
}

function projectRow(ui, row, flowCount) {
  const project = row.project;
  const key = ui.projects.key(project);
  const decisions = row.open_decisions;
  return el("div", { class: "workspace-project-row", "data-project": project },
    el("a", { class: "workspace-project-link", href: projectHref(ui, project), "data-focus": "workspace-project:" + project },
      projectMark(ui, project),
      el("span", { class: "workspace-project-name" }, el("b", {}, ui.projects.name(project)),
        el("span", { class: "id", title: project }, project), key === null ? null : el("span", { class: "faint", title: "Key " + key }, key)),
      row.error ? el("span", { class: "workspace-project-error" }, row.error.message) : null,
      el("span", { class: "workspace-project-facts" },
        row.error ? el("span", { class: "chip", "data-status": "blocked" }, "Unreadable")
          : el("span", { class: "workspace-project-counts", title: stateCounts(ui.vocabulary, row.states) }, row.open_tasks + " open · ",
            decisions + " dec · ", flowCount + plural(flowCount, " flow", " flows")),
        row.error ? null : el("span", { class: "workspace-project-side" },
          relativeTime(ui.clock, row.last_activity_at) ?? "No changes yet"))));
}

export function mountProjects(ui, root, route) {
  let projects = [];
  const head = { view: PROJECTS, title: VIEW_TITLES.projects, sub: el("span", {}, "Registered projects and local ledgers"),
    actions: el("button", { type: "button", class: "btn you", "data-focus": "workspace-register", "data-write": true,
      onClick: () => ui.dialogs.openForm("register", { project: null, task: null, path: null }) }, ico("plus"), el("span", {}, "Register project")) };
  return overviewView(ui, root, route, head, "pfilter", PROJECT_LABELS, OPEN, (current, overview, focus, choose) => {
    projects = overview.status.projects;
    const active = new Map();
    for (const flow of overview.flows) {
      if (flow.state !== CLOSED) active.set(flow.project, (active.get(flow.project) ?? 0) + 1);
    }
    const openRows = projects.filter((row) => row.open_tasks > 0);
    const rows = (current === ALL ? projects : projects.filter((row) => row.open_tasks > 0 || row.error))
      .map((row) => projectRow(ui, row, active.get(row.project) ?? 0));
    return [
      segments(PROJECT_LABELS, current, "Show", focus, choose, { open: openRows.length, all: projects.length }, OPEN),
      el("div", { class: "project-unavailable" }, unavailableProjects(projects)),
      el("div", { class: "panel", "data-list": "items" }, rows)];
  });
}
