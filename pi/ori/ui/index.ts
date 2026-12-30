import type { Theme } from "@earendil-works/pi-coding-agent";
import { ScrollView, type TuiMouseEvent, type TUI } from "@earendil-works/pi-tui";
import { input, ProjectService, type Clients } from "ori-api";
import { watchInbox, type InboxSource, type Skipped } from "../inbox.js";
import { browseView } from "./browse.js";
import { inspect } from "./inspect.js";
import { matchesOnly, routeSegments, viewLabel, initialRoute, viewTabs, type View } from "./route.js";
import { REGISTER_ROW_TITLE, isFileHit, UNAVAILABLE_ROW_KEY, row, parentIndex, visibleIndex, activeTab, tabDetail, taskTabsOwnKey, selectTab, focusedSection, readerLinks, type Detail, type ReaderLink, type Row, type List, type Page } from "./page.js";
import { accepts, adoptRevision, canEdit, moveDraft, registerDraft, saveCopyDraft, review, stageChoice, startDraft } from "./edit.js";
import { draftKey, previousDraft, type Action, type Draft, type Submission, type WorkbenchSession } from "./session.js";
import { FilterForm, Form, inputCursor, SingleLineInput } from "./form.js";
import { activeHints, bound, recordHints, hint, HINTS, inputFor, isLeave, KEYS, keyLabel, normalizeKey, optionKeys, viewKeys, type Binding, type Hint } from "./keys.js";
import { FILTER_SHEETS, toggleLogs } from "./filters.js";
import { join } from "node:path";
import { createPalette, scrollDiagnosis, type Palette, type PaletteItem, type Entry } from "./palette.js";
import { continuation, PAGE_STEP, PagedRead, readPages, selectionAfter, windowAfter, type More, type PageKey, type PageReader, type Paging, type PageRequest, type ReadFailure, type ReadKind } from "./paging.js";
import { describe } from "./ledger.js";
import { registrationDefault } from "./register.js";
import { clampIndex, cycle, EMPTY_CHIP, FLOW_MOTIONS, editable, shortestSuffixes } from "./vocabulary.js";
import { hitIndex, type Hit, type Target } from "./hits.js";
import { activeLayer, fits, render, roomForDetails, type ActionHint, type ReaderPlacement, type Presentation } from "./render.js";
import { createNavigation, emptyPage, firstRecord, placeKey, onUnlisted, unlisted, type Place } from "./navigation.js";
import { createAttention } from "./counts.js";
import { workspaceAttention } from "./attention.js";
import { createSubmit, DELIVERY_UNCERTAIN } from "./submit.js";

export type { Presentation } from "./render.js";
export { createWorkbenchSession, type WorkbenchSession } from "./session.js";

export interface WorkbenchOptions {
  client(signal: AbortSignal): Clients;
  currentProject(): string | undefined;
  inbox?(root: string): InboxSource | undefined;
  // Whether the working directory has been resolved, so that currentProject() is known. The value at
  // construction; setProjectResolved() tells each change.
  projectResolved: boolean;
  // The change stream's latest project paths, read without a request.
  registeredProjects(): readonly string[];
  workingDirectory(): string;
  tui: TUI;
  theme: Theme;
  done(): void;
  workspaceAttention(): ReturnType<typeof workspaceAttention>;
  toggleSize(): void;
  online: boolean;
  session: WorkbenchSession;
  // With animation off every state shows its still form and no timer runs.
  animate: boolean;
  clock: Clock;
}

export interface Clock {
  // Calls `callback` every `ms` milliseconds until the returned function is called.
  every(callback: () => void, ms: number): () => void;
}

export const ANIMATION_INTERVAL_MS = 250;

const edits: readonly (readonly [Binding | undefined, Action])[] = [
  ["edit", "Edit task"], ["status", "Change status"], ["note", "Add note"], ["child", "New child"], [undefined, "New decision"],
];

function actionLabel(action: Action) {
  if (action === "Edit task") return "Edit fields";
  if (action === "New child") return "Add a subtask";
  return action;
}

type Command = ActionHint & { binding?: Binding; display?: Hint | false; run(): void };

const PAGE_SCROLL_DIVISOR = 3;
const DRAFT_RESTORED = "Draft restored";
const CHANGED_ELSEWHERE = "Changed elsewhere · draft kept";
const READING = "Reading · try again when it finishes";
const OFFLINE_SAVE = "Offline · cannot save until the daemon is reachable";
const OFFLINE_PAGE = "Offline · retry Load more when connected";
const PROJECT_REMOVED = "Project removed from Ori";
const SKIPPED_INBOX = "Skipped Inbox projects";

function inboxDetail({ paths, stale }: Skipped): Detail {
  return { sections: [
    { label: (stale ? "Stale · " : "") + SKIPPED_INBOX, body: `(${paths.length})`, heading: true },
    { label: "", body: "Unreadable at the last successful sync:" },
    ...paths.map(body => ({ label: "", body, location: true })),
  ] };
}

export function createWorkbench(host: WorkbenchOptions) {
  const { session, tui, theme } = host;
  let pinned = pinCurrentProject();
  let initialized = host.projectResolved;
  let page = emptyPage(initialRoute(pinned));
  let online = host.online;
  let disposed = false;
  let registration: AbortController | undefined;
  let restoring: Pick<Place, "selectedKey" | "firstKey"> | undefined;
  // The read of the newest page of the Timeline: the first one, or one that follows a change notice.
  let head: "first" | "follow" | undefined;
  // Whether the details are those of the last read of the selection.
  let readerCurrent = false;
  let detail: Detail | undefined;
  let form: Form | undefined;
  let choice: number | undefined;
  let filters: FilterForm | undefined;
  let search: SingleLineInput | undefined;
  let staged: Submission | undefined;
  let abandoning = false;
  const interrupted = session.lastClosedDraft;
  delete session.lastClosedDraft;
  let resumeNotice = "";
  if (interrupted) {
    const { project, view, kind } = interrupted;
    const same = project === pinned;
    const label = () => project ? shortestSuffixes([...host.registeredProjects(), project]).get(project)! : "All Projects";
    if (kind === "search" && session.searchDrafts.has(project ?? "")) {
      resumeNotice = "Search draft kept" + (same ? "" : " in " + label()) + " · " + keyLabel("search") + " to resume";
    } else if (kind === "filters" && session.filterDrafts.has(placeKey(project, view))) {
      resumeNotice = "Filter draft kept for " + (same ? view + " · " + keyLabel("filter") + " to resume" : label() + " " + view);
    }
  }
  let message = "";
  let keysHelp: { scroll: number } | undefined;
  let menu: {
    index: number;
    items: Command[];
    target?: string;
    missing?: { command: Pick<Command, "key" | "label" | "group">; refused: boolean };
    diagnosis?: { detail: Detail; reader: Page["reader"] };
  } | undefined;
  let lastWidth = 0;
  let lastHeight = 0;
  let invalidated = true;

  const current = () => page.list.rows[page.index];
  const task = () => detail?.record?.task;
  const visibleDetail = () => detail && tabDetail(page, detail);
  const focused = () => entries() && page.reader.focusVisible === false && !page.reader.revealFocus
    ? undefined : focusedSection(page.reader, visibleDetail());
  const focusedLink = () => focused()?.open;
  const entries = () => page.expanded && (page.reader.tab === "Log" || page.reader.tab === "Files");
  let viewport: ReaderPlacement["viewport"] | undefined;

  function switchTab(index: number) {
    const tab = detail!.tabs![index];
    readerRead.selectionMoved();
    page.reader = selectTab(page.reader, tab.label);
    viewport = undefined;
    restoreFocus(tab.sections, page.reader.focusKey);
  }

  function restoreFocus(sections: Detail["sections"], key: string | undefined) {
    const reader = page.reader;
    let section = key === undefined ? undefined : sections.find(s => s.key === key);
    if (entries()) {
      const items = sections.filter(s => s.key !== undefined);
      section ??= items[clampIndex(reader.index ?? 0, items.length)];
      reader.index = section && items.indexOf(section);
    }
    if (reader.focusKey !== section?.key) {
      reader.focusKey = section?.key;
      reader.revealFocus = !!section;
    }
  }
  let hits: Hit[] = [];
  let hints: Hint[] = [];
  let settled: { view: View; kind: Row["target"]["kind"]; details: boolean; writes: Pick<Command, "binding" | "display">[] } | undefined;
  let pressed: number | undefined;
  function clearHits() {
    hits = [];
    pressed = undefined;
  }
  const redraw = () => {
    clearHits();
    syncPaletteLayout();
    syncActions();
    if (!disposed) tui.requestRender();
  };
  const inbox = watchInbox(host.inbox, redraw);
  function skipped() {
    const data = inbox.read(page.route.project);
    return data && !online ? { ...data, stale: true } : data;
  }
  const saveDraft = () => {
    if (form?.draft.dirty) session.drafts.set(draftKey(form.draft), form.draft);
  };

  function navigateReader(target: number | { focusKey: string | undefined; reveal?: "keep" | "end" }) {
    const reader = page.reader;
    reader.restoreTop = reader.top = undefined;
    reader.focusVisible = false;
    if (typeof target === "number") {
      reader.revealFocus = false;
      reader.scroll = Math.max(0, target);
      if (entries() && reader.index !== undefined && viewport && viewport.entries.length) {
        const { room, total, entries: rows } = viewport;
        reader.scroll = Math.min(reader.scroll, Math.max(0, total - room));
        const nameVisible = reader.tab === "Files" && rows.some(({ start, end }) =>
          end - start > 1 && start >= reader.scroll && start < reader.scroll + room);
        const visible = ({ start, end }: typeof rows[number]) => start < reader.scroll + room &&
          (nameVisible ? start >= reader.scroll : end > reader.scroll);
        const row = rows[reader.index];
        const index = visible(row) ? reader.index : row.start < reader.scroll ? rows.findIndex(visible) : rows.findLastIndex(visible);
        if (index >= 0) {
          reader.focusVisible = true;
          if (reader.index !== index) {
            readerRead.selectionMoved();
            reader.index = index;
            reader.focusKey = visibleDetail()!.sections.filter(s => s.key !== undefined)[index].key;
          }
          viewport = { ...viewport, start: rows[index].start, end: rows[index].end };
        }
      }
      return;
    }
    reader.revealFocus = target.reveal ?? true;
    if (reader.focusKey !== target.focusKey) {
      readerRead.selectionMoved();
      reader.focusKey = target.focusKey;
      viewport = undefined;
      if (entries()) restoreFocus(visibleDetail()!.sections, target.focusKey);
    }
  }

  function restoreReaderWindow(reason: "reply" | "return" | "resize") {
    const reader = page.reader;
    reader.restoreTop = reader.scroll > 0 ? reader.top : undefined;
    const whole = viewport?.start !== undefined && viewport.end !== undefined &&
      viewport.start >= reader.scroll && viewport.end <= reader.scroll + viewport.room;
    if (reason === "resize" && !entries() && (!reader.focusVisible || whole)) reader.revealFocus = true;
    else if (entries() || reader.focusVisible) reader.revealFocus ||= "keep";
  }

  function restoreReader(result: Detail, pending: PageRequest | undefined) {
    if (entries()) viewport = undefined;
    if (page.reader.tab && !activeTab(page, result)) {
      page.reader = selectTab(page.reader, "Work");
      pending = undefined;
    }
    const next = tabDetail(page, result);
    const reader = page.reader;
    const key = selectionAfter(reader.focusKey, !!pending?.selectAdded, () => ({
      previousKeys: new Set(visibleDetail()?.sections.flatMap(section => section.key === undefined ? [] : [section.key])),
      nextRows: next.sections.flatMap(section => section.key === undefined || section.page !== pending?.key ? []
        : [{ key: section.key, more: section.open?.kind === "more" }]),
    }));
    let focused = key === undefined ? undefined : next.sections.find(section => section.key === key);
    if (!focused && pending?.selectAdded) {
      focused = next.sections.findLast(section => section.key !== undefined && section.page === pending.key)
        ?? next.sections.findLast(section => section.key !== undefined);
    }
    restoreReaderWindow("reply");
    restoreFocus(next.sections, focused?.key);
    reconcile(result);
  }

  function reconcile(next: Detail | undefined) {
    const prior = task();
    detail = next;
    const latest = task();
    if (prior && (!latest || prior.revision !== latest.revision || !(form ? accepts(form.draft.action, latest) : canEdit(latest)))) {
      if (form?.draft.task) {
        form.stale = true;
        message = CHANGED_ELSEWHERE;
      } else if (choice !== undefined) message = "Decision changed · choice discarded";
      choice = undefined;
      if (staged !== session.uncertain) staged = undefined;
    }
  }

  // Reading on in the rows shown gives up a read that would replace them with the newest page.
  function leaveHead() {
    if (!head) return;
    head = undefined;
    page.newActivity = true;
    listRead.cancel();
    detailGate.open();
  }

  function following() {
    return (listRead.pages?.timeline?.loaded ?? 0) <= 1 && !page.expanded && !page.index && !page.reader.scroll && !menu && !filters && !search;
  }

  let listedProjects = false;
  let registered: string[] = [];
  const submission = createSubmit(session, {
    client: signal => host.client(signal),
    get disposed() { return disposed; },
    writable: canSubmit, redraw, saveDraft,
    message(text) { message = text; },
    clearEditor() { form = undefined; choice = undefined; },
    conflict() {
      choice = undefined;
      if (form) form.stale = true;
    },
    saved(project) {
      navigateReader(0);
      if (project) {
        addProjectTab(project);
        open(emptyPage({ ...nextRoute(page.route.view), project }));
      }
    },
    finish() { staged = undefined; refresh(); },
  });
  const { submit } = submission;
  const available = () => online && !disposed && !submission.write;
  // Whether the working directory is resolved, as last told. Reads wait and the actions that resolve or write
  // are not offered while it is not, on first open or after a reconnect.
  let resolved = host.projectResolved;
  const unresolved = () => !resolved;
  const offersWrites = () => writeRefusal("registry") === undefined;
  function createGate() {
    let release: () => void;
    const closed = () => new Promise<void>(resolve => { release = resolve; });
    let waiting = closed();
    return {
      wait: () => unresolved() ? waiting : undefined,
      open() {
        if (unresolved()) return;
        release();
        waiting = closed();
      },
    };
  }
  // A read asked for while unresolved is in flight: it waits at one of these two gates.
  // The list and palette reads go as soon as the resolution ends.
  const listGate = createGate();
  // Details go after a list read that waited with them: its completion reads them again in their place.
  const detailGate = createGate();
  const listRead = new PagedRead<List>({
    available, beforeRead: listGate.wait, redraw, selected: () => current()?.key, read: readList, apply: showList, failed: listFailed,
  });
  const readerRead = new PagedRead<Detail>({
    available, beforeRead: detailGate.wait, redraw, selected: () => page.reader.focusKey,
    read: (signal, paging) => inspect(host.client(signal), current(), page.expanded, paging),
    apply(next, pending) {
      restoreReader(next, pending);
      readerCurrent = true;
    },
    failed(_error, kind) {
      settled = undefined;
      if (kind === "read") readerCurrent = false;
    },
  });
  const reading = () => listRead.running || readerRead.running;

  const { isTree, readFolds, foldList, toggleFold, stepTree, savePlace, restorePage, pushHistory, collapseHistory,
    hasHistory, popHistory, pruneUnlisted, forgetProject, markTimelineActivity, replaceProject } =
    createNavigation(session, {
      get page() { return page; },
      get restoring() { return restoring; },
      get readerPages() { return readerRead.pages; },
      listRead, move, clearMessage() { message = ""; },
    });

  const pickers = createPalette(session, {
    client: signal => host.client(signal),
    get registered() { return registered; },
    available, beforeRead: listGate.wait, redraw, detailsVisible: () => page.expanded || canShowDetails(),
    paletteEntries, selectEntry, moveDraft, pageAction,
    opened(restored) {
      menu = undefined;
      message = restored ? DRAFT_RESTORED : "";
    },
    clearMessage() { message = ""; },
    queryChanged() { if (message !== DRAFT_RESTORED) message = ""; },
  });
  const { openPicker, closePalette, paletteMatches, syncPaletteLayout, syncPaletteCommands, choiceKey, moreChoices, choices, paletteMenu, moveChoice, paletteInput } = pickers;

  const counts = createAttention({
    client: signal => host.client(signal),
    currentProject: () => host.currentProject(),
    workspaceAttention: () => host.workspaceAttention(),
    activeProject: () => page.route.project, projectTabs, syncPaletteCommands, redraw,
  });
  const { attentionReads, applyCounts, markRefused, stopCounting, readCounts } = counts;

  function readList(signal: AbortSignal, paging: Paging): Promise<List> {
    stopCounting();
    const previous = head && !restoring ? undefined : paging.previous;
    return readPages({ ...paging, previous }, reader => readListAttempt(signal, reader));
  }

  function registryChanged(paths: readonly string[]) {
    return registered.length !== paths.length || registered.some((path, i) => paths[i] !== path);
  }

  async function readListAttempt(signal: AbortSignal, reader: PageReader): Promise<List> {
    signal.throwIfAborted();
    const client = host.client(signal);
    const projects = await client.projects.projectListJson(input(ProjectService.methods.projectlist.In, {}));
    if (signal.aborted || leaveRemoved(projects.projects)) return page.list;
    const changed = registryChanged(projects.projects);
    syncPaletteCommands(() => { registered = projects.projects; }, changed);
    if (changed && filters && page.route.view === "Timeline" && !page.route.project) {
      const saved = filters.snapshot();
      filters = new FilterForm(theme, FILTER_SHEETS.Timeline!.open(page.route, registered));
      filters.restore(saved);
    }
    listedProjects = true;
    if (page.route.pinned?.kind === "record") {
      void readCounts(0);
      return page.list;
    }
    const order = projectTabs().filter(path => path !== undefined);
    const folds = readFolds(listRead.pending?.unfold);
    const route = page.route;
    const status = attentionReads(client, reader.restart);
    const shared = route.view === "Projects" || route.project === undefined ? status.all
      : route.project === host.currentProject() ? status.working : undefined;
    const [result, tabs] = await Promise.allSettled([browseView(client, route, reader, registered, order, shared, folds), status.tabs()]);
    if (!signal.aborted && tabs.status === "fulfilled") applyCounts(tabs.value, result.status === "fulfilled" ? result.value : undefined);
    if (result.status === "rejected") throw result.reason;
    if (tabs.status === "rejected") throw tabs.reason;
    if (signal.aborted) return result.value;
    if (head === "follow" && !following()) {
      leaveHead();
      redraw();
    }
    return result.value;
  }

  function showList(result: List, pending: PageRequest | undefined, kind: ReadKind) {
    const first = head === "first";
    const jumpNewest = head !== undefined && !restoring;
    head = undefined;
    const prior = current();
    const targetKey = prior?.key ?? restoring?.selectedKey;
    foldList(result, pending?.unfold);
    const key = selectionAfter(targetKey, !!pending?.selectAdded, () => ({
      previousKeys: new Set(page.list.rows.map(item => item.key)),
      nextRows: result.rows.filter(item => item.page === pending?.key).map(item => ({ key: item.key, more: item.target.kind === "more" })),
    }));
    let index = jumpNewest ? 0 : visibleIndex(result, key);
    if (targetKey === UNAVAILABLE_ROW_KEY && index < 0) page.expanded = false;
    if (page.route.view === "Projects" && !targetKey) {
      index = result.rows.findIndex(item => item.target.kind === "project" && item.project === page.route.project);
    }
    if (index < 0 && prior && (form?.draft.task || choice !== undefined)) {
      result.rows.unshift(prior);
      result.all?.unshift(prior);
      index = 0;
    }
    const top = firstRecord(page) ?? restoring?.firstKey;
    const remapped = top === undefined ? -1 : result.rows.findIndex(row => row.key === top);
    windowAfter(page, remapped, result.rows.length);
    page.index = index >= 0 ? index : clampIndex(page.index, result.rows.length);
    page.list = result;
    if (pending?.unfold && page.top && remapped < 0 && current()?.key === targetKey) page.heldLine = page.line;
    if (current()?.key !== targetKey) {
      const open = pickers.current;
      if (open && open.picker.kind !== "commands") closePalette(open);
      reconcile(undefined);
      clearReader();
    }
    restoring = undefined;
    if (kind === "read") {
      settled = undefined;
      readerCurrent = false;
      readDetail();
    } else completeReader();
    // Changes during the first read are followed once; the next ones wait for a refresh.
    if (first && page.newActivity && following()) followTimeline();
    detailGate.open();
  }

  function listFailed(error: unknown, kind: ReadKind) {
    detailGate.open();
    settled = undefined;
    if (kind === "page") return completeReader();
    readerCurrent = false;
    const project = page.route.pinned?.project ?? page.route.project;
    const refused = markRefused(error, project);
    if (page.list.rows.length) return;
    if (page.route.view === "Search") page.list = { rows: [], warnings: [], failed: true };
    else {
      const headline = refused && project !== undefined
        ? shortestSuffixes([...registered, project]).get(project)! + " could not be read"
        : viewLabel(page.route.view, project) + " could not be loaded";
      page.list = { rows: [], warnings: [], unreadable: [{ headline, message: describe(error) }] };
    }
  }

  function clearReader() {
    readerRead.open();
    readerCurrent = false;
    detail = undefined;
    page.reader = { scroll: 0 };
    page.preview = undefined;
  }

  function readDetail() {
    leaveHead();
    const item = current();
    if (item && item.target.kind !== "more") return readerRead.refresh();
    readerRead.open();
    reconcile(undefined);
    readerCurrent = true;
  }

  // A page of the list leaves the details of the selection as they are, unless their last read failed.
  function completeReader() {
    if (!readerCurrent && !readerRead.running) readDetail();
  }

  function followTimeline() {
    head = "follow";
    page.newActivity = false;
    listRead.refresh();
  }

  function readPage() {
    if (!available()) return;
    head = page.route.view === "Timeline" ? "first" : undefined;
    if (head) page.newActivity = false;
    listRead.refresh();
  }

  function restart() {
    page.list = { rows: [], warnings: [] };
    page.index = 0;
    page.top = undefined;
    restoring = undefined;
    listRead.open();
    clearReader();
    refresh();
  }

  function refresh() {
    if (page.route.view === "Timeline") {
      // Refresh returns the Timeline to its newest page.
      page.expanded = false;
      restoring = undefined;
      listRead.cancel();
    }
    readPage();
  }

  function changed(reason: "reconnect" | "live") {
    markTimelineActivity();
    // The stream can lag a registration made here, so it only prompts the read that decides what was removed.
    const paths = host.registeredProjects();
    if (page.route.view !== "Timeline" || onUnlisted(page, paths)
      || ((filters || pickers.current) && registryChanged(paths))) return refresh();
    if (reason === "reconnect" && !page.list.pages) return readPage();
    if (listRead.running || page.newActivity || !following()) {
      page.newActivity = true;
      redraw();
    } else followTimeline();
  }

  // Pins the working project when it is first known.
  function pin() {
    if (initialized || unresolved()) return;
    const project = pinCurrentProject();
    replaceProject(pinned, project);
    pinned = project;
    initialized = true;
  }

  function show(next: Place) {
    leaveHead();
    stopCounting();
    settled = undefined;
    page = next;
    viewport = undefined;
    restoring = next.selectedKey ? { selectedKey: next.selectedKey, firstKey: next.firstKey } : undefined;
    listRead.open(next.listPages);
    readerRead.open(next.readerPages);
    readerCurrent = false;
    detail = undefined;
    message = "";
    counts.clearFailure();
    if (page.route.view === "Timeline" && page.list.rows.length) readDetail();
    else readPage();
  }

  function open(next: Page) {
    savePlace(page);
    pushHistory(page);
    show(next);
  }

  function back() {
    if (page.expanded && page.route.pinned?.kind !== "record") {
      page.expanded = false;
      page.reader = page.preview ?? { scroll: 0 };
      page.preview = undefined;
      restoreReaderWindow("return");
      if (current()?.target.kind === "event") {
        message = "";
        readDetail();
      }
      return;
    }
    const prior = popHistory();
    if (!prior) return;
    savePlace(page);
    show(prior);
  }

  // Drops everything held for projects the ledger no longer lists. A page on such a project moves to All Projects.
  function leaveRemoved(listed: readonly string[]) {
    const removed = (project: string | undefined) => unlisted(project, listed);
    if (removed(pinned)) pinned = undefined;
    session.projects = session.projects.filter(path => !removed(path));
    for (const project of session.searchDrafts.keys()) if (removed(project)) session.searchDrafts.delete(project);
    if (removed(interrupted?.project)) resumeNotice = "";
    if (removed(session.lastClosedDraft?.project)) delete session.lastClosedDraft;
    for (const key of session.filterDrafts.keys()) if (removed(JSON.parse(key)[0])) session.filterDrafts.delete(key);
    const pruned = pruneUnlisted(listed);
    let closed = false;
    let kept = false;
    const open = pickers.current;
    if (open && open.picker.kind !== "commands" && removed(open.picker.task.project)) {
      closed = true;
      kept = open.picker.kind === "parent" && !!open.input.getValue();
      closePalette(open);
    }
    if (staged && staged !== session.uncertain && staged.draft?.task && removed(staged.project)) {
      closed = true;
      staged = undefined;
    }
    if (removed(form?.draft.project)) {
      closed = true;
      kept = form!.draft.dirty;
      saveDraft();
      form = undefined;
      staged = undefined;
    }
    if (choice !== undefined && removed(current()?.project)) {
      closed = true;
      choice = undefined;
      staged = undefined;
    }
    // An uncertain delivery stays reported; show() below clears the message.
    const reported = message;
    const moved = onUnlisted(page, listed);
    if (moved || closed || pruned) keysHelp = undefined;
    if (moved) {
      pickers.discardPalette();
      menu = filters = search = undefined;
      const { view, query } = page.route;
      registered = [...listed];
      show(restorePage(undefined, view === "Files" ? "Projects" : view, view === "Search" ? query : undefined));
    }
    if (moved || closed) message = session.uncertain && (staged || reported === DELIVERY_UNCERTAIN) ? reported : kept ? PROJECT_REMOVED + " · draft kept" : PROJECT_REMOVED;
    if (moved || pruned) collapseHistory();
    return moved;
  }

  function move(delta: number) {
    const next = clampIndex(page.index + delta, page.list.rows.length);
    page.heldLine = undefined;
    if (next === page.index) return;
    listRead.selectionMoved();
    page.index = next;
    clearReader();
    message = "";
    readDetail();
  }

  function nextPage(retry: PageKey | undefined): PageKey | undefined {
    if (pickers.current) return pickers.current.picker.kind === "links" && moreChoices(pickers.current) ? choiceKey(pickers.current) : undefined;
    if (page.expanded) {
      const sections = visibleDetail()?.sections ?? [];
      const focused = focusedSection(page.reader, visibleDetail());
      return continuation(sections.map(s => s.open?.kind === "more" ? s.page : undefined),
        focused ? sections.indexOf(focused) : -1, focused?.page, retry);
    }
    return continuation(page.list.rows.map(row => row.target.kind === "more" ? row.page : undefined), page.index, current()?.page, retry);
  }

  const loadingPage = () => pickers.current ? choices.loading : listRead.loading ?? readerRead.loading;

  function loadMore(key: PageKey, selectAdded: boolean, reader: boolean) {
    if (loadingPage()) return;
    message = "";
    leaveHead();
    (reader ? readerRead : listRead).request(key, selectAdded);
  }

  function choose(index: number) {
    const options = detail?.record?.options;
    if (!options || index < 0 || index >= options.length) return;
    choice = index;
    navigateReader({ focusKey: undefined });
    message = "";
  }

  function start(action: Action, editedOption?: number) {
    const record = action === "New task" ? undefined : task();
    const project = record?.project ?? page.route.project;
    if (!project) {
      message = "Select a project with " + keyLabel("projects") + " first";
      return;
    }
    const draft = startDraft(action, project, record, detail?.record?.links ?? []);
    if (editedOption !== undefined) {
      draft.editedOption = editedOption;
      draft.fields[0].value = editable(detail!.record!.options[editedOption]);
      draft.dirty = true;
    }
    const { opened, restored } = openDraft(draft);
    choice = undefined;
    opened.stale = opened.draft.task?.revision !== record?.revision;
    message = opened.stale ? CHANGED_ELSEWHERE : restored ? DRAFT_RESTORED : "";
  }

  // Opens the unsaved draft of the same action when there is one, else the new draft.
  function openDraft(draft: Draft) {
    const saved = previousDraft(session, draft);
    const opened = new Form(tui, theme, saved ?? draft);
    form = opened;
    return { opened, restored: saved !== undefined };
  }

  function readMessage(failure: ReadFailure | undefined) {
    if (!failure) return "";
    if (failure.error === undefined) return failure.kind === "page" ? (online ? "Could not load more" : OFFLINE_PAGE) : "";
    return (failure.kind === "page" ? "Could not load more · " : "") + describe(failure.error);
  }

  // A picker that could not read its first page offers Load more, so its message is that of a page.
  const shownMessage = () => menu?.missing?.refused ? (online ? READING : OFFLINE_SAVE) : message
    || (choices.hasFailure ? readMessage(choices.readFailure ?? choices.pageFailure) || OFFLINE_PAGE : "")
    || pickers.current?.warning
    || (!page.list.unreadable?.length || page.list.rows.length ? readMessage(listRead.readFailure ?? listRead.pageFailure) : "")
    || readMessage(readerRead.readFailure ?? readerFailure()) || resumeNotice || counts.failure || (session.uncertain ? "Delivery uncertain · " + keyLabel("review") + " review" : "");

  function readerFailure() {
    const failure = readerRead.pageFailure;
    if (!activeTab(page, detail) || (failure?.key && visibleDetail()?.sections.some(s => s.page === failure.key))) return failure;
  }

  const activeRead = () => pickers.current ? choices : page.expanded ? readerRead : listRead;

  const layer = () => activeLayer({ page, keysHelp, menu: pickers.current ?? menu, search, filters, review: staged, form, choice });

  function pageAction() {
    const active = layer();
    if (submission.write || loadingPage() || (active.kind !== "list" && active.kind !== "reader" && active.kind !== "menu")) return;
    const failure = activeRead() === readerRead ? readerFailure() : activeRead().pageFailure;
    const key = nextPage(failure?.key);
    if (!key) return;
    if (failure?.key !== key) return { key };
    // Actions exposes Load more, but retry belongs to the view that failed.
    if (menu) return;
    return { key, failure: failure.error === undefined ? (online ? "" : OFFLINE_PAGE) : describe(failure.error) };
  }

  const listChrome = () => {
    const active = layer();
    const data = !submission.write && (active.kind === "reader" || active.kind === "list") ? skipped() : undefined;
    return { page, message: shownMessage(), pageFailure: pageAction()?.failure,
      inbox: data && { count: data.paths.length, stale: data.stale }, refreshFailure: readMessage(activeRead().readFailure) };
  };

  // A pane too short for them shows no details whatever the setting.
  const canShowDetails = () => !page.expanded && roomForDetails(listChrome(), lastWidth, lastHeight);

  function toggleDetails() {
    session.detailsVisible = !session.detailsVisible;
  }

  function paletteEntries(open: Palette): PaletteItem[] {
    const { project } = page.route;
    const items: PaletteItem[] = [];
    const add = (group: string, key: string, label: string, run: () => void, identity?: string) =>
      items.push({ group, key, label, run, identity: identity ?? group + label });
    viewTabs(project).forEach((view, i) => add("View", keyLabel(viewKeys[i]), viewLabel(view, project), () => openView(view)));
    add("View", keyLabel("search"), "Search", openSearch);
    if (open.details) add("View", keyLabel("details"), session.detailsVisible ? "Hide details pane" : "Show details pane", toggleDetails);
    if (offersWrites()) {
      if (!project || !counts.tabs.unreadable.has(project)) add("Write", "", "New task", () => start("New task"));
      add("Project", "", "Register project", startRegister);
    }
    const labels = shortestSuffixes(registered);
    for (const path of registered) {
      add("Project", "", "Project  " + labels.get(path)! + "  " + path, () => {
        addProjectTab(path);
        switchProject(path);
      }, path);
    }
    return items;
  }

  const filterKey = () => placeKey(page.route.project, page.route.view);
  const searchKey = () => page.route.project ?? "";

  function saveInputs() {
    if (pickers.current) closePalette(pickers.current);
    const { project, view, query } = page.route;
    if (search) {
      const text = search.getValue();
      if (text && text !== query) {
        session.searchDrafts.set(searchKey(), { text, cursor: inputCursor(search) });
        session.lastClosedDraft = { project, view, kind: "search" };
      } else session.searchDrafts.delete(searchKey());
    }
    if (filters) {
      const { dirty, fields } = filters.draft;
      const applied = FILTER_SHEETS[view]!.open(page.route, registered);
      const values = new Map(applied.fields.map(field => [field.label, field.value]));
      if (dirty && fields.some(field => field.value !== values.get(field.label))) {
        session.filterDrafts.set(filterKey(), filters.snapshot());
        session.lastClosedDraft = { project, view, kind: "filters" };
      } else session.filterDrafts.delete(filterKey());
    }
  }

  function openSearch() {
    menu = undefined;
    search = new SingleLineInput();
    const saved = session.searchDrafts.get(searchKey());
    search.setValue(saved?.text ?? page.route.query);
    if (saved) {
      inputCursor(search, saved.cursor);
      message = DRAFT_RESTORED;
    }
    search.focused = true;
  }

  function openFilters() {
    menu = undefined;
    filters = new FilterForm(theme, FILTER_SHEETS[page.route.view]!.open(page.route, registered));
    const saved = session.filterDrafts.get(filterKey());
    if (saved) {
      filters.restore(saved);
      message = DRAFT_RESTORED;
    }
  }

  function openPalette() {
    openPicker({ kind: "commands" });
  }

  function selectEntry(open: Palette, entry: Entry) {
    const { picker, input } = open;
    closePalette(open);
    message = "";
    if (entry.kind === "task") return openReaderLink(entry.item);
    if (picker.kind === "commands") throw new Error("Missing task for picker");
    if (!writable() || task()?.project !== picker.task.project || task()?.id !== picker.task.id || task()?.revision !== picker.task.revision) {
      message = "Task changed · review actions again";
      return;
    }
    const draft = entry.kind === "parent" ? moveDraft(picker.task, input.getValue(), entry.choice)
      : startDraft("Remove a link…", picker.task.project, picker.task, [entry.link]);
    staged = review(draft, host.workingDirectory());
    navigateReader(0);
  }

  async function startRegister() {
    registration?.abort();
    registration = new AbortController();
    const { signal } = registration;
    try {
      const suggestion = await registrationDefault(host.client(signal), host.workingDirectory());
      if (signal.aborted) return;
      const { restored } = openDraft(registerDraft(suggestion.path));
      choice = undefined;
      message = restored ? DRAFT_RESTORED : suggestion.note;
    } catch (error) {
      if (signal.aborted) return;
      message = describe(error);
    }
    registration = undefined;
    redraw();
  }

  function storedFile() {
    return page.route.view === "Files" && page.expanded && detail?.file?.source === "stored" ? detail.file : undefined;
  }

  function startSave() {
    const file = storedFile();
    if (!file) {
      message = "Choose a stored file";
      return;
    }
    message = openDraft(saveCopyDraft(file, join(host.workingDirectory(), file.name))).restored ? DRAFT_RESTORED : "";
  }

  function writeRefusal(scope: "registry" | "record") {
    if (!available()) return submission.write ? "Saving…" : OFFLINE_SAVE;
    if (unresolved() || (scope === "record" && reading())) return READING;
    if (scope === "record" && !readerCurrent) {
      const failure = readMessage(listRead.readFailure ?? readerRead.readFailure);
      const reason = failure || viewLabel(page.route.view, page.route.project) + " could not be loaded";
      const retry = form && !staged ? keyLabel("leave") + " leave to retry"
        : keyLabel("back") + (form ? " back to form" : " back");
      return reason + " · " + retry;
    }
  }

  function writable() {
    return writeRefusal("record") === undefined;
  }

  function submitRefusal() {
    const draft = staged ? staged.draft : form?.draft;
    return writeRefusal(draft?.action === "Register project" ? "registry" : "record");
  }

  function canSubmit() {
    return submitRefusal() === undefined;
  }

  function editInput(data: string) {
    if ((form && !staged ? isLeave(data) : bound(data, "back")) || (staged && bound(data, "left"))) {
      if (staged) {
        staged = undefined;
        abandoning = false;
        message = "";
      } else {
        saveDraft();
        form = undefined;
        choice = undefined;
        message = "";
        refresh();
      }
      return;
    }
    if (staged && staged === session.uncertain && normalizeKey(data) === KEYS.abandon) {
      abandoning = true;
      message = "Abandon retry? No request will be sent. This cannot undo a saved change.";
      return;
    }
    if (bound(data, "submit")) {
      if (abandoning) {
        session.uncertain = undefined;
        staged = undefined;
        abandoning = false;
        message = "Retry abandoned · check the record before submitting again";
        return;
      }
      const refused = submitRefusal();
      if (refused !== undefined) {
        message = refused;
        return;
      }
      if (staged) void submit(staged);
      else if (choice !== undefined) {
        staged = stageChoice(task()!, choice, detail!.record!.options[choice]);
        navigateReader(0);
        message = "";
      } else if (form && !form.stale) {
        staged = review(form.draft, host.workingDirectory());
        navigateReader(0);
        message = "";
      }
      return;
    }
    if (staged) return;
    if (form) {
      const latest = task();
      if (form.stale && bound(data, "reset") && latest && accepts(form.draft.action, latest)
        && (latest.type_ !== "decision" || latest.resolution === form.draft.task?.resolution)) {
        adoptRevision(form.draft, latest);
        form = new Form(tui, theme, form.draft);
        message = "Revision updated · review your draft";
      } else {
        if (!form.stale) message = "";
        form.handleInput(data);
      }
      saveDraft();
    } else if (choice !== undefined) {
      const key = normalizeKey(data);
      if (key === KEYS.up || key === KEYS.left) choose(choice - 1);
      else if (key === KEYS.down || key === KEYS.right) choose(choice + 1);
      else if (key === KEYS.editOption) start("Write answer", choice);
      else if (key === KEYS.answer) start("Write answer");
      else if (key) choose(optionKeys.findIndex(id => KEYS[id] === key));
    }
  }

  function nextRoute(view: View): Page["route"] {
    return { ...page.route, view, pinned: undefined };
  }

  function openPinned(view: "Tasks" | "Files", item: Row) {
    const next = emptyPage({ ...page.route, view, pinned: { kind: "record", key: item.key, project: item.project } });
    next.list.rows = [item];
    next.expanded = true;
    open(next);
  }

  function inspectTask(item: Row) {
    openPinned("Tasks", { ...item, target: { kind: "task" } });
  }

  function openReaderLink({ project, id, title }: Pick<ReaderLink, "project" | "id" | "title">) {
    inspectTask({ project, id, title, key: JSON.stringify([project, id]), target: { kind: "task" },
      depth: 0, context: false, state: "", chip: EMPTY_CHIP, flow: undefined });
  }

  function supportsWrites() {
    const { view } = page.route;
    return view === "Needs you" || view === "Tasks" || view === "Decisions";
  }

  function opensTask(item: Row) {
    return page.expanded && !!item.id && item.target.kind !== "task";
  }

  function activateLink(link: ReaderLink | More) {
    if (link.kind === "more") loadMore(link.page, true, true);
    else openReaderLink(link);
  }

  function activate(item: Row) {
    const link = focusedLink();
    const file = focused()?.file;
    if (item.target.kind === "more") loadMore(item.target.page, true, false);
    else if (item.target.kind === "register") startRegister();
    else if (item.target.kind === "hit" && isFileHit(item.target.hit)) {
      const { artifact: name, taskId } = item.target.hit;
      openPinned("Files", row(item.project, taskId ?? "", "", name, { kind: "file", file: { name, taskId } }));
    } else if (page.route.view === "Projects") {
      addProjectTab(item.project);
      savePlace(page);
      pushHistory(page);
      show(restorePage(item.project, "Tasks"));
    } else if (!page.expanded) {
      page.preview = page.reader;
      page.expanded = true;
      page.reader = { scroll: 0 };
      if (item.target.kind === "event") readDetail();
    } else if (link) activateLink(link);
    else if (file) openPinned("Files", file);
    else if (opensTask(item)) inspectTask(item);
    // A loaded section that is no link has nothing to open.
    else if (page.reader.focusKey === undefined) back();
  }

  function openView(view: View) {
    const route = page.route;
    if (view === route.view && !route.pinned) return;
    savePlace(page);
    pushHistory(page);
    show(restorePage(route.project, view));
  }

  function pinCurrentProject() {
    const project = host.currentProject();
    if (project) session.projects = session.projects.filter(path => path !== project);
    return project;
  }

  function projectTabs() {
    return [undefined, ...(pinned ? [pinned] : []), ...session.projects];
  }

  function addProjectTab(path: string) {
    if (!projectTabs().includes(path)) session.projects.push(path);
  }

  function switchProject(project: string | undefined, { recordHistory = true } = {}) {
    if (project === page.route.project) return;
    const { view, query } = page.route;
    const kept = project === undefined && view === "Files" ? "Projects" : project !== undefined && view === "Projects" ? "Needs you" : view;
    if (recordHistory) {
      savePlace(page);
      pushHistory(page);
    }
    show(restorePage(project, kept, kept === "Search" ? query : undefined));
  }

  function selectSegment(index: number) {
    if (!routeSegments(page.route)?.select(index)) return;
    page.route.pinned = undefined;
    page.expanded = false;
    restart();
  }

  function canChoose() {
    const record = detail?.record;
    return page.expanded && record?.task.type_ === "decision" && record.task.resolution !== "answered"
      && canEdit(record.task) && record.options.length > 0 && writable() && !session.uncertain;
  }

  function ownerId(item: Row) {
    if (item.target.kind === "flow" && (page.expanded || page.route.view === "Flows")) return item.target.flow.budgetRoot;
    if (item.target.kind === "event" || item.target.kind === "file") return item.id || undefined;
    if (!page.expanded) return;
    const record = task();
    if (record?.type_ === "decision") return record.parent;
    if (record && detail?.flow?.budget && record.root.id !== record.id) return record.root.id;
  }

  // Menu-only entries have no key, so identify a command by key and label together.
  function sameCommand(item: Command, chosen: Pick<Command, "key" | "label" | "group">) {
    return item.group === "Inbox" ? chosen.group === item.group : item.key === chosen.key && item.label === chosen.label;
  }

  function openActions(diagnosis?: Skipped) {
    menu = { index: 0, items: [], target: current()?.key };
    if (diagnosis) menu.diagnosis = { detail: inboxDetail(diagnosis), reader: { scroll: 0 } };
    menu.items = actions();
  }

  function selectAction(index: number) {
    if (!menu) return;
    menu.index = clampIndex(index, menu.items.length);
    menu.missing = undefined;
  }

  function syncActions() {
    if (!menu) return;
    const sameTarget = menu.target === current()?.key;
    const remembered = sameTarget ? menu.missing : undefined;
    const chosen = remembered?.command ?? menu.items[menu.index];
    if (chosen.group === "Inbox") {
      const data = skipped();
      if (!data) { menu = undefined; return; }
      if (menu.diagnosis) menu.diagnosis.detail = inboxDetail(data);
    }
    menu.items = actions();
    const index = menu.items.findIndex(item => sameCommand(item, chosen));
    menu.index = index >= 0 ? index : clampIndex(menu.index, menu.items.length);
    menu.missing = index < 0 && sameTarget && (!online || reading() || unresolved())
      ? remembered ?? { command: { key: chosen.key, label: chosen.label, group: chosen.group }, refused: false }
      : undefined;
  }

  function actions() {
    const items: Command[] = [];
    function add(group: string, binding: Binding | undefined, label: string, run: () => void, display?: Hint | false) {
      const key = binding ? keyLabel(binding) : "";
      items.push({ group, binding, key, label, run, display });
    }
    const item = current();
    const route = page.route;
    const picker = route.view === "Projects";
    const data = skipped();
    if (data) add("Inbox", undefined, `${SKIPPED_INBOX} (${data.paths.length})`, () => openActions(data));
    if (listedProjects && offersWrites() && (picker || !registered.length)) add("Project", "register", "Register project…", startRegister);
    const link = focusedLink();
    const file = page.expanded && focused()?.file;
    const eventOrFile = item?.target.kind === "event" || item?.target.kind === "file";
    function addOwner() {
      const owner = item && ownerId(item);
      if (owner) add("Open", "owner", "Open " + owner, () => openReaderLink({ project: item.project, id: owner, title: owner }),
        !eventOrFile || (page.expanded && link) ? hint("owner", "open " + owner) : false);
    }
    const detailFirst = !page.expanded && eventOrFile;
    if (!detailFirst) addOwner();
    const more = item?.target.kind === "more" || link?.kind === "more";
    if (item && !(more && loadingPage()) && !(item.target.kind === "register" && !offersWrites()) && (!page.expanded || page.reader.focusKey === undefined || file || link || opensTask(item))) {
      const label = item.target.kind === "more" ? "Load more" : picker ? (item.target.kind === "register" ? REGISTER_ROW_TITLE : "Use project") : !page.expanded ? "Open detail"
        : file ? "Open file" : link ? "Open link" : opensTask(item) ? "Open task" : "Back to list";
      const action = more ? HINTS.more.label : page.expanded && !link && !file ? "open " + item.id : undefined;
      const display = !page.expanded || file || link || opensTask(item)
        ? hint(!page.expanded && isTree() && item.hasChildren ? "enter" : "open", action) : false;
      add("Open", "enter", label, () => activate(item), display);
    }
    if (detailFirst) addOwner();
    if (session.uncertain) add("Write", "review", "Review uncertain request", () => {
      staged = session.uncertain;
      message = "Uncertain result · retry identical request?";
    });
    if (!picker) {
      if (storedFile() && writable() && !session.uncertain) add("File", "status", "Save copy…", startSave, hint("save-copy"));
      if (supportsWrites() && writable() && !session.uncertain) {
        const record = task();
        if (record && canEdit(record)) {
          if (record.type_ !== "decision") {
            for (const [id, action] of edits) add("Task", id, actionLabel(action), () => start(action));
            if (accepts("Archive branch", record)) add("Task", "archive", "Archive branch", () => start("Archive branch"));
            add("Task", "move", "Move task…", () => openPicker({ kind: "parent", task: record }));
            add("Task", "link", "Link to another task", () => start("Link to another task"));
            if (detail!.record!.links.length > 0) add("Task", "unlink", "Remove a link…", () => openPicker({ kind: "links", task: record }));
            if (accepts("Append root log", record)) add("Task", "log", "Append root log", () => start("Append root log"));
          } else if (record.resolution === "answered") add("Decision", "reopen", "Reopen", () => start("Reopen"));
          else {
            if (canChoose()) items.push({ group: "Decision", key: HINTS.choose.key, label: "Choose option", run: () => choose(0) });
            add("Decision", "answer", "Write answer", () => start("Write answer"));
            add("Decision", "edit", actionLabel("Edit task"), () => start("Edit task"));
          }
        } else if (record && accepts("Restore branch", record)) add("Task", "reopen", "Restore branch", () => start("Restore branch"), hint("restore"));
        if (!route.project || !counts.tabs.unreadable.has(route.project)) add("Task", "new", "New task", () => start("New task"));
      }
      const segments = routeSegments(route);
      if (segments) for (const step of [1, -1]) {
        const index = cycle(segments.active, step, segments.items.length);
        add("Filter", step === 1 ? "segment" : "prevSegment", "Segment: " + segments.items[index].label, () => selectSegment(index));
      }
      if (!page.expanded) {
        const sheet = FILTER_SHEETS[route.view];
        if (sheet) {
          add("Filter", "filter", sheet.heading, openFilters);
          if (route.view === "Timeline") add("Filter", "logs", "Toggle logs", () => {
            session.filterDrafts.delete(filterKey());
            toggleLogs(route);
            restart();
          });
          // A kept draft is cleared too, also over a view without an applied filter.
          if (sheet.resettable(route) || session.filterDrafts.has(filterKey())) {
            add("Filter", "clear", "Clear filters", () => {
              session.filterDrafts.delete(filterKey());
              if (!sheet.resettable(route)) return;
              sheet.clear(route);
              restart();
            });
          }
        }
        if (route.project && route.project !== pinned) {
          const closed = route.project;
          const tabs = projectTabs();
          add("View", "closeTab", "Close project tab", () => {
            session.projects.splice(session.projects.indexOf(closed), 1);
            forgetProject(closed);
            switchProject(tabs[tabs.indexOf(closed) - 1], { recordHistory: false });
            collapseHistory();
          });
        }
      }
      add("View", "projects", "Open project", () => openView("Projects"));
      const project = route.project ?? item?.project;
      if (route.view !== "Files" && project) {
        const task = page.expanded ? item?.id : undefined;
        add("View", undefined, task ? "Task files" : "Project files", () => {
          if (route.project && !task) return openView("Files");
          open(emptyPage({ ...route, view: "Files", pinned: { kind: "files", project, task } }));
        });
      }
    }
    add("View", "commands", "Commands", openPalette);
    add("View", "search", "Search", openSearch);
    const next = pageAction();
    if (next) {
      const target = page.expanded ? focusedLink() : item?.target;
      add(page.expanded ? "Reader" : "List", "more", "Load more",
        () => loadMore(next.key, target?.kind === "more", page.expanded));
    }
    const tabs = projectTabs();
    const tab = activeTab(page, detail);
    if (tab) {
      const available = detail!.tabs!;
      const active = available.indexOf(tab);
      add("Reader", "tab", "Next task tab", () => switchTab(cycle(active, 1, available.length)));
      add("Reader", "prevTab", "Previous task tab", () => switchTab(cycle(active, -1, available.length)));
    } else if (tabs.length > 1 && !taskTabsOwnKey(page, detail, reading())) {
      const active = tabs.indexOf(route.project);
      add("View", "tab", "Next project", () => switchProject(tabs[cycle(active, 1, tabs.length)]));
      add("View", "prevTab", "Previous project", () => switchProject(tabs[cycle(active, -1, tabs.length)]));
    }
    if (canShowDetails()) {
      const label = session.detailsVisible ? "Hide details" : "Show details";
      add("View", "details", label, toggleDetails, { ...hint("details", label.toLowerCase()), short: "details" });
    }
    add("View", "refresh", "Refresh", refresh);
    if (page.expanded || hasHistory()) add("View", "back", "Back", back);
    return items;
  }

  function navigate(data: string) {
    let key = normalizeKey(data);
    if (key === KEYS.first) key = KEYS.home;
    if (key === KEYS.last) key = KEYS.end;
    const selection = current();
    if (menu || page.route.view === "Projects") {
      if (key === KEYS.left) key = KEYS.back;
      if (key === KEYS.right) key = KEYS.enter;
    } else if (page.expanded) {
      if (key === KEYS.prevLink || key === KEYS.nextLink) {
        const sections = visibleDetail()?.sections ?? [];
        const focused = focusedSection(page.reader, visibleDetail());
        const step = key === KEYS.nextLink ? 1 : -1;
        let index = focused ? sections.indexOf(focused) : step === 1 ? -1 : 0;
        for (let i = 0; i < sections.length; i++) {
          index = cycle(index, step, sections.length);
          if (sections[index].open || (entries() && sections[index].key)) {
            navigateReader({ focusKey: sections[index].key });
            break;
          }
        }
        return;
      }
      if (key === KEYS.left) key = KEYS.back;
      if (key === KEYS.right) {
        if (!selection || (!focusedLink() && !focused()?.file && !opensTask(selection))) return;
        key = KEYS.enter;
      }
    } else if (key === KEYS.left || key === KEYS.right) {
      if (key === KEYS.right && !selection) return;
      if (selection && isTree() && stepTree(key)) return;
      if (key === KEYS.left && !hasHistory()) return;
      key = key === KEYS.left ? KEYS.back : KEYS.enter;
    }
    const option = optionKeys.findIndex(id => KEYS[id] === key);
    if (option >= 0 && !menu) {
      if (canChoose() && option < detail!.record!.options.length) choose(option);
      else {
        const view = viewTabs(page.route.project)[option];
        if (view) openView(view);
      }
      return;
    }
    if (key === KEYS.commands || key === KEYS.commandsAlt) {
      openPalette();
      return;
    }
    if (key === KEYS.keys) {
      menu = undefined;
      keysHelp = { scroll: 0 };
      return;
    }
    if (key === KEYS.actionsAlt || key === KEYS.actions) {
      if (menu) menu = undefined;
      else openActions();
      return;
    }
    if (key === KEYS.back) {
      if (menu) menu = undefined;
      else back();
      return;
    }
    const delta = key === KEYS.up || key === KEYS.upAlt ? -1 : key === KEYS.down || key === KEYS.downAlt ? 1 : 0;
    if (delta || key === KEYS.home || key === KEYS.end) {
      const index = (position: number, count: number) => key === KEYS.home ? 0 : key === KEYS.end ? count - 1 : position + delta;
      if (menu) selectAction(index(menu.index, menu.items.length));
      else if (entries()) {
        const items = visibleDetail()?.sections.filter(s => s.key !== undefined) ?? [];
        const { scroll } = page.reader;
        if (delta && viewport && viewport.start !== undefined && viewport.end !== undefined &&
          (delta > 0 ? viewport.end > scroll + viewport.room : viewport.start < scroll)) {
          navigateReader(scroll + delta);
        } else if (items.length) {
          const next = clampIndex(index(page.reader.index ?? 0, items.length), items.length);
          navigateReader({ focusKey: items[next].key, reveal: delta < 0 || key === KEYS.end ? "end" : undefined });
        }
      } else if (page.expanded || (!current() && page.list.unreadable?.length)) navigateReader(index(page.reader.scroll, Number.MAX_SAFE_INTEGER));
      else move(index(page.index, page.list.rows.length) - page.index);
      return;
    }
    if (menu && menu.target !== current()?.key) {
      menu = undefined;
      message = "Selection changed · review actions again";
      return;
    }
    if (menu?.missing && key === KEYS.enter) {
      menu.missing.refused = true;
      return;
    }
    const named = key === KEYS.projectsAlt ? KEYS.projects : key;
    const action = menu && key === KEYS.enter ? menu.items[menu.index]
      : actions().find(item => item.binding && KEYS[item.binding] === named);
    if (action) {
      menu = undefined;
      action.run();
    }
  }

  function footer(active: ReturnType<typeof layer>, painting: boolean): Hint[] {
    const close = hint("close-pi");
    const back = hint("back-bksp");
    const leave = hint("leave-f2");
    const move = hint("move");
    const keys = hint("keys");
    const submit = (label: string) => hint("submit", label);
    const enter = (label: string) => hint("enter", label);
    const next = hint("next-field");
    const change = hint("change");
    if (submission.write) return [close];
    if (active.kind === "keys") return [{ ...move, label: "scroll" }, back, close];
    if (menu?.diagnosis) return [{ ...move, label: "scroll" }, back, close];
    if (pickers.current?.diagnosis) return [{ ...move, label: "scroll" }, hint("refresh", "retry"), back, close];
    if (pickers.current) {
      const continuation = paletteMatches(pickers.current)[pickers.current.index]?.more;
      if (continuation && loadingPage()) return [move, leave, close];
      const label = continuation ? HINTS.more.label : pickers.current.picker.kind === "commands" ? "run" : "review";
      const more: Hint[] = pageAction() ? [hint("more")] : [];
      return [enter(label), move, ...more, leave, close];
    }
    if (active.kind === "menu") return [hint("open", "choose"), move, back, keys, close];
    if (active.kind === "search") return [enter("search"), leave, close];
    if (active.kind === "filters") {
      const field = active.editor.field;
      const result: Hint[] = [submit("apply"), hint("reset"), next];
      if (field.multiple) result.push({ ...change, label: "value" }, hint("toggle"), hint("clear-one"));
      else if (field.choices) result.push(change);
      return [...result, leave, close];
    }
    if (abandoning) return [submit("abandon"), { ...back, label: "cancel" }, close];
    if (staged && staged === session.uncertain) return [submit("retry"), hint("abandon"), { ...back, label: "cancel" }, close];
    if (active.kind === "review") return [submit("confirm"), back, close];
    if (active.kind === "form") {
      const editor = active.editor;
      const result: Hint[] = [editor.stale ? hint("adopt") : submit("review")];
      if (editor.multiple) result.push(next);
      if (editor.multiline) result.push(hint("newline"));
      if (editor.field.choices) result.push(change);
      return [...result, leave, close];
    }
    if (active.kind === "choice") return [submit("review"), hint("answer"), hint("edit-option"),
      move, hint("bksp", "cancel"), close];

    const commands = actions();
    const kind = current()?.target.kind;
    const { view } = page.route;
    let displayed: Pick<Command, "binding" | "display">[] = commands;
    if (painting && kind && offersWrites() && !listRead.hasFailure && !readerRead.hasFailure && active.kind === "list") {
      // Hold only write hints while the next record loads. List actions always follow the current page.
      const details = canShowDetails();
      if (!reading()) {
        const writes = commands.filter(item => ["Task", "Decision", "Write", "Project"].includes(item.group))
          .map(({ binding, display }) => ({ binding, display }));
        settled = { view, kind, details, writes };
      } else if (readerRead.running && !loadingPage() && settled?.view === view && settled.kind === kind && settled.details === details) {
        displayed = [...settled.writes, ...commands];
      }
    }
    const { has, get } = activeHints(displayed);
    const result: Hint[] = [];
    function add(id: Hint["id"]) {
      const display = get(id);
      if (display) result.push(display);
    }
    const item = current();
    const picker = view === "Projects";
    const tree = item && !page.expanded && isTree();
    const branch = tree && item.hasChildren;
    const parent = tree && parentIndex(page.list.rows, page.index) >= 0;
    if (listedProjects && !registered.length && has("register")) return [hint("register-here"), hint("refresh"), keys, close];
    add("open");
    add("more");
    if (canChoose()) result.push(hint("choose"));
    add("answer");
    add(picker ? "register" : "reopen");
    add("review");
    if (branch && !matchesOnly(page.route.filters)) result.push(item.folded ? hint("fold") : { id: "fold", input: inputFor("left") });
    else if (parent) result.push(hint("parent"));
    if (entries()) result.push(move);
    if (page.expanded && readerLinks(visibleDetail()).length) {
      result.push(hint("next-link"), hint("prev-link"));
    }
    add("status");
    add("owner");
    const taskActions = has("edit") || has("review") || get("reopen")?.id === "reopen";
    if (taskActions || skipped()) result.push(hint("actions"));
    add("filter");
    if (view === "Timeline") add("logs");
    add("clear");
    add("edit");
    add("note");
    if (view === "Tasks" && !page.expanded && page.route.project) add("new");
    add("projects");
    add("close-tab");
    if (!page.expanded || page.route.pinned?.kind === "record") add("segment");
    if (picker) result.push(move);
    if (page.expanded) result.push(hint("scroll"));
    if (item) add("details");
    add("search");
    add("commands");
    add("refresh");
    if (has("back")) result.push(tree && (parent || branch || matchesOnly(page.route.filters)) ? hint("bksp") : back);
    return [...result, keys, close];
  }

  function handleInput(data: string) {
    registration?.abort();
    if (disposed) return;
    const pasting = [form, filters, search, pickers.current?.input].find(editor => editor?.pasting);
    if (pasting) {
      if (pickers.current) paletteInput(data);
      else pasting.handleInput(data);
      redraw();
      return;
    }
    if (bound(data, "close")) return host.done();
    if (bound(data, "maximize")) return host.toggleSize();
    if (submission.write || invalidated || !fits(lastWidth, Math.min(lastHeight, tui.terminal.rows))) return;
    try {
      resumeNotice = "";
      const active = layer();
      if (active.kind === "search" || active.kind === "filters") message = "";
      if (active.kind === "keys") {
        const { help } = active;
        const key = normalizeKey(data);
        const step = Math.max(1, lastHeight - 8);
        if (key === KEYS.keys || key === KEYS.back || key === KEYS.left) keysHelp = undefined;
        else if (key === KEYS.first || key === KEYS.home) help.scroll = 0;
        else if (key === KEYS.last || key === KEYS.end) help.scroll = Number.MAX_SAFE_INTEGER;
        else if (key === KEYS.downAlt || key === KEYS.down) help.scroll++;
        else if (key === KEYS.upAlt || key === KEYS.up) help.scroll--;
        else if (key === KEYS.pageUp) help.scroll -= step;
        else if (key === KEYS.pageDown) help.scroll += step;
      } else if (active.kind === "search") {
        if (isLeave(data)) {
          session.searchDrafts.delete(searchKey());
          search = undefined;
        } else if (bound(data, "enter")) {
          session.searchDrafts.delete(searchKey());
          const query = active.editor.getValue().trim();
          search = undefined;
          if (query) open(emptyPage({ ...nextRoute("Search"), query }));
        } else active.editor.handleInput(data);
      } else if (pickers.current) paletteInput(data);
      else if (menu?.diagnosis) {
        const key = normalizeKey(data);
        if (key === KEYS.back || key === KEYS.left) menu.diagnosis = undefined;
        else scrollDiagnosis(menu.diagnosis.reader, key);
      } else if (active.kind === "filters") {
        const { editor } = active;
        const sheet = FILTER_SHEETS[page.route.view]!;
        if (isLeave(data)) {
          session.filterDrafts.delete(filterKey());
          filters = undefined;
        } else if (bound(data, "reset")) {
          sheet.reset(editor.draft);
          editor.syncEditors();
        } else if (bound(data, "submit")) {
          const next = { ...page.route };
          sheet.apply(next, editor.draft);
          session.filterDrafts.delete(filterKey());
          filters = undefined;
          if (next.project && next.project !== page.route.project) {
            addProjectTab(next.project);
            open(emptyPage(next));
          } else {
            page.route = next;
            restart();
          }
        } else editor.handleInput(data);
      } else if (bound(data, "pageUp") || bound(data, "pageDown")) {
        const direction = bound(data, "pageUp") ? -1 : 1;
        if (menu) selectAction(menu.index + direction * PAGE_STEP);
        else if (active.kind === "list") move(direction * PAGE_STEP);
        else {
          const lines = Math.max(1, Math.floor(lastHeight / PAGE_SCROLL_DIVISOR));
          navigateReader(page.reader.scroll + direction * Math.min(lines, viewport?.room ?? lines));
        }
      } else if (active.kind === "review" || active.kind === "form" || active.kind === "choice") editInput(data);
      else navigate(data);
    } catch (error) {
      message = describe(error);
    }
    redraw();
  }

  function click(target: Target) {
    registration?.abort();
    if (target.kind === "refresh" || target.kind === "more") return handleInput(inputFor(target.kind));
    if (target.kind === "hint") {
      const hint = hints[target.index];
      if (reading() && !footer(layer(), false).some(item => item.id === hint.id && item.input === hint.input && item.label === hint.label)) return;
      return handleInput(hint.input);
    }
    if (target.kind === "maximize") return host.toggleSize();
    if (submission.write) return;
    if (target.kind === "projects") openView("Projects");
    if (target.kind === "segment") selectSegment(target.index);
    if (target.kind === "scope") switchProject(projectTabs()[target.index]);
    if (target.kind === "menu" && pickers.current) {
      moveChoice(pickers.current, target.index);
      return handleInput(inputFor("enter"));
    }
    if (target.kind === "menu" && menu) {
      selectAction(target.index);
      return handleInput(inputFor("enter"));
    }
    if (target.kind === "choice") {
      if (!page.expanded && choice === undefined) return handleInput(inputFor("enter"));
      if (choice !== undefined || canChoose()) choose(target.index);
    }
    if (target.kind === "inspector") switchTab(target.index);
    if (target.kind === "entry") {
      const entry = visibleDetail()!.sections[target.index];
      if (entry.file && entry.key === page.reader.focusKey) openPinned("Files", entry.file);
      else if (entry.key !== page.reader.focusKey) navigateReader({ focusKey: entry.key, reveal: "keep" });
    }
    if (target.kind === "link") activateLink(readerLinks(visibleDetail())[target.index]);
    if (target.kind === "tab") openView(viewTabs(page.route.project)[target.index]);
    if (target.kind === "field" && filters) filters.activateField(target.index);
    if (target.kind === "toggle") {
      move(target.index - page.index);
      toggleFold();
    }
    if (target.kind === "row") {
      const row = page.list.rows[target.index];
      if (row.target.kind === "more") {
        loadMore(row.target.page, true, false);
        return redraw();
      }
      if (target.index === page.index) return handleInput(inputFor("enter"));
      move(target.index - page.index);
    }
    redraw();
  }

  function wheel(target: Target, delta: number) {
    registration?.abort();
    if (submission.write) return;
    const active = layer();
    if (active.kind === "keys") {
      active.help.scroll += delta;
      return redraw();
    }
    if (active.kind === "menu" || active.kind === "choice") return handleInput(delta > 0 ? inputFor("down") : inputFor("up"));
    if (active.kind === "filters" && target.kind === "field") return handleInput(delta > 0 ? inputFor("down") : inputFor("up"));
    if (active.kind === "list" && (target.kind === "row" || target.kind === "toggle" || target.kind === "list")) move(Math.sign(delta));
    else if (target.kind === "reader" || target.kind === "entry" || target.kind === "choice" || target.kind === "link") navigateReader(page.reader.scroll + delta);
    redraw();
  }

  // The frame clock runs only while a mounted view shows a state that moves.
  let frame = 0;
  let stopClock: (() => void) | undefined;
  const moves = () => page.list.rows.some(row => (row.flow !== undefined && FLOW_MOTIONS[row.flow] !== undefined) || row.chip.motion !== undefined)
    || !!detail?.sections.some(section => section.chip?.motion);
  function syncClock(visible: boolean) {
    const wanted = host.animate && visible && !disposed && moves();
    if (wanted && !stopClock) {
      stopClock = host.clock.every(() => {
        frame++;
        tui.requestRender();
      }, ANIMATION_INTERVAL_MS);
    } else if (!wanted && stopClock) {
      stopClock();
      stopClock = undefined;
    }
  }

  function view(presentation: Presentation) {
    let mounted = true;
    let allocated: number | undefined;
    function invalidate() {
      invalidated = true;
      clearHits();
    }
    invalidate();
    const height = () => {
      const room = tui.terminal.rows - 4;
      return presentation === "inline" ? Math.min(room, Math.max(14, Math.floor(tui.terminal.rows / 2))) : room;
    };
    function paint(width: number, rows: number) {
      if (!mounted || disposed) return [];
      if (lastWidth !== width || lastHeight !== rows) {
        lastWidth = width;
        lastHeight = rows;
        syncPaletteLayout();
        syncActions();
        pressed = undefined;
        restoreReaderWindow("resize");
      }
      invalidated = false;
      const active = layer();
      hints = footer(active, true);
      syncClock(true);
      const drawn = render({ now: new Date(),
        frame: host.animate ? frame : undefined, presentation, detailsVisible: session.detailsVisible, pinnedProject: pinned, projects: projectTabs(), registered, ...counts.tabs, detail, form, filters, choice, review: staged, online, busy: (online && unresolved()) || readerRead.running || (listRead.running && head !== "follow"), loading: listRead.loading, readerLoading: readerRead.loading,
        menu: pickers.current ? paletteMenu() : menu, search, ...listChrome(),
        keysHelp, footer: hints, recordHints: recordHints(hints) }, theme, width, rows);
      hits = drawn.hits;
      const { list, reader, menuTop, keysScroll } = drawn.placement;
      if (list) {
        page.top = list.top;
        page.line = list.line;
        page.heldLine = undefined;
      }
      // A failed or interrupted first read leaves the saved window for the next detail reply.
      const diagnosis = pickers.current?.diagnosis ?? menu?.diagnosis;
      if (reader && diagnosis) diagnosis.reader.scroll = reader.scroll;
      else if (reader && (detail || staged || page.list.unreadable?.length)) {
        const { viewport: window, ...position } = reader;
        viewport = window;
        Object.assign(page.reader, position, { restoreTop: undefined, revealFocus: false });
      }
      pickers.place(menuTop);
      if (keysHelp && keysScroll !== undefined) keysHelp.scroll = keysScroll;
      return drawn.lines;
    }

    return new class extends ScrollView {
      readonly capturesViewportInput = true;
      handleInput(data: string) {
        if (mounted) handleInput(data);
      }
      handleMouse(event: TuiMouseEvent): ReturnType<ScrollView["handleMouse"]> {
        if (!mounted || disposed) return;
        const { x, y, screenX, screenY, width, height } = event;
        const index = hitIndex(hits, x, y);
        const hit = hits[index];
        if (event.type === "wheel" && event.wheelDelta) {
          // A hint in the details scrolls them as the text around it does.
          const under = hits.filter(({ target }) => target.kind !== "hint");
          const scrolled = under[hitIndex(under, x, y)];
          if (scrolled) wheel(scrolled.target, event.wheelDelta);
        } else if (event.type === "press" && event.button === "left") pressed = index;
        else if (event.type === "release" && event.button === "left") {
          const valid = hit && index === pressed;
          pressed = undefined;
          if (valid) click(hit.target);
        } else if (event.type !== "click" || event.button !== "left") {
          // The release has already acted, so the click the host sends after it does nothing.
          if (event.type === "drag" && index !== pressed) pressed = undefined;
          return;
        }
        return { handled: true, render: false, focus: event.type === "press",
          target: { component: this, originX: screenX - x, originY: screenY - y, width, height } };
      }
      invalidate() {
        if (mounted) invalidate();
      }
      dispose() {
        mounted = false;
        syncClock(false);
        invalidate();
      }
      render(width: number) {
        // Pi measures the natural height again after resize, before allocating its children.
        const rows = height();
        return allocated === undefined ? paint(width, rows) : Array<string>(Math.max(0, rows)).fill("");
      }
      updateLayout(contentHeight: number, rows: number, requestRender: () => void) {
        super.updateLayout(contentHeight, rows, requestRender);
        const prior = allocated ?? height();
        allocated = rows;
        // The viewport callback reuses cached component output. A new height changes the content.
        if (mounted && prior !== rows) {
          invalidate();
          tui.requestRender();
        }
      }
    }({ render: width => paint(width, allocated ?? height()), invalidate() {} }, { scrollbar: "hidden", overscroll: "contain" });
  }

  inbox.select(host.currentProject());
  refresh();
  return {
    view,
    setOnline(value: boolean) {
      if (online === value) return;
      syncPaletteCommands(() => { online = value; });
      if (value) {
        if (message === OFFLINE_SAVE) message = "";
        pin();
        changed("reconnect");
        if (!reading() && current()?.target.kind === "event") readDetail();
      } else {
        if (head === "follow") leaveHead();
        registration?.abort();
        listRead.goOffline();
        readerRead.goOffline();
        choices.goOffline();
        settled = undefined;
        stopCounting();
      }
      redraw();
    },
    // Returns whether reads were waiting for this.
    setProjectResolved(value: boolean) {
      if (disposed) return false;
      if (value) inbox.select(host.currentProject());
      if (resolved === value) return false;
      syncPaletteCommands(() => { resolved = value; });
      if (value) {
        pin();
        listGate.open();
        if (!listRead.running) detailGate.open();
      }
      redraw();
      return value;
    },
    refresh() {
      if (disposed) return;
      inbox.select(host.currentProject());
      changed("live");
    },
    dispose() {
      if (disposed) return;
      disposed = true;
      inbox.select(undefined);
      registration?.abort();
      saveInputs();
      syncClock(false);
      saveDraft();
      listRead.cancel();
      readerRead.cancel();
      stopCounting();
      submission.write?.abort();
    },
  };
}
