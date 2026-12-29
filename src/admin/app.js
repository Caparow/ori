// Portal shell: top bar, sidebar, phone sheet, notices, write and interaction gates.
import { createApi, DAEMON_UNREACHABLE_MESSAGE, isWorkspaceConflict } from "/admin/api.js";
import { activeFlows, positionFlowHint, arrangeChildren, createClock, button, el, focusableControls, ico, inputWithClear, operationError, pageHead, plural, time, VIEW_TITLES, zoneLabel } from "/admin/dom.js";
import { CURSOR_STALE } from "/admin/paging.js";
import { refocusReadErrors, createDrafts, createRefreshQueue, createModalHost, createStorage, createToasts, focusHeading } from "/admin/shell.js";
import { unavailableProjects } from "/admin/read_errors.js";
import { VIEWS, createRouter, parseRoute, routeHref, withRoute } from "/admin/router.js";
import { createLayers } from "/admin/layers.js";
import { createLive } from "/admin/live.js";
import { mountProject } from "/admin/project.js";
import { mountNeeds } from "/admin/needs.js";
import { mountFlows, mountProjects, mountTasks } from "/admin/workspace.js";
import { mountDecisions } from "/admin/decision.js";
import { mountTimeline } from "/admin/timeline.js";
import * as vocabulary from "/admin/vocabulary.js";

const TOP_VIEWS = Object.freeze(["needs", "decisions", "timeline"]);
const WORKSPACE_PAGES = Object.freeze(["tasks", "flows", "projects"]);
const COUNT_TITLES = Object.freeze({
  tasks: "open top-level tasks",
  flows: "active flows",
  projects: "registered projects",
});
const PHONE = "(max-width: 760px)";
const BUSY_FORM = "form[aria-busy=true]";
const PRESS_HOLD_MAX_MS = 5000;
const TRANSIENT_OPEN = "[aria-haspopup=menu][aria-expanded=true]";
const ZONE_ATTRIBUTES = Object.freeze(["hidden", "open", "class", "data-sheet"]);
const SIDEBAR_LABEL = "Projects and workspace pages";
const CONNECTING_DELAY = 150;
const SKELETON_METRICS = 4;
const SKELETON_LINES = 4;
const THEME_KEY = "theme";
const THEMES = Object.freeze(["system", "light", "dark"]);
const THEME_LABELS = Object.freeze({ system: "System", light: "Light", dark: "Dark" });
const THEME_ICONS = Object.freeze({ system: "monitor", light: "sun", dark: "moon" });


function readSessionStorage(win) {
  try {
    return win.sessionStorage;
  } catch {
    return null;
  }
}

function mountView(ui, root, route) {
  switch (route.view) {
    case "needs":
      return mountNeeds(ui, root, route);
    case "decisions":
      return mountDecisions(ui, root, route);
    case "timeline":
      return mountTimeline(ui, root, route);
    case "tasks":
      return mountTasks(ui, root, route);
    case "flows":
      return mountFlows(ui, root, route);
    case "projects":
      return mountProjects(ui, root, route);
    case "project":
      return mountProject(ui, root, route);
    default:
      throw new RangeError("Unknown view: " + route.view);
  }
}

/** Empty workspace: the view's head with its zone label and the call to register. */
function emptyWorkspace(ui, root, view, register) {
  const sub = el("div", { class: "sub" },
    view === "timeline" ? el("span", {}, "Changes across all projects, newest first") : null, zoneLabel(ui.clock));
  const body = view === "timeline"
    ? el("div", { class: "panel" }, el("p", { class: "muted empty-events" },
      "No events yet. Changes appear here as you and your agents work."))
    : el("div", { class: "panel calm empty-workspace" },
      el("h3", {}, "Register a project to start"),
      el("p", { class: "muted" }, "Ori keeps one ledger per project directory. Register a directory, then create tasks here or let agents create them over MCP. Decisions, blocked work and waiting flows from every project collect on this page."),
      el("button", { type: "button", class: "btn you", "data-write": true, onClick: () => register(null) }, "Register project"));
  root.replaceChildren(el("section", { "data-view": view, "data-empty": true },
    pageHead(VIEW_TITLES[view], sub, null), body));
  return {
    update() {
      return true;
    },
    async refresh(change) {},
    dispose() {
      root.replaceChildren();
    },
  };
}

export function boot(window) {
  const document = window.document;
  const byId = (id) => document.getElementById(id);
  const clock = createClock(window.Intl, window.Date);
  const api = createApi(window.fetch.bind(window));
  const host = createModalHost(byId("modal"), byId("toasts"));
  const viewRoot = byId("view");
  viewRoot.dataset.layer = "";
  const drafts = createDrafts(window, (root) => refresh.settleDraft(root), () =>
    [viewRoot, ...layers.roots()]);
  const phone = window.matchMedia(PHONE);
  const state = {
    mounted: null,
    restore: null,
    notice: null,
    writesBlocked: false,
    sheet: false,
    press: { pointers: new Set(), timer: 0, released: null, release: null, skipped: false, panels: new Set() },
    zoneFrame: 0,
    bootTimer: 0,
  };
  const refreshAll = async () => {
    const route = router.route();
    await refresh.enqueueAndWait({ fetch: true, projects: null, view: true, layers: new Set() });
    return router.route() === route;
  };
  const live = createLive(window, api, clock, {
    refresh: (projects, view) => enqueue({ fetch: true, projects, view, layers: new Set() }),
    statusChanged(lost) {
      if (lost) clearConnecting();
      renderBanner();
    },
    interactionIdle,
    ready: () => render(router.route()),
    failed(error) {
      clearConnecting();
      viewRoot.replaceChildren(routeHead("This page tries again on its own."), operationError("Ori did not read the workspace.", error));
    },
    showVectors(settings) {
      vectors.textContent = settings.semantic_search ? "Vectors on" : "Vectors off";
    },
  });
  const { loadOverview, offline, retryConnection, watch, disconnect, name } = live;
  const routes = createRouter(window, {
    confirmPage() {
      if (!drafts.confirmAll()) return false;
      if (drafts.dirty(viewRoot)) {
        state.mounted.view.dispose();
        state.mounted = null;
      }
      return true;
    },
    confirmLayers: (route, entry) => layers.confirmLayers(route, entry),
    arrive(route, restore, clearNotice) {
      if (restore !== undefined) state.restore = restore;
      if (clearNotice) state.notice = null;
      render(route);
    },
    closeSheet,
  });
  const { router, pageRoute, base, replaceRoute, pageEntry, saveEntry, adopt } = routes;
  const storage = createStorage(readSessionStorage(window));
  const toast = createToasts(byId("toasts"));
  const ui = {
    api,
    vocabulary,
    taskView: { mode: "tree", selection: null, filtersOpen: false },
    clock,
    storage,
    readErrors: Object.freeze({ storage, name, toast, refresh: refreshAll, refocus: refocusReadErrors }),
    router: Object.freeze(router),
    projects: Object.freeze({
      all: () => live.overview().status.projects.map((row) => row.project),
      paths: () => live.overview().status.projects.filter((row) => !row.error).map((row) => row.project),
      name,
      key: live.key,
      mark: live.mark,
    }),
    live: Object.freeze({
      online: live.online,
      offline: live.offline,
      onStatus: live.onStatus,
      refreshPanel(panel) {
        enqueue({ fetch: false, projects: new Set(), view: false, layers: new Set(), panels: new Set([panel]) })
          .catch((error) => window.reportError(error));
      },
      refresh: refreshAll,
      reloadView() {
        state.mounted.loading = true;
        return enqueue({ fetch: false, projects: null, view: true, reload: true, layers: new Set() });
      },
    }),
    drafts,
    toast,
  };
  const layers = createLayers(host, ui, routes.layerHistory, {
    enqueue: (part) => enqueue(part), commands, closeSheet,
    writesBlocked: () => state.writesBlocked,
    onEmpty: () => focusHeading(document),
    onMissing(project, id) {
      state.notice = { kind: "missing", project, id };
      renderNotice();
    },
  });
  const { dialogs, syncLayers, openLayer } = layers;
  const refresh = createShellRefresh(window, state, {
    layers, getOverview: live.overview, route: router.route,
    viewRoot, drafts, focusHeading, unreachable: api.isUnreachable, stale: (error) => api.isError(error, CURSOR_STALE),
    loadOverview, render, renderNav, offline, updateZone, idle, interactionIdle, interacting,
  });
  const { enqueue, applyRestore } = refresh;
  ui.dialogs = Object.freeze(dialogs);
  Object.freeze(ui);
  host.onDismiss(() => dialogs.close());

  // Shell elements are built once; only their contents follow the data.
  const top = byId("top");
  const sidebar = byId("sidebar");
  const main = byId("main");
  const scrim = byId("sheet-scrim");
  const banner = byId("banner");
  const notice = byId("notice");
  const liveStatus = el("span", { class: "live-status" });
  const brandLink = () => el("a", { class: "brand", href: "/", "aria-label": "Ori home" },
    el("img", { src: "/favicon.svg", alt: "", width: 22, height: 22 }), el("span", {}, "Ori"), liveStatus);
  const browseBadge = el("span", {});
  const browse = el("button", {
    type: "button",
    class: "browse",
    "aria-haspopup": "dialog",
    "aria-expanded": "false",
    "aria-controls": "sidebar",
    onClick: () => openSheet(),
  }, ico("menu"), "Browse", browseBadge);
  const topViews = el("div", { class: "views wsnav", role: "group", "aria-label": "Views" });
  let theme = "system";
  const themeBtn = el("button", {
    type: "button",
    class: "theme-btn",
    "data-focus": "theme",
    onClick: () => applyTheme(THEMES[(THEMES.indexOf(theme) + 1) % THEMES.length], true),
  });
  function applyTheme(next, persist) {
    theme = next === "light" || next === "dark" ? next : "system";
    if (theme === "system") {
      delete document.documentElement.dataset.theme;
      if (persist) ui.storage.remove(THEME_KEY);
    } else {
      document.documentElement.dataset.theme = theme;
      if (persist) ui.storage.write(THEME_KEY, theme);
    }
    const label = THEME_LABELS[theme];
    themeBtn.title = "Theme: " + label + " (click to switch)";
    themeBtn.setAttribute("aria-label", "Switch theme, currently " + label);
    themeBtn.replaceChildren(ico(THEME_ICONS[theme]), el("span", { class: "theme-label" }, label));
  }
  applyTheme(ui.storage.read(THEME_KEY), false);
  const palette = () => openLayer({ tool: "palette" }, {});
  const help = () => openLayer({ tool: "help" }, {});
  function commands() {
    const project = router.route().dialog?.project ?? router.route().project;
    return [
      ...VIEWS.map((view, i) => ({ label: VIEW_TITLES[view], key: String(i + 1),
        run: () => router.go(pageRoute(view, null), { replace: false }) })),
      { label: "Search", key: "/", run: () => dialogs.openSearch({}) },
      { label: "New task", key: "N", run: () => ui.projects.paths().length
        ? dialogs.openForm("new-task", { project, task: null, path: null }) : register(null) },
      { label: "Register project", key: "R", run: () => register(null) },
      { label: "Switch theme", run: () => themeBtn.click() },
      { label: "Keyboard shortcuts", key: "?", run: help },
    ];
  }
  top.replaceChildren(browse, brandLink(), el("div", { class: "spacer" }),
    el("div", { class: "top-right" },
      el("button", {
        type: "button",
        class: "search-trigger",
        "aria-label": "Search all projects",
        onClick: () => dialogs.openSearch({}),
      }, el("span", { class: "stext" }, "Search"), el("kbd", { class: "kbd" }, "/")),
      el("button", { class: "command-trigger btn", type: "button", "aria-label": "Commands", onClick: palette },
        el("span", {}, "Commands"), el("kbd", { class: "kbd" }, "⌘K")),
      themeBtn, el("button", { class: "help-trigger btn", type: "button", "aria-label": "Keyboard shortcuts", onClick: help }, "?")));
  const sheetClose = el("button", { type: "button", class: "close-x sheet-only", "aria-label": "Close navigation", onClick: () => closeSheet(true) }, ico("close"));
  const pages = el("div", { class: "wsnav", role: "group", "aria-label": "Workspace pages" });
  const unavailable = el("div", { class: "side-unavailable" });
  const find = el("input", {
    class: "find",
    type: "text",
    placeholder: "Find a project",
    "aria-label": "Find a project",
    autocomplete: "off",
    onInput: () => renderProjects(),
  });
  const findWrap = inputWithClear(find, () => renderProjects());
  findWrap.wrap.classList.add("side-find");
  findWrap.wrap.hidden = true;
  const connection = el("span", {});
  const vectors = el("span", {});
  const footer = el("footer", { class: "daemon" }, connection, el("span", {}, "Ori ", vocabulary.daemonVersion), vectors);
  const projectList = el("div", { class: "projects", role: "list" });
  sidebar.replaceChildren(
    el("div", { class: "side-head sheet-head" }, el("h2", {}, "Workspace"), sheetClose),
    topViews,
    pages,
    unavailable,
    el("div", { class: "side-head" }, el("h2", {}, "Projects"),
      el("button", { type: "button", class: "side-search", "aria-label": "Filter projects", onClick: () => {
        findWrap.wrap.hidden = !findWrap.wrap.hidden;
        if (findWrap.wrap.hidden && find.value) {
          find.value = "";
          findWrap.sync();
          renderProjects();
        }
        if (!findWrap.wrap.hidden) find.focus();
      } }, ico("search")),
      el("button", {
        type: "button",
        class: "link-btn",
        "data-write": true,
        "aria-label": "Register project from the sidebar",
        title: "Register project",
        onClick: () => register(null),
      }, "+ Register project")),
    findWrap.wrap,
    projectList, footer,
  );
  // Present before the first overview, so that its arrival does not move the controls below them under the pointer.
  arrangeChildren(topViews, TOP_VIEWS.map((view) => viewLink(view, null, "", "count-neutral")));
  arrangeChildren(pages, WORKSPACE_PAGES.map((view) => viewLink(view, null, "", "n")));

  const registered = (project) => live.overview().status.projects.some((row) => row.project === project);

  /** Render the route; before the first overview it is only recorded. */
  function render(route) {
    if (live.overview() === null) return;
    let next = route;
    if (next.project !== null && !registered(next.project)) {
      state.notice = { kind: "unregistered", path: next.project, redirected: true };
      next = withRoute(next, { view: VIEWS[0], project: null, tab: null });
    }
    if (next.dialog !== null && !registered(next.dialog.project)) {
      state.notice ??= { kind: "unregistered", path: next.dialog.project, redirected: false };
      next = withRoute(next, { dialog: null });
    }
    if (next !== route) {
      replaceRoute(next, next.dialog === route.dialog ? base() : pageEntry());
    }
    renderNotice();
    renderNav();
    renderView(next);
    syncLayers(next);
    applyRestore();
    scheduleZone();
  }

  function clearConnecting() {
    window.clearTimeout(state.bootTimer);
    state.bootTimer = 0;
    if (live.overview() === null || state.mounted === null) viewRoot.replaceChildren();
  }

  function renderView(route) {
    clearConnecting();
    const empty = live.overview().status.projects.length === 0;
    const key = (empty ? "empty:" : "") + route.view + "\n" + (route.project ?? "");
    if (state.mounted?.key !== key || route.view !== "tasks" && route.tab !== "tasks") {
      ui.taskView.selection = null;
      ui.taskView.filtersOpen = false;
    }
    if (state.mounted !== null && state.mounted.key === key && state.mounted.view.update(route)) return;
    state.mounted?.view.dispose();
    const view = empty ? emptyWorkspace(ui, viewRoot, route.view, register) : mountView(ui, viewRoot, route);
    state.mounted = { key, view, stale: new Set(), loading: true };
    enqueue({ fetch: false, projects: null, view: true, layers: new Set() });
  }

  function renderNotice() {
    const current = state.notice;
    if (current === null) {
      notice.hidden = true;
      notice.replaceChildren();
      return;
    }
    const message = current.kind === "missing"
      ? [el("span", { class: "id" }, current.id), " is not in " + ui.projects.name(current.project) +
        ". It may have moved to another project, where it has a new ID. The link was left out; the page is unchanged."]
      : ["The link points to ", el("span", { class: "id" }, current.path), ", which is not a registered project.",
        current.redirected ? " Showing Needs you instead." : " The link was left out; the page is unchanged."];
    const parts = [el("span", { class: "grow" }, message)];
    if (current.kind === "unregistered") {
      parts.push(el("button", { type: "button", class: "btn small", "data-write": true, onClick: () => register(current.path) }, "Register this directory"));
    }
    parts.push(el("button", {
      type: "button",
      class: "btn small",
      onClick: () => {
        state.notice = null;
        renderNotice();
      },
    }, "Dismiss"));
    notice.replaceChildren(...parts);
    notice.hidden = false;
  }

  function badgeInfo({ attention, open_decisions: decisions, blocked, waiting_flows: waiting }) {
    const parts = [];
    if (blocked) parts.push(blocked + " blocked");
    if (decisions > 0) parts.push(decisions + plural(decisions, " open decision", " open decisions"));
    if (waiting > 0) parts.push(waiting + plural(waiting, " waiting flow", " waiting flows"));
    return { count: attention, title: parts.join(", ") };
  }

  function countBadge(count, title, cls) {
    return el("span", { class: cls, title }, String(count));
  }

  function viewLink(view, badge, title, badgeClass) {
    const current = router.route().project === null && router.route().view === view;
    const tag = badge === null || badge === 0 ? null : countBadge(badge, title, badgeClass);
    return el("a", { href: routeHref(pageRoute(view, null)), "data-focus": "view:" + view,
      "aria-current": current ? "page" : null },
      el("kbd", { class: "kbd", "aria-hidden": "true" }, VIEWS.indexOf(view) + 1),
      el("span", {}, VIEW_TITLES[view]), tag);
  }

  function renderNav() {
    const counts = live.overview().status.counts;
    const badge = badgeInfo(counts);
    const openDecisions = counts.open_decisions;
    const decisionsTitle = openDecisions + plural(openDecisions, " open decision", " open decisions");
    const numbers = Object.freeze({
      tasks: counts.open_tasks,
      flows: activeFlows(live.overview().status),
      projects: counts.projects,
    });
    if (badge.count > 0) browseBadge.replaceChildren(countBadge(badge.count, badge.title, "count-you"));
    else browseBadge.replaceChildren();
    const [needs, decisions, timeline] = TOP_VIEWS;
    arrangeChildren(topViews, [
      viewLink(needs, badge.count, badge.title, badge.count ? "count-you" : "count-neutral"),
      viewLink(decisions, openDecisions, decisionsTitle, "count-neutral"),
      viewLink(timeline, null, "", "count-neutral")]);
    arrangeChildren(pages, WORKSPACE_PAGES.map((view) =>
      viewLink(view, numbers[view], numbers[view] + " " + COUNT_TITLES[view], "n")));
    const rows = live.overview().status.projects;
    const own = router.route().project === null || rows.some((row) => row.project === router.route().project && row.error);
    unavailable.replaceChildren(...(own ? [] : unavailableProjects(rows)));
    renderProjects();
  }

  function projectEntry(row) {
    const error = row.error ?? null;
    const current = router.route().project === row.project;
    const badge = error === null ? badgeInfo(row) : null;
    return el("div", { class: "proj-entry", role: "listitem", "data-project": row.project },
      el("a", {
        class: "proj",
        href: routeHref(pageRoute(VIEWS[0], row.project)),
        title: row.project,
        "data-focus": "project:" + row.project,
        "aria-current": current ? "page" : null,
      },
      el("span", { class: "mark", "aria-hidden": "true" }, ui.projects.mark(row.project)),
      el("span", { class: "proj-label" }, el("b", {}, ui.projects.name(row.project))),
      error ? countBadge("!", "Unreadable", "count-you err") : badge.count > 0 ? countBadge(badge.count, badge.title, "count-you") : null));
  }

  function renderProjects() {
    const rows = live.overview().status.projects;
    const query = find.value.trim().toLocaleLowerCase();
    const shown = rows.filter((row) => (ui.projects.name(row.project) + "\n" + row.project).toLocaleLowerCase().includes(query));
    arrangeChildren(projectList, shown.map(projectEntry));
    if (!rows.length) {
      projectList.append(el("p", { class: "hint side-empty" }, "No projects yet. Register a directory to start its ledger."));
    } else if (!shown.length) {
      projectList.append(el("p", { class: "hint side-empty" }, "No project matches this filter."));
    }
  }

  /** While the daemon cannot be reached, every [data-write] control is disabled and describes why through the banner. */
  function gateWrites(blocked) {
    state.writesBlocked = blocked;
    api.blockWrites(blocked);
    for (const control of document.querySelectorAll("[data-write], [data-write-blocked]")) syncWriteControl(control);
    writeObserver.takeRecords();
  }

  /** The disabled state a control's owner last set, kept while the gate holds the control disabled. */
  function syncWriteControl(control) {
    const held = control.hasAttribute("data-write-blocked");
    if (state.writesBlocked && control.hasAttribute("data-write")) {
      if (!held) {
        control.dataset.writeBlocked = String(control.disabled);
        control.setAttribute("aria-describedby", "banner");
      }
      control.disabled = true;
    } else if (!state.writesBlocked && held) {
      control.disabled = control.dataset.writeBlocked === "true";
      control.removeAttribute("data-write-blocked");
      control.removeAttribute("aria-describedby");
    }
  }

  const writeObserver = new window.MutationObserver((records) => {
    if (!state.writesBlocked) return;
    for (const record of records) {
      const control = record.target;
      if (record.type === "attributes") {
        if (control.hasAttribute("data-write-blocked")) {
          control.dataset.writeBlocked = String(control.disabled);
          control.disabled = true;
        }
        continue;
      }
      for (const node of record.addedNodes) {
        if (node.nodeType !== window.Node.ELEMENT_NODE) continue;
        syncWriteControl(node);
        for (const inner of node.querySelectorAll("[data-write]")) syncWriteControl(inner);
      }
    }
    writeObserver.takeRecords();
  });
  writeObserver.observe(document.body, { subtree: true, childList: true, attributes: true, attributeFilter: ["disabled"] });

  /** Shown after an observed connection loss while the portal is not online. */
  function renderBanner() {
    liveStatus.textContent = ui.live.online() ? "Live" : "Connecting…";
    liveStatus.dataset.online = footer.dataset.online = String(ui.live.online());
    gateWrites(live.lossSeen() && !ui.live.online());
    connection.textContent = ui.live.online() ? "ori serve :" + window.location.port : "Connecting…";
    const focused = banner.contains(document.activeElement);
    if (!live.lossSeen() || ui.live.online()) {
      banner.hidden = true;
      banner.replaceChildren();
      if (focused) focusHeading(document);
      return;
    }
    const parts = [el("b", {}, DAEMON_UNREACHABLE_MESSAGE)];
    if (live.lastData() !== null) {
      parts.push(el("span", {}, "Showing data from ", time(live.lastData(), clock, { format: "relative" }), "."));
    }
    parts.push(el("span", {}, "Start it with ", el("code", {}, "ori serve"), "; this page reconnects on its own."),
      button("Retry now", () => {
        retryConnection().catch((error) => window.reportError(error));
      }, "btn small"));
    banner.replaceChildren(...parts);
    banner.hidden = false;
    if (focused) banner.querySelector("button")?.focus();
  }

  // Zone label (plan 2.0 D3): page-layer labels are visible only while a page-layer time is visible.
  function updateZone() {
    const times = [top, sidebar, main].some((region) => [...region.querySelectorAll("time")]
      .some((t) => !t.closest("dialog[open]") && t.checkVisibility({ visibilityProperty: true })));
    for (const zone of document.querySelectorAll("[data-zone]")) {
      if (!zone.closest("#modal") && zone.hidden !== !times) zone.hidden = !times;
    }
  }
  function scheduleZone() {
    if (state.zoneFrame) return;
    state.zoneFrame = window.requestAnimationFrame(() => {
      state.zoneFrame = 0;
      updateZone();
    });
  }
  const zoneWatch = new window.MutationObserver(scheduleZone);
  for (const region of [top, sidebar, main]) {
    zoneWatch.observe(region, { childList: true, subtree: true, attributes: true, attributeFilter: [...ZONE_ATTRIBUTES] });
  }

  function openSheet() {
    state.sheet = true;
    sidebar.dataset.sheet = "open";
    sidebar.setAttribute("role", "dialog");
    sidebar.setAttribute("aria-modal", "true");
    sidebar.setAttribute("aria-label", "Navigation");
    scrim.hidden = false;
    top.inert = true;
    main.inert = true;
    browse.setAttribute("aria-expanded", "true");
    sheetClose.focus();
    scheduleZone();
  }

  function closeSheet(restore) {
    if (!state.sheet) return;
    state.sheet = false;
    delete sidebar.dataset.sheet;
    sidebar.removeAttribute("role");
    sidebar.removeAttribute("aria-modal");
    sidebar.setAttribute("aria-label", SIDEBAR_LABEL);
    scrim.hidden = true;
    top.inert = false;
    main.inert = false;
    browse.setAttribute("aria-expanded", "false");
    if (restore) browse.focus();
    scheduleZone();
  }

  function register(path) {
    dialogs.openForm("register", Object.freeze({ project: null, task: null, path }));
  }

  function formIdle() {
    if (!document.querySelector(BUSY_FORM)) return Promise.resolve();
    return new Promise((resolve) => {
      const observer = new window.MutationObserver(() => {
        if (document.querySelector(BUSY_FORM)) return;
        observer.disconnect();
        resolve();
      });
      observer.observe(document.body, { subtree: true, childList: true, attributes: true, attributeFilter: ["aria-busy"] });
    });
  }

  /**
   * A refresh render replaces nodes, so a pointer pressed on one would release on another and lose its click. While a
   * pointer is pressed, refreshOnce waits before rendering the overview and the views skip their render (canRefresh keeps
   * their projects stale); the release renders what was skipped once (renderHeld).
   * Release: pointerup, pointercancel, lostpointercapture, window blur, the page hiding, a pointermove with no button
   * down, and PRESS_HOLD_MAX_MS after the latest pointerdown.
   */
  function interactionIdle() {
    if (!interacting()) return Promise.resolve();
    state.press.released ??= new Promise((resolve) => {
      state.press.release = resolve;
    });
    return state.press.released;
  }

  /** Called when a press ends and when the DOM changes: once nothing is in progress, waiters resume and held renders run. */
  function settleInteraction() {
    if (interacting()) return;
    const press = state.press;
    press.release?.();
    press.released = null;
    press.release = null;
    renderHeld();
  }

  function endPress(pointer) {
    const press = state.press;
    if (pointer === undefined) press.pointers.clear();
    else press.pointers.delete(pointer);
    if (press.pointers.size > 0) return;
    window.clearTimeout(press.timer);
    press.timer = 0;
    settleInteraction();
  }

  async function idle() {
    await formIdle();
  }

  /** What a press made the views skip is rendered once, from the stale sets they kept. */
  function renderHeld() {
    const press = state.press;
    if (!press.skipped || interacting()) return;
    press.skipped = false;
    const panels = new Set(press.panels);
    press.panels.clear();
    const mount = state.mounted;
    const held = layers.held();
    const projects = new Set([...mount?.stale ?? [], ...held.projects]);
    enqueue({ fetch: false, projects, view: projects.size > 0, layers: held.layers, panels });
  }

  document.addEventListener("pointerdown", (event) => {
    state.press.pointers.add(event.pointerId);
    window.clearTimeout(state.press.timer);
    state.press.timer = window.setTimeout(() => endPress(), PRESS_HOLD_MAX_MS);
  }, true);
  // The click follows pointerup in the same task: the hold ends after it.
  document.addEventListener("pointerup", (event) => window.setTimeout(() => endPress(event.pointerId), 0), true);
  for (const type of ["pointercancel", "lostpointercapture"]) {
    document.addEventListener(type, (event) => endPress(event.pointerId), true);
  }
  document.addEventListener("pointermove", (event) => {
    if (event.buttons === 0) endPress(event.pointerId);
  }, true);
  window.addEventListener("blur", () => endPress());
  document.addEventListener("visibilitychange", () => {
    if (document.hidden) endPress();
  });

  /**
   * An open menu is an interaction in progress like a pressed pointer: a render that rebuilds it would close it under
   * the user. Whatever closes it (item, Escape, outside click, the node leaving the page) reaches renderHeld through the
   * observer. Popovers are excluded: the tree opens its hint on any keyboard-focused row, which would hold every refresh.
   */
  function interacting() {
    return state.press.pointers.size > 0 ||
      [...document.querySelectorAll(TRANSIENT_OPEN)].some((control) => control.checkVisibility());
  }

  new window.MutationObserver(() => settleInteraction()).observe(document.body, {
    subtree: true, childList: true, attributes: true, attributeFilter: ["aria-expanded", "hidden", "open"],
  });

  function routeHead(note) {
    const title = router.route().project === null ? VIEW_TITLES[router.route().view] : "Project";
    return pageHead(title, el("div", { class: "sub", role: "status" }, note), null);
  }

  document.addEventListener("click", (event) => {
    const link = event.target.closest("a[href]");
    if (!link || event.defaultPrevented || event.button !== 0 || event.metaKey || event.ctrlKey || event.shiftKey ||
      event.altKey || link.target || link.hasAttribute("download")) return;
    const url = new URL(link.href, window.location.href);
    if (url.origin !== window.location.origin || url.pathname !== "/") return;
    event.preventDefault();
    const fromSheet = state.sheet && sidebar.contains(link);
    const route = parseRoute(url);
    const pageLink = viewRoot.contains(link) && !route.dialog && !route.search && !route.form;
    const localTab = route.project !== null && route.project === router.route().project && route.tab !== router.route().tab;
    if (!router.go(route, { replace: false })) return;
    if (pageLink) {
      state.restore = { scroll: 0, heading: !localTab, focus: localTab ? "project-tab:" + route.tab : null };
      applyRestore();
    }
    if (fromSheet) {
      closeSheet(false);
      main.focus();
    }
  });
  document.addEventListener("keydown", (event) => {
    if (event.key === "Escape" && document.querySelector(".flow-hint:popover-open, .tag-popover:popover-open, .swim-tip:popover-open")) return;
    if (state.sheet && event.key === "Tab") {
      const controls = focusableControls(sidebar);
      const last = controls.at(-1);
      if (document.activeElement === (event.shiftKey ? sheetClose : last)) {
        event.preventDefault();
        (event.shiftKey ? last : sheetClose).focus();
      }
      return;
    }
    if (state.sheet && event.key === "Escape") {
      // A modal opened over the sheet takes Esc itself.
      if (host.root() !== null) return;
      event.preventDefault();
      closeSheet(true);
      return;
    }
    if (event.defaultPrevented || event.isComposing || event.repeat || event.altKey || state.sheet ||
        live.overview() === null || event.target.closest("input,textarea,select") || event.target.isContentEditable) return;
    if (!layers.acceptsKeys()) return;
    if (event.shiftKey && event.key === "/") return;
    if (event.ctrlKey || event.metaKey) {
      if (event.key.toLowerCase() !== "k" || event.shiftKey || event.ctrlKey === event.metaKey) return;
      event.preventDefault();
      palette();
      return;
    }
    const key = event.key;
    if (layers.shortcut(key, () => state.mounted?.view.shortcut?.(key))) {
      event.preventDefault();
      return;
    }
    const action = key === ":" ? palette : commands().find((item) => item.key === (key === "p" ? "6" : key))?.run;
    if (action) {
      event.preventDefault();
      action();
    }
  });
  function alignFlowHint(event) {
    const hint = document.querySelector(".flow-hint:popover-open");
    if (!hint) return;
    if (event.type === "resize" || !hint.contains(event.target)) positionFlowHint(hint, event.type === "scroll");
  }
  window.addEventListener("resize", alignFlowHint);
  window.addEventListener("scroll", alignFlowHint, { capture: true, passive: true });
  scrim.addEventListener("click", () => closeSheet(true));
  phone.addEventListener("change", () => {
    if (!phone.matches) closeSheet(false);
    scheduleZone();
  });
  window.addEventListener("pagehide", () => {
    layers.dismissBulk();
    disconnect();
    saveEntry();
  });
  window.addEventListener("pageshow", (event) => {
    if (event.persisted) watch();
  });
  state.restore = adopt();
  state.bootTimer = window.setTimeout(() => {
    if (live.overview() === null && !live.lossSeen()) {
      viewRoot.replaceChildren(routeHead("Connecting to Ori…"),
      el("div", { class: "loading-queue", "aria-hidden": "true" },
        el("div", { class: "metrics" }, Array.from({ length: SKELETON_METRICS }, () => el("div", { class: "panel metric" },
          el("span", { class: "skel" }), el("strong", { class: "skel" })))),
        el("div", { class: "panel" }, Array.from({ length: SKELETON_LINES }, () => el("div", { class: "skel skel-line" })))));
    }
  }, CONNECTING_DELAY);
  watch();
}

export function createShellRefresh(window, state, shell) {
  const byId = (id) => window.document.getElementById(id);
  const { viewRoot, drafts, focusHeading, unreachable, stale, loadOverview, render, renderNav, offline, updateZone,
    idle, interactionIdle, interacting, getOverview, route, layers } = shell;
  const { enqueue, enqueueAndWait, pendingReload } = createRefreshQueue(window, {
    idle, stale: error => stale(error) || isWorkspaceConflict(error), refreshOnce, refreshPanel,
  });

  function applyRestore() {
    const restore = state.restore;
    // Only the page needs to finish rendering. A dialog request can outlive the dialog.
    if (restore === null || state.mounted.loading) return;
    state.restore = null;
    if (restore.scroll !== null) {
      // A wrapped zone label changes the document height and the browser’s scroll anchor.
      updateZone();
      window.scrollTo(0, restore.scroll);
    }
    if (restore.heading) focusHeading(window.document);
    if (restore.focus === null) return;
    let target;
    for (const region of [byId("top"), byId("sidebar"), byId("main")]) {
      target = [...region.querySelectorAll("[data-focus]")].find((e) => e.getAttribute("data-focus") === restore.focus &&
        e.checkVisibility());
      if (target) break;
    }
    if (state.mounted.view.restoreFocus?.(restore.focus, target)) return;
    if (target) target.focus({ preventScroll: true });
  }

  /**
   * Wraps a refresh's canApply: views call it as a gate before each step that may change the DOM, so the control
   * focused in root at the latest permitted call is the one the refresh may remove, and settle() gives the page
   * heading the focus if it did. A call made after the focus left root keeps the earlier record.
   */
  function watchFocus(root, canApply) {
    let focused = null;
    return {
      canApply() {
        const permitted = canApply();
        if (permitted && root.contains(window.document.activeElement)) focused = window.document.activeElement;
        return permitted;
      },
      settle() {
        if (focused !== null && !focused.isConnected) focusHeading(window.document);
      },
    };
  }

  function refreshPanel(panel, fetched) {
    const canStart = () => panel.el.isConnected;
    const canApply = () => {
      if (!canStart()) return false;
      if (!interacting()) return true;
      state.press.panels.add(panel);
      state.press.skipped = true;
      return false;
    };
    if (canStart()) return refreshPart(panel, { canApply }, fetched);
  }

  /** Refreshes a view or a dialog; after a failure its changed projects stay in stale. */
  async function refreshOwner(part, root, owner, change, defer) {
    let refreshed;
    try {
      refreshed = await refreshPart(owner, change, part.fetch);
    } catch (error) {
      defer();
      throw error;
    }
    if (refreshed && !change.initial && root !== null) {
      for (const panel of part.panels ?? []) {
        if (root.contains(panel.el)) part.panels.delete(panel);
      }
    }
    return refreshed;
  }

  async function refreshOnce(part) {
    if (getOverview() === null) return;
    if (part.fetch) {
      const before = getOverview().status.projects.map((row) => row.project).join("\n");
      if (!await loadOverview()) return;
      await interactionIdle();
      if (getOverview().status.projects.map((row) => row.project).join("\n") !== before) render(route());
      else renderNav();
    }
    const paths = getOverview().status.projects.map((row) => row.project);
    const projects = part.projects ?? new Set(paths);
    const project = route().project;
    const mount = state.mounted;
    const overview = getOverview();
    if (mount !== null && (part.view || (part.fetch && (project === null || projects.has(project))))) {
      const changes = new Set([...mount.stale, ...projects]);
      const reload = Boolean(part.reload);
      const invalidated = part.fetch || mount.stale.size > 0;
      // A reload the owner asked for paints over a dirty draft; automatic refreshes wait for it (3.3).
      // An interaction holds only the render: the read starts (canStart), and the views skip applying it (canApply).
      const defer = () => {
        for (const project of changes) mount.stale.add(project);
      };
      const permitted = (interactionHolds) => {
        if (state.mounted !== mount) return false;
        if (reload || canRefresh(viewRoot, interactionHolds)) return true;
        defer();
        return false;
      };
      const canStart = () => permitted(false);
      if (canStart()) {
        mount.stale.clear();
        const focus = watchFocus(viewRoot, () => permitted(true));
        await refreshOwner(part, viewRoot, mount.view, { projects: changes, overview, canApply: focus.canApply, reload, invalidated, initial: false }, defer);
        if (state.mounted === mount) focus.settle();
        if (state.mounted === mount && mount.loading && !pendingReload()) {
          mount.loading = false;
          applyRestore();
        }
        // Dirty kept cards were skipped: their refresh stays pending until the layer settles.
        if (state.mounted === mount && drafts.dirty(viewRoot)) defer();
      }
    }
    await layers.refresh(part, projects, overview, { canRefresh, refreshOwner, refreshPart });
  }

  function canRefresh(root, interactionHolds) {
    const pressed = interactionHolds && interacting();
    if (!pressed && (root === null || !drafts.dirty(root))) return true;
    if (pressed) state.press.skipped = true;
    return false;
  }

  function settleDraft(root) {
    const mount = state.mounted;
    if (root === viewRoot && mount !== null && mount.stale.size) {
      enqueue({ fetch: false, projects: new Set(mount.stale), view: true, layers: new Set() });
      return;
    }
    layers.settleDraft(root);
  }

  /**
   * Refresh a view or layer under the error rule (3.3): DAEMON_UNREACHABLE shows the offline banner and returns false;
   * any other error propagates. A part that did not fetch the overview (fetched false) queues one overview fetch, which
   * decides whether the banner stays; a failure inside a fetch part keeps the banner until the next change or snapshot.
   */
  async function refreshPart(object, change, fetched) {
    try {
      await object.refresh(change);
    } catch (error) {
      if (!unreachable(error)) throw error;
      offline();
      if (!fetched) enqueue({ fetch: true, projects: null, view: false, layers: new Set() });
      return false;
    }
    return true;
  }

  return { enqueue, enqueueAndWait, applyRestore, settleDraft, watchFocus };
}

boot(window);
