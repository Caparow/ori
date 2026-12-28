import { TASK_TABS } from "/admin/task.js";
import { FORM_KINDS } from "/admin/forms.js";
import { PROJECT_TABS } from "/admin/project.js";
import { PROJECT_TASK_FILTERS, taskFilterKeys } from "/admin/tree.js";
import { WORKSPACE_TASK_FILTERS, FLOW_FILTER, PROJECT_FILTER } from "/admin/workspace.js";
import { DECISION_SCOPE } from "/admin/decision.js";
import { TIMELINE_FILTERS } from "/admin/timeline.js";
import { SEARCH_KEYS } from "/admin/search.js";

export const VIEWS = Object.freeze(["needs", "decisions", "timeline", "tasks", "flows", "projects"]);
const VIEW_MEMORY_KEYS = Object.freeze(["selection", "expanded", "pages", "blockedPages", "waitingPages"]);
const SHELL_MEMORY_KEYS = Object.freeze(["scroll", "focus"]);

function filterKeys() {
  return [...taskFilterKeys(PROJECT_TASK_FILTERS), DECISION_SCOPE, ...TIMELINE_FILTERS,
    ...taskFilterKeys(WORKSPACE_TASK_FILTERS), FLOW_FILTER, PROJECT_FILTER];
}

/**
 * @typedef {{kind: "task", project: string, id: string, tab: string}
 *   | {kind: "decision", project: string, id: string, tab: string}
 *   | {kind: "artifact", project: string, name: string, task: string|null, revision?: number}} DialogRef
 * @typedef {{view: string, project: string|null, tab: string|null, dialog: DialogRef|null, form: string|null, tool: string|null,
 *   search: Readonly<Record<string, string>>|null, filters: Readonly<Record<string, string>>}} Route
 * @typedef {{id: string, index: number, scroll?: number, focus?: string|null, selection?: {project: string, id: string}|null,
 *   expanded?: {project: string, id: string}[], pages?: number, blockedPages?: number, waitingPages?: number, pushed?: {from: string, index?: number},
 *   under?: {kind: "task"|"decision", project: string, id: string, tab: string, under?: DialogRef}}} EntryState
 */

function pick(query, keys) {
  return Object.freeze(Object.fromEntries(keys.filter((k) => query.has(k)).map((k) => [k, query.get(k)])));
}

function overlay({ form, search, tool }) {
  return { form: form ?? null, search: form ? null : search ?? null, tool: form || search ? null : tool ?? null };
}

/** @returns {Route} */
export function parseRoute(url) {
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
    const revision = Number(value("arevision"));
    if (!query.has("arevision") || Number.isSafeInteger(revision) && revision > 0) {
      dialog = Object.freeze({ kind: "artifact", project: tproject, name: value("artifact"), task: value("atask"),
        ...(query.has("arevision") ? { revision } : {}) });
    }
  }
  return Object.freeze({
    view: project !== null ? "project" : VIEWS.includes(query.get("view")) ? query.get("view") : VIEWS[0],
    project,
    tab: project === null ? null : Object.hasOwn(PROJECT_TABS, query.get("tab")) ? query.get("tab") : Object.keys(PROJECT_TABS)[0],
    dialog,
    ...overlay({
      tool: ["palette", "help"].includes(query.get("tool")) ? query.get("tool") : null,
      form: FORM_KINDS.includes(query.get("form")) ? query.get("form") : null,
      search: query.has("search") ? pick(query, SEARCH_KEYS) : null,
    }),
    filters: pick(query, filterKeys()),
  });
}

export function routeHref(route) {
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
      if (dialog.revision !== undefined) query.set("arevision", dialog.revision);
    }
  }
  if (route.tool) query.set("tool", route.tool);
  if (route.form !== null) query.set("form", route.form);
  for (const [key, value] of Object.entries(route.search ?? {})) query.set(key, value);
  const text = query.toString();
  return "/" + (text ? "?" + text : "");
}

export function withRoute(route, changes) {
  const next = { ...route, ...changes };
  if (changes.form || changes.search || changes.tool) Object.assign(next, overlay(changes));
  return Object.freeze(next);
}

function isRef(value) {
  return value !== null && typeof value === "object" && typeof value.project === "string" && typeof value.id === "string";
}

/** history.state as the router wrote it, or null when it is not an object or a known field has the wrong type. */
function validState(value) {
  if (value === null || typeof value !== "object" || Array.isArray(value)) return null;
  const validPages = v => Number.isSafeInteger(v) && v >= 1;
  const checks = {
    id: (v) => typeof v === "string",
    index: (v) => Number.isSafeInteger(v) && v >= 0,
    scroll: (v) => typeof v === "number" && Number.isFinite(v),
    focus: (v) => v === null || typeof v === "string",
    selection: (v) => v === null || isRef(v),
    expanded: (v) => Array.isArray(v) && v.every(isRef),
    pages: validPages,
    blockedPages: validPages,
    waitingPages: validPages,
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

export function dialogKey(ref) {
  return [ref.kind, ref.project, ref.kind === "artifact" ? ref.name + "\n" + ref.task + "\n" + (ref.revision ?? "") : ref.id].join("\n");
}

export function createRouter(window, { confirmPage, confirmLayers, arrive, closeSheet }) {
  let currentRoute = parseRoute(new URL(window.location.href));
  let currentEntry = null;
  let correcting = null;
  let pendingClose = null;
  const document = window.document;
  const history = window.history;
  const newId = () => window.crypto.randomUUID();

  // Router side of history.state (plan 3.6).
  /** The current entry's valid state; an invalid state keeps only the router's id, index, pushed and under. */
  function base() {
    const valid = validState(history.state);
    if (valid !== null && typeof valid.id === "string") return { ...valid, index: currentEntry.index };
    const kept = { id: currentEntry.id, index: currentEntry.index };
    if (currentEntry.pushed) kept.pushed = currentEntry.pushed;
    if (currentEntry.under) kept.under = currentEntry.under;
    return kept;
  }

  // History.state is read-only for an entry left by a traversal, so the scroll and focus of such an entry are kept here.
  const leftEntries = new Map();

  function writeEntry(next) {
    history.replaceState(next, "");
    currentEntry = next;
  }

  function focusValue() {
    return document.activeElement?.getAttribute("data-focus") ?? null;
  }

  function pushEntry(route, extra) {
    writeEntry({ ...base(), scroll: window.scrollY, focus: focusValue() });
    const next = { id: newId(), index: currentEntry.index + 1, ...extra };
    history.pushState(next, "", routeHref(route));
    currentEntry = next;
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
    currentRoute = route;
    currentEntry = entry;
  }

  /** Take the landed entry after a traversal or a load; one without an id gets one. */
  function adopt() {
    const landed = validState(history.state);
    if (landed === null || typeof landed.id !== "string" || landed.index === undefined) {
      writeEntry({ ...landed ?? {}, id: landed?.id ?? newId(), index: landed?.index ?? 0 });
    } else {
      currentEntry = { ...landed };
    }
    const left = leftEntries.get(currentEntry.id);
    leftEntries.delete(currentEntry.id);
    return left ?? { scroll: currentEntry.scroll ?? null, focus: currentEntry.focus ?? null };
  }

  function pageChanged(route) {
    const current = currentRoute;
    return route.view !== current.view || route.project !== current.project || route.tab !== current.tab ||
      filterKeys().some((key) => route.filters[key] !== current.filters[key]);
  }

  function confirmNavigation(route, entry) {
    if (!pageChanged(route)) return confirmLayers(route, entry);
    return confirmPage();
  }

  function navigate(route, replace, entry) {
    if (replace) replaceRoute(route, entry);
    else pushEntry(route, entry);
    currentRoute = route;
    arrive(route, null, true);
  }

  const router = {
    route: () => currentRoute,
    href: routeHref,
    page(view, project, tab, filters) {
      return Object.freeze({ view, project, tab, dialog: null, form: null, search: null, tool: null, filters });
    },
    projectPage(path) {
      return router.page("project", path, Object.keys(PROJECT_TABS)[0], Object.freeze({}));
    },
    go(route, { replace }) {
      const entry = replace ? base() : {};
      const current = currentRoute.dialog;
      const sameDialog = current && route.dialog ? dialogKey(current) === dialogKey(route.dialog) : current === route.dialog;
      const sameSearch = currentRoute.search && route.search && !pageChanged(route);
      if (!replace && sameDialog && (sameSearch || current?.tab !== route.dialog?.tab)) {
        if (currentEntry.pushed) entry.pushed = currentEntry.pushed;
        if (currentEntry.under) entry.under = currentEntry.under;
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
        ...valid.blockedPages ? { blockedPages: valid.blockedPages } : {},
        ...valid.waitingPages ? { waitingPages: valid.waitingPages } : {},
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

  function returnToOpener() {
    const pending = { promise: null, resolve: null };
    pending.promise = new Promise((resolve) => {
      pending.resolve = resolve;
    });
    pendingClose = pending;
    const origin = currentEntry.pushed.index;
    history.go(origin === undefined ? -1 : origin - currentEntry.index);
    return pending.promise;
  }

  window.addEventListener("popstate", () => {
    const landed = validState(history.state);
    if (correcting !== null) {
      const target = correcting;
      correcting = null;
      if (landed?.id === target) return;
    }
    if (pendingClose !== null) {
      // The traversal of a close: the draft question was already asked.
      const pending = pendingClose;
      pendingClose = null;
      currentRoute = parseRoute(new URL(window.location.href));
      arrive(currentRoute, adopt(), false);
      pending.resolve(true);
      return;
    }
    const route = parseRoute(new URL(window.location.href));
    if (!confirmNavigation(route, landed ?? {})) {
      const delta = (landed?.index ?? 0) - currentEntry.index;
      if (delta === 0) throw new Error("Cannot restore a traversal without distinct history indices");
      correcting = currentEntry.id;
      history.go(-delta);
      return;
    }
    closeSheet(false);
    leftEntries.set(currentEntry.id, { scroll: window.scrollY, focus: focusValue() });
    currentRoute = route;
    arrive(route, adopt(), true);
  });

  // A reload commits history.state only when it was written before the unload: pagehide runs too late for it.
  const saveEntry = () => writeEntry({ ...base(), scroll: window.scrollY, focus: focusValue() });
  window.addEventListener("beforeunload", saveEntry);
  history.scrollRestoration = "manual";
  const layerHistory = {
    base, pageEntry, returnToOpener,
    pending: () => pendingClose?.promise,
    entry: () => ({ ...currentEntry }),
    push: (route, extra) => navigate(route, false, {
      pushed: { from: currentEntry.id, index: currentEntry.index }, ...extra,
    }),
    replace(route, entry) {
      replaceRoute(route, entry);
      arrive(route, undefined, false);
    },
  };
  return { router, pageRoute, base, replaceRoute, pageEntry, saveEntry, adopt, layerHistory };
}
