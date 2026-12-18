// Portal shell: router and history, top bar, sidebar, phone sheet, notices, live refresh and the modal layers.
import { createApi, DAEMON_UNREACHABLE } from "/admin/api.js";
import { createClock, createDrafts, createModalHost, createStorage, createToasts, dialogHead, el, focusableControls, focusHeading, ico, inputWithClear, operationError, plural, retryRead,
  time, zoneLabel } from "/admin/dom.js";
import { mountProject } from "/admin/project.js";
import { mountNeeds } from "/admin/needs.js";
import { mountFlows, mountProjects, mountTasks } from "/admin/workspace.js";
import { mountDecisions, openDecisionDialog } from "/admin/decision.js";
import { mountTimeline } from "/admin/timeline.js";
import { openTaskDialog, TASK_TABS } from "/admin/task.js";
import { FORM_KINDS, openForm } from "/admin/forms.js";
import { openArtifactDialog } from "/admin/files.js";
import { openSearch } from "/admin/search.js";
import * as vocabulary from "/admin/vocabulary.js";

const VIEWS = Object.freeze(["needs", "decisions", "timeline", "tasks", "flows", "projects"]);
const TOP_VIEWS = Object.freeze(["needs", "decisions", "timeline"]);
const WORKSPACE_PAGES = Object.freeze(["tasks", "flows", "projects"]);
const TITLES = Object.freeze({
  needs: "Needs you",
  decisions: "Decisions",
  timeline: "Timeline",
  tasks: "All tasks",
  flows: "All flows",
  projects: "All projects",
});
const COUNT_TITLES = Object.freeze({
  tasks: "open top-level tasks",
  flows: "active flows",
  projects: "registered projects",
});
const PROJECT_TABS = Object.freeze(["tasks", "decisions", "timeline", "files"]);
const FILTER_KEYS = Object.freeze(["filter", "q", "ptype", "pstatus", "pflow", "proot", "scope", "types", "period", "since", "until", "tl_task", "tl_project",
  "wfilter", "wq", "wtype", "wstatus", "wflow", "wroot", "fstate", "pfilter"]);
const SEARCH_KEYS = Object.freeze(["search", "sscope", "mode", "stype", "sstatus", "sfield", "sactive"]);
const VIEW_MEMORY_KEYS = Object.freeze(["selection", "expanded", "pages"]);
const SHELL_MEMORY_KEYS = Object.freeze(["scroll", "focus"]);
const OVERVIEW_LIMIT = 100;
const NOT_FOUND = "not_found";
const FORM_KEY = "form:";
const SEARCH_KEY = "search";
const PHONE = "(max-width: 760px)";
const BUSY_FORM = "form[aria-busy=true]";
const EVENTS = "/admin/api/events";
const READ_PREFIX = "Cannot read the project folder: ";
const ZONE_ATTRIBUTES = Object.freeze(["hidden", "open", "class", "data-sheet"]);
const SIDEBAR_LABEL = "Projects and workspace pages";
const CONNECTING_DELAY = 150;
const THEME_KEY = "theme";
const THEMES = Object.freeze(["system", "light", "dark"]);
const THEME_LABELS = Object.freeze({ system: "System", light: "Light", dark: "Dark" });
const THEME_ICONS = Object.freeze({ system: "monitor", light: "sun", dark: "moon" });

/**
 * @typedef {{kind: "task", project: string, id: string, tab: string}
 *   | {kind: "decision", project: string, id: string}
 *   | {kind: "artifact", project: string, name: string, task: string|null}} DialogRef
 * @typedef {{view: string, project: string|null, tab: string|null, dialog: DialogRef|null, form: string|null,
 *   search: Readonly<Record<string, string>>|null, filters: Readonly<Record<string, string>>}} Route
 * @typedef {{id: string, index: number, scroll?: number, focus?: string|null, selection?: {project: string, id: string}|null,
 *   expanded?: {project: string, id: string}[], pages?: number, pushed?: {from: string, index?: number},
 *   under?: {kind: "task", project: string, id: string, tab: string}}} EntryState
 */

function pick(query, keys) {
  return Object.freeze(Object.fromEntries(keys.filter((k) => query.has(k)).map((k) => [k, query.get(k)])));
}

/** @returns {Route} */
function parseRoute(url) {
  const query = url.searchParams;
  const value = (key) => query.get(key) || null;
  const project = value("project");
  const tproject = value("tproject");
  let dialog = null;
  if (tproject !== null && value("task") !== null) {
    const tab = TASK_TABS.includes(query.get("dtab")) ? query.get("dtab") : TASK_TABS[0];
    dialog = Object.freeze({ kind: "task", project: tproject, id: value("task"), tab });
  } else if (tproject !== null && value("decision") !== null) {
    dialog = Object.freeze({ kind: "decision", project: tproject, id: value("decision") });
  } else if (tproject !== null && value("artifact") !== null) {
    dialog = Object.freeze({ kind: "artifact", project: tproject, name: value("artifact"), task: value("atask") });
  }
  return Object.freeze({
    view: project !== null ? "project" : VIEWS.includes(query.get("view")) ? query.get("view") : VIEWS[0],
    project,
    tab: project === null ? null : PROJECT_TABS.includes(query.get("tab")) ? query.get("tab") : PROJECT_TABS[0],
    dialog,
    form: FORM_KINDS.includes(query.get("form")) ? query.get("form") : null,
    search: query.has("search") ? pick(query, SEARCH_KEYS) : null,
    filters: pick(query, FILTER_KEYS),
  });
}

function routeHref(route) {
  const query = new URLSearchParams();
  if (route.project !== null) {
    query.set("project", route.project);
    query.set("tab", route.tab);
  } else if (route.view !== VIEWS[0]) {
    query.set("view", route.view);
  }
  for (const [key, value] of Object.entries(route.filters)) query.set(key, value);
  const dialog = route.dialog;
  if (dialog !== null) {
    query.set("tproject", dialog.project);
    if (dialog.kind === "task") {
      query.set("task", dialog.id);
      query.set("dtab", dialog.tab);
    } else if (dialog.kind === "decision") {
      query.set("decision", dialog.id);
    } else {
      query.set("artifact", dialog.name);
      if (dialog.task !== null) query.set("atask", dialog.task);
    }
  }
  if (route.form !== null) query.set("form", route.form);
  for (const [key, value] of Object.entries(route.search ?? {})) query.set(key, value);
  const text = query.toString();
  return "/" + (text ? "?" + text : "");
}

function withRoute(route, changes) {
  return Object.freeze({ ...route, ...changes });
}

function pageRoute(view, project) {
  return Object.freeze({
    view: project === null ? view : "project",
    project,
    tab: project === null ? null : PROJECT_TABS[0],
    dialog: null,
    form: null,
    search: null,
    filters: Object.freeze({}),
  });
}

function isRef(value) {
  return value !== null && typeof value === "object" && typeof value.project === "string" && typeof value.id === "string";
}

/** history.state as the router wrote it, or null when it is not an object or a known field has the wrong type. */
function validState(value) {
  if (value === null || typeof value !== "object" || Array.isArray(value)) return null;
  const checks = {
    id: (v) => typeof v === "string",
    index: (v) => Number.isSafeInteger(v) && v >= 0,
    scroll: (v) => typeof v === "number" && Number.isFinite(v),
    focus: (v) => v === null || typeof v === "string",
    selection: (v) => v === null || isRef(v),
    expanded: (v) => Array.isArray(v) && v.every(isRef),
    pages: (v) => Number.isInteger(v) && v >= 1,
    pushed: (v) => v !== null && typeof v === "object" && typeof v.from === "string" &&
      (v.index === undefined || (Number.isSafeInteger(v.index) && v.index >= 0 && v.index < value.index)),
    under: (v) => isRef(v) && v.kind === "task" && TASK_TABS.includes(v.tab),
  };
  for (const [key, field] of Object.entries(value)) {
    if (Object.hasOwn(checks, key) && !checks[key](field)) return null;
  }
  return value;
}

/** Shortest path suffix that no other registered project shares. */
function projectNames(paths) {
  const suffixes = (path) => {
    const parts = path.split("/").filter(Boolean);
    return parts.map((_, index) => parts.slice(-index - 1).join("/"));
  };
  const counts = new Map();
  for (const suffix of paths.flatMap(suffixes)) counts.set(suffix, (counts.get(suffix) ?? 0) + 1);
  return new Map(paths.map((path) => [path, suffixes(path).find((s) => counts.get(s) === 1) ?? path]));
}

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

function openDialog(ui, host, ref, isActive) {
  switch (ref.kind) {
    case "task":
      return openTaskDialog(ui, host, ref, isActive);
    case "decision":
      return openDecisionDialog(ui, host, ref);
    case "artifact":
      return openArtifactDialog(ui, host, ref);
    default:
      throw new RangeError("Unknown dialog: " + ref.kind);
  }
}

function dialogKey(ref) {
  return [ref.kind, ref.project, ref.kind === "artifact" ? ref.name + "\n" + ref.task : ref.id].join("\n");
}

function dialogLabel(ref) {
  return ref.kind === "artifact" ? ref.name : ref.id;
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
      el("button", { type: "button", class: "btn primary", onClick: () => register(null) }, "Register a project"));
  root.replaceChildren(el("section", { "data-view": view, "data-empty": true },
    el("div", { class: "page-head" }, el("div", {}, el("h1", {}, TITLES[view]), sub)), body));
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
  const history = window.history;
  const byId = (id) => document.getElementById(id);
  const clock = createClock(window.Intl, window.Date);
  const api = createApi(window.fetch.bind(window), window.location);
  const host = createModalHost(byId("modal"), byId("toasts"));
  const viewRoot = byId("view");
  viewRoot.dataset.layer = "";
  const drafts = createDrafts(window, settleDraft, () =>
    [viewRoot, ...state.layers.map((layer) => layer.handle.root()).filter((root) => root !== null)]);
  const phone = window.matchMedia(PHONE);
  const newId = () => window.crypto.randomUUID();
  const state = {
    route: parseRoute(new URL(window.location.href)),
    correcting: null,
    entry: null,
    overview: null,
    starting: false,
    names: new Map(),
    keys: new Map(),
    generations: new Map(),
    events: null,
    eventsOpen: false,
    fetchOk: true,
    lossSeen: false,
    lastData: null,
    mounted: null,
    layers: [],
    pendingForm: null,
    pendingClose: null,
    restore: null,
    notice: null,
    sheet: false,
    queue: { pending: null, running: null },
    zoneFrame: 0,
    bootTimer: 0,
  };

  // Router side of history.state (plan 3.6).
  /** The current entry's valid state; an invalid state keeps only the router's id, index, pushed and under. */
  function base() {
    const valid = validState(history.state);
    if (valid !== null && typeof valid.id === "string") return { ...valid, index: state.entry.index };
    const kept = { id: state.entry.id, index: state.entry.index };
    if (state.entry.pushed) kept.pushed = state.entry.pushed;
    if (state.entry.under) kept.under = state.entry.under;
    return kept;
  }

  // History.state is read-only for an entry left by a traversal, so the scroll and focus of such an entry are kept here.
  const leftEntries = new Map();

  function writeEntry(next) {
    history.replaceState(next, "");
    state.entry = next;
  }

  function focusValue() {
    return document.activeElement?.getAttribute("data-focus") ?? null;
  }

  function pushEntry(route, extra) {
    writeEntry({ ...base(), scroll: window.scrollY, focus: focusValue() });
    const next = { id: newId(), index: state.entry.index + 1, ...extra };
    history.pushState(next, "", routeHref(route));
    state.entry = next;
  }

  /** The current entry without the layer markers, for a route whose dialog was dropped. */
  function pageEntry() {
    const entry = base();
    delete entry.pushed;
    delete entry.under;
    return entry;
  }

  function replaceRoute(route, entry) {
    history.replaceState(entry, "", routeHref(route));
    state.entry = entry;
  }

  /** Take the landed entry after a traversal or a load; one without an id gets one. */
  function adopt() {
    const landed = validState(history.state);
    if (landed === null || typeof landed.id !== "string" || landed.index === undefined) {
      writeEntry({ ...landed ?? {}, id: landed?.id ?? newId(), index: landed?.index ?? 0 });
    } else {
      state.entry = { ...landed };
    }
    const left = leftEntries.get(state.entry.id);
    leftEntries.delete(state.entry.id);
    state.restore = left ?? { scroll: state.entry.scroll ?? null, focus: state.entry.focus ?? null };
  }

  function applyRestore() {
    const restore = state.restore;
    if (restore === null) return;
    state.restore = null;
    if (restore.scroll !== null) window.scrollTo(0, restore.scroll);
    if (restore.focus === null) return;
    for (const region of [byId("top"), byId("sidebar"), byId("main")]) {
      const target = [...region.querySelectorAll("[data-focus]")].find((e) => e.getAttribute("data-focus") === restore.focus &&
        e.checkVisibility());
      if (target) {
        target.focus({ preventScroll: true });
        return;
      }
    }
  }

  function confirmNavigation(route, entry) {
    const current = state.route;
    const pageChanged = route.view !== current.view || route.project !== current.project || route.tab !== current.tab ||
      FILTER_KEYS.some((key) => route.filters[key] !== current.filters[key]);
    if (!pageChanged) return confirmLayers(route, entry);
    if (!drafts.confirmAll()) return false;
    if (drafts.dirty(viewRoot)) {
      state.mounted.view.dispose();
      state.mounted = null;
    }
    return true;
  }

  function navigate(route, replace, entry) {
    state.restore = null;
    state.notice = null;
    if (replace) replaceRoute(route, entry);
    else pushEntry(route, entry);
    render(route);
  }

  const router = {
    route: () => state.route,
    href: routeHref,
    go(route, { replace }) {
      const entry = replace ? base() : {};
      const current = state.route.dialog;
      if (!replace && current?.kind === "task" && route.dialog?.kind === "task" &&
          dialogKey(current) === dialogKey(route.dialog) && current.tab !== route.dialog.tab && state.entry.pushed) {
        entry.pushed = state.entry.pushed;
      }
      if (!confirmNavigation(route, entry)) return false;
      navigate(route, replace, entry);
      return true;
    },
    memory() {
      const valid = validState(history.state);
      if (valid === null || !VIEW_MEMORY_KEYS.some((key) => Object.hasOwn(valid, key))) return null;
      return {
        selection: valid.selection ?? null,
        expanded: valid.expanded ?? null,
        pages: valid.pages ?? null,
        focus: valid.focus ?? null,
      };
    },
    remember(partial) {
      for (const key of Object.keys(partial)) {
        if (SHELL_MEMORY_KEYS.includes(key)) throw new RangeError("Written by the router: " + key);
        if (!VIEW_MEMORY_KEYS.includes(key)) throw new RangeError("Not a view memory field: " + key);
      }
      writeEntry({ ...base(), ...partial });
    },
  };

  // Layers of the route, bottom first (plan 3.3 Layers); `under` counts only while its task layer is held.
  function chain(route, entry) {
    const items = [];
    const under = entry.under;
    if (under && route.dialog !== null && route.dialog.kind !== "task") {
      const ref = Object.freeze({ kind: "task", project: under.project, id: under.id, tab: under.tab });
      const key = dialogKey(ref);
      if (state.layers.some((layer) => layer.key === key)) items.push({ key, kind: "dialog", ref });
    }
    if (route.dialog !== null) items.push({ key: dialogKey(route.dialog), kind: "dialog", ref: route.dialog });
    if (route.form !== null) items.push({ key: FORM_KEY + route.form, kind: "form", ref: null });
    else if (route.search !== null) items.push({ key: SEARCH_KEY, kind: "search", ref: null });
    return items;
  }

  function topLayerChange(route) {
    if (route.form !== null) return { form: null };
    if (route.search !== null) return { search: null };
    return { dialog: null };
  }

  /** Open a layer by pushing its route; false when the owner kept a draft the new route would discard. */
  function openLayer(changes, extra) {
    const next = withRoute(state.route, changes);
    // A form or search opened over a secondary dialog keeps the task held below it.
    const entry = changes.dialog === undefined && state.entry.under ? { under: state.entry.under, ...extra } : extra;
    if (!confirmLayers(next, entry)) return false;
    closeSheet(true);
    navigate(next, false, { pushed: { from: state.entry.id, index: state.entry.index }, ...entry });
    return true;
  }

  function confirmLayers(next, entry) {
    const kept = chain(next, entry).map((item) => item.key);
    const firstReplaced = state.layers.findIndex((layer, index) => kept[index] !== layer.key);
    if (firstReplaced !== -1) {
      for (const layer of state.layers.slice(firstReplaced).reverse()) {
        const root = layer.handle.root();
        if (root !== null && drafts.dirty(root)) return drafts.confirmDiscard(root);
      }
    }
    return true;
  }

  function secondary() {
    const dialog = state.route.dialog;
    if (dialog === null || dialog.kind !== "task" || state.route.form !== null || state.route.search !== null) return {};
    return { under: { kind: "task", project: dialog.project, id: dialog.id, tab: dialog.tab } };
  }

  const dialogs = {
    openTask(ref, tab) {
      const dialog = Object.freeze({ kind: "task", project: ref.project, id: ref.id, tab: tab ?? TASK_TABS[0] });
      return openLayer({ dialog, form: null, search: null }, {});
    },
    openDecision(ref) {
      const dialog = Object.freeze({ kind: "decision", project: ref.project, id: ref.id });
      return openLayer({ dialog, form: null, search: null }, secondary());
    },
    openArtifact(ref) {
      const dialog = Object.freeze({ kind: "artifact", project: ref.project, name: ref.name, task: ref.task });
      return openLayer({ dialog, form: null, search: null }, secondary());
    },
    openForm(kind, context) {
      if (!FORM_KINDS.includes(kind)) throw new RangeError("Unknown form: " + kind);
      return new Promise((resolve) => {
        state.pendingForm = { kind, context, resolve };
        if (!openLayer({ form: kind, search: null }, {})) {
          state.pendingForm = null;
          resolve(null);
        }
      });
    },
    openSearch(search) {
      return openLayer({ search: Object.freeze({ search: "", ...search }), form: null }, {});
    },
    async missingTask(root) {
      const layer = state.layers.at(-1);
      if (layer?.handle.root() !== root || !await dialogs.close()) return;
      missingNotice(layer);
      renderNotice();
    },
    /** Return to the opening entry across tab changes, or replace a directly loaded dialog. */
    async close() {
      // A close already traversing back settles every caller that asks meanwhile.
      if (state.pendingClose !== null) return state.pendingClose.promise;
      const route = state.route;
      if (state.layers.length === 0) return true;
      const root = state.layers.at(-1).handle.root();
      if (root !== null && !drafts.confirmDiscard(root)) return false;
      if (state.entry.pushed) {
        const pending = { promise: null, resolve: null };
        pending.promise = new Promise((resolve) => {
          pending.resolve = resolve;
        });
        state.pendingClose = pending;
        const origin = state.entry.pushed.index;
        history.go(origin === undefined ? -1 : origin - state.entry.index);
        return pending.promise;
      }
      const entry = base();
      let next = withRoute(route, topLayerChange(route));
      if (route.form === null && route.search === null && entry.under) {
        const under = entry.under;
        next = withRoute(route, { dialog: Object.freeze({ kind: "task", project: under.project, id: under.id, tab: under.tab }) });
        delete entry.under;
      }
      replaceRoute(next, entry);
      render(next);
      return true;
    },
  };

  const ui = Object.freeze({
    api,
    vocabulary,
    clock,
    storage: createStorage(readSessionStorage(window)),
    router: Object.freeze(router),
    projects: Object.freeze({
      name: (path) => state.names.get(path) ?? path,
      key: (path) => state.keys.get(path) ?? null,
    }),
    live: Object.freeze({
      online: () => state.eventsOpen && state.fetchOk,
      refreshPanel(panel) {
        enqueue({ fetch: false, projects: new Set(), view: false, layers: new Set(), panels: new Set([panel]) })
          .catch((error) => window.reportError(error));
      },
      refresh: () => enqueue({ fetch: true, projects: null, view: true, layers: new Set() }),
      reloadView: () => enqueue({ fetch: false, projects: null, view: true, reload: true, layers: new Set() }),
    }),
    drafts,
    toast: createToasts(byId("toasts")),
    dialogs: Object.freeze(dialogs),
  });
  host.onDismiss(() => dialogs.close());

  // Shell elements are built once; only their contents follow the data.
  const top = byId("top");
  const sidebar = byId("sidebar");
  const main = byId("main");
  const scrim = byId("sheet-scrim");
  const banner = byId("banner");
  const notice = byId("notice");
  const brandLink = () => el("a", { class: "brand", href: "/", "aria-label": "Ori home" },
    el("img", { src: "/favicon.svg", alt: "", width: 22, height: 22 }), el("span", {}, "ori"));
  const sheetBrand = () => el("div", { class: "brand" },
    el("img", { src: "/favicon.svg", alt: "", width: 22, height: 22 }), el("span", {}, "ori"));
  const browseBadge = el("span", {});
  const browse = el("button", {
    type: "button",
    class: "browse",
    "aria-haspopup": "dialog",
    "aria-expanded": "false",
    "aria-controls": "sidebar",
    onClick: () => openSheet(),
  }, ico("menu"), "Browse", browseBadge);
  const topViews = el("nav", { class: "views", "aria-label": "Views" });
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
  top.replaceChildren(browse, brandLink(), topViews, el("div", { class: "spacer" }),
    el("div", { class: "top-right" },
      el("button", {
        type: "button",
        class: "search-trigger",
        "aria-label": "Search all projects",
        onClick: () => dialogs.openSearch({}),
      }, ico("search"),
      el("span", { class: "stext" }, "Search tasks, notes, logs, files"), el("kbd", { class: "kbd" }, "/")),
      themeBtn));
  const sheetClose = el("button", { type: "button", class: "close-x", "aria-label": "Close navigation", onClick: () => closeSheet(true) }, ico("close"));
  const sheetViews = el("div", { class: "wsnav sheet-only", role: "group", "aria-label": "Views" });
  const pages = el("div", { class: "wsnav", role: "group", "aria-label": "Workspace pages" });
  const find = el("input", {
    class: "find",
    type: "text",
    placeholder: "Find a project",
    "aria-label": "Find a project",
    autocomplete: "off",
    onInput: () => renderProjects(),
  });
  const findWrap = inputWithClear(find, () => renderProjects());
  const projectList = el("div", { class: "projects", role: "list" });
  sidebar.replaceChildren(
    el("div", { class: "sheet-head sheet-only" }, sheetBrand(), sheetClose),
    sheetViews,
    pages,
    el("div", { class: "side-head" }, el("h2", {}, "Projects"),
      el("button", {
        type: "button",
        class: "icon-btn",
        "aria-label": "Register a project from the sidebar",
        title: "Register a project",
        onClick: () => register(null),
      }, ico("plus"))),
    el("div", { class: "side-find" }, findWrap.wrap),
    projectList,
  );

  const registered = (project) => state.overview.status.projects.some((row) => row.project === project);

  /** Render the route; before the first overview it is only recorded. */
  function render(route) {
    state.route = route;
    if (state.overview === null) return;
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
      state.route = next;
    }
    renderNotice();
    renderNav();
    renderView(next);
    syncLayers(next);
    scheduleZone();
  }

  function clearConnecting() {
    window.clearTimeout(state.bootTimer);
    state.bootTimer = 0;
    if (state.overview === null || state.mounted === null) viewRoot.replaceChildren();
  }

  function renderView(route) {
    clearConnecting();
    const empty = state.overview.status.projects.length === 0;
    const key = (empty ? "empty:" : "") + route.view + "\n" + (route.project ?? "");
    if (state.mounted !== null && state.mounted.key === key && state.mounted.view.update(route)) {
      const restore = state.restore;
      if (restore !== null && state.queue.running !== null) {
        // A rejection of the queue reaches the callers of enqueue; this continuation only restores the view.
        state.queue.running.then(() => {
          if (state.restore === restore) applyRestore();
        }, () => {});
      } else {
        applyRestore();
      }
      return;
    }
    state.mounted?.view.dispose();
    const view = empty ? emptyWorkspace(ui, viewRoot, route.view, register) : mountView(ui, viewRoot, route);
    const mount = { key, view, stale: new Set() };
    state.mounted = mount;
    enqueue({ fetch: false, projects: null, view: true, layers: new Set() }).then(() => {
      if (state.mounted === mount) applyRestore();
    });
  }

  // Modal layers: after every render the host's stack equals the route's chain.
  function syncLayers(route) {
    const wanted = chain(route, state.entry);
    let keep = 0;
    while (keep < wanted.length && keep < state.layers.length && state.layers[keep].key === wanted[keep].key) keep += 1;
    const topKept = state.layers[keep - 1];
    if (topKept?.object && keep === wanted.length && !topKept.object.update(route)) keep -= 1;
    while (state.layers.length > keep) discardTop();
    for (const item of wanted.slice(keep)) openLayerFor(item, route);
  }

  function discardTop() {
    const layer = state.layers.pop();
    layer.object?.dispose?.();
    host.close();
    if (state.layers.length === 0) focusHeading(document);
    layer.form?.resolve(layer.form.result);
    const below = state.layers.at(-1);
    if (below?.object && below.stale.size) {
      const projects = new Set(below.stale);
      enqueue({ fetch: false, projects, view: false, layers: new Set([below]) });
    }
  }

  function openLayerFor(item, route) {
    const layer = { key: item.key, kind: item.kind, ref: item.ref, object: null, stale: new Set(), handle: host.open(),
      form: null, reload: false, opened: false };
    state.layers.push(layer);
    if (item.kind === "form") {
      const pending = state.pendingForm !== null && state.pendingForm.kind === route.form ? state.pendingForm : null;
      state.pendingForm = null;
      layer.form = { resolve: pending === null ? () => {} : pending.resolve, result: null };
      const dialog = route.dialog;
      const decisionForm = dialog !== null && dialog.kind === "decision" && (route.form === "edit" || route.form === "move");
      const context = pending !== null ? pending.context : Object.freeze({
        project: dialog !== null ? dialog.project : route.project,
        task: dialog !== null && (dialog.kind === "task" || decisionForm) ? dialog.id : null,
        path: null,
      });
      openForm(ui, layer.handle, route.form, context).then((result) => {
        layer.form.result = result;
      });
    } else if (item.kind === "search") {
      layer.object = openSearch(ui, layer.handle, route.search);
      enqueue({ fetch: false, projects: null, view: false, layers: new Set([layer]) });
    } else {
      runOpener(layer);
    }
  }

  function missingNotice(layer) {
    state.notice = { kind: "missing", project: layer.ref.project, id: dialogLabel(layer.ref) };
  }

  function runOpener(layer) {
    const head = dialogHead("Loading...", null, () => dialogs.close(), { hideTitle: true });
    const close = head.querySelector(".close-x");
    close.autofocus = true;
    const skeleton = (kind) => el("div", { class: "skel skel-" + kind, "aria-hidden": "true" });
    close.before(skeleton("title"));
    head.prepend(el("div", { class: "muted" }, dialogLabel(layer.ref), " · Loading…"));
    layer.handle.show(el("div", { class: "dlg-frame dlg-loading", "data-dialog": "loading", "aria-busy": "true" },
      head, el("div", { class: "tabs" }, skeleton("line"), skeleton("line"), skeleton("line")),
      el("div", { class: "dlg-body" }, el("div", { class: "task-work" },
        el("div", {}, skeleton("block"), skeleton("line"), skeleton("line"), skeleton("line")),
        el("div", {}, skeleton("block"), skeleton("line"))))),
    { size: layer.ref.kind === "task" ? "wide" : layer.ref.kind });
    openDialog(ui, layer.handle, layer.ref, () => state.layers.includes(layer)).then((object) => {
      if (!state.layers.includes(layer) || object === null) return;
      layer.object = object;
      if (layer === state.layers.at(-1) && layer.ref.kind === "task") object.update(state.route);
      // Changes that arrived while the opening fetch was in flight refresh the dialog once.
      const projects = layer.stale.size ? new Set(layer.stale) : new Set([layer.ref.project]);
      enqueue({ fetch: false, projects, view: false, layers: new Set([layer]) });
    }, (error) => {
      if (!api.isError(error, null)) throw error;
      if (!state.layers.includes(layer)) return;
      if (error.code === NOT_FOUND) {
        missingNotice(layer);
        const next = withRoute(state.route, { dialog: null });
        replaceRoute(next, pageEntry());
        render(next);
        return;
      }
      layer.handle.show(openFailure(layer, error), { size: "narrow" });
    });
  }

  function openFailure(layer, error) {
    const title = "Ori did not open " + dialogLabel(layer.ref) + ".";
    const close = () => dialogs.close();
    return el("div", { "data-dialog": "error", class: "dlg-frame" },
      dialogHead(title, null, close),
      el("div", { class: "dlg-body" }, operationError(null, error)),
      el("div", { class: "dlg-foot" },
        el("button", { type: "button", class: "btn", onClick: close }, "Close"),
        el("button", { type: "button", class: "btn primary", onClick: () => runOpener(layer) }, "Retry")));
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
      parts.push(el("button", { type: "button", class: "btn small", onClick: () => register(current.path) },
        "Register this directory"));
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

  function badgeInfo() {
    const decisions = state.overview.status.counts.open_decisions;
    const waiting = state.overview.flows.filter((row) => row.state === "waiting").length;
    const parts = [];
    if (decisions > 0) parts.push(decisions + plural(decisions, " open decision", " open decisions"));
    if (waiting > 0) parts.push(waiting + plural(waiting, " waiting flow", " waiting flows"));
    return { count: decisions + waiting, title: parts.join(", ") };
  }

  function countBadge(count, title, cls) {
    return el("span", { class: cls, title }, String(count));
  }

  function viewLink(view, badge, title, withIcon, badgeClass) {
    const current = state.route.project === null && state.route.view === view;
    const tag = badge > 0 ? countBadge(badge, title, badgeClass) : null;
    return el("a", { href: routeHref(pageRoute(view, null)), "data-focus": "view:" + view,
      "aria-current": current ? "page" : null },
    ...(withIcon ? [el("span", { class: "ic" }, ico(view)), el("span", {}, TITLES[view]), tag]
      : [TITLES[view], tag === null ? null : [" ", tag]]));
  }

  function renderNav() {
    const badge = badgeInfo();
    const counts = state.overview.status.counts;
    const openDecisions = counts.open_decisions;
    const decisionsTitle = openDecisions + plural(openDecisions, " open decision", " open decisions");
    const numbers = Object.freeze({
      tasks: counts.open_tasks,
      flows: state.overview.flows.filter((row) => row.state !== "closed").length,
      projects: counts.projects,
    });
    if (badge.count > 0) browseBadge.replaceChildren(countBadge(badge.count, badge.title, "count-you"));
    else browseBadge.replaceChildren();
    topViews.replaceChildren(...TOP_VIEWS.map((view) => view === TOP_VIEWS[0]
      ? viewLink(view, badge.count, badge.title, false, "count-you")
      : view === TOP_VIEWS[1]
        ? viewLink(view, openDecisions, decisionsTitle, false, "count-neutral")
        : viewLink(view, 0, "", false, "count-neutral")));
    sheetViews.replaceChildren(...TOP_VIEWS.map((view) => view === TOP_VIEWS[0]
      ? viewLink(view, badge.count, badge.title, true, "count-you")
      : view === TOP_VIEWS[1]
        ? viewLink(view, openDecisions, decisionsTitle, true, "n")
        : viewLink(view, 0, "", true, "n")));
    pages.replaceChildren(...WORKSPACE_PAGES.map((view) => {
      const current = state.route.project === null && state.route.view === view;
      return el("a", { href: routeHref(pageRoute(view, null)), "data-focus": "view:" + view,
        "aria-current": current ? "page" : null },
      el("span", { class: "ic" }, ico(view)), el("span", {}, TITLES[view]),
      el("span", { class: "n", title: numbers[view] + " " + COUNT_TITLES[view] }, String(numbers[view])));
    }));
    renderProjects();
  }

  /** The read error without its operating-system text, which goes to the title. */
  function readError(error) {
    if (error.message.startsWith(READ_PREFIX)) {
      return { text: READ_PREFIX.slice(0, -2) + ".", title: error.message.slice(READ_PREFIX.length) };
    }
    return { text: error.message, title: null };
  }

  function projectEntry(row) {
    const error = row.error ?? null;
    let line;
    if (error !== null) {
      line = el("small", { class: "err" }, "Could not be read");
    } else if (row.last_activity_at) {
      const ago = time(row.last_activity_at, clock, { format: "relative" });
      ago.title = "Last change " + ago.title;
      line = el("small", {}, ago);
    } else {
      line = el("small", {}, "No tasks yet");
    }
    const key = ui.projects.key(row.project);
    const current = state.route.project === row.project;
    const decisions = error === null ? row.open_decisions : 0;
    const detail = error === null ? null : readError(error);
    return el("div", { class: "proj-entry", role: "listitem", "data-project": row.project },
      el("a", {
        class: "proj",
        href: routeHref(pageRoute(VIEWS[0], row.project)),
        title: row.project,
        "data-focus": "project:" + row.project,
        "aria-current": current ? "page" : null,
      },
      el("span", { class: "mark", "aria-hidden": "true" }, key === null ? "··" : key.slice(0, 2)),
      el("span", { class: "proj-label" }, el("b", {}, ui.projects.name(row.project)), line),
      decisions > 0 ? countBadge(decisions, decisions + plural(decisions, " open decision", " open decisions"), "count-you") : null),
      detail === null ? null : el("div", { class: "side-error readerr" },
        el("span", { class: "side-error-message", title: detail.title }, detail.text),
        el("span", {}, error.fix),
        el("button", { type: "button", class: "btn small", onClick: (event) => retryRead(ui, event.currentTarget, row.project, () =>
          state.overview.status.projects.some((item) => item.project === row.project && !item.error)) }, "Retry")));
  }

  function renderProjects() {
    const rows = state.overview.status.projects;
    const query = find.value.trim().toLocaleLowerCase();
    const shown = rows.filter((row) => (ui.projects.name(row.project) + "\n" + row.project).toLocaleLowerCase().includes(query));
    projectList.replaceChildren(...shown.map(projectEntry));
    if (!rows.length) {
      projectList.append(el("p", { class: "hint side-empty" }, "No projects yet. Register a directory to start its ledger."));
    } else if (!shown.length) {
      projectList.append(el("p", { class: "hint side-empty" }, "No project matches this filter."));
    }
  }

  async function retryConnection() {
    if (state.overview === null) {
      if (!state.eventsOpen) watch();
      if (state.starting) return;
      state.starting = true;
      try {
        if (await loadOverview()) render(state.route);
      } finally {
        state.starting = false;
      }
      return;
    }
    if (!state.eventsOpen) watch();
    await ui.live.refresh();
  }

  /** Shown after an observed connection loss while the portal is not online. */
  function renderBanner() {
    const focused = banner.contains(document.activeElement);
    if (!state.lossSeen || ui.live.online()) {
      banner.hidden = true;
      banner.replaceChildren();
      if (focused) focusHeading(document);
      return;
    }
    const parts = [el("b", {}, "Ori daemon is not reachable.")];
    if (state.lastData !== null) {
      parts.push(el("span", {}, "Showing data from ", time(state.lastData, clock, { format: "relative" }), "."));
    }
    parts.push(el("span", {}, "Start it with ", el("code", {}, "ori serve"), "; this page reconnects on its own."),
      el("button", { type: "button", class: "btn small", onClick: () => {
        retryConnection().catch((error) => window.reportError(error));
      } }, "Retry now"));
    banner.replaceChildren(...parts);
    banner.hidden = false;
    if (focused) banner.querySelector("button")?.focus();
  }

  // Zone label (plan 2.0 D3): page-layer labels are visible only while a page-layer time is visible.
  function scheduleZone() {
    if (state.zoneFrame) return;
    state.zoneFrame = window.requestAnimationFrame(() => {
      state.zoneFrame = 0;
      const times = [top, sidebar, main].some((region) => [...region.querySelectorAll("time")]
        .some((t) => !t.closest("dialog[open]") && t.checkVisibility({ visibilityProperty: true })));
      for (const zone of document.querySelectorAll("[data-zone]")) {
        if (!zone.closest("#modal") && zone.hidden !== !times) zone.hidden = !times;
      }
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

  async function fetchOverview() {
    const status = await api.call("project_status", { all: true, limit: OVERVIEW_LIMIT });
    const flows = [];
    let cursor = null;
    do {
      const page = await api.call("flow_list", cursor === null ? { all: true } : { all: true, cursor });
      flows.push(...page.items);
      cursor = page.next_cursor;
    } while (cursor !== null);
    return Object.freeze({ status, flows });
  }

  function offline() {
    clearConnecting();
    state.fetchOk = false;
    state.lossSeen = true;
    renderBanner();
  }

  /** Apply a fetched overview; false when the fetch could not reach the daemon. */
  async function loadOverview() {
    let overview;
    try {
      overview = await fetchOverview();
    } catch (error) {
      if (!api.isError(error, DAEMON_UNREACHABLE)) throw error;
      offline();
      return false;
    }
    state.fetchOk = true;
    state.overview = overview;
    state.lastData = clock.date(clock.now()).toISOString();
    state.names = projectNames(overview.status.projects.map((row) => row.project));
    for (const row of overview.status.projects) if (row.key) state.keys.set(row.project, row.key);
    renderBanner();
    return true;
  }

  function idle() {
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
   * One refresh at a time; requests arriving meanwhile join one follow-up. part: {fetch, projects (null for all),
   * view, layers, panels}. Resolves when the queue is empty.
   */
  function enqueue(part) {
    const pending = state.queue.pending;
    state.queue.pending = pending === null ? part : {
      fetch: pending.fetch || part.fetch,
      projects: pending.projects === null || part.projects === null ? null : new Set([...pending.projects, ...part.projects]),
      view: pending.view || part.view,
      reload: Boolean(pending.reload || part.reload),
      layers: new Set([...pending.layers, ...part.layers]),
      panels: new Set([...pending.panels ?? [], ...part.panels ?? []]),
    };
    if (state.queue.running === null) {
      state.queue.running = drain().finally(() => {
        state.queue.running = null;
      });
    }
    return state.queue.running;
  }

  async function drain() {
    while (state.queue.pending !== null) {
      await idle();
      const part = state.queue.pending;
      state.queue.pending = null;
      try {
        await refreshOnce(part);
      } finally {
        for (const panel of part.panels ?? []) {
          const canApply = () => panel.el.isConnected;
          if (canApply()) await refreshPart(panel, { canApply }, part.fetch);
        }
      }
    }
  }

  async function refreshOwner(part, root, owner, change) {
    const refreshed = await refreshPart(owner, change, part.fetch);
    if (refreshed && !change.initial && root !== null) {
      for (const panel of part.panels ?? []) {
        if (root.contains(panel.el)) part.panels.delete(panel);
      }
    }
    return refreshed;
  }

  async function refreshOnce(part) {
    if (state.overview === null) return;
    if (part.fetch) {
      const before = state.overview.status.projects.map((row) => row.project).join("\n");
      if (!await loadOverview()) return;
      if (state.overview.status.projects.map((row) => row.project).join("\n") !== before) render(state.route);
      else renderNav();
    }
    const paths = state.overview.status.projects.map((row) => row.project);
    const projects = part.projects ?? new Set(paths);
    const project = state.route.project;
    const mount = state.mounted;
    const overview = state.overview;
    if (mount !== null && (part.view || (part.fetch && (project === null || projects.has(project))))) {
      const changes = new Set([...mount.stale, ...projects]);
      const reload = Boolean(part.reload);
      // A reload the owner asked for paints over a dirty draft; automatic refreshes wait for it (3.3).
      const canApply = () => state.mounted === mount && (reload || canRefresh(viewRoot, mount.stale, changes));
      if (canApply()) {
        mount.stale.clear();
        await refreshOwner(part, viewRoot, mount.view, { projects: changes, overview, canApply, reload, initial: false });
        // Dirty kept cards were skipped: their refresh stays pending until the layer settles.
        if (state.mounted === mount && drafts.dirty(viewRoot)) for (const changed of changes) mount.stale.add(changed);
      }
    }
    for (const layer of [...state.layers]) {
      if (!state.layers.includes(layer)) continue;
      if (layer.kind === "form") continue;
      const scoped = layer.kind === "search" || projects.has(layer.ref.project);
      if (!scoped || !(part.fetch || part.layers.has(layer))) continue;
      const root = layer.handle.root();
      if (layer !== state.layers.at(-1) || layer.object === null) {
        for (const project of projects) layer.stale.add(project);
        continue;
      }
      const changes = new Set([...layer.stale, ...projects]);
      const reload = layer.reload;
      const canApply = () => {
        if (!state.layers.includes(layer)) return false;
        if (layer !== state.layers.at(-1)) {
          for (const project of changes) layer.stale.add(project);
          return false;
        }
        return reload || canRefresh(root, layer.stale, changes);
      };
      const changed = part.fetch || layer.stale.size > 0;
      const change = { projects: changes, overview, canApply, reload, initial: !layer.opened && !changed };
      if (canApply()) {
        layer.stale.clear();
        layer.reload = false;
        layer.opened = true;
        if (!await refreshOwner(part, root, layer.object, change) && reload) {
          for (const project of changes) layer.stale.add(project);
        }
      }
      if (layer === state.layers.at(-1) && drafts.dirty(root) && layer.stale.size && layer.object.defer) {
        await refreshPart({ refresh: () => layer.object.defer(() => {
          layer.reload = true;
          return enqueue({ fetch: false, projects: new Set(layer.stale), view: false, layers: new Set([layer]) });
        }) }, change, part.fetch);
      }
    }
  }

  function canRefresh(root, stale, projects) {
    if (root === null || !drafts.dirty(root)) return true;
    for (const project of projects) stale.add(project);
    return false;
  }

  function settleDraft(root) {
    const mount = state.mounted;
    if (root === viewRoot && mount !== null && mount.stale.size) {
      enqueue({ fetch: false, projects: new Set(mount.stale), view: true, layers: new Set() });
      return;
    }
    const layer = state.layers.find((item) => item.handle.root() === root);
    if (layer !== undefined && layer.stale.size) {
      enqueue({ fetch: false, projects: new Set(layer.stale), view: false, layers: new Set([layer]) });
    }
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
      if (!api.isError(error, DAEMON_UNREACHABLE)) throw error;
      offline();
      if (!fetched) enqueue({ fetch: true, projects: null, view: false, layers: new Set() });
      return false;
    }
    return true;
  }

  function onSnapshot(rows) {
    state.eventsOpen = true;
    state.generations = new Map(rows.filter((row) => "generation" in row).map((row) => [row.project, row.generation]));
    if (state.overview !== null) {
      renderBanner();
      enqueue({ fetch: true, projects: null, view: true, layers: new Set() });
      return;
    }
    if (state.starting) return;
    state.starting = true;
    // The first overview renders the recorded route; a failed fetch waits for the next snapshot.
    loadOverview().then((loaded) => {
      state.starting = false;
      if (!loaded) return;
      render(state.route);
    });
  }

  function onChange({ project, generation }) {
    if (state.generations.get(project) === generation) return;
    state.generations.set(project, generation);
    if (state.overview !== null) enqueue({ fetch: true, projects: new Set([project]), view: false, layers: new Set() });
  }

  function watch() {
    state.events?.close();
    const events = new window.EventSource(EVENTS);
    state.events = events;
    events.addEventListener("open", () => {
      if (state.events !== events) return;
      state.eventsOpen = true;
      renderBanner();
    });
    events.addEventListener("snapshot", (event) => {
      if (state.events === events) onSnapshot(JSON.parse(event.data).projects);
    });
    events.addEventListener("change", (event) => {
      if (state.events === events) onChange(JSON.parse(event.data));
    });
    events.addEventListener("unavailable", () => {
      if (state.events === events && state.overview !== null) enqueue({ fetch: true, projects: null, view: false, layers: new Set() });
    });
    events.addEventListener("error", () => {
      if (state.events !== events) return;
      clearConnecting();
      state.eventsOpen = false;
      state.lossSeen = true;
      renderBanner();
    });
  }

  document.addEventListener("click", (event) => {
    const link = event.target.closest("a[href]");
    if (!link || event.defaultPrevented || event.button !== 0 || event.metaKey || event.ctrlKey || event.shiftKey ||
      event.altKey || link.target || link.hasAttribute("download")) return;
    const url = new URL(link.href, window.location.href);
    if (url.origin !== window.location.origin || url.pathname !== "/") return;
    event.preventDefault();
    const fromSheet = state.sheet && sidebar.contains(link);
    if (router.go(parseRoute(url), { replace: false }) && fromSheet) {
      closeSheet(false);
      main.focus();
    }
  });
  window.addEventListener("popstate", () => {
    const landed = validState(history.state);
    if (state.correcting !== null) {
      const target = state.correcting;
      state.correcting = null;
      if (landed?.id === target) return;
    }
    if (state.pendingClose !== null) {
      // The traversal of a close: the draft question was already asked.
      const pending = state.pendingClose;
      state.pendingClose = null;
      adopt();
      render(parseRoute(new URL(window.location.href)));
      pending.resolve(true);
      return;
    }
    const route = parseRoute(new URL(window.location.href));
    if (!confirmNavigation(route, landed ?? {})) {
      const delta = (landed?.index ?? 0) - state.entry.index;
      if (delta === 0) throw new Error("Cannot restore a traversal without distinct history indices");
      state.correcting = state.entry.id;
      history.go(-delta);
      return;
    }
    closeSheet(false);
    state.notice = null;
    leftEntries.set(state.entry.id, { scroll: window.scrollY, focus: focusValue() });
    adopt();
    render(route);
  });
  document.addEventListener("keydown", (event) => {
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
    const search = event.key === "/" ? !event.metaKey && !event.ctrlKey :
      event.key.toLowerCase() === "k" && event.metaKey !== event.ctrlKey;
    if (!search || event.defaultPrevented || event.isComposing || event.altKey || event.shiftKey ||
        state.sheet || host.root() !== null || state.overview === null ||
        event.target.closest("input,textarea,select") || event.target.isContentEditable) return;
    event.preventDefault();
    dialogs.openSearch({});
  });
  scrim.addEventListener("click", () => closeSheet(true));
  phone.addEventListener("change", () => {
    if (!phone.matches) closeSheet(false);
    scheduleZone();
  });
  // A reload commits history.state only when it was written before the unload: pagehide runs too late for it.
  const saveEntry = () => writeEntry({ ...base(), scroll: window.scrollY, focus: focusValue() });
  window.addEventListener("beforeunload", saveEntry);
  window.addEventListener("pagehide", () => {
    state.events?.close();
    saveEntry();
  });
  window.addEventListener("pageshow", (event) => {
    if (event.persisted) watch();
  });
  history.scrollRestoration = "manual";
  adopt();
  state.bootTimer = window.setTimeout(() => {
    if (state.overview === null && !state.lossSeen) {
      viewRoot.replaceChildren(el("p", { class: "hint", role: "status" }, "Connecting to Ori…"));
    }
  }, CONNECTING_DELAY);
  watch();
}

boot(window);
