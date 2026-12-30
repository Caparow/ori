import { input, type Clients, TaskService, type TaskSummary, type TaskDetail, type ListedLink, type UnavailableProject } from "ori-api";
import { draftKey, previousDraft, type Draft, type WorkbenchSession } from "./session.js";
import { sourceOf } from "./attention.js";
import { unavailableDetail } from "./inspect.js";
import { COLLAPSED_UNREADABLE, UNAVAILABLE_ROW_KEY, unavailableSummary, type Detail, type ReaderState } from "./page.js";
import { SingleLineInput } from "./form.js";
import { bound, isLeave, KEYS, keyLabel, normalizeKey } from "./keys.js";
import { hasMore, PAGE_STEP, PagedRead, position, selectionAfter, windowAfter, type ListWindow, type PageKey, type Paging, LIST_LIMIT, readPages, scopedPage } from "./paging.js";
import { clampIndex, linkIdentity, shortestSuffixes, linkLabel } from "./vocabulary.js";
import { TOP_LEVEL, type Choice } from "./fields.js";

function paletteUnavailable(reports: readonly UnavailableProject[] | undefined, registered: readonly string[]) {
  if (!reports?.length) return;
  const projects = new Map(reports.map(item => [item.project, item.error]));
  const labels = shortestSuffixes([...registered, ...projects.keys()]);
  const sources = [...projects].map(([project, error]) => ({ label: labels.get(project)!, source: sourceOf(error) }));
  const summary = unavailableSummary(sources.map(({ label }) => label));
  if (projects.size >= COLLAPSED_UNREADABLE) return { summary, sources };
  const [{ source }] = sources;
  return { message: [summary, source.cause, source.fix].filter(Boolean).join(" · ") };
}

export type Picker = { kind: "commands" } | { kind: "parent" | "links"; task: TaskDetail };

export type Entry = { kind: "task"; item: TaskSummary; label: string }
  | { kind: "parent"; choice: Choice; label: string }
  | { kind: "link"; link: ListedLink; label: string };

export function matches(label: string, text: string) {
  const haystack = label.toLowerCase();
  return text.toLowerCase().split(/\s+/).every(word => haystack.includes(word));
}

function parentFilter(task: TaskDetail) {
  const excluded = new Set([task.id]);
  return (item: TaskSummary) => {
    // Ancestors come before their descendants, also across pages. Those that do not match only lead to the excluded branch.
    if (item.parent && excluded.has(item.parent)) excluded.add(item.id);
    return !item.context && !excluded.has(item.id) && item.id !== task.parent;
  };
}

function taskEntries(picker: Picker, items: TaskSummary[], registered: readonly string[], text: string): Entry[] {
  if (picker.kind === "commands") {
    if (!items.length) return [];
    const labels = shortestSuffixes([...registered, ...items.map(item => item.project)]);
    return items.map(item => ({ kind: "task", item, label: item.id + "  " + item.title + "  ·  " + labels.get(item.project)! }));
  }
  const entries: Entry[] = [];
  const parent = (value: string, label: string) => entries.push({ kind: "parent", choice: { value, label }, label });
  const eligible = parentFilter(picker.task);
  if (picker.task.parent && matches(TOP_LEVEL, text)) parent(TOP_LEVEL, TOP_LEVEL);
  for (const item of items) if (eligible(item)) parent(item.id, item.id + "  " + item.title);
  return entries;
}

export function readChoices(client: Clients, picker: Picker, text: string, registered: readonly string[], paging: Paging) {
  return readPages(paging, async reader => {
    let entries: Entry[];
    if (picker.kind === "links") {
      const { project, id } = picker.task;
      const links = await reader.read("links", cursor => client.tasks.taskLinksJson(input(TaskService.methods.tasklinks.In,
        { project, task: id, limit: LIST_LIMIT, cursor })).then(scopedPage));
      entries = links.map(link => ({ kind: "link", link, label: linkLabel(link.edge, id) + " " + link.peer.id }));
    } else {
      const words = text.trim() || undefined;
      const scope = picker.kind === "commands" ? { all: true, projectOrder: [] }
        : { project: picker.task.project, excludeDecisions: true, treeContext: words ? true : undefined };
      const tasks = await reader.read("tasks", cursor => client.tasks.taskListJson(input(TaskService.methods.tasklist.In,
        { ...scope, cursor, view: "current", words, limit: LIST_LIMIT })),
        picker.kind === "commands" ? undefined : (prior, added) => {
          const eligible = parentFilter(picker.task);
          prior.forEach(eligible);
          return added.some(eligible);
        });
      entries = taskEntries(picker, tasks, registered, text);
    }
    return { entries, pages: reader.pages };
  });
}

export type PaletteItem = { project?: string; identity: string; key: string; label: string; group: string; more?: boolean; run(): void };

export interface Palette extends ListWindow {
  picker: Picker;
  input: SingleLineInput;
  details: boolean;
  warning?: string;
  summary?: PaletteItem;
  diagnosis?: { detail: Detail; reader: ReaderState };
  items: PaletteItem[];
  index: number;
}

export function scrollDiagnosis(reader: ReaderState, key: string | undefined) {
  if (key === KEYS.home || key === KEYS.first) reader.scroll = 0;
  else if (key === KEYS.end || key === KEYS.last) reader.scroll = Number.MAX_SAFE_INTEGER;
  else if (key === KEYS.up || key === KEYS.upAlt) reader.scroll--;
  else if (key === KEYS.down || key === KEYS.downAlt) reader.scroll++;
  else if (key === KEYS.pageUp) reader.scroll -= PAGE_STEP;
  else if (key === KEYS.pageDown) reader.scroll += PAGE_STEP;
}

export function createPalette(session: WorkbenchSession, host: {
  client(signal: AbortSignal): Clients;
  readonly registered: readonly string[];
  available(): boolean;
  beforeRead(): Promise<void> | undefined;
  redraw(): void;
  detailsVisible(): boolean;
  paletteEntries(open: Palette): PaletteItem[];
  selectEntry(open: Palette, entry: Entry): void;
  moveDraft(task: TaskDetail, text: string): Draft;
  opened(restored: boolean): void;
  pageAction(): { key: PageKey } | undefined;
  clearMessage(): void;
  queryChanged(): void;
}) {
  const { available, beforeRead, redraw, paletteEntries, selectEntry, pageAction } = host;
  let palette: Palette | undefined;

  function positionChoices(open: Palette, prior: PaletteItem[], items: PaletteItem[], key: string | undefined) {
    const top = prior[open.top ?? -1];
    windowAfter(open, top && !top.more ? items.findIndex(item => item.identity === top.identity) : -1, items.length);
    const index = items.findIndex(item => item.identity === key);
    open.index = index >= 0 ? index : clampIndex(open.index, items.length);
  }

  function paletteMatches(open: Palette) {
    const commands = open.picker.kind === "commands"
      ? paletteEntries(open).filter(item => matches(item.label + " " + item.group, open.input.getValue())) : [];
    const items = [...commands, ...open.items];
    if (open.summary) items.unshift(open.summary);
    if (moreChoices(open)) items.push({ group: "", key: "", identity: "more", label: "Load more", more: true, run: () => choices.request(choiceKey(open), true) });
    return items;
  }

  // Notices can change the space for details even without a resize.
  function syncPaletteLayout() {
    const open = palette;
    if (open?.picker.kind !== "commands") return;
    const details = host.detailsVisible();
    if (details !== open.details) syncPaletteCommands(() => { open.details = details; });
  }

  function syncPaletteCommands(change: () => void, scopeChanged?: boolean) {
    const open = palette;
    if (!open) return change();
    const query = open.input.getValue();
    const prior = open.picker.kind === "commands" ? paletteMatches(open) : undefined;
    change();
    const changed = prior && scopeChanged;
    if (changed || query !== open.input.getValue()) {
      choices.open();
      open.warning = undefined;
      open.summary = open.diagnosis = undefined;
      if (changed) {
        const listed = new Set(host.registered);
        open.items = open.items.filter(item => item.project && listed.has(item.project));
        positionChoices(open, prior, paletteMatches(open), prior[open.index]?.identity);
      } else {
        open.items = [];
        open.index = 0;
        open.top = undefined;
        host.queryChanged();
      }
      choices.refresh();
    } else if (prior) {
      positionChoices(open, prior, paletteMatches(open), prior[open.index]?.identity);
    }
  }

  const choiceKey = (open: Palette) => open.picker.kind === "links" ? "links" : "tasks";
  const moreChoices = (open: Palette) => choices.hasFailure || hasMore(choices.pages ?? {}, choiceKey(open));
  const selectedChoice = () => paletteMatches(palette!)[palette!.index]?.identity;
  const choices = new PagedRead<Awaited<ReturnType<typeof readChoices>>>({
    available, beforeRead, redraw, selected: selectedChoice,
    read: (signal, paging) => readChoices(host.client(signal), palette!.picker, palette!.input.getValue(), host.registered, paging),
    apply(result, pending) {
      const open = palette!;
      const previous = open.items;
      const prior = paletteMatches(open);
      const selected = pending || open.items.length ? prior[open.index]?.identity : undefined;
      open.items = result.entries.map(entry => ({
        project: entry.kind === "task" ? entry.item.project : undefined,
        identity: entry.kind === "task" ? JSON.stringify([entry.item.project, entry.item.id])
          : entry.kind === "parent" ? entry.choice.value : linkIdentity(entry.link.edge),
        key: "", label: entry.label, group: entry.kind === "task" ? "Task" : entry.kind === "link" ? "Link" : "New parent",
        run: () => selectEntry(open, entry),
      }));
      const key = selectionAfter(selected, !!pending?.selectAdded, () => ({
        previousKeys: new Set(previous.map(item => item.identity)),
        nextRows: open.items.map(item => ({ key: item.identity })),
      }));
      const problem = paletteUnavailable(result.pages.tasks?.unavailable, host.registered);
      open.warning = problem?.message;
      if (open.diagnosis) {
        if (problem?.sources) open.diagnosis.detail = unavailableDetail(problem.sources);
        else open.diagnosis = undefined;
      }
      open.summary = problem?.sources ? { identity: UNAVAILABLE_ROW_KEY, key: "", group: "", label: problem.summary,
        run: () => { open.diagnosis = { detail: unavailableDetail(problem.sources), reader: { scroll: 0 } }; } } : undefined;
      positionChoices(open, prior, paletteMatches(open), key);
    },
  });

  function openPicker(picker: Picker) {
    const input = new SingleLineInput();
    input.focused = picker.kind !== "links";
    const saved = picker.kind === "parent" && previousDraft(session, host.moveDraft(picker.task, ""));
    if (saved) input.setValue(saved.fields[0].value);
    host.opened(!!saved);
    palette = { picker, input, details: host.detailsVisible(), items: [], index: 0 };
    choices.refresh();
  }

  function discardPalette() {
    choices.open();
    palette = undefined;
  }

  function closePalette(open: Palette) {
    discardPalette();
    if (open.picker.kind === "parent") {
      const draft = host.moveDraft(open.picker.task, open.input.getValue());
      if (draft.dirty) session.drafts.set(draftKey(draft), draft);
      else session.drafts.delete(draftKey(draft));
    }
  }

  function paletteMenu() {
    const open = palette!;
    const items = paletteMatches(open);
    const name = open.picker.kind === "commands" ? keyLabel("commands") : open.picker.kind === "links" ? "Remove a link…" : "Find a parent  ";
    const more = moreChoices(open);
    const count = position(items.map(item => !!item.more), open.index);
    return { items, diagnosis: open.diagnosis, index: open.index, loading: choices.running, top: open.top,
      title: name + open.input.getValue() + "  ·  " + count + (choices.running && !more ? "  Loading…" : "") };
  }

  function moveChoice(open: Palette, index: number) {
    if (open.index !== index) choices.selectionMoved();
    open.index = index;
  }

  function paletteInput(data: string) {
    const open = palette!;
    const items = paletteMatches(open);
    const key = normalizeKey(data);
    const links = open.picker.kind === "links";
    if (open.diagnosis) {
      const { reader } = open.diagnosis;
      if (isLeave(data)) closePalette(open);
      else if (key === KEYS.refresh) {
        open.diagnosis = undefined;
        choices.refresh();
      } else if (key === KEYS.back || key === KEYS.left) open.diagnosis = undefined;
      else scrollDiagnosis(reader, key);
      return;
    }
    const next = key === KEYS.more && pageAction();
    if (next) return choices.request(next.key, !!items[open.index]?.more);
    if (isLeave(data) || (links && key === KEYS.left)) {
      closePalette(open);
      host.clearMessage();
    } else if (key === KEYS.home || key === KEYS.end || (links && (key === KEYS.first || key === KEYS.last))) {
      moveChoice(open, key === KEYS.home || key === KEYS.first ? 0 : Math.max(0, items.length - 1));
    } else if (key === KEYS.up || key === KEYS.down || (links && (key === KEYS.downAlt || key === KEYS.upAlt))) {
      moveChoice(open, clampIndex(open.index + (key === KEYS.up || key === KEYS.upAlt ? -1 : 1), items.length));
    } else if (bound(data, "pageUp") || bound(data, "pageDown")) {
      moveChoice(open, clampIndex(open.index + (bound(data, "pageUp") ? -PAGE_STEP : PAGE_STEP), items.length));
    } else if (key === KEYS.enter || (links && key === KEYS.right) || (open.picker.kind !== "commands" && bound(data, "submit"))) {
      const chosen = items[open.index];
      if (!chosen) return;
      if (!chosen.more && chosen.identity !== UNAVAILABLE_ROW_KEY && open.picker.kind === "commands") closePalette(open);
      chosen.run();
    } else if (!links) {
      syncPaletteCommands(() => open.input.handleInput(data));
    }
  }

  return {
    get current() { return palette; },
    place(top: number | undefined) { if (palette) palette.top = top; },
    openPicker, closePalette, discardPalette,
    paletteMatches, syncPaletteLayout, syncPaletteCommands, choiceKey, moreChoices, choices, paletteMenu, moveChoice, paletteInput,
  };
}
