import type { KeybindingsManager, Theme } from "@earendil-works/pi-coding-agent";
import { Input, Key, matchesKey, parseKey, type TUI } from "@earendil-works/pi-tui";
import { READ_RETRY_MS, Refusal, transient, type Clients } from "ori-api";
import { browse, inspect, views, type Detail, type Route, type Row } from "./browse.js";
import { adoptRevision, canEdit, draftKey, previousDraft, review, stageChoice, startDraft, type Action, type Submission, type WorkbenchSession } from "./edit.js";
import { Form } from "./form.js";
import { describe } from "./ledger.js";
import { fits, render, type Page } from "./render.js";

export { createWorkbenchSession, type WorkbenchSession } from "./edit.js";

export interface WorkbenchOptions {
  client(signal: AbortSignal): Clients;
  suggestedProject(projects: readonly string[]): string | undefined;
  cwd: string;
  tui: TUI;
  theme: Theme;
  keybindings: KeybindingsManager;
  done(): void;
  online: boolean;
  session: WorkbenchSession;
}

function emptyPage(route: Route): Page {
  return { route, list: { rows: [], warnings: [] }, index: 0, scroll: 0, expanded: false };
}

const edits = new Map<string, Action>([
  ["e", "Edit task"], ["s", "Change status"], ["c", "New child"], ["q", "New decision"], ["m", "Add note"],
]);

export function createWorkbench(host: WorkbenchOptions) {
  const { session, tui, theme } = host;
  const history: Page[] = [];
  let page = emptyPage({ view: "Needs you", query: "", finished: false, allDecisions: false });
  let online = host.online;
  let disposed = false;
  let read: AbortController | undefined;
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
  let help = false;
  let previousWidth = 0;
  let previousHeight = 0;

  const current = () => page.list.rows[page.index];
  const task = () => detail?.record?.task;
  const redraw = () => { if (!disposed) tui.requestRender(); };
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
    read?.abort();
  }

  async function load(list: boolean, attempt: number) {
    if (!online || disposed || write) return;
    stopReading();
    if (stale) message = "";
    const controller = new AbortController();
    const { signal } = controller;
    read = controller;
    const client = host.client(signal);
    const prior = current();
    redraw();
    try {
      if (list && !page.pinned) {
        const result = await browse(client, page.route);
        if (signal.aborted) return;
        let index = result.rows.findIndex(item => item.key === prior?.key);
        if (page.route.view === "Projects" && !prior) {
          const selected = page.route.project ?? host.suggestedProject(result.rows.map(item => item.project).filter(Boolean));
          index = result.rows.findIndex(item => item.project === selected);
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
      }
      const item = current();
      const next = item && await inspect(client, item);
      if (signal.aborted) return;
      reconcile(next);
      stale = false;
    } catch (error) {
      if (!signal.aborted) {
        stale = true;
        message = describe(error);
        if (transient(error) && attempt < READ_RETRY_MS.length) {
          retry = setTimeout(() => void load(list, attempt + 1), READ_RETRY_MS[attempt]);
        }
      }
    } finally {
      if (read === controller) {
        read = undefined;
        redraw();
      }
    }
  }

  function refresh() {
    void load(true, 0);
  }

  function open(next: Page) {
    history.push(page);
    page = next;
    detail = undefined;
    message = "";
    refresh();
  }

  function back() {
    if (page.expanded && !page.pinned) {
      page.expanded = false;
      page.scroll = page.listScroll ?? 0;
      return;
    }
    const prior = history.pop();
    if (!prior) {
      host.done();
      return;
    }
    page = prior;
    detail = undefined;
    message = "";
    refresh();
  }

  function move(delta: number) {
    const next = Math.max(0, Math.min(page.index + delta, page.list.rows.length - 1));
    if (next === page.index) return;
    page.index = next;
    page.scroll = 0;
    detail = undefined;
    message = "";
    void load(false, 0);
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
    if (matchesKey(data, Key.escape)) {
      if (staged) {
        staged = undefined;
        abandoning = false;
        message = "";
      } else if (form?.draft.dirty && !form.escaping) {
        form.escaping = true;
        message = "Esc again to leave · draft kept";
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

  function navigate(data: string) {
    const key = parseKey(data);
    const item = current();
    const route = page.route;
    if (key === "escape") return back();
    if (key === "r") return refresh();
    if (key === "up" || key === "down") {
      const delta = key === "up" ? -1 : 1;
      if (page.expanded) page.scroll = Math.max(0, page.scroll + delta);
      else move(delta);
      return;
    }
    if (key === "enter" && item) {
      if (route.view === "Projects") {
        const prior = history.pop()!;
        page = emptyPage({ ...prior.route, project: item.project || undefined, fileProject: undefined, task: undefined });
        detail = undefined;
        refresh();
      } else if (!page.expanded) {
        page.listScroll = page.scroll;
        page.expanded = true;
        page.scroll = 0;
      } else if (item.id && item.target.kind !== "task") inspectTask(item);
      else back();
      return;
    }
    if (route.view === "Projects") return;
    if (!page.expanded && (key === "left" || key === "right")) {
      const view = views[(views.indexOf(route.view as typeof views[number]) + (key === "left" ? -1 : 1) + views.length) % views.length];
      open(emptyPage({ ...route, view, task: undefined }));
      return;
    }
    if (key === "p") return open(emptyPage({ ...route, view: "Projects" }));
    if (data === "/" || key === "/") {
      search = new Input();
      search.setValue(route.query);
      search.focused = true;
      return;
    }
    if (!page.expanded && (route.view === "Tasks" && key === "f" || route.view === "Decisions" && key === "tab")) {
      if (key === "f") route.finished = !route.finished;
      else route.allDecisions = !route.allDecisions;
      page.scroll = 0;
      refresh();
      return;
    }
    if (key === "v" && route.view !== "Files" && (item || route.project)) {
      open(emptyPage({ ...route, view: "Files", fileProject: item?.project, task: page.expanded ? task()?.id : undefined }));
      return;
    }
    if (!supportsWrites() || !writable()) return;
    if (session.uncertain) {
      if (key === "!") {
        staged = session.uncertain;
        message = "Uncertain result · retry identical request?";
      }
      return;
    }
    if (key === "n") return start("New task");
    const record = task();
    if (!record || !canEdit(record)) return;
    if (record.type_ !== "decision") {
      const action = edits.get(key ?? "");
      if (action) start(action);
    } else if (record.resolution === "answered") {
      if (key === "u") start("Reopen");
    } else if (key === "a") start("Write answer");
    else if (key === "o") choose(0);
    else if (key && /^[1-9]$/.test(key)) choose(Number(key) - 1);
  }

  function hints() {
    if (write) return ["Saving…"];
    if (search) return ["Enter search", "Esc cancel"];
    if (abandoning) return ["Ctrl-S abandon", "Esc cancel"];
    if (staged && staged === session.uncertain) return ["Ctrl-S retry", "d abandon", "Esc cancel", "PgUp/Dn review"];
    if (staged) return ["Ctrl-S confirm", "Esc back", "PgUp/Dn review"];
    if (form) return [form.stale ? "Ctrl-R adopt latest" : "Ctrl-S review", ...(form.multiple ? ["Tab field"] : []), "Esc back"];
    if (choice !== undefined) return ["↑↓ choose", "Ctrl-S save", "e edit", "a draft", "Esc cancel"];
    if (page.route.view === "Projects") return ["↑↓ select", "Enter use project", "Esc back"];
    const result: string[] = [];
    const record = task();
    if (supportsWrites() && session.uncertain) result.push("! retry");
    else if (supportsWrites() && record && canEdit(record)) {
      if (record.type_ === "decision") {
        if (record.resolution === "answered") result.push("u reopen");
        else {
          if (detail?.record?.options.length) result.push("1–9/o choose");
          result.push("a answer");
        }
      } else result.push("e edit", "s status", "m note", "c child", "q decision");
    }
    if (page.expanded) {
      if (current()?.id && current()?.target.kind !== "task") result.push("Enter task");
      result.push("PgUp/Dn scroll");
    } else {
      if (page.route.view === "Decisions") result.push("Tab " + (page.route.allDecisions ? "open" : "all"));
      if (page.route.view === "Tasks") result.push("f finished");
      result.push("↑↓ select", "Enter detail", "←→ view", "p project", "/ search");
    }
    if (page.route.view !== "Files" && (current() || page.route.project)) result.push(page.expanded && record ? "v task files" : "v project files");
    if (supportsWrites() && !session.uncertain) result.push("n new");
    return [...result, "r refresh", "Esc back"];
  }

  refresh();
  return {
    get capturesViewportInput() { return true; },
    invalidate() { previousWidth = 0; },
    setOnline(value: boolean) {
      if (online === value) return;
      online = value;
      if (value) refresh();
      else stopReading();
      redraw();
    },
    refresh,
    dispose() {
      disposed = true;
      saveDraft();
      stopReading();
      write?.abort();
    },
    handleInput(data: string) {
      if (disposed || write) return;
      if (!fits(previousWidth, Math.min(previousHeight, tui.terminal.rows))) {
        if (matchesKey(data, Key.escape)) host.done();
        return;
      }
      try {
        if (matchesKey(data, Key.f1)) help = !help;
        else if (help) {
          if (matchesKey(data, Key.escape)) help = false;
        } else if (search) {
          if (matchesKey(data, Key.escape)) search = undefined;
          else if (matchesKey(data, Key.enter)) {
            const query = search.getValue().trim();
            search = undefined;
            if (query) open(emptyPage({ ...page.route, view: "Search", query, task: undefined }));
          } else search.handleInput(data);
        } else if (matchesKey(data, Key.pageUp) || matchesKey(data, Key.pageDown)) {
          const delta = Math.max(1, Math.floor((tui.terminal.rows - 12) / 3));
          page.scroll = Math.max(0, page.scroll + (matchesKey(data, Key.pageUp) ? -delta : delta));
        } else if (form || staged || choice !== undefined) editInput(data);
        else navigate(data);
      } catch (error) {
        message = describe(error);
      }
      redraw();
    },
    render(width: number) {
      const rows = tui.terminal.rows;
      if (choice !== undefined && (previousWidth !== width || previousHeight !== rows)) page.scroll = -1;
      previousWidth = width;
      previousHeight = rows;
      return render({ page, detail, form, choice, review: staged, online, busy: !!read,
        help, search, message: message || (supportsWrites() && session.uncertain ? "Delivery uncertain · ! review" : ""), hints: hints() }, theme, width, rows);
    },
  };
}
