import type { KeybindingsManager, Theme } from "@earendil-works/pi-coding-agent";
import { Input, Key, matchesKey, parseKey, ScrollView, type TuiMouseEvent, type TUI } from "@earendil-works/pi-tui";
import { READ_RETRY_MS, Refusal, transient, type Clients } from "ori-api";
import { browse, inspect, views, type workspaceAttention, type Detail, type Route, type Row } from "./browse.js";
import { adoptRevision, canEdit, draftKey, previousDraft, review, stageChoice, startDraft, type Action, type Submission, type WorkbenchSession } from "./edit.js";
import { Form } from "./form.js";
import { describe } from "./ledger.js";
import { fits, render, type ActionHint, type Page, type Hit, type Target, type Presentation } from "./render.js";

export { createWorkbenchSession, type WorkbenchSession } from "./edit.js";

export interface WorkbenchOptions {
  client(signal: AbortSignal): Clients;
  currentProject(): string | undefined;
  tui: TUI;
  theme: Theme;
  keybindings: KeybindingsManager;
  done(): void;
  workspaceAttention(): ReturnType<typeof workspaceAttention>;
  toggleSize(): void;
  online: boolean;
  session: WorkbenchSession;
}

function emptyPage(route: Route): Page {
  return { route, list: { rows: [], warnings: [] }, index: 0, scroll: 0, expanded: false };
}

const edits = new Map<string, Action>([
  ["e", "Edit task"], ["s", "Change status"], ["c", "New child"], ["q", "New decision"], ["m", "Add note"],
]);

type Read = "list" | "follow" | "detail" | "older";
type Command = ActionHint & { run(): void };

export function createWorkbench(host: WorkbenchOptions) {
  const { session, tui, theme } = host;
  const history: Page[] = [];
  let pinned = pinCurrentProject();
  let initialized = host.online;
  let page = emptyPage({ view: "Needs you", project: pinned, query: "", finished: false, allDecisions: false });
  let online = host.online;
  let disposed = false;
  let read: { controller: AbortController; kind: Read } | undefined;
  let retry: NodeJS.Timeout | undefined;
  let write: AbortController | undefined;
  let detail: Detail | undefined;
  let form: Form | undefined;
  let choice: number | undefined;
  let search: Input | undefined;
  let staged: Submission | undefined;
  let abandoning = false;
  let message = "";
  let stale = false;
  let menu: { index: number; items: Command[]; target?: string } | undefined;
  let previousWidth = 0;
  let previousHeight = 0;

  const current = () => page.list.rows[page.index];
  const task = () => detail?.record?.task;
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
    const latest = task();
    if (prior && (!latest || prior.revision !== latest.revision || !canEdit(latest))) {
      if (form?.draft.task) {
        form.stale = true;
        message = "Changed elsewhere · draft kept";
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
    return !page.list.older && !page.expanded && !page.index && !page.scroll && !menu && !search;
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
    const timeline = page.route.view === "Timeline";
    const firstPage = timeline && kind === "list";
    if (timeline && (kind === "list" || kind === "follow")) page.newActivity = false;
    redraw();
    try {
      if (kind !== "detail" && !page.pinned) {
        const cursor = kind === "older" ? page.list.nextCursor : undefined;
        const shared = page.route.project === host.currentProject() ? host.workspaceAttention : undefined;
        const result = await browse(client, page.route, cursor, shared);
        if (signal.aborted) return;
        if (kind === "follow" && !following()) {
          page.newActivity = true;
          return;
        }
        let index = timeline ? 0 : result.rows.findIndex(item => item.key === prior?.key);
        if (cursor) {
          index = result.rows.length ? page.list.rows.length : page.index;
          result.rows = page.list.rows.concat(result.rows);
          result.warnings = [...new Set([...page.list.warnings, ...result.warnings])];
        }
        if (page.route.view === "Projects" && !prior) {
          index = result.rows.findIndex(item => item.project === (page.route.project ?? ""));
        }
        if (index < 0 && prior && (form?.draft.task || choice !== undefined)) {
          result.rows.unshift(prior);
          index = 0;
        }
        page.index = index >= 0 ? index : Math.max(0, Math.min(page.index, result.rows.length - 1));
        page.list = result;
        if (current()?.key !== prior?.key) {
          detail = undefined;
          page.scroll = 0;
        }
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
    if (page.route.view === "Timeline") page.expanded = false;
    void load("list", 0);
  }

  function changed() {
    for (const prior of history) if (prior.route.view === "Timeline") prior.newActivity = true;
    if (page.route.view !== "Timeline") return refresh();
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
    else refresh();
  }

  function open(next: Page) {
    history.push(page);
    show(next);
  }

  function back() {
    if (page.expanded && !page.pinned) {
      page.expanded = false;
      page.scroll = page.listScroll ?? 0;
      if (current()?.target.kind === "event") {
        message = "";
        void load("detail", 0);
      }
      return;
    }
    const prior = history.pop();
    if (!prior) {
      host.done();
      return;
    }
    show(prior);
  }

  function move(delta: number) {
    const next = Math.max(0, Math.min(page.index + delta, page.list.rows.length - 1));
    if (delta === 1 && next === page.index && page.list.nextCursor) return older();
    if (next === page.index) return;
    page.index = next;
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
    const draft = startDraft(action, project, record);
    if (editedOption !== undefined) {
      draft.editedOption = editedOption;
      draft.fields[0].value = detail!.record!.options[editedOption];
      draft.dirty = true;
    }
    const saved = previousDraft(session, draft);
    form = new Form(tui, theme, saved ?? draft);
    choice = undefined;
    form.stale = form.draft.task?.revision !== record?.revision;
    message = form.stale ? "Changed elsewhere · draft kept" : saved ? "Draft restored" : "";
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
    session.uncertain = request;
    message = "Saving…";
    redraw();
    try {
      const response = await request.send(host.client(controller.signal));
      if (disposed) return;
      session.uncertain = undefined;
      if (request.draft) session.drafts.delete(draftKey(request.draft));
      form = undefined;
      choice = undefined;
      message = "Saved " + response.task.id + " · revision " + response.task.revision;
      page.scroll = 0;
    } catch (error) {
      if (disposed) return;
      if (error instanceof Refusal) {
        session.uncertain = undefined;
        message = describe(error);
        if (error.failure.code === "conflict") {
          choice = undefined;
          if (form) form.stale = true;
        }
      } else {
        saveDraft();
        message = "Delivery uncertain · check before retrying";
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
      if (!writable()) return;
      if (abandoning) {
        session.uncertain = undefined;
        staged = undefined;
        abandoning = false;
        message = "Retry abandoned · check the record before submitting again";
      } else if (staged) void submit(staged);
      else if (choice !== undefined) void submit(stageChoice(task()!, choice, detail!.record!.options[choice]));
      else if (form && !form.stale) {
        staged = review(form.draft);
        page.scroll = 0;
        message = "";
      }
      return;
    }
    if (staged) return;
    if (form) {
      const latest = task();
      if (form.stale && matchesKey(data, Key.ctrl("r")) && latest && canEdit(latest)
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
      else if (key === "a") start("Write answer");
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

  function supportsWrites() {
    const { view } = page.route;
    return view === "Needs you" || view === "Tasks" || view === "Decisions";
  }

  function opensTask(item: Row) {
    return page.expanded && !!item.id && item.target.kind !== "task";
  }

  function activate(item: Row) {
    if (page.route.view === "Projects") {
      const prior = history.pop()!;
      if (!projectTabs().includes(item.project)) session.projects.push(item.project);
      history.length = 0;
      show(emptyPage({ ...prior.route, project: item.project, fileProject: undefined, task: undefined }));
    } else if (!page.expanded) {
      page.listScroll = page.scroll;
      page.expanded = true;
      page.scroll = 0;
      if (item.target.kind === "event") void load("detail", 0);
    } else if (opensTask(item)) inspectTask(item);
    else back();
  }

  function switchTab(delta: number) {
    const index = views.indexOf(page.route.view as typeof views[number]);
    const view = views[(index + delta + views.length) % views.length];
    history.length = 0;
    show(emptyPage({ ...page.route, view, fileProject: undefined, task: undefined }));
  }

  function pinCurrentProject() {
    const project = host.currentProject();
    if (project) session.projects = session.projects.filter(path => path !== project);
    return project;
  }

  function projectTabs() {
    return [undefined, ...(pinned ? [pinned] : []), ...session.projects];
  }

  function switchProject(project: string | undefined) {
    history.length = 0;
    show(emptyPage({ ...page.route, project, fileProject: undefined, task: undefined }));
  }

  function filter() {
    const route = page.route;
    if (route.view === "Tasks") route.finished = !route.finished;
    else route.allDecisions = !route.allDecisions;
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
    if (item) {
      const label = picker ? "Use project" : !page.expanded ? "Open detail"
        : opensTask(item) ? "Open task" : "Back to list";
      add("Open", "Enter", label, () => activate(item));
    }
    if (!picker) {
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
            } else if (record.resolution === "answered") add("Decision", "u", "Reopen", () => start("Reopen"));
            else {
              if (detail?.record?.options.length) add("Decision", "o", "Choose option (1–9)", () => choose(0));
              add("Decision", "a", "Write answer", () => start("Write answer"));
            }
          }
          add("Task", "n", "New task", () => start("New task"));
        }
      }
      if (!page.expanded) {
        if (route.view === "Tasks") add("Filter", "f", route.finished ? "Hide finished" : "Show finished", filter);
        if (route.view === "Decisions") add("Filter", "f", route.allDecisions ? "Open only" : "All decisions", filter);
        const tabs = projectTabs();
        if (tabs.length > 1 && route.view !== "Files") {
          const active = tabs.indexOf(route.project);
          add("View", "Tab", "Next project", () => switchProject(tabs[(active + 1) % tabs.length]));
          add("View", "Shift+Tab", "Previous project", () => switchProject(tabs[(active + tabs.length - 1) % tabs.length]));
          if (route.project && route.project !== pinned) {
            const index = session.projects.indexOf(route.project);
            add("View", "Shift+P", "Close project tab", () => {
              session.projects.splice(index, 1);
              switchProject(tabs[active - 1]);
            });
          }
        }
        if (page.list.nextCursor) add("Timeline", "]", "Older events", older);
        add("View", "Left", "Previous tab", () => switchTab(-1));
        add("View", "Right", "Next tab", () => switchTab(1));
      }
      add("View", "p", "Open project", () => open(emptyPage({ ...route, view: "Projects" })));
      add("View", "/", "Search", () => {
        search = new Input();
        search.setValue(route.query);
        search.focused = true;
      });
      if (route.view !== "Files" && (item || route.project)) {
        const task = page.expanded ? item?.id : undefined;
        add("View", "v", task ? "Task files" : "Project files", () =>
          open(emptyPage({ ...route, view: "Files", fileProject: item?.project, task })));
      }
    }
    add("View", "r", "Refresh", refresh);
    if (page.expanded || history.length) add("View", "Backspace", "Back", back);
    return items;
  }

  function navigate(data: string) {
    let key = parseKey(data);
    if (menu || page.expanded || page.route.view === "Projects") {
      if (key === "left") key = "backspace";
      if (key === "right") key = "enter";
    }
    if (key === "f1" || key === "?") {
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
      if (menu) menu.index = Math.max(0, Math.min(menu.items.length - 1, index(menu.index, menu.items.length)));
      else if (page.expanded) page.scroll = Math.max(0, index(page.scroll, Number.MAX_SAFE_INTEGER));
      else move(index(page.index, page.list.rows.length) - page.index);
      return;
    }
    if (menu && menu.target !== current()?.key) {
      menu = undefined;
      message = "Selection changed · review actions again";
      return;
    }
    const selected = menu && key === "enter" ? menu.items[menu.index].key.toLowerCase() : key === "P" ? "shift+p" : key;
    const digit = selected && /^[1-9]$/.test(selected);
    const action = actions().find(item => item.key.toLowerCase() === (digit ? "o" : selected));
    if (action) {
      menu = undefined;
      if (digit) choose(Number(selected) - 1);
      else action.run();
    }
  }

  type Hint = [label: string, input: string | ((column: number) => string)];
  function footer(): Hint[] {
    const close: Hint = ["⎋ close", "\x1b"];
    const cancel: Hint = ["⌫ cancel", "\x7f"];
    const leave: Hint = ["F2 back", "\x1bOQ"];
    const vertical = (column: number) => column === 0 ? "\x1b[A" : "\x1b[B";
    const select: Hint = ["↑↓ select", vertical];
    const scroll: Hint = ["⇞⇟ scroll", column => column === 0 ? "\x1b[5~" : "\x1b[6~"];
    if (write) return [close];
    if (menu) return [select, ["→/↵ run", "\r"], ["← back", "\x1bOP"], close];
    if (search) return [["↵ search", "\r"], leave, close];
    if (abandoning) return [["⌃S abandon", "\x13"], cancel, close];
    if (staged === session.uncertain && staged) return [["⌃S retry", "\x13"], ["d abandon", "d"], cancel, close];
    if (staged) return [["⌃S confirm", "\x13"], ["←/⌫ back", "\x7f"], close];
    if (form) {
      const hints: Hint[] = [form.stale ? ["⌃R adopt latest", "\x12"] : ["⌃S review", "\x13"]];
      if (form.multiple) hints.push(["⇥ field", "\t"]);
      return [...hints, leave, close];
    }
    if (choice !== undefined) return [["↑↓ choose", vertical], ["e edit", "e"], ["a draft", "a"], ["⌃S save", "\x13"], cancel, close];
    const hints: Hint[] = [];
    const available = actions();
    function add(key: string, label: string) {
      if (available.some(item => item.key === key)) hints.push([label, key]);
    }
    if (page.route.view === "Projects") hints.push(["→/↵ open", "\r"], select);
    else {
      if (page.expanded) {
        const item = current();
        if (item && opensTask(item)) hints.push(["→/↵ task", "\r"]);
        hints.push(scroll);
      } else {
        if (current()) hints.push(["↵ detail", "\r"]);
        hints.push(select, ["←→ tabs", column => column === 0 ? "\x1b[D" : "\x1b[C"]);
      }
      add("!", "! retry");
      add("o", "1–9 choose");
      add("a", "a answer");
      add("u", "u reopen");
      add("]", "] older");
      add("e", "e edit");
      add("s", "s status");
      add("f", page.route.view === "Decisions" ? "f filter" : "f finished");
      add("p", "p projects");
      if (available.some(item => item.key === "Shift+P")) hints.push(["⇧P close tab", "P"]);
      add("/", "/ search");
      if (current() && !page.expanded) hints.push(scroll);
      add("n", "n new");
      add("m", "m note");
      add("v", "v files");
    }
    if (page.expanded || history.length) hints.push([page.expanded || page.route.view === "Projects" ? "←/⌫ back" : "⌫ back", "\x7f"]);
    return [...hints, ["r refresh", "r"], ["? actions", "\x1bOP"], close];
  }

  function handleInput(data: string) {
    if (disposed) return;
    if (matchesKey(data, Key.escape)) return host.done();
    if (matchesKey(data, Key.f4)) return host.toggleSize();
    if (write || !fits(previousWidth, Math.min(previousHeight, tui.terminal.rows))) return;
    try {
      if (menu) navigate(data);
      else if (search) {
        if (matchesKey(data, Key.f2)) search = undefined;
        else if (matchesKey(data, Key.enter)) {
          const query = search.getValue().trim();
          search = undefined;
          if (query) open(emptyPage({ ...page.route, view: "Search", query, task: undefined }));
        } else search.handleInput(data);
      } else if (matchesKey(data, Key.pageUp) || matchesKey(data, Key.pageDown)) {
        const delta = Math.max(1, Math.floor(previousHeight / 3));
        page.scroll = Math.max(0, page.scroll + (matchesKey(data, Key.pageUp) ? -delta : delta));
      } else if (form || staged || choice !== undefined) editInput(data);
      else navigate(data);
    } catch (error) {
      message = describe(error);
    }
    redraw();
  }

  function click(target: Target, column: number) {
    if (target.kind === "maximize") return host.toggleSize();
    if (target.kind === "hint") {
      const [, input] = hints[target.index];
      return handleInput(typeof input === "string" ? input : input(column));
    }
    if (write) return;
    if (target.kind === "scope") return switchProject(projectTabs()[target.index]);
    if (target.kind === "menu" && menu) {
      menu.index = target.index;
      return handleInput("\r");
    }
    if (target.kind === "choice" && (choice !== undefined || actions().some(item => item.key === "o"))) choose(target.index);
    if (target.kind === "tab" && views[target.index] !== page.route.view)
      switchTab(target.index - views.indexOf(page.route.view as typeof views[number]));
    if (target.kind === "row") {
      if (target.index === page.index) return handleInput("\r");
      move(target.index - page.index);
    }
    redraw();
  }

  function wheel(target: Target, delta: number) {
    if (write) return;
    if (menu || choice !== undefined) return handleInput(delta > 0 ? "\x1b[B" : "\x1b[A");
    if (target.kind === "row" || target.kind === "list") move(Math.sign(delta));
    else if (target.kind === "reader" || target.kind === "choice") page.scroll = Math.max(0, page.scroll + delta);
    redraw();
  }

  function view(presentation: Presentation) {
    let mounted = true;
    let allocated: number | undefined;
    function invalidate() {
      previousWidth = 0;
      previousHeight = 0;
      clearHits();
    }
    invalidate();
    const height = () => {
      const room = tui.terminal.rows - 4;
      return presentation === "inline" ? Math.min(room, Math.max(14, Math.floor(tui.terminal.rows / 2))) : room;
    };
    function paint(width: number, rows: number) {
      if (!mounted || disposed) return [];
      if (previousWidth !== width || previousHeight !== rows) {
        pressed = undefined;
        if (choice !== undefined) page.scroll = -1;
      }
      previousWidth = width;
      previousHeight = rows;
      hints = footer();
      const frame = render({ presentation, projects: projectTabs(), page, detail, form, choice, review: staged, online, busy: !!read && read.kind !== "follow",
        menu, search, message: message || (supportsWrites() && session.uncertain ? "Delivery uncertain · ! review" : ""),
        footer: hints.map(([label]) => label) }, theme, width, rows);
      hits = frame.hits;
      return frame.lines;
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
          if (valid) click(hit.target, x - hit.x);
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
      saveDraft();
      stopReading();
      write?.abort();
    },
  };
}
