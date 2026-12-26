import type { KeybindingsManager, Theme } from "@earendil-works/pi-coding-agent";
import { Input, Key, matchesKey, parseKey, ScrollView, type TuiMouseEvent, type TUI } from "@earendil-works/pi-tui";
import { input, ProjectService, READ_RETRY_MS, Refusal, transient, type Clients } from "ori-api";
import { browse, inspect, REGISTER_ROW_TITLE, UNREADABLE_TAB, moveTargets, projectName, scopeProject, viewLabel, tabAttention, unreadableProjects, workspaceAttention, initialRoute, NO_TASK_FILTERS, viewTabs, type Detail, type ReaderLink, type Route, type Row, type View } from "./browse.js";
import { accepts, adoptRevision, canEdit, draftKey, previousDraft, moveDraft, registerDraft, saveCopyDraft, review, stageChoice, startDraft, type Action, type Draft, type Submission, type WorkbenchSession } from "./edit.js";
import { FilterForm, Form } from "./form.js";
import { FILTER_SHEETS } from "./filters.js";
import { join } from "node:path";
import { describe } from "./ledger.js";
import { registrationDefault } from "./register.js";
import { clampIndex, cycle, EMPTY_CHIP, FLOW_MOTIONS, DECISION_SEGMENTS, FLOW_SEGMENTS, TASK_SEGMENTS, editable, nextSegment, previousSegment, revisionLabel, shortestSuffixes } from "./vocabulary.js";
import { fits, render, type ActionHint, type Page, type Hit, type Target, type Presentation } from "./render.js";

export { createWorkbenchSession, type WorkbenchSession } from "./edit.js";

export interface WorkbenchOptions {
  client(signal: AbortSignal): Clients;
  currentProject(): string | undefined;
  // The change stream's latest project paths, read without a request.
  registeredProjects(): readonly string[];
  workingDirectory(): string;
  tui: TUI;
  theme: Theme;
  keybindings: KeybindingsManager;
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

function emptyPage(route: Route): Page {
  return { route, list: { rows: [], warnings: [] }, index: 0, scroll: 0, expanded: false };
}

const edits: readonly (readonly [string, Action])[] = [
  ["e", "Edit task"], ["s", "Change status"], ["c", "Add note"], ["n", "New child"], ["", "New decision"],
];

type Read = "list" | "follow" | "detail" | "older";
type Command = ActionHint & { run(): void };

type PlaceRoute = Pick<Route, "tasks" | "decisions" | "flows" | "filters" | "timeline" | "search" | "query">;
type SavedPlace = Pick<Page, "selectedKey" | "index" | "scroll" | "listScroll" | "expanded"> & { route: PlaceRoute };

const MAX_HISTORY = 50;
const placeKey = (project: string | undefined, view: View) => JSON.stringify([project ?? "", view]);

function placeRoute({ tasks, decisions, flows, filters, timeline, search, query }: PlaceRoute): PlaceRoute {
  return { tasks, decisions, flows, filters: { ...filters, tags: filters.tags.slice() }, timeline: { ...timeline, groups: timeline.groups?.slice() },
    search: { ...search, type: search.type.slice(), status: search.status.slice(), field: search.field.slice(), tags: search.tags.slice() }, query };
}

const unlisted = (project: string | undefined, listed: readonly string[]) => !!project && !listed.includes(project);

function onUnlisted({ route, pinned }: Page, listed: readonly string[]) {
  return unlisted(route.project, listed) || unlisted(route.fileProject, listed) || unlisted(pinned?.project, listed);
}

function samePlace(a: Page, b: Page) {
  return JSON.stringify(a.route) === JSON.stringify(b.route) && a.expanded === b.expanded && !!a.pinned === !!b.pinned;
}

const PALETTE_TASKS = 30;
const PAGE_SCROLL_DIVISOR = 3;
const UNREADABLE_CODES = ["unregistered_project", "project_unavailable"];
const DRAFT_RESTORED = "Draft restored";
const CHANGED_ELSEWHERE = "Changed elsewhere · draft kept";
const PROJECT_REMOVED = "Project removed from Ori";
const DELIVERY_UNCERTAIN = "Delivery uncertain · check before retrying";

// The bytes a terminal sends for the keys a footer hint or a mouse action stands for.
const INPUT = {
  enter: "\r", ctrlS: "\x13", ctrlR: "\x12", backspace: "\x7f", f1: "\x1bOP", f2: "\x1bOQ",
  up: "\x1b[A", down: "\x1b[B", pageUp: "\x1b[5~", pageDown: "\x1b[6~", tab: "\t", escape: "\x1b",
} as const;

export function createWorkbench(host: WorkbenchOptions) {
  const { session, tui, theme } = host;
  const history: Page[] = [];
  const places = new Map<string, SavedPlace>();
  let pinned = pinCurrentProject();
  let initialized = host.online;
  let page = emptyPage(initialRoute(pinned));
  let online = host.online;
  let disposed = false;
  let read: { controller: AbortController; kind: Read } | undefined;
  let retry: NodeJS.Timeout | undefined;
  let write: AbortController | undefined;
  let detail: Detail | undefined;
  let form: Form | undefined;
  let choice: number | undefined;
  let filters: FilterForm | undefined;
  let search: Input | undefined;
  let palette: { input: Input; tasks: Command[]; index: number } | undefined;
  let staged: Submission | undefined;
  let abandoning = false;
  let message = "";
  let stale = false;
  let menu: { index: number; items: Command[]; target?: string } | undefined;
  let lastWidth = 0;
  let lastHeight = 0;
  let invalidated = true;

  const current = () => page.list.rows[page.index];
  const task = () => detail?.record?.task;
  const readerLinks = () => detail?.sections.flatMap(section => section.open ? [section.open] : []) ?? [];
  let hits: Hit[] = [];
  let hints: Hint[] = [];
  let pressed: number | undefined;
  function clearHits() {
    hits = [];
    pressed = undefined;
  }
  const redraw = () => {
    clearHits();
    if (!disposed) tui.requestRender();
  };
  const saveDraft = () => {
    if (form?.draft.dirty) session.drafts.set(draftKey(form.draft), form.draft);
  };

  function reconcile(next: Detail | undefined) {
    const prior = task();
    detail = next;
    if (page.readerLink !== undefined && page.readerLink >= readerLinks().length) page.readerLink = undefined;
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

  function stopReading() {
    clearTimeout(retry);
    if (read?.kind === "follow") page.newActivity = true;
    read?.controller.abort();
    read = undefined;
  }

  function following() {
    return !page.list.older && !page.expanded && !page.index && !page.scroll && !menu && !filters && !search;
  }

  let registered: string[] = [];
  let attention: Record<string, string> = {};
  let unreadable: ReadonlySet<string> = new Set();

  // The badge's read covers the working project, or every project when there is none; only other opened tabs need a read of their own.
  function attentionCounts(client: Clients) {
    const scope = host.currentProject();
    const own = host.workspaceAttention();
    const others = scope !== undefined && projectTabs().some(path => path !== undefined && path !== scope);
    return (others ? workspaceAttention(client) : own).then(read => ({ marks: tabAttention(read), unreadable: unreadableProjects(read) }));
  }

  async function load(kind: Read, attempt: number) {
    if (!online || disposed || write) return;
    stopReading();
    if (stale) message = "";
    const controller = new AbortController();
    const { signal } = controller;
    read = { controller, kind };
    const client = host.client(signal);
    const prior = current();
    const targetKey = prior?.key ?? page.selectedKey;
    const timeline = page.route.view === "Timeline";
    const firstPage = timeline && kind === "list";
    if (timeline && (kind === "list" || kind === "follow")) page.newActivity = false;
    redraw();
    try {
      if (kind !== "detail") {
        const projects = await client.projects.projectListJson(input(ProjectService.methods.projectlist.In, {}));
        if (signal.aborted || leaveRemoved(projects.projects)) return;
        registered = projects.projects;
      }
      if (kind !== "detail" && !page.pinned) {
        const cursor = kind === "older" ? page.list.nextCursor : undefined;
        const shared = page.route.project === host.currentProject() ? host.workspaceAttention : undefined;
        const [result, tabs] = await Promise.all([browse(client, page.route, cursor, shared), attentionCounts(client)]);
        if (signal.aborted) return;
        attention = tabs.marks;
        unreadable = tabs.unreadable;
        if (kind === "follow" && !following()) {
          page.newActivity = true;
          return;
        }
        const jumpNewest = timeline && (kind === "list" || kind === "follow") && !page.selectedKey;
        let index = jumpNewest ? 0 : result.rows.findIndex(item => item.key === targetKey);
        if (cursor) {
          index = result.rows.length ? page.list.rows.length : page.index;
          result.rows = page.list.rows.concat(result.rows);
          result.warnings = [...new Set([...page.list.warnings, ...result.warnings])];
        }
        if (page.route.view === "Projects" && !targetKey) {
          index = result.rows.findIndex(item => item.target.kind === "project" && item.project === page.route.project);
        }
        if (index < 0 && prior && (form?.draft.task || choice !== undefined)) {
          result.rows.unshift(prior);
          index = 0;
        }
        page.index = index >= 0 ? index : clampIndex(page.index, result.rows.length);
        page.list = result;
        if (current()?.key !== targetKey) {
          detail = undefined;
          page.readerLink = undefined;
          page.scroll = 0;
        }
        page.selectedKey = undefined;
        redraw();
      }
      kind = "detail";
      read.kind = kind;
      const item = current();
      const next = item && await inspect(client, item, page.expanded);
      if (signal.aborted) return;
      reconcile(next);
      stale = false;
    } catch (error) {
      if (signal.aborted) return;
      if (kind === "older" && error instanceof Refusal && error.failure.code === "cursor_stale") {
        message = "Timeline changed · restarting from newest";
        return load("list", 0);
      }
      stale = true;
      message = describe(error);
      if (kind !== "detail" && page.route.view === "Search") {
        page.list = { rows: [], warnings: [], failed: true };
      } else if (kind !== "detail" && !page.list.rows.length) {
        const broken = page.route.project;
        const refused = broken !== undefined && error instanceof Refusal && UNREADABLE_CODES.includes(error.failure.code);
        const headline = refused ? projectName(broken) + " could not be read" : viewLabel(page.route.view, broken) + " could not be loaded";
        page.list = { rows: [], warnings: [], unreadable: [{ headline, message }] };
        if (refused) {
          attention = { ...attention, [broken]: UNREADABLE_TAB };
          unreadable = new Set([...unreadable, broken]);
        }
        message = "";
      }
      if (transient(error) && attempt < READ_RETRY_MS.length) {
        retry = setTimeout(() => void load(kind, attempt + 1), READ_RETRY_MS[attempt]);
      }
    } finally {
      if (read?.controller === controller) {
        read = undefined;
        redraw();
        if (!stale && firstPage && page.newActivity && following()) void load("follow", 0);
      }
    }
  }

  function refresh() {
    if (page.route.view === "Timeline") {
      page.expanded = false;
      page.selectedKey = undefined;
    }
    void load("list", 0);
  }

  function changed() {
    for (const prior of history) if (prior.route.view === "Timeline") prior.newActivity = true;
    // The stream can lag a registration made here, so it only prompts the read that decides what was removed.
    if (page.route.view !== "Timeline" || onUnlisted(page, host.registeredProjects())) return refresh();
    if (read || page.newActivity || !following()) {
      page.newActivity = true;
      redraw();
    } else void load("follow", 0);
  }

  function show(next: Page) {
    stopReading();
    page = next;
    detail = undefined;
    message = "";
    if (page.route.view === "Timeline" && page.list.rows.length) void load("detail", 0);
    else void load("list", 0);
  }

  function savePlace(p: Page) {
    if (p.pinned) return;
    places.set(placeKey(p.route.project, p.route.view), {
      selectedKey: p.list.rows[p.index]?.key ?? p.selectedKey, index: p.index, scroll: p.scroll,
      listScroll: p.listScroll, expanded: p.expanded, route: placeRoute(p.route),
    });
  }

  function restorePage(project: string | undefined, view: View, fallbackQuery?: string) {
    const saved = places.get(placeKey(project, view));
    const route = { ...initialRoute(project), view, ...(saved ? placeRoute(saved.route) : {}) };
    if (view === "Search" && !route.query && fallbackQuery) route.query = fallbackQuery;
    const restored = emptyPage(route);
    if (!saved) return restored;
    const { selectedKey, index, scroll, listScroll, expanded } = saved;
    return { ...restored, selectedKey, index, scroll, listScroll, expanded };
  }

  function pushHistory(prior: Page) {
    const last = history.at(-1);
    if (last && samePlace(last, prior)) return;
    history.push(prior);
    while (history.length > MAX_HISTORY) history.shift();
  }

  function open(next: Page) {
    savePlace(page);
    pushHistory(page);
    show(next);
  }

  function back() {
    if (page.expanded && !page.pinned) {
      page.expanded = false;
      page.readerLink = undefined;
      page.scroll = page.listScroll ?? 0;
      if (current()?.target.kind === "event") {
        message = "";
        void load("detail", 0);
      }
      return;
    }
    if (!history.length) return;
    savePlace(page);
    show(history.pop()!);
  }

  function collapseHistory() {
    for (let i = history.length - 1; i > 0; i--) {
      if (samePlace(history[i - 1], history[i])) history.splice(i - 1, 1);
    }
    const previous = history.at(-1);
    if (previous && samePlace(previous, page)) history.pop();
  }

  // Drops everything held for projects the ledger no longer lists. A page on such a project moves to All Projects.
  function leaveRemoved(listed: readonly string[]) {
    const removed = (project: string | undefined) => unlisted(project, listed);
    if (removed(pinned)) pinned = undefined;
    session.projects = session.projects.filter(path => !removed(path));
    for (const key of places.keys()) if (removed(JSON.parse(key)[0])) places.delete(key);
    const visited = history.length;
    for (let i = history.length - 1; i >= 0; i--) if (onUnlisted(history[i], listed)) history.splice(i, 1);
    let closed = false;
    let kept = false;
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
    if (moved) {
      menu = palette = filters = search = undefined;
      const { view, query } = page.route;
      registered = [...listed];
      show(restorePage(undefined, view === "Files" ? "Projects" : view, view === "Search" ? query : undefined));
    }
    if (moved || closed) message = session.uncertain && (staged || reported === DELIVERY_UNCERTAIN) ? reported : kept ? PROJECT_REMOVED + " · draft kept" : PROJECT_REMOVED;
    if (moved || history.length < visited) collapseHistory();
    return moved;
  }

  function move(delta: number) {
    const next = clampIndex(page.index + delta, page.list.rows.length);
    if (delta === 1 && next === page.index && page.list.nextCursor) return older();
    if (next === page.index) return;
    page.index = next;
    page.readerLink = undefined;
    page.scroll = 0;
    detail = undefined;
    message = "";
    void load("detail", 0);
  }

  function older() {
    if (!read || read.kind === "detail" || read.kind === "follow") void load("older", 0);
  }

  function choose(index: number) {
    const options = detail?.record?.options;
    if (!options || index < 0 || index >= options.length) return;
    choice = index;
    page.readerLink = undefined;
    page.scroll = -1;
    message = "";
  }

  function start(action: Action, editedOption?: number) {
    const record = action === "New task" ? undefined : task();
    const project = record?.project ?? page.route.project;
    if (!project) {
      message = "Select a project with p first";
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

  function toggleDetails() {
    session.detailsVisible = !session.detailsVisible;
  }

  function paletteEntries(): Command[] {
    const route = page.route;
    const project = scopeProject(route);
    const items: Command[] = [];
    const add = (group: string, key: string, label: string, run: () => void) => items.push({ group, key, label, run });
    viewTabs(project).forEach((view, i) => add("View", String(i + 1), viewLabel(view, project), () => openView(view)));
    add("View", "/", "Search", () => {
      search = new Input();
      search.setValue(route.query);
      search.focused = true;
    });
    add("View", "d", session.detailsVisible ? "Hide details pane" : "Show details pane", toggleDetails);
    if (online) {
      if (!project || !unreadable.has(project)) add("Write", "", "New task", () => start("New task"));
      add("Project", "", "Register project", startRegister);
    }
    const labels = shortestSuffixes(registered);
    for (const path of registered) {
      add("Project", "", "Project  " + labels.get(path)! + "  " + path, () => {
        addProjectTab(path);
        switchProject(path);
      });
    }
    return items;
  }

  function paletteMatches() {
    const words = palette!.input.getValue().toLowerCase().split(/\s+/).filter(Boolean);
    return [...paletteEntries(), ...palette!.tasks].filter(item => words.every(word => (item.label + " " + item.group).toLowerCase().includes(word)));
  }

  function openPalette() {
    const opened = { input: new Input(), tasks: [] as Command[], index: 0 };
    opened.input.focused = true;
    palette = opened;
    const controller = new AbortController();
    const route = { ...page.route, view: "Tasks" as const, tasks: "current" as const, filters: NO_TASK_FILTERS, task: undefined };
    void browse(host.client(controller.signal), route).then(list => {
      if (palette !== opened || disposed) return;
      const labels = shortestSuffixes([...registered, ...list.rows.map(row => row.project)]);
      opened.tasks = list.rows.slice(0, PALETTE_TASKS).map(row => ({
        group: "Task", key: "", label: row.id + "  " + row.title + "  ·  " + (labels.get(row.project) ?? projectName(row.project)),
        run: () => inspectTask(row),
      }));
      redraw();
    }).catch(error => {
      if (palette === opened) message = describe(error);
      redraw();
    });
  }

  function paletteMenu() {
    const open = palette!;
    const matches = paletteMatches();
    return { items: matches, index: Math.min(open.index, Math.max(0, matches.length - 1)),
      title: ":" + open.input.getValue() + "  ·  " + (matches.length ? open.index + 1 : 0) + "/" + matches.length };
  }

  function paletteInput(data: string) {
    const open = palette!;
    const matches = paletteMatches();
    if (matchesKey(data, Key.f2)) palette = undefined;
    else if (matchesKey(data, Key.up) || matchesKey(data, Key.down)) {
      open.index = clampIndex(open.index + (matchesKey(data, Key.up) ? -1 : 1), matches.length);
    } else if (matchesKey(data, Key.enter)) {
      const chosen = matches[open.index];
      if (!chosen) return;
      palette = undefined;
      chosen.run();
    } else {
      open.input.handleInput(data);
      open.index = 0;
    }
  }

  function startRegister() {
    const suggestion = registrationDefault(host.workingDirectory(), registered);
    const { restored } = openDraft(registerDraft(suggestion.path));
    choice = undefined;
    message = restored ? DRAFT_RESTORED : suggestion.note;
  }

  async function startMove() {
    const record = task();
    if (!record) return;
    const controller = new AbortController();
    message = "Loading tasks…";
    redraw();
    try {
      const targets = await moveTargets(host.client(controller.signal), record.project, record);
      if (disposed) return;
      if (!targets.length) {
        message = "No other task to move this under";
        return;
      }
      const { opened, restored } = openDraft(moveDraft(record.project, record, targets));
      opened.stale = opened.draft.task?.revision !== record.revision;
      message = opened.stale ? CHANGED_ELSEWHERE : restored ? DRAFT_RESTORED : "";
    } catch (error) {
      message = describe(error);
    }
    redraw();
  }

  function storedFile() {
    const item = current();
    return page.route.view === "Files" && page.expanded && item?.target.kind === "file" && item.target.file.source === "stored"
      ? item.target.file : undefined;
  }

  function startSave() {
    const file = storedFile();
    if (!file) {
      message = "Choose a stored file";
      return;
    }
    message = openDraft(saveCopyDraft(file, join(host.workingDirectory(), file.name))).restored ? DRAFT_RESTORED : "";
  }

  function writable() {
    return online && !stale && !read && !write;
  }

  async function submit(request: Submission) {
    if (!writable()) return;
    if (session.uncertain && session.uncertain !== request) {
      message = "Check the previous submission first";
      return;
    }
    const controller = new AbortController();
    write = controller;
    if (!request.local) session.uncertain = request;
    message = "Saving…";
    redraw();
    try {
      const response = await request.send(host.client(controller.signal));
      if (disposed) return;
      session.uncertain = undefined;
      if (request.draft) session.drafts.delete(draftKey(request.draft));
      form = undefined;
      choice = undefined;
      message = "Saved " + response.id + (response.revision === undefined ? "" : " · " + revisionLabel(response.revision));
      page.scroll = 0;
      if (response.opens) {
        addProjectTab(response.opens);
        open(emptyPage({ ...page.route, project: response.opens, fileProject: undefined, task: undefined }));
      }
    } catch (error) {
      if (disposed) return;
      if (request.local) {
        message = describe(error);
      } else if (error instanceof Refusal) {
        session.uncertain = undefined;
        message = describe(error);
        if (error.failure.code === "conflict") {
          choice = undefined;
          if (form) form.stale = true;
        }
      } else {
        saveDraft();
        message = DELIVERY_UNCERTAIN;
        form = undefined;
        choice = undefined;
      }
    } finally {
      staged = undefined;
      write = undefined;
      refresh();
    }
  }

  function editInput(data: string) {
    if (matchesKey(data, form && !staged ? Key.f2 : Key.backspace) || (staged && matchesKey(data, Key.left))) {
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
    if (staged && staged === session.uncertain && parseKey(data) === "d") {
      abandoning = true;
      message = "Abandon retry? No request will be sent. This cannot undo a saved change.";
      return;
    }
    if (matchesKey(data, Key.ctrl("s"))) {
      if (!writable()) {
        message = !online ? "Offline · cannot save until the daemon is reachable" : write ? "Saving…" : "Reading · try again when it finishes";
        return;
      }
      if (abandoning) {
        session.uncertain = undefined;
        staged = undefined;
        abandoning = false;
        message = "Retry abandoned · check the record before submitting again";
      } else if (staged) void submit(staged);
      else if (choice !== undefined) {
        staged = stageChoice(task()!, choice, detail!.record!.options[choice]);
        page.scroll = 0;
        message = "";
      } else if (form && !form.stale) {
        staged = review(form.draft);
        page.scroll = 0;
        message = "";
      }
      return;
    }
    if (staged) return;
    if (form) {
      const latest = task();
      if (form.stale && matchesKey(data, Key.ctrl("r")) && latest && accepts(form.draft.action, latest)
        && (latest.type_ !== "decision" || latest.resolution === form.draft.task?.resolution)) {
        adoptRevision(session, form.draft, latest);
        form = new Form(tui, theme, form.draft);
        message = "Revision updated · review your draft";
      } else {
        if (!form.stale) message = "";
        form.handleInput(data);
      }
      saveDraft();
    } else if (choice !== undefined) {
      const key = parseKey(data);
      if (key === "up" || key === "left") choose(choice - 1);
      else if (key === "down" || key === "right") choose(choice + 1);
      else if (key === "e") start("Write answer", choice);
      else if (key === "w") start("Write answer");
      else if (key && /^[1-9]$/.test(key)) choose(Number(key) - 1);
    }
  }

  function inspectTask(item: Row) {
    const next = emptyPage({ ...page.route, view: "Tasks", task: item.id });
    next.pinned = { ...item, target: { kind: "task" } };
    next.list.rows = [next.pinned];
    next.expanded = true;
    open(next);
  }

  function openReaderLink({ project, id, title }: ReaderLink) {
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

  function activate(item: Row) {
    if (item.target.kind === "register") startRegister();
    else if (page.route.view === "Projects") {
      addProjectTab(item.project);
      savePlace(page);
      pushHistory(page);
      show(restorePage(item.project, "Tasks"));
    } else if (!page.expanded) {
      page.listScroll = page.scroll;
      page.expanded = true;
      page.readerLink = undefined;
      page.scroll = 0;
      if (item.target.kind === "event") void load("detail", 0);
    } else if (page.readerLink !== undefined) openReaderLink(readerLinks()[page.readerLink]);
    else if (opensTask(item)) inspectTask(item);
    else back();
  }

  function openView(view: View) {
    const route = page.route;
    if (view === route.view) return;
    if (view === "Files") return open(emptyPage({ ...initialRoute(route.project), view, fileProject: route.project, task: undefined }));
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

  function neighbourSegment(step: typeof nextSegment) {
    const { view, tasks, decisions, flows } = page.route;
    return view === "Tasks" ? step(TASK_SEGMENTS, tasks) : view === "Decisions" ? step(DECISION_SEGMENTS, decisions)
      : step(FLOW_SEGMENTS, flows);
  }

  function filter(step: typeof nextSegment) {
    const route = page.route;
    if (route.view === "Tasks") route.tasks = step(TASK_SEGMENTS, route.tasks).value;
    else if (route.view === "Decisions") route.decisions = step(DECISION_SEGMENTS, route.decisions).value;
    else route.flows = step(FLOW_SEGMENTS, route.flows).value;
    page.scroll = 0;
    refresh();
  }

  function selectSegment(index: number) {
    const route = page.route;
    if (route.view === "Tasks" && TASK_SEGMENTS[index] && TASK_SEGMENTS[index].value !== route.tasks) route.tasks = TASK_SEGMENTS[index].value;
    else if (route.view === "Decisions" && DECISION_SEGMENTS[index] && DECISION_SEGMENTS[index].value !== route.decisions) route.decisions = DECISION_SEGMENTS[index].value;
    else if (route.view === "Flows" && FLOW_SEGMENTS[index] && FLOW_SEGMENTS[index].value !== route.flows) route.flows = FLOW_SEGMENTS[index].value;
    else return;
    page.scroll = 0;
    refresh();
  }

  function actions() {
    const items: Command[] = [];
    function add(group: string, key: string, label: string, run: () => void) {
      items.push({ group, key, label, run });
    }
    const item = current();
    const route = page.route;
    const picker = route.view === "Projects";
    if (picker && item?.target.kind !== "register") add("Project", "", "Register project…", startRegister);
    if (item && (page.readerLink === undefined || detail)) {
      const label = picker ? (item.target.kind === "register" ? REGISTER_ROW_TITLE : "Use project") : !page.expanded ? "Open detail"
        : page.readerLink !== undefined ? "Open link" : opensTask(item) ? "Open task" : "Back to list";
      add("Open", "Enter", label, () => activate(item));
    }
    if (!picker) {
      if (storedFile() && writable() && !session.uncertain) add("File", "s", "Save copy…", startSave);
      if (supportsWrites() && writable()) {
        const record = task();
        if (session.uncertain) add("Write", "!", "Review uncertain request", () => {
          staged = session.uncertain;
          message = "Uncertain result · retry identical request?";
        });
        else {
          if (record && canEdit(record)) {
            if (record.type_ !== "decision") {
              for (const [key, action] of edits) add("Task", key, action, () => start(action));
              if (record.parent === undefined) add("Task", "x", "Archive branch", () => start("Archive branch"));
              add("Task", "m", "Move task…", () => void startMove());
              add("Task", "l", "Link to another task", () => start("Link to another task"));
              if (detail!.record!.links.length > 0) add("Task", "u", "Remove a link…", () => start("Remove a link…"));
              if (record.parent === undefined) add("Task", "L", "Append root log", () => start("Append root log"));
            } else if (record.resolution === "answered") add("Decision", "R", "Reopen", () => start("Reopen"));
            else {
              if (page.expanded && detail?.record?.options.length) add("Decision", "o", "Choose option (1–9)", () => choose(0));
              add("Decision", "w", "Write answer", () => start("Write answer"));
              add("Decision", "e", "Edit task", () => start("Edit task"));
            }
          } else if (record && accepts("Restore branch", record)) add("Task", "R", "Restore branch", () => start("Restore branch"));
          if (!route.project || !unreadable.has(route.project)) add("Task", "N", "New task", () => start("New task"));
        }
      }
      if (!page.expanded) {
        if (route.view === "Tasks" || route.view === "Decisions" || route.view === "Flows") {
          add("Filter", "v", "Segment: " + neighbourSegment(nextSegment).label, () => filter(nextSegment));
          add("Filter", "V", "Segment: " + neighbourSegment(previousSegment).label, () => filter(previousSegment));
        }
        const sheet = FILTER_SHEETS[route.view];
        if (sheet) {
          add("Filter", "f", sheet.heading, () => {
            filters = new FilterForm(theme, sheet.open(route));
          });
          if (sheet.resettable(route)) {
            add("Filter", "", "Clear filters", () => {
              sheet.clear(route);
              page.index = 0;
              page.scroll = 0;
              refresh();
            });
          }
        }
        if (route.project && route.project !== pinned) {
          const closed = route.project;
          const tabs = projectTabs();
          add("View", "Shift+P", "Close project tab", () => {
            session.projects.splice(session.projects.indexOf(closed), 1);
            for (const key of places.keys()) if (JSON.parse(key)[0] === closed) places.delete(key);
            for (let i = history.length - 1; i >= 0; i--) if (history[i].route.project === closed) history.splice(i, 1);
            switchProject(tabs[tabs.indexOf(closed) - 1], { recordHistory: false });
            collapseHistory();
          });
        }
        if (page.list.nextCursor) add("Timeline", "]", "Older events", older);
      }
      add("View", "p", "Open project", () => openView("Projects"));
      add("View", ":", "Commands", openPalette);
      add("View", "/", "Search", () => {
        search = new Input();
        search.setValue(route.query);
        search.focused = true;
      });
      if (route.view !== "Files" && (item || route.project)) {
        const task = page.expanded ? item?.id : undefined;
        add("View", "", task ? "Task files" : "Project files", () =>
          open(emptyPage({ ...route, view: "Files", fileProject: item?.project, task })));
      }
    }
    const tabs = projectTabs();
    if (tabs.length > 1) {
      const active = tabs.indexOf(route.project);
      add("View", "Tab", "Next project", () => switchProject(tabs[cycle(active, 1, tabs.length)]));
      add("View", "Shift+Tab", "Previous project", () => switchProject(tabs[cycle(active, -1, tabs.length)]));
    }
    if (!page.expanded) add("View", "d", session.detailsVisible ? "Hide details" : "Show details", toggleDetails);
    add("View", "r", "Refresh", refresh);
    if (page.expanded || history.length) add("View", "Backspace", "Back", back);
    add("Keys", "1–6", "Open view", () => {});
    add("Keys", "←/→", "Back / open", () => {});
    add("Keys", "↑/↓", "Select or scroll (k/j)", () => {});
    add("Keys", "g/G", "First / last", () => {});
    add("Keys", "⇞/⇟", "Scroll reader", () => {});
    add("Keys", "F4", "Maximize or restore", () => host.toggleSize());
    add("Keys", "⎋", "Close", () => host.done());
    return items;
  }

  function navigate(data: string) {
    let key = parseKey(data);
    if (key === "g") key = "home";
    if (key === "G" || key === "shift+g") key = "end";
    const selection = current();
    if (menu || page.route.view === "Projects") {
      if (key === "left") key = "backspace";
      if (key === "right") key = "enter";
    } else if (page.expanded) {
      if (key === "[" || key === "]") {
        const count = readerLinks().length;
        if (count) {
          const step = key === "]" ? 1 : -1;
          page.readerLink = cycle(page.readerLink ?? (step === 1 ? -1 : 0), step, count);
          page.scroll = -1;
        }
        return;
      }
      if (key === "left") key = "backspace";
      if (key === "right") {
        if (!selection || (page.readerLink === undefined && !opensTask(selection))) return;
        key = "enter";
      }
    } else if (key === "left" || key === "right") {
      if (key === "right" && !selection) return;
      if (key === "left" && !history.length) return;
      key = key === "left" ? "backspace" : "enter";
    }
    if (key && /^[1-9]$/.test(key) && !menu) {
      const record = task();
      if (page.expanded && record?.type_ === "decision" && record.resolution !== "answered" && Number(key) <= (detail?.record?.options.length ?? 0)) {
        choose(Number(key) - 1);
        return;
      }
      const tabs = viewTabs(scopeProject(page.route));
      if (Number(key) <= tabs.length) openView(tabs[Number(key) - 1]);
      return;
    }
    if (key === ":") {
      openPalette();
      return;
    }
    if (key === "f1" || key === "?" || key === "a") {
      menu = menu ? undefined : { index: 0, items: actions(), target: current()?.key };
      return;
    }
    if (key === "backspace") {
      if (menu) menu = undefined;
      else back();
      return;
    }
    const delta = key === "up" || key === "k" ? -1 : key === "down" || key === "j" ? 1 : 0;
    if (delta || key === "home" || key === "end") {
      const index = (position: number, count: number) => key === "home" ? 0 : key === "end" ? count - 1 : position + delta;
      if (menu) menu.index = clampIndex(index(menu.index, menu.items.length), menu.items.length);
      else if (page.expanded) page.scroll = Math.max(0, index(page.scroll, Number.MAX_SAFE_INTEGER));
      else move(index(page.index, page.list.rows.length) - page.index);
      return;
    }
    if (menu && menu.target !== current()?.key) {
      menu = undefined;
      message = "Selection changed · review actions again";
      return;
    }
    // Menu-only entries have no key, so a chosen entry is found by key and label together.
    const chosen = menu && key === "enter" ? menu.items[menu.index] : undefined;
    const named = key === "P" ? "shift+p" : key;
    const action = chosen ? actions().find(item => item.key === chosen.key && item.label === chosen.label)
      : actions().find(item => item.key === named || (item.key.length > 1 && item.key.toLowerCase() === named));
    if (action) {
      menu = undefined;
      action.run();
    }
  }

  type Hint = [label: string, input: string];
  function footer(): Hint[] {
    const close: Hint = ["⎋ close", INPUT.escape];
    const cancel: Hint = ["⌫ cancel", INPUT.backspace];
    const leave: Hint = ["F2 back", INPUT.f2];
    const upHint: Hint = ["↑ up", INPUT.up];
    const downHint: Hint = ["↓ down", INPUT.down];
    const pageUpHint: Hint = ["⇞ page up", INPUT.pageUp];
    const pageDownHint: Hint = ["⇟ page down", INPUT.pageDown];
    if (write) return [close];
    if (palette) return [["↵ run", INPUT.enter], upHint, downHint, leave, close];
    if (menu) return [upHint, downHint, ["→/↵ run", INPUT.enter], ["← back", INPUT.f1], close];
    if (search) return [["↵ search", INPUT.enter], leave, close];
    if (filters) return [["⌃S apply", INPUT.ctrlS], ["⌃R reset", INPUT.ctrlR], ["⇥ field", INPUT.tab], leave, close];
    if (abandoning) return [["⌃S abandon", INPUT.ctrlS], cancel, close];
    if (staged === session.uncertain && staged) return [["⌃S retry", INPUT.ctrlS], ["d abandon", "d"], cancel, close];
    if (staged) return [["⌃S confirm", INPUT.ctrlS], ["←/⌫ back", INPUT.backspace], close];
    if (form) {
      const hints: Hint[] = [form.stale ? ["⌃R adopt latest", INPUT.ctrlR] : ["⌃S review", INPUT.ctrlS]];
      if (form.multiple) hints.push(["⇥ field", INPUT.tab]);
      return [...hints, leave, close];
    }
    if (choice !== undefined) return [upHint, downHint, ["e edit", "e"], ["w answer", "w"], ["⌃S review", INPUT.ctrlS], cancel, close];
    const hints: Hint[] = [];
    const available = actions();
    function add(key: string, label: string) {
      if (available.some(item => item.key === key)) hints.push([label, key]);
    }
    if (page.route.view === "Projects") hints.push(["→/↵ open", INPUT.enter], upHint, downHint);
    else {
      if (page.expanded) {
        const item = current();
        if (readerLinks().length) {
          hints.push(["] next link", "]"], ["[ prev link", "["]);
          if (page.readerLink !== undefined) hints.push(["→/↵ open", INPUT.enter]);
        } else if (item && opensTask(item)) hints.push(["→/↵ task", INPUT.enter]);
        hints.push(pageUpHint, pageDownHint);
      } else {
        if (current()) hints.push(["↵ detail", INPUT.enter]);
        hints.push(upHint, downHint);
      }
      add("!", "! retry");
      add("o", "1–9 choose");
      add("w", "w answer");
      const restore = available.find(item => item.key === "R");
      if (restore) hints.push(["R " + restore.label.toLowerCase(), "R"]);
      add("]", "] older");
      add("e", "e edit");
      if (available.some(item => item.key === "s")) hints.push([storedFile() ? "s save copy" : "s status", "s"]);
      add("v", "v segment");
      add("f", "f filter");
      add("p", "p projects");
      if (available.some(item => item.key === "Shift+P")) hints.push(["⇧P close tab", "P"]);
      add("/", "/ search");
      add(":", ": commands");
      if (page.route.project) add("N", "N new");
      add("c", "c note");
      add("m", "m move");
    }
    if (!page.expanded) {
      if (current() && session.detailsVisible) hints.push(pageUpHint, pageDownHint);
      hints.push([session.detailsVisible ? "d hide details" : "d show details", "d"]);
    }
    if (page.expanded || history.length) hints.push([page.expanded || page.route.view === "Projects" ? "←/⌫ back" : "⌫ back", INPUT.backspace]);
    return [...hints, ["r refresh", "r"], ["? actions", INPUT.f1], close];
  }

  function handleInput(data: string) {
    if (disposed) return;
    if (matchesKey(data, Key.escape)) return host.done();
    if (matchesKey(data, Key.f4)) return host.toggleSize();
    if (write || invalidated || !fits(lastWidth, Math.min(lastHeight, tui.terminal.rows))) return;
    try {
      if (menu) navigate(data);
      else if (search) {
        if (matchesKey(data, Key.f2)) search = undefined;
        else if (matchesKey(data, Key.enter)) {
          const query = search.getValue().trim();
          search = undefined;
          if (query) open(emptyPage({ ...page.route, view: "Search", query, task: undefined }));
        } else search.handleInput(data);
      } else if (palette) paletteInput(data);
      else if (filters) {
        const sheet = FILTER_SHEETS[page.route.view]!;
        if (matchesKey(data, Key.f2)) filters = undefined;
        else if (matchesKey(data, Key.ctrl("r"))) {
          sheet.reset(filters.draft);
          filters.syncEditors();
        } else if (matchesKey(data, Key.ctrl("s"))) {
          sheet.apply(page.route, filters.draft);
          filters = undefined;
          page.index = 0;
          page.scroll = 0;
          refresh();
        } else filters.handleInput(data);
      } else if (matchesKey(data, Key.pageUp) || matchesKey(data, Key.pageDown)) {
        const delta = Math.max(1, Math.floor(lastHeight / PAGE_SCROLL_DIVISOR));
        const step = matchesKey(data, Key.pageUp) ? -delta : delta;
        if (!session.detailsVisible && !page.expanded && !form && !staged && choice === undefined) move(step);
        else page.scroll = Math.max(0, page.scroll + step);
      } else if (form || staged || choice !== undefined) editInput(data);
      else navigate(data);
    } catch (error) {
      message = describe(error);
    }
    redraw();
  }

  function click(target: Target) {
    if (target.kind === "maximize") return host.toggleSize();
    if (target.kind === "hint") {
      const [, input] = hints[target.index];
      return handleInput(input);
    }
    if (write) return;
    if (target.kind === "projects") openView("Projects");
    if (target.kind === "segment") selectSegment(target.index);
    if (target.kind === "scope") return switchProject(projectTabs()[target.index]);
    if (target.kind === "menu" && palette) {
      palette.index = target.index;
      return handleInput(INPUT.enter);
    }
    if (target.kind === "menu" && menu) {
      menu.index = target.index;
      return handleInput(INPUT.enter);
    }
    if (target.kind === "choice" && (choice !== undefined || actions().some(item => item.key === "o"))) choose(target.index);
    if (target.kind === "link" && !staged && choice === undefined) openReaderLink(readerLinks()[target.index]);
    if (target.kind === "tab") openView(viewTabs(scopeProject(page.route))[target.index]);
    if (target.kind === "field" && filters) filters.activateField(target.index);
    if (target.kind === "row" && !filters) {
      if (target.index === page.index) return handleInput(INPUT.enter);
      move(target.index - page.index);
    }
    redraw();
  }

  function wheel(target: Target, delta: number) {
    if (write) return;
    if (menu || choice !== undefined) return handleInput(delta > 0 ? INPUT.down : INPUT.up);
    if (filters && target.kind === "field") return handleInput(delta > 0 ? INPUT.down : INPUT.up);
    if (!filters && (target.kind === "row" || target.kind === "list")) move(Math.sign(delta));
    else if (target.kind === "reader" || target.kind === "choice" || target.kind === "link") page.scroll = Math.max(0, page.scroll + delta);
    redraw();
  }

  // The frame clock runs only while a mounted view shows a state that moves.
  let frame = 0;
  let stopClock: (() => void) | undefined;
  let invalidateView: (() => void) | undefined;
  const moves = () => page.list.rows.some(row => (row.flow !== undefined && FLOW_MOTIONS[row.flow] !== undefined) || row.chip.motion !== undefined)
    || !!detail?.sections.some(section => section.chip?.motion);
  function syncClock(visible: boolean) {
    const wanted = host.animate && visible && !disposed && moves();
    if (wanted && !stopClock) {
      stopClock = host.clock.every(() => {
        frame++;
        invalidateView?.();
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
        pressed = undefined;
        if (choice !== undefined || page.readerLink !== undefined) page.scroll = -1;
      }
      lastWidth = width;
      lastHeight = rows;
      invalidated = false;
      hints = footer();
      invalidateView = invalidate;
      syncClock(true);
      const drawn = render({ frame: host.animate ? frame : undefined, presentation, detailsVisible: session.detailsVisible, pinnedProject: pinned, projects: projectTabs(), registered, attention, unreadable, page, detail, form, filters, choice, review: staged, online, busy: !!read && read.kind !== "follow",
        menu: palette ? paletteMenu() : menu, search, message: message || (supportsWrites() && session.uncertain ? "Delivery uncertain · ! review" : ""),
        footer: hints.map(([label]) => label) }, theme, width, rows);
      hits = drawn.hits;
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
        const index = hits.findIndex(cell => x >= cell.x && x < cell.x + cell.width && y >= cell.y && y < cell.y + cell.height);
        const hit = hits[index];
        if (event.type === "wheel" && event.wheelDelta) {
          if (hit) wheel(hit.target, event.wheelDelta);
        } else if (event.type === "press" && event.button === "left") pressed = index;
        else if (event.type === "click" && event.button === "left") {
          const valid = hit && index === pressed;
          pressed = undefined;
          if (valid) click(hit.target);
        } else {
          if (event.type === "drag") pressed = undefined;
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
        if (invalidateView === invalidate) invalidateView = undefined;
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

  refresh();
  return {
    view,
    setOnline(value: boolean) {
      if (online === value) return;
      online = value;
      if (value) {
        if (!initialized) {
          const project = pinCurrentProject();
          for (const prior of [...history, page]) {
            if (prior.route.project === pinned) prior.route.project = project;
          }
          pinned = project;
          initialized = true;
        }
        changed();
        if (!read && current()?.target.kind === "event") void load("detail", 0);
      } else stopReading();
      redraw();
    },
    refresh: changed,
    dispose() {
      disposed = true;
      syncClock(false);
      saveDraft();
      stopReading();
      write?.abort();
    },
  };
}
