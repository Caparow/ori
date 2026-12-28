// Workspace views share the shell's project and flow overview.
import { listKeys, activeFlows, budgetSummary, el, flowPill, focusControl, ico, pageHead, plural, queueRow, relativeTime, stateCounts, waitLabel, VIEW_TITLES, zoneLabel } from "/admin/dom.js";
import { projectReadErrors, listReadErrors, groupProjects, reconcileProjects, unavailableMark, unavailableProjects, collapsesReadErrors } from "/admin/read_errors.js";
import { listPaging, readListPages } from "/admin/paging.js";
import { expandedBranches, taskRows, taskTreeControls, forcedOpen, phoneTags, maxIdWidth, readExpansion, treeRows, writeExpansion } from "/admin/tree.js";

export const WORKSPACE_TASK_FILTERS = Object.freeze({ prefix: "w", segment: "wfilter", search: "wq" });
export const FLOW_FILTER = "fstate";
export const PROJECT_FILTER = "pfilter";
const TASKS = "tasks";
const FLOWS = "flows";
const PROJECTS = "projects";
const OPEN = "open";
const ALL = "all";
const CLOSED = "closed";
const ACTIVE = "active";
const PAGE_LIMIT = 50;
/** The flow segments: the served state words between the two aggregates. */
function flowLabels(words) {
  return Object.freeze({ active: "Active", waiting: words.waiting, running: words.running, paused: words.paused, closed: words.closed, all: "All" });
}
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

function readCollapsed(storage) {
  const value = storage.read(COLLAPSED_KEY);
  return new Set(Array.isArray(value) && value.every((path) => typeof path === "string") ? value : []);
}

function groupCountText(filters, count, incomplete) {
  if (filters.text.trim() || incomplete) return count + SHOWN;
  if (filters.type || filters.status || filters.flow || filters.tags.length || filters.roots) return count + " matching";
  return count === 1 ? "1 task" : count + " tasks";
}

export function mountTasks(ui, root, route) {
  const win = root.ownerDocument.defaultView;
  const controls = taskTreeControls(ui, root, route, {
    render, activate: (row, action) => onActivate(row.project, expandedByProject.get(row.project), row, action),
    scope: { all: true }, limit: PAGE_LIMIT, class: "workspace-task-filters",
    ...WORKSPACE_TASK_FILTERS, currentRoute: () => ui.router.route(), skipEmptyClear: true,
    target: root, textFocus: "workspace-task-text", segmentFocus: FOCUS_PREFIX + "wfilter:", focusWithTagsOpen: false,
    focus: key => FOCUS_PREFIX + key + ":", clearFocus: FOCUS_PREFIX + "clear",
    filterLabel: "Filter tasks in all projects", clearLabel: "Clear filters", errorTitle: "Ori did not read the tasks.",
  });
  const { paging, query: filters, clearButton } = controls;
  let selection = null;
  let remembered = null;
  let projects = [];
  let loaded;
  const expandedByProject = new Map();
  const overridesByProject = new Map();

  const groups = el("div", {});
  const treeErrors = el("div", { class: "tree-read-errors" });
  const footer = el("div", { class: "more-row", hidden: true });
  const load = el("button", { type: "button", class: "btn small", "data-focus": "workspace-load-more",
    onClick: paging.loadMore,
  }, LOAD_MORE);
  const note = el("span", {});
  const panel = el("div", { class: "workspace-tasks-panel" },
    controls.toolbar, controls.bulk.bar,
    treeErrors,
    el("div", { class: "panel" }, groups, paging.failure, footer));
  workspacePage(ui, root, TASKS, VIEW_TITLES.tasks, el("span", {}, "Hierarchical task ledger across all readable projects"),
    el("button", { type: "button", class: "btn you", "data-write": true, onClick: () =>
      ui.dialogs.openForm("new-task", { project: null, task: null, path: null }) }, "+ New task"), panel);

  function rememberExpansion() {
    ui.router.remember({ expanded: [...expandedByProject].flatMap(([project, ids]) =>
      [...ids].map((id) => ({ project, id }))) });
  }

  function onActivate(project, expanded, row, action) {
    if (action === "open") {
      ui.dialogs.openTask({ project, id: row.id, type: row.type });
    } else if (action === "select") {
      selection = { project, id: row.id };
      ui.router.remember({ selection });
    } else {
      const overrides = overridesByProject.get(project);
      overrides.set(row.id, expanded.has(row.id));
      if (!forcedOpen(filters)) {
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
        controls.bulk.sync();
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

  function emptyText() {
    return !(filters.text || filters.type || filters.status || filters.flow || filters.tags.length || filters.roots) ?
      [el("div", { class: "empty-title" }, NO_TASKS), el("div", { class: "empty-hint" }, NO_TASKS_HINT)] :
      [NO_MATCHES, " ", clearButton(FOCUS_PREFIX + "clear-empty")];
  }

  function render(returningToTree) {
    const active = groups.contains(root.ownerDocument.activeElement) ? root.ownerDocument.activeElement.dataset.focus : null;
    const idCol = maxIdWidth(loaded.rows);
    if (idCol) panel.style.setProperty("--id-col", idCol);
    else panel.style.removeProperty("--id-col");
    const filtered = forcedOpen(filters);
    const saved = filtered ? {} : readExpansion(ui.storage);
    const collapsedGroups = readCollapsed(ui.storage);
    const lastLoaded = loaded.rows.length ? loaded.rows.at(-1).project : null;
    let matches = 0;
    expandedByProject.clear();
    for (const { project, rows } of projects) {
      if (!rows.length) continue;
      const overrides = overridesByProject.get(project) ?? new Map();
      overridesByProject.set(project, overrides);
      expandedByProject.set(project, expandedBranches(rows, project, filters, { remembered, overrides, saved: saved[project] ?? {} }));
    }
    remembered = null;
    const collapsed = collapsesReadErrors(projects);
    treeErrors.replaceChildren(...(collapsed ? projectReadErrors(ui.readErrors, projects, () => projects) : []));
    const swim = ui.taskView.mode === "swimlanes";
    const more = loaded.cursor !== null;
    if (!swim && ui.taskView.mode !== "tree") {
      if (!collapsed) {
        for (const entry of projects.filter(entry => entry.error)) {
          const { project } = entry;
          treeErrors.append(groupHead(project, ui.projects.name(project), el("span", { class: "disc leaf", "aria-hidden": "true" }, "!"),
            el("span", { class: "workspace-group-count", "data-error": "true" }, "Unreadable"), openProject(project)),
            el("div", { class: "workspace-read-error" }, projectReadErrors(ui.readErrors, [entry], () => projects)));
        }
      }
      controls.renderFlat(groups, footer, projects.flatMap(entry => entry.rows), selection, more, emptyText);
      return;
    }
    const parts = projects.flatMap((entry, index) => {
      const { project, rows } = entry;
      if (!rows.length && (!entry.error || collapsed)) return [];
      const name = ui.projects.name(project);
      const count = filters.text.trim() ? rows.length : rows.filter((row) => !row.context).length;
      const warning = entry.error && !collapsed
        ? el("div", { class: "workspace-read-error" }, projectReadErrors(ui.readErrors, [entry], () => projects)) : null;
      if (!rows.length) {
        const head = groupHead(project, name, el("span", { class: "disc leaf", "aria-hidden": "true" }, "!"),
          el("span", { class: "workspace-group-count", "data-error": "true" }, "Unreadable"), openProject(project));
        if (swim) return [{ project, name, rows, header: () => head, warning }];
        return [el("section", { class: "workspace-task-group", "data-project": project, "aria-label": name }, head, warning)];
      }

      matches += count;
      const expanded = expandedByProject.get(project);
      function header(body, label) {
        const toggle = groupToggle(project, name, body.id, body);
        showGroup(toggle, name, body, collapsedGroups.has(project));
        return groupHead(project, name, toggle, el("span", { class: "workspace-group-count" }, label), openProject(project));
      }
      if (swim) return [{ project, name, rows, header, warning }];
      const treeEl = el("div", { class: "tree", role: "tree", id: GROUP_ID_PREFIX + index, "aria-label": name + " tasks" },
        treeRows(ui, rows.map((row) => ({
          ...row, has_children: !filters.roots && row.has_children, parent: filters.roots ? null : row.parent,
        })), {
          project, expanded, selection: selection && selection.project === project ? selection.id : null,
          returningToTree: returningToTree && !collapsedGroups.has(project),
          phone: phoneTags(win).matches,
          bulk: controls.bulk,
          tagFilterOpen: controls.tagFilterOpen,
          onTagClick: controls.onTagClick,
          onActivate: (row, action) => onActivate(project, expanded, row, action),
        }));
      const incomplete = loaded.cursor !== null && (filters.roots || project === lastLoaded);
      return [el("section", { class: "workspace-task-group", "data-project": project, "aria-label": name },
        header(treeEl, groupCountText(filters, count, incomplete)), warning, treeEl)];
    });
    if (swim) {
      controls.board.render(groups, footer, parts, selection, more, emptyText);
      return;
    }
    if (!matches && !more) {
      parts.push(el("div", { class: "empty-tree" }, emptyText()));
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

  return controls.view((memory, typing) => {
    remembered = forcedOpen(filters) ? null : memory?.expanded ?? null;
    if (!typing) selection = memory?.selection ?? null;
    overridesByProject.clear();
  }, (page, change) => {
    const rows = taskRows(page.items);
    projects = groupProjects(change.overview.status.projects, page.unavailable, rows);
    loaded = { rows, cursor: page.cursor };
    render(false);
  });
}

/**
 * The page head is drawn once at mount and kept by every refresh, as the Needs you page keeps its own; render returns the rest.
 * read, where not null, fetches what the overview lacks for a segment; choosing a segment meanwhile discards it.
 * It returns {error} for a failure to show; choosing the failed segment again repeats the read.
 */
function overviewView(ui, root, route, head, key, labels, initial, read, render) {
  let current = choice(route.filters[key], labels, initial);
  let refocus = false;
  let disposed = false;
  let failed = false;
  const pageHeading = pageHead(head.title, el("div", { class: "sub" }, head.sub, zoneLabel(ui.clock)), head.actions);
  const page = el("section", { class: "workspace-page", "data-view": head.view }, pageHeading);
  root.replaceChildren(page);
  listKeys(page, head.view === FLOWS ? ".qrow" : ".workspace-project-link", null);
  return {
    shortcut(pressed) {
      if (pressed !== "x") return false;
      if (current !== initial) navigateFilter(ui, key, initial, initial);
      return true;
    },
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
      const requested = current;
      const loaded = read === null ? null : await read(requested, change);
      if (disposed || requested !== current || !change.canApply()) return;
      failed = Boolean(loaded?.error);
      const active = root.contains(root.ownerDocument.activeElement) ? root.ownerDocument.activeElement.dataset.focus : null;
      const focus = FOCUS_PREFIX + key + ":";
      const content = render(current, change.overview, focus, (value) => {
        if (value !== current) navigateFilter(ui, key, value, initial);
        else if (failed) ui.live.reloadView();
      }, loaded);
      if (content === null) return;
      while (page.lastChild !== pageHeading) page.lastChild.remove();
      page.append(...content);
      if (refocus) focusControl(root, focus + current);
      else if (active) focusControl(root, active);
      refocus = false;
    },
    dispose() {
      disposed = true;
      root.replaceChildren();
    },
  };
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
  const warnings = listReadErrors(ui.readErrors);
  const labels = flowLabels(ui.vocabulary.flows);
  const head = { view: FLOWS, title: VIEW_TITLES.flows, sub: el("span", {}, "Multi-session agent workstreams, checkpoints, and round budgets"), actions: null };
  const paging = listPaging({ api: ui.api, reloadView: ui.live.reloadView, remember: ui.router.remember }, "Ori did not read the flows.", { catchInitial: true });
  let shown = null;
  const read = async (current, change) => {
    if (shown !== current) paging.reset();
    if (current !== CLOSED && current !== ALL) return null;
    const args = { all: true, limit: PAGE_LIMIT, ...current === CLOSED ? { state: CLOSED } : {} };
    return paging.read(change, ui.router.memory()?.pages ?? 1, count => readListPages(ui.api, "flow_list", args, count, () => true));
  };
  const load = el("button", { type: "button", class: "btn small", "data-focus": "workspace-flows-more",
    onClick: paging.loadMore }, LOAD_MORE);
  return overviewView(ui, root, route, head, FLOW_FILTER, labels, ACTIVE, read, (current, overview, focus, choose, loaded) => {
    const applied = loaded === null || paging.accept(loaded);
    if (!applied && shown === current) return null;
    const projects = applied ? reconcileProjects(overview.status.projects, loaded === null ? overview.flowUnavailable : loaded.unavailable)
      : overview.status.projects;
    const states = overview.status.flow_states;
    const active = activeFlows(overview.status);
    const closed = states[CLOSED] ?? 0;
    const counts = { active, waiting: states.waiting ?? 0, running: states.running ?? 0, paused: states.paused ?? 0, closed, all: active + closed };
    const flows = loaded === null ? overview.flows.filter((flow) => current === ACTIVE || flow.state === current)
      : loaded.error ? [] : loaded.items;
    shown = applied ? current : null;
    const more = loaded !== null && !loaded.error && loaded.cursor !== null;
    const rows = flows.map((flow) => flowRow(ui, flow));
    return [
      el("div", { class: "flow-read-errors" }, warnings(projects, applied)),
      segments(labels, current, "State", focus, choose, counts, ACTIVE),
      el("div", { class: "flow-unavailable" }, unavailableMark(projects)),
      el("div", { class: "panel", "data-list": "items" }, rows.length || loaded?.error ? rows
        : el("p", { class: "workspace-empty muted" }, "No flows in this state."),
      paging.failure,
      rows.length ? el("div", { class: "more-row" }, more ? load : null, rows.length + SHOWN + (more ? "." : ", all loaded.")) : null)];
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
  const head = { view: PROJECTS, title: VIEW_TITLES.projects, sub: el("span", {}, "Registered projects and local ledgers"),
    actions: el("button", { type: "button", class: "btn you", "data-focus": "workspace-register", "data-write": true,
      onClick: () => ui.dialogs.openForm("register", { project: null, task: null, path: null }) }, ico("plus"), el("span", {}, "Register project")) };
  return overviewView(ui, root, route, head, PROJECT_FILTER, PROJECT_LABELS, OPEN, null, (current, overview, focus, choose) => {
    const { projects } = overview.status;
    const openRows = projects.filter(row => !row.error && (row.open_tasks > 0 || activeFlows(row) > 0));
    const selected = new Set(openRows);
    const rows = (current === ALL ? projects : projects.filter(row => row.error || selected.has(row)))
      .map((row) => projectRow(ui, row, row.error ? 0 : activeFlows(row)));
    return [
      segments(PROJECT_LABELS, current, "Show", focus, choose, { open: openRows.length, all: projects.length }, OPEN),
      el("div", { class: "project-unavailable" }, unavailableProjects(projects)),
      el("div", { class: "panel", "data-list": "items" }, rows.length ? rows : el("p", { class: "muted" }, "No projects with open work."))];
  });
}
