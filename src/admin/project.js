import { el, retryRead, tabs, tabVisibility, zoneLabel } from "/admin/dom.js";
import { mountRail } from "/admin/rail.js";
import { mountTree } from "/admin/tree.js";
import { timelinePanel } from "/admin/timeline.js";
import { mountDecisions } from "/admin/decision.js";
import { fileList } from "/admin/files.js";

const TAB_PREFIX = "project";
const TIMELINE_TAB = "timeline";
const TIMELINE_FILTERS = Object.freeze(["types", "period", "since", "until", "tl_task", "tl_project"]);
const PANEL_ID = "project-panel";
const TAB_FOCUS = "project-tab:";
const TAB_LABELS = Object.freeze({ tasks: "Tasks", decisions: "Decisions", timeline: "Timeline", files: "Files" });
const IMPORT_COMMAND = "ori project import SNAPSHOT";

function projectsRoute() {
  return Object.freeze({ view: "projects", project: null, tab: null, dialog: null, form: null, search: null,
    filters: Object.freeze({}) });
}

/** A tab's content with the view contract: update(route) -> boolean, refresh(change), dispose(). */
function staticPart(holder, handle) {
  holder.replaceChildren(handle.el);
  return {
    update(next) {
      return handle.update ? handle.update(next) : true;
    },
    refresh: handle.refresh,
    dispose() {
      handle.dispose();
      holder.replaceChildren();
    },
  };
}

export function mountProject(ui, root, route) {
  const project = route.project;
  const name = ui.projects.name(project);
  const path = () => el("span", { class: "id project-path", title: project }, project);
  const sub = el("div", { class: "sub" }, path(), zoneLabel(ui.clock));
  const head = el("div", { class: "page-head project-head" }, el("div", {}, el("h1", { "data-key": ui.projects.key(project) }, name), sub));
  const body = el("div", { class: "project-body" });
  root.replaceChildren(el("section", { "data-view": "project", "data-project": project },
    el("nav", { class: "crumbs", "aria-label": "Breadcrumb" },
      el("a", { href: ui.router.href(projectsRoute()) }, "All projects"), " / " + name),
    head,
    body));
  const state = { route, mode: null, bar: null, counts: null, overview: null, part: null, rail: null, disposed: false };

  const tabSize = tabVisibility();

  function chooseTab(key) {
    if (key === state.route.tab) return;
    const filters = { ...state.route.filters };
    if (state.route.tab === TIMELINE_TAB) {
      for (const name of TIMELINE_FILTERS) delete filters[name];
    }
    // The new page renders its tab bar at once; focus follows the chosen tab.
    if (ui.router.go({ ...state.route, tab: key, filters }, { replace: false })) {
      root.ownerDocument.getElementById(TAB_PREFIX + "-tab-" + key).focus();
    }
  }

  function tabBar(counts) {
    const list = Object.keys(TAB_LABELS).map((key) => ({
      key,
      label: TAB_LABELS[key],
      count: counts === null || !Object.hasOwn(counts, key) || counts[key] === 0 ? null : counts[key],
      controls: PANEL_ID,
    }));
    const bar = tabs(TAB_PREFIX, list, state.route.tab, chooseTab);
    for (const tab of bar.querySelectorAll("[role=tab]")) tab.setAttribute("data-focus", TAB_FOCUS + tab.dataset.tab);
    return el("div", { class: "project-tabs" }, bar,
      el("button", { class: "btn you", type: "button", id: "project-new-task", "data-write": true,
        onClick: () => ui.dialogs.openForm("new-task", { project, task: null, path: null }) }, "+ New task"));
  }

  /** The tab panel for the route's tab; the Tasks tab holds the tree and the rail. */
  function mountTab() {
    const tab = state.route.tab;
    const panel = el("div", { id: PANEL_ID, role: "tabpanel", "aria-labelledby": TAB_PREFIX + "-tab-" + tab,
      "data-tab": tab });
    body.replaceChildren(panel);
    if (tab === "tasks") {
      const main = el("div", { class: "project-main" });
      state.rail = mountRail(ui, project);
      panel.append(el("div", { class: "cols" }, main, state.rail.el));
      state.part = mountTree(ui, main, state.route);
    } else if (tab === "decisions") {
      const holder = el("div", { class: "project-decisions" });
      panel.append(holder);
      state.part = mountDecisions(ui, holder, state.route);
    } else if (tab === TIMELINE_TAB) {
      const holder = el("div", { class: "project-timeline" });
      panel.append(holder);
      const timeline = timelinePanel(ui, Object.freeze({ project, task: null }));
      state.part = staticPart(holder, timeline);
    } else {
      const holder = el("div", { class: "project-files" });
      panel.append(holder);
      state.part = staticPart(holder, fileList(ui, Object.freeze({ project, task: null })));
    }
  }

  function showTabs() {
    state.mode = "tabs";
    state.bar = tabBar(state.counts);
    head.append(state.bar);
    tabSize.observe(state.bar);
    mountTab();
  }

  function leaveTabs() {
    if (state.part !== null) state.part.dispose();
    state.part = null;
    state.rail?.dispose();
    state.rail = null;
    tabSize.disconnect();
    if (state.bar !== null) state.bar.remove();
    state.bar = null;
  }

  function showError(error) {
    leaveTabs();
    state.mode = "error";
    body.replaceChildren(el("div", { class: "panel project-callout", role: "alert" },
      el("h2", {}, "This project could not be read"),
      el("p", { class: "muted" }, error.message),
      error.fix ? el("p", {}, error.fix) : null,
      el("div", { class: "project-actions" },
        el("button", { type: "button", class: "btn primary", onClick: (event) => retryRead(ui, event.currentTarget, project, () => !state.disposed && state.mode !== "error") }, "Retry"))));
  }

  async function copyImport() {
    try {
      await root.ownerDocument.defaultView.navigator.clipboard.writeText(IMPORT_COMMAND);
    } catch (error) {
      ui.toast(el("span", {}, "Could not copy (" + error.message + "). Copy it by hand: ",
        el("code", { class: "copy-by-hand" }, IMPORT_COMMAND)));
      return;
    }
    ui.toast("Copied: " + IMPORT_COMMAND);
  }

  function showEmpty() {
    leaveTabs();
    state.mode = "empty";
    body.replaceChildren(el("div", { class: "panel project-callout project-empty" },
      el("h2", {}, "Start this project's ledger"),
      el("p", { class: "muted" }, "Create the first task here, or let an agent create it over MCP. To bring existing work in, convert it to a snapshot and run ",
        el("code", {}, IMPORT_COMMAND), " in ", el("span", { class: "id project-path" }, project),
        "; import only works on an empty project."),
      el("div", { class: "project-actions" },
        el("button", {
          type: "button",
          class: "btn you",
          "data-write": true,
          onClick: () => ui.dialogs.openForm("new-task", Object.freeze({ project, task: null, path: null })),
        }, "Create the first task"),
        el("button", { type: "button", class: "btn", onClick: () => copyImport() }, "Copy import command")),
      el("p", { class: "faint project-note" }, "Ori keeps this ledger in ", el("span", { class: "id project-path" }, project + "/.ori/"),
        ". Git ignores it.")));
  }

  /** Rebuild the tab bar when a count changes; a focused tab keeps the focus. */
  function updateCounts(counts) {
    if (state.counts !== null && counts.tasks === state.counts.tasks && counts.decisions === state.counts.decisions && counts.files === state.counts.files) return;
    state.counts = counts;
    const active = root.ownerDocument.activeElement;
    const focused = state.bar.contains(active) ? active.id : null;
    const bar = tabBar(counts);
    state.bar.replaceWith(bar);
    state.bar = bar;
    tabSize.observe(state.bar);
    if (focused !== null) root.ownerDocument.getElementById(focused).focus();
  }

  async function refreshStatus(change) {
    const status = await ui.api.call("project_status", { project });
    if (state.disposed || !change.canApply()) return;
    state.overview = change.overview;
    if (status.counts.all_tasks === 0 && status.counts.archived_tasks === 0) {
      showEmpty();
      return;
    }
    const mount = state.mode !== "tabs";
    if (mount) showTabs();
    updateCounts({ tasks: status.counts.open_tasks, decisions: status.counts.open_decisions, files: status.counts.artifacts });
    if (state.rail !== null) state.rail.render(status, change.overview.flows);
    if (mount) await state.part.refresh(change);
  }

  // Before the first refresh the page shows the tab of the route; the refresh may replace it by a panel.
  showTabs();

  return {
    update(next) {
      if (next.tab !== state.route.tab) return false;
      state.route = next;
      return state.part === null || state.part.update(next);
    },
    async refresh(change) {
      const row = change.overview.status.projects.find((entry) => entry.project === project);
      // An unregistered project is routed away by the shell.
      if (row === undefined) return;
      if (row.error) {
        showError(row.error);
        return;
      }
      const part = state.part;
      if (change.reload && part !== null && state.overview === change.overview) return part.refresh(change);
      const results = await Promise.allSettled([refreshStatus(change), part === null ? null : part.refresh(change)]);
      const errors = results.filter((result) => result.status === "rejected").map((result) => result.reason);
      const failures = errors.filter((error) => !ui.api.isUnreachable(error));
      if (failures.length > 1) throw new AggregateError(failures, "Project and tab refresh failed");
      if (failures.length) throw failures[0];
      if (errors.length) throw errors[0];
    },
    dispose() {
      state.disposed = true;
      leaveTabs();
      root.replaceChildren();
    },
  };
}
