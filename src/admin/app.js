// Portal shell: router and history, top bar, sidebar, phone sheet, notices, live refresh and the modal layers.
import { createApi, DAEMON_UNREACHABLE, DAEMON_UNREACHABLE_MESSAGE } from "/admin/api.js";
import { positionFlowHint, arrangeChildren, createClock, createDrafts, createModalHost, createStorage, createToasts, button, dialogHead, el, focusableControls, focusHeading, ico, inputWithClear, operationError, pageHead, plural,
  readPages, time, unavailableProjects, VIEW_TITLES, zoneLabel } from "/admin/dom.js";
import { mountProject } from "/admin/project.js";
import { mountNeeds } from "/admin/needs.js";
import { mountFlows, mountProjects, mountTasks } from "/admin/workspace.js";
import { mountDecisions } from "/admin/decision.js";
import { mountTimeline } from "/admin/timeline.js";
import { openTaskDialog, TASK_ACTIONS, TASK_TABS } from "/admin/task.js";
import { FORM_KINDS, openForm } from "/admin/forms.js";
import { openArtifactDialog } from "/admin/files.js";
import { openSearch } from "/admin/search.js";
import { openCommands } from "/admin/commands.js";
import * as vocabulary from "/admin/vocabulary.js";

const VIEWS = Object.freeze(["needs", "decisions", "timeline", "tasks", "flows", "projects"]);
const MARK_LENGTH = 2;
const TOP_VIEWS = Object.freeze(["needs", "decisions", "timeline"]);
const WORKSPACE_PAGES = Object.freeze(["tasks", "flows", "projects"]);
const COUNT_TITLES = Object.freeze({
  tasks: "open top-level tasks",
  flows: "active flows",
  projects: "registered projects",
});
const PROJECT_TABS = Object.freeze(["tasks", "decisions", "timeline", "files"]);
const FILTER_KEYS = Object.freeze(["filter", "q", "ptype", "pstatus", "pflow", "proot", "scope", "types", "period", "since", "until", "tl_task", "tl_project",
  "wfilter", "wq", "wtype", "wstatus", "wflow", "wroot", "fstate", "pfilter"]);
const SEARCH_KEYS = Object.freeze(["search", "sscope", "mode", "stype", "sstatus", "sfield", "sclosed"]);
const VIEW_MEMORY_KEYS = Object.freeze(["selection", "expanded", "pages"]);
const SHELL_MEMORY_KEYS = Object.freeze(["scroll", "focus"]);
const OVERVIEW_LIMIT = 100;
const FORM_KEY = "form:";
const SEARCH_KEY = "search";
const PHONE = "(max-width: 760px)";
const BUSY_FORM = "form[aria-busy=true]";
const PRESS_HOLD_MAX_MS = 5000;
const TRANSIENT_OPEN = "[aria-haspopup=menu][aria-expanded=true]";
const EVENTS = "/admin/api/events";
const ZONE_ATTRIBUTES = Object.freeze(["hidden", "open", "class", "data-sheet"]);
const SIDEBAR_LABEL = "Projects and workspace pages";
const CONNECTING_DELAY = 150;
const SKELETON_METRICS = 4;
const SKELETON_LINES = 4;
const THEME_KEY = "theme";
const THEMES = Object.freeze(["system", "light", "dark"]);
const THEME_LABELS = Object.freeze({ system: "System", light: "Light", dark: "Dark" });
const THEME_ICONS = Object.freeze({ system: "monitor", light: "sun", dark: "moon" });

/**
 * @typedef {{kind: "task", project: string, id: string, tab: string}
 *   | {kind: "decision", project: string, id: string, tab: string}
 *   | {kind: "artifact", project: string, name: string, task: string|null}} DialogRef
 * @typedef {{view: string, project: string|null, tab: string|null, dialog: DialogRef|null, form: string|null,
 *   search: Readonly<Record<string, string>>|null, filters: Readonly<Record<string, string>>}} Route
 * @typedef {{id: string, index: number, scroll?: number, focus?: string|null, selection?: {project: string, id: string}|null,
 *   expanded?: {project: string, id: string}[], pages?: number, pushed?: {from: string, index?: number},
 *   under?: {kind: "task"|"decision", project: string, id: string, tab: string, under?: DialogRef}}} EntryState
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
    dialog = Object.freeze({ kind: "decision", project: tproject, id: value("decision"),
      tab: TASK_TABS.includes(query.get("dtab")) ? query.get("dtab") : TASK_TABS[0] });
  } else if (tproject !== null && value("artifact") !== null) {
    dialog = Object.freeze({ kind: "artifact", project: tproject, name: value("artifact"), task: value("atask") });
  }
  return Object.freeze({
    view: project !== null ? "project" : VIEWS.includes(query.get("view")) ? query.get("view") : VIEWS[0],
    project,
    tab: project === null ? null : PROJECT_TABS.includes(query.get("tab")) ? query.get("tab") : PROJECT_TABS[0],
    dialog,
    tool: ["palette", "help"].includes(query.get("tool")) ? query.get("tool") : null,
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
      if (dialog.tab && dialog.tab !== TASK_TABS[0]) query.set("dtab", dialog.tab);
    } else {
      query.set("artifact", dialog.name);
      if (dialog.task !== null) query.set("atask", dialog.task);
    }
  }
  if (route.tool) query.set("tool", route.tool);
  if (route.form !== null) query.set("form", route.form);
  for (const [key, value] of Object.entries(route.search ?? {})) query.set(key, value);
  const text = query.toString();
  return "/" + (text ? "?" + text : "");
}

function withRoute(route, changes) {
  return Object.freeze({ ...route, ...changes });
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
    under: (v) => isRef(v) && TASK_TABS.includes(v.tab) && (v.kind === "task" ||
      v.kind === "decision" && (!v.under || isRef(v.under) && v.under.kind === "task" && TASK_TABS.includes(v.under.tab))),
  };
  for (const [key, field] of Object.entries(value)) {
    if (Object.hasOwn(checks, key) && !checks[key](field)) return null;
  }
  return value;
}

function projectMark(path, summaries, names) {
  const row = summaries.get(path);
  const key = row.key ?? row.default_key;
  if (key != null) return key.slice(0, MARK_LENGTH);
  const label = names.get(path).split("/").at(-1);
  const words = label.split(/[^\p{L}\p{N}]+/u).filter(Boolean);
  if (!words.length) return Array.from(label).slice(0, MARK_LENGTH).join("");
  return (words.length > 1 ? words[0][0] + words[1][0] : words[0].slice(0, MARK_LENGTH)).toUpperCase();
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
    case "decision":
      return openTaskDialog(ui, host, ref, isActive);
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
      button("Register project", () => register(null), "btn you"));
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
  const history = window.history;
  const byId = (id) => document.getElementById(id);
  const clock = createClock(window.Intl, window.Date);
  const api = createApi(window.fetch.bind(window));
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
    settings: null,
    starting: false,
    names: new Map(),
    summaries: new Map(),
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
    writesBlocked: false,
    sheet: false,
    queue: { pending: null, running: null },
    press: { pointers: new Set(), timer: 0, released: null, release: null, skipped: false, panels: new Set() },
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
    // Only the page needs to finish rendering. A dialog request can outlive the dialog.
    if (restore === null || state.mounted.loading) return;
    state.restore = null;
    if (restore.scroll !== null) {
      // A wrapped zone label changes the document height and the browser’s scroll anchor.
      updateZone();
      window.scrollTo(0, restore.scroll);
    }
    if (restore.heading) focusHeading(document);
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
    page(view, project, tab, filters) {
      return Object.freeze({ view, project, tab, dialog: null, form: null, search: null, filters });
    },
    projectPage(path) {
      return router.page("project", path, PROJECT_TABS[0], Object.freeze({}));
    },
    go(route, { replace }) {
      const entry = replace ? base() : {};
      const current = state.route.dialog;
      if (!replace && current && route.dialog && dialogKey(current) === dialogKey(route.dialog) &&
          current.tab !== route.dialog.tab) {
        if (state.entry.pushed) entry.pushed = state.entry.pushed;
        if (state.entry.under) entry.under = state.entry.under;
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

  const pageRoute = (view, project) => project === null
    ? router.page(view, null, null, Object.freeze({}))
    : router.projectPage(project);

  // A drawer underneath a secondary dialog only survives while its original layer is held.
  function chain(route, entry) {
    const items = [];
    const under = entry.under;
    if (under && route.dialog !== null && route.dialog.kind !== "task") {
      const held = under.kind === "decision" && under.under ? [under.under, under] : [under];
      for (const ref of held) {
        const key = dialogKey(ref);
        if (state.layers.some((layer) => layer.key === key)) items.push({ key, kind: "dialog", ref });
      }
    }
    if (route.dialog !== null) items.push({ key: dialogKey(route.dialog), kind: "dialog", ref: route.dialog });
    if (route.form !== null) items.push({ key: FORM_KEY + route.form, kind: "form", ref: null });
    else if (route.search !== null) items.push({ key: SEARCH_KEY, kind: "search", ref: null });
    else if (route.tool) items.push({ key: route.tool, kind: "tool", ref: null });
    return items;
  }

  function topLayerChange(route) {
    if (route.tool) return { tool: null };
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

  function secondary(kind) {
    const dialog = state.route.dialog;
    if (state.route.form !== null || state.route.search !== null || !dialog) return {};
    if (dialog.kind === "task") return { under: dialog };
    if (kind === "artifact" && dialog.kind === "decision") {
      return { under: state.entry.under ? { ...dialog, under: state.entry.under } : dialog };
    }
    return {};
  }

  const dialogs = {
    openTask(ref, tab) {
      const dialog = Object.freeze({ kind: "task", project: ref.project, id: ref.id, tab: tab ?? TASK_TABS[0] });
      return openLayer({ dialog, form: null, search: null }, {});
    },
    openDecision(ref) {
      const dialog = Object.freeze({ kind: "decision", project: ref.project, id: ref.id, tab: TASK_TABS[0] });
      return openLayer({ dialog, form: null, search: null }, secondary(dialog.kind));
    },
    openArtifact(ref) {
      const dialog = Object.freeze({ kind: "artifact", project: ref.project, name: ref.name, task: ref.task });
      return openLayer({ dialog, form: null, search: null }, secondary(dialog.kind));
    },
    openForm(kind, context) {
      if (!FORM_KINDS.includes(kind)) throw new RangeError("Unknown form: " + kind);
      if (state.writesBlocked) {
        ui.toast(DAEMON_UNREACHABLE_MESSAGE);
        return Promise.resolve(null);
      }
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
      if (!route.tool && route.form === null && route.search === null && entry.under) {
        const under = entry.under;
        next = withRoute(route, { dialog: Object.freeze({ kind: under.kind, project: under.project, id: under.id, tab: under.tab }) });
        if (under.under) entry.under = under.under;
        else delete entry.under;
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
      paths: () => state.overview.status.projects.filter((row) => !row.error).map((row) => row.project),
      name: (path) => state.names.get(path) ?? path,
      key: (path) => state.summaries.get(path)?.key ?? null,
      mark: (path) => projectMark(path, state.summaries, state.names),
    }),
    live: Object.freeze({
      online: () => state.eventsOpen && state.fetchOk,
      refreshPanel(panel) {
        enqueue({ fetch: false, projects: new Set(), view: false, layers: new Set(), panels: new Set([panel]) })
          .catch((error) => window.reportError(error));
      },
      refresh: () => enqueue({ fetch: true, projects: null, view: true, layers: new Set() }),
      reloadView() {
        state.mounted.loading = true;
        return enqueue({ fetch: false, projects: null, view: true, reload: true, layers: new Set() });
      },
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
    const project = state.route.dialog?.project ?? state.route.project;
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
    applyRestore();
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
    if (state.mounted !== null && state.mounted.key === key && state.mounted.view.update(route)) return;
    state.mounted?.view.dispose();
    const view = empty ? emptyWorkspace(ui, viewRoot, route.view, register) : mountView(ui, viewRoot, route);
    state.mounted = { key, view, stale: new Set(), loading: true };
    enqueue({ fetch: false, projects: null, view: true, layers: new Set() });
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
      const context = pending !== null ? pending.context : Object.freeze({
        project: dialog !== null ? dialog.project : route.project,
        task: route.form !== "new-task" && dialog !== null && (dialog.kind === "task" || dialog.kind === "decision") ? dialog.id : null,
        path: null,
      });
      openForm(ui, layer.handle, route.form, context).then((result) => {
        layer.form.result = result;
      });
    } else if (item.kind === "tool") {
      openCommands(ui, layer.handle, route.tool, commands(), state.overview.status.projects.map((row) => row.project), TASK_ACTIONS);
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
    head.append(el("div", { class: "muted" }, dialogLabel(layer.ref), " · Loading…"));
    layer.handle.show(el("div", { class: "dlg-frame dlg-loading", "data-dialog": "loading", "aria-busy": "true" },
      head, el("div", { class: "tabs" }, skeleton("line"), skeleton("line"), skeleton("line")),
      el("div", { class: "dlg-body" }, el("div", { class: "task-work" },
        el("div", {}, skeleton("block"), skeleton("line"), skeleton("line"), skeleton("line")),
        el("div", {}, skeleton("block"), skeleton("line"))))),
    { size: layer.ref.kind === "task" ? "wide" : layer.ref.kind });
    openDialog(ui, layer.handle, layer.ref, () => state.layers.includes(layer)).then((object) => {
      if (!state.layers.includes(layer) || object === null) return;
      layer.object = object;
      if (layer === state.layers.at(-1) && layer.ref.kind !== "artifact") object.update(state.route);
      // Changes that arrived while the opening fetch was in flight refresh the dialog once.
      const projects = layer.stale.size ? new Set(layer.stale) : new Set([layer.ref.project]);
      enqueue({ fetch: false, projects, view: false, layers: new Set([layer]) });
    }, (error) => {
      if (!api.isError(error, null)) throw error;
      if (!state.layers.includes(layer)) return;
      if (api.isNotFound(error)) {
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
        button("Close", close, "btn"),
        button("Retry", () => runOpener(layer), "btn primary")));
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
      parts.push(button("Register this directory", () => register(current.path), "btn small"));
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
    const current = state.route.project === null && state.route.view === view;
    const tag = badge === null ? null : countBadge(badge, title, badgeClass);
    return el("a", { href: routeHref(pageRoute(view, null)), "data-focus": "view:" + view,
      "aria-current": current ? "page" : null },
      el("kbd", { class: "kbd", "aria-hidden": "true" }, VIEWS.indexOf(view) + 1),
      el("span", {}, VIEW_TITLES[view]), tag);
  }

  function renderNav() {
    const counts = state.overview.status.counts;
    const badge = badgeInfo(counts);
    const openDecisions = counts.open_decisions;
    const decisionsTitle = openDecisions + plural(openDecisions, " open decision", " open decisions");
    const numbers = Object.freeze({
      tasks: counts.open_tasks,
      flows: state.overview.flows.filter((row) => row.state !== "closed").length,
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
    const rows = state.overview.status.projects;
    const own = state.route.project === null || rows.some((row) => row.project === state.route.project && row.error);
    unavailable.replaceChildren(...(own ? [] : unavailableProjects(rows)));
    renderProjects();
  }

  function projectEntry(row) {
    const error = row.error ?? null;
    const current = state.route.project === row.project;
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
    const rows = state.overview.status.projects;
    const query = find.value.trim().toLocaleLowerCase();
    const shown = rows.filter((row) => (ui.projects.name(row.project) + "\n" + row.project).toLocaleLowerCase().includes(query));
    arrangeChildren(projectList, shown.map(projectEntry));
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
        if (await loadOverview()) {
          await interactionIdle();
          render(state.route);
        }
      } finally {
        state.starting = false;
      }
      return;
    }
    if (!state.eventsOpen) watch();
    await ui.live.refresh();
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
    gateWrites(state.lossSeen && !ui.live.online());
    connection.textContent = ui.live.online() ? "ori serve :" + window.location.port : "Connecting…";
    const focused = banner.contains(document.activeElement);
    if (!state.lossSeen || ui.live.online()) {
      banner.hidden = true;
      banner.replaceChildren();
      if (focused) focusHeading(document);
      return;
    }
    const parts = [el("b", {}, DAEMON_UNREACHABLE_MESSAGE)];
    if (state.lastData !== null) {
      parts.push(el("span", {}, "Showing data from ", time(state.lastData, clock, { format: "relative" }), "."));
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

  async function fetchOverview() {
    const [status, settings] = await Promise.all([
      api.call("project_status", { all: true, limit: OVERVIEW_LIMIT }), state.settings ?? api.settings(),
    ]);
    state.settings = settings;
    vectors.textContent = settings.semantic_search ? "Vectors on" : "Vectors off";
    const flows = await readPages(api, "flow_list", { all: true });
    const waiting = flows.filter((row) => row.state === "waiting");
    return Object.freeze({ status, flows, waiting });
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
    state.summaries = new Map(overview.status.projects.map((row) => [row.project, row]));
    renderBanner();
    return true;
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
    const projects = new Set(mount?.stale);
    const layers = new Set();
    for (const layer of state.layers) {
      if (layer.stale.size === 0) continue;
      layers.add(layer);
      for (const project of layer.stale) projects.add(project);
    }
    enqueue({ fetch: false, projects, view: projects.size > 0, layers, panels });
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
        if (permitted && root.contains(document.activeElement)) focused = document.activeElement;
        return permitted;
      },
      settle() {
        if (focused !== null && !focused.isConnected) focusHeading(document);
      },
    };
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
          const canStart = () => panel.el.isConnected;
          const canApply = () => {
            if (!canStart()) return false;
            if (!interacting()) return true;
            state.press.panels.add(panel);
            state.press.skipped = true;
            return false;
          };
          if (canStart()) await refreshPart(panel, { canApply }, part.fetch);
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
      await interactionIdle();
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
      // An interaction holds only the render: the read starts (canStart), and the views skip applying it (canApply).
      const permitted = (interactionHolds) => state.mounted === mount &&
        (reload || canRefresh(viewRoot, mount.stale, changes, interactionHolds));
      const canStart = () => permitted(false);
      if (canStart()) {
        mount.stale.clear();
        const focus = watchFocus(viewRoot, () => permitted(true));
        await refreshOwner(part, viewRoot, mount.view, { projects: changes, overview, canApply: focus.canApply, reload, initial: false });
        if (state.mounted === mount) focus.settle();
        if (state.mounted === mount && mount.loading && !state.queue.pending?.reload) {
          mount.loading = false;
          applyRestore();
        }
        // Dirty kept cards were skipped: their refresh stays pending until the layer settles.
        if (state.mounted === mount && drafts.dirty(viewRoot)) for (const changed of changes) mount.stale.add(changed);
      }
    }
    for (const layer of [...state.layers]) {
      if (!state.layers.includes(layer)) continue;
      if (layer.kind === "form" || layer.kind === "tool") continue;
      const scoped = layer.kind === "search" || projects.has(layer.ref.project);
      if (!scoped || !(part.fetch || part.layers.has(layer))) continue;
      const root = layer.handle.root();
      if (layer !== state.layers.at(-1) || layer.object === null) {
        for (const project of projects) layer.stale.add(project);
        continue;
      }
      const changes = new Set([...layer.stale, ...projects]);
      const reload = layer.reload;
      const permitted = (interactionHolds) => {
        if (!state.layers.includes(layer)) return false;
        if (layer !== state.layers.at(-1)) {
          for (const project of changes) layer.stale.add(project);
          return false;
        }
        return reload || canRefresh(root, layer.stale, changes, interactionHolds);
      };
      const canStart = () => permitted(false);
      const canApply = () => permitted(true);
      const changed = part.fetch || layer.stale.size > 0;
      const change = { projects: changes, overview, canApply, reload, initial: !layer.opened && !changed };
      if (canStart()) {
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

  function canRefresh(root, stale, projects, interactionHolds) {
    const pressed = interactionHolds && interacting();
    if (!pressed && (root === null || !drafts.dirty(root))) return true;
    for (const project of projects) stale.add(project);
    if (pressed) state.press.skipped = true;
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
    state.settings = null;
    state.generations = new Map(rows.filter((row) => "generation" in row).map((row) => [row.project, row.generation]));
    if (state.overview !== null) {
      renderBanner();
      enqueue({ fetch: true, projects: null, view: true, layers: new Set() });
      return;
    }
    if (state.starting) return;
    state.starting = true;
    // The first overview renders the recorded route; a failed fetch waits for the next snapshot.
    loadOverview().then(async (loaded) => {
      if (loaded) await interactionIdle();
      state.starting = false;
      if (loaded) render(state.route);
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
    const route = parseRoute(url);
    const pageLink = viewRoot.contains(link) && !route.dialog && !route.search && !route.form;
    const localTab = route.project !== null && route.project === state.route.project && route.tab !== state.route.tab;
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
  const ownDecision = (event) => {
    const card = event.target.closest(".dcard");
    return card !== null && card.dataset.taskId !== card.closest(".decision-dialog")?.dataset.decision ? card : null;
  };
  const listPosition = (event) => {
    const list = event.target.closest("[data-list=items],[data-list=edges],.file-table,.timeline-panel");
    if (list === null) return null;
    const items = [...list.querySelectorAll(".qrow,.task-links .link-btn,.task-question,.workspace-project-link,.file-name,.decision-open,.timeline-target")]
      .filter((item) => item.checkVisibility());
    const index = items.findIndex((item) => item.contains(event.target) ||
      item.closest("li,.dcard,.file-row,.timeline-event")?.contains(event.target));
    return index < 0 ? null : { items, index };
  };
  /** Keys outside a modal's own shortcuts: the first entry whose key and scope match the event runs. */
  const KEY_ACTIONS = [
    { key: "s", scope: (event) => event.target.closest(".file-row,.file-dialog"), run(event, file) {
      const link = event.target.closest("a[download]") ?? file.querySelector(".file-actions > a[download]");
      if (link !== null) link.click();
    } },
    { key: "R", scope: ownDecision, run: (event, card) => card.querySelector("[data-focus^='decision-reopen:']")?.click() },
    { key: "w", scope: (event) => {
      const card = ownDecision(event);
      return card !== null && card.querySelector("[name=answer],[data-option='0']") !== null ? card : null;
    }, run(event, card) {
      const field = card.querySelector("[name=answer]");
      if (field === null) card.querySelector("[data-option='0']").click();
      else if (field.disabled) card.querySelector("[data-toggle-written]").click();
      else field.focus();
    } },
    { key: "x", scope: (event) => event.target.closest("[data-links]"),
      run: (event) => event.target.closest("[data-edge]")?.querySelector(".task-remove")?.click() },
    { key: "x", scope: (event, layer) => layer ? event.target.closest(".timeline-panel") : viewRoot,
      run: (event, region) => [...region.querySelectorAll("[data-clear-filters]")].find((button) => button.checkVisibility())?.click() },
    { key: "j", scope: listPosition, run: (event, { items, index }) => items[index + 1]?.focus() },
    { key: "k", scope: listPosition, run: (event, { items, index }) => items[index - 1]?.focus() },
  ];
  document.addEventListener("keydown", (event) => {
    if (event.key === "Escape" && document.querySelector(".flow-hint:popover-open")) return;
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
        state.overview === null || event.target.closest("input,textarea,select") || event.target.isContentEditable) return;
    const layer = state.layers.at(-1);
    if (layer && (layer.kind !== "dialog" || !layer.object)) return;
    if (event.shiftKey && event.key === "/") return;
    if (event.ctrlKey || event.metaKey) {
      if (event.key.toLowerCase() !== "k" || event.shiftKey || event.ctrlKey === event.metaKey) return;
      event.preventDefault();
      palette();
      return;
    }
    const key = event.key;
    if (event.target.closest("[data-unlink-panel],.confirm,[data-status-panel]")) return;
    for (const item of KEY_ACTIONS) {
      const scope = item.key === key ? item.scope(event, layer) : null;
      if (scope === null) continue;
      event.preventDefault();
      item.run(event, scope);
      return;
    }
    if (layer?.object.shortcut && layer.object.shortcut(key)) {
      event.preventDefault();
      return;
    }
    if (!layer && key === "Escape" && state.entry.index > 0) {
      event.preventDefault();
      history.back();
      return;
    }
    const action = key === ":" ? palette : commands().find((item) => item.key === (key === "p" ? "6" : key))?.run;
    if (action) {
      event.preventDefault();
      action();
    }
  });
  function alignFlowHint() {
    const hint = document.querySelector(".flow-hint:popover-open");
    if (hint) positionFlowHint(hint);
  }
  window.addEventListener("resize", alignFlowHint);
  window.addEventListener("scroll", alignFlowHint, { capture: true, passive: true });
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
      const title = state.route.project === null ? VIEW_TITLES[state.route.view] : "Project";
      viewRoot.replaceChildren(pageHead(title, el("div", { class: "sub", role: "status" }, "Connecting to Ori…"), null),
      el("div", { class: "loading-queue", "aria-hidden": "true" },
        el("div", { class: "metrics" }, Array.from({ length: SKELETON_METRICS }, () => el("div", { class: "panel metric" },
          el("span", { class: "skel" }), el("strong", { class: "skel" })))),
        el("div", { class: "panel" }, Array.from({ length: SKELETON_LINES }, () => el("div", { class: "skel skel-line" })))));
    }
  }, CONNECTING_DELAY);
  watch();
}

boot(window);
