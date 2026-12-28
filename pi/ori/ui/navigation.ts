import { foldRows, parentIndex, visibleIndex, type List, type Page } from "./page.js";
import { matchesOnly, initialRoute, type Route, type View } from "./route.js";
import { type WorkbenchSession } from "./session.js";
import { KEYS } from "./keys.js";
import { type PagedRead, type ListWindow, type Pages } from "./paging.js";

export function emptyPage(route: Route): Page {
  return { route, list: { rows: [], warnings: [] }, index: 0, reader: { scroll: 0 }, expanded: false };
}

// listPages preserves replay depth. Only a served list, including an empty one, has list.pages.
export type Place = Page & { selectedKey?: string; firstKey?: string; listPages?: Pages; readerPages?: Pages };

type PlaceRoute = Pick<Route, "tasks" | "decisions" | "flows" | "filters" | "timeline" | "search" | "query">;
type SavedPlace = ListWindow & Pick<Place, "selectedKey" | "firstKey" | "index" | "reader" | "listPages" | "readerPages" | "preview" | "expanded">
  & { route: PlaceRoute; ancestors: string[] };

export function firstRecord(p: Page) {
  const row = p.list.rows[p.top ?? -1];
  return row?.target.kind === "more" ? undefined : row?.key;
}

const MAX_HISTORY = 50;
export const placeKey = (project: string | undefined, view: View) => JSON.stringify([project ?? "", view]);

function placeRoute({ tasks, decisions, flows, filters, timeline, search, query }: PlaceRoute): PlaceRoute {
  return { tasks, decisions, flows, filters: { ...filters, tags: filters.tags.slice() }, timeline: { ...timeline, groups: timeline.groups?.slice() },
    search: { ...search, type: search.type.slice(), status: search.status.slice(), field: search.field.slice(), tags: search.tags.slice() }, query };
}

export const unlisted = (project: string | undefined, listed: readonly string[]) => !!project && !listed.includes(project);

export function onUnlisted({ route }: Page, listed: readonly string[]) {
  return unlisted(route.project, listed) || unlisted(route.pinned?.project, listed);
}

function samePlace(a: Page, b: Page) {
  return JSON.stringify(a.route) === JSON.stringify(b.route) && a.expanded === b.expanded;
}

export function createNavigation(session: WorkbenchSession, state: {
  readonly page: Page;
  readonly restoring: Pick<Place, "selectedKey" | "firstKey"> | undefined;
  readonly readerPages: Pages | undefined;
  readonly listRead: PagedRead<List>;
  move(delta: number): void;
  clearMessage(): void;
}) {
  const history: Place[] = [];
  const places = new Map<string, SavedPlace>();

  // A filtered tree holds matches only, so nothing in it folds.
  const isTree = () => state.page.route.view === "Tasks" && !state.page.route.pinned;
  const folds = () => state.page.route.project === undefined ? session.folds.all : session.folds.project;

  function readFolds(unfold: string | undefined) {
    return unfold ? new Map([...folds(), [unfold, false]]) : folds();
  }

  function foldList(list: List, unfold?: string) {
    if (unfold) folds().set(unfold, false);
    if (!isTree() || matchesOnly(state.page.route.filters)) return;
    const all = list.all ?? list.rows;
    // A project's tree starts with its closed and archived branches folded.
    if (state.page.route.project !== undefined) for (const { key, hasChildren, ended } of all) if (hasChildren && !folds().has(key)) folds().set(key, ended === true);
    list.all = all;
    list.rows = foldRows(all, ({ key }) => folds().get(key) === true);
    const continuation = state.listRead.loading ?? state.listRead.pageFailure?.key;
    if (continuation && !list.rows.some(row => row.target.kind === "more" && row.page === continuation)) state.listRead.selectionMoved();
  }

  // A branch that is not read yet opens when its read succeeds.
  function toggleFold() {
    const { key, folded, id } = state.page.list.rows[state.page.index];
    const branch = `branch:${id}` as const;
    if (folded && state.page.route.project && !state.listRead.pages?.[branch]) {
      state.clearMessage();
      state.listRead.request(branch, false, key);
      return;
    }
    folds().set(key, !folded);
    foldList(state.page.list);
    state.page.index = visibleIndex(state.page.list, key);
  }

  // Left folds the branch, else goes to its parent; Right unfolds it, else goes to its first child. False when neither applies.
  function stepTree(key: typeof KEYS.left | typeof KEYS.right): boolean {
    const { hasChildren, folded } = state.page.list.rows[state.page.index];
    const foldable = hasChildren === true && !matchesOnly(state.page.route.filters);
    const parent = parentIndex(state.page.list.rows, state.page.index);
    if (foldable && (key === KEYS.left ? !folded : folded)) toggleFold();
    else if (key === KEYS.right && hasChildren) state.move(1);
    else if (key === KEYS.left && parent >= 0) state.move(parent - state.page.index);
    else return false;
    return true;
  }

  function savePlace(p: Page) {
    if (p.route.pinned) return;
    const ancestors: string[] = [];
    for (let i = p.index; p.list.rows[i]?.depth; ) {
      i = parentIndex(p.list.rows, i);
      ancestors.push(p.list.rows[i].key);
    }
    places.set(placeKey(p.route.project, p.route.view), {
      ancestors,
      selectedKey: p.list.rows[p.index]?.key ?? state.restoring?.selectedKey, index: p.index,
      firstKey: firstRecord(p) ?? state.restoring?.firstKey, top: p.top, reader: { ...p.reader }, readerPages: state.readerPages,
      preview: p.preview, listPages: state.listRead.pages, expanded: p.expanded, route: placeRoute(p.route),
    });
  }

  function restorePage(project: string | undefined, view: View, fallbackQuery?: string) {
    const saved = places.get(placeKey(project, view));
    const route = { ...initialRoute(project), view, ...(saved ? placeRoute(saved.route) : {}) };
    if (view === "Search" && !route.query && fallbackQuery) route.query = fallbackQuery;
    const restored = emptyPage(route);
    if (!saved) return restored;
    const { selectedKey, firstKey, index, top, reader, listPages, readerPages, preview, expanded } = saved;
    const folded = project ? session.folds.project : session.folds.all;
    const ancestor = !matchesOnly(route.filters) && saved.ancestors.findLast(key => folded.get(key));
    return { ...restored, selectedKey: ancestor || selectedKey, firstKey, index, top, reader: { ...reader }, listPages, readerPages, preview, expanded };
  }

  function pushHistory(prior: Page) {
    const last = history.at(-1);
    if (last && samePlace(last, prior)) return;
    history.push(Object.assign(prior, { selectedKey: state.restoring?.selectedKey, firstKey: state.restoring?.firstKey,
      listPages: state.listRead.pages, readerPages: state.readerPages }));
    while (history.length > MAX_HISTORY) history.shift();
  }

  function collapseHistory() {
    for (let i = history.length - 1; i > 0; i--) {
      if (samePlace(history[i - 1], history[i])) history.splice(i - 1, 1);
    }
    const previous = history.at(-1);
    if (previous && samePlace(previous, state.page)) history.pop();
  }

  function prune(removed: (project: string | undefined) => boolean, drop: (prior: Place) => boolean) {
    for (const key of places.keys()) if (removed(JSON.parse(key)[0])) places.delete(key);
    const visited = history.length;
    for (let i = history.length - 1; i >= 0; i--) if (drop(history[i])) history.splice(i, 1);
    return history.length < visited;
  }

  function pruneUnlisted(listed: readonly string[]) {
    const removed = (project: string | undefined) => unlisted(project, listed);
    for (const held of [session.folds.project, session.folds.all]) {
      for (const key of held.keys()) if (removed(JSON.parse(key)[0])) held.delete(key);
    }
    return prune(removed, prior => onUnlisted(prior, listed));
  }

  function forgetProject(closed: string) {
    prune(project => project === closed, prior => prior.route.project === closed);
  }

  function markTimelineActivity() {
    for (const prior of history) if (prior.route.view === "Timeline") prior.newActivity = true;
  }

  function replaceProject(pinned: string | undefined, project: string | undefined) {
    for (const prior of [...history, state.page]) {
      if (prior.route.project === pinned) prior.route.project = project;
    }
  }

  return {
    isTree, readFolds, foldList, toggleFold, stepTree, savePlace, restorePage, pushHistory, collapseHistory,
    hasHistory: () => history.length > 0, popHistory: () => history.pop(),
    pruneUnlisted, forgetProject, markTimelineActivity, replaceProject,
  };
}
