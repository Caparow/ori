import { READ_RETRY_MS, Refusal, transient, type Artifact, type ArtifactVersion, type DecisionSummary, type Event, type FlowSummary,
  type SearchHit, type ListedLink, type TaskSummary, type UnavailableProject } from "ori-api";
import { clampIndex } from "./vocabulary.js";

export const LIST_LIMIT = 50n;
export const READER_LIMIT = 16n;
export const REVISION_LIMIT = 20n;
export const ACTIVITY_LIMIT = 25n;
export const ATTENTION_LIMIT = 10n;
export const PAGE_STEP = 10;
const MAX_EMPTY_PAGES = 15;

interface Items {
  tasks: TaskSummary;
  [branch: `branch:${string}`]: TaskSummary;
  decisions: DecisionSummary;
  blocked: TaskSummary;
  waiting: FlowSummary;
  progress: TaskSummary;
  flows: FlowSummary;
  timeline: Event;
  search: SearchHit;
  files: Artifact;
  children: TaskSummary;
  links: ListedLink;
  notes: Event;
  logs: Event;
  flowEvents: Event;
  revisions: ArtifactVersion;
}

export type PageKey = keyof Items;
export interface More { kind: "more"; page: PageKey }

interface Part<T> {
  items: T[];
  nextCursor?: string;
  nextProject?: string;
  unavailable: UnavailableProject[];
  warnings?: string[];
}

export function scopedPage<T>({ items, nextCursor }: { items: T[]; nextCursor?: string; unavailable?: never }): Part<T> {
  return { items, nextCursor, unavailable: [] };
}

interface Page<T> extends Part<T> {
  warnings: string[];
  loaded: number;
}

export type Pages = { [K in PageKey]?: Page<Items[K]> };

export interface Paging {
  previous?: Pages;
  more?: PageKey;
  reuse?: boolean;
  onRestart?(): void;
}

// A page asked for and not yet shown.
export interface PageRequest {
  key: PageKey;
  selectAdded: boolean;
  // The key of the row selected when the page was asked for.
  selected: string | undefined;
  // The folded row that opens once its branch is read.
  unfold?: string;
}

export interface ListWindow {
  top?: number;
}

// Stay at the start until scrolled. Then follow the first record, falling back to its slot.
export function windowAfter(window: ListWindow, first: number, count: number) {
  if (window.top !== undefined && window.top > 0) window.top = first >= 0 ? first : clampIndex(window.top, count);
}

// "read" reads the loaded pages again, "page" only the requested one.
export type ReadKind = "read" | "page";

// A failure without an error says that the daemon was offline.
export interface ReadFailure { kind: ReadKind; key?: PageKey; error?: unknown }

interface PagedView<T> {
  available(): boolean;
  // What a read has to wait for before it starts, if anything. The read counts as running meanwhile.
  beforeRead(): Promise<void> | undefined;
  redraw(): void;
  selected(): string | undefined;
  read(signal: AbortSignal, paging: Paging): Promise<T>;
  // `pending.selectAdded` is false when the selection has moved since the request.
  apply(result: T, pending: PageRequest | undefined, kind: ReadKind): void;
  failed?(error: unknown, kind: ReadKind): void;
}

// The key of the first added row when that is to be selected and there is one, else the key selected before.
export function selectionAfter(selectedKey: string | undefined, selectAdded: boolean,
  rows: () => { previousKeys: ReadonlySet<string>; nextRows: readonly { key: string; more?: boolean }[] }) {
  if (!selectAdded) return selectedKey;
  const { previousKeys, nextRows } = rows();
  const added = nextRows.find(row => !row.more && !previousKeys.has(row.key));
  return added?.key ?? selectedKey;
}

// The one owner of the page loads of a list: what is loaded, asked for, running and failed.
// A refresh reads the requested page too, whichever of the two was asked for first, so neither is lost.
export class PagedRead<T extends { pages?: Pages }> {
  private controller?: AbortController;
  private retry?: NodeJS.Timeout;
  private requested?: PageRequest & { moved?: boolean };
  private loaded?: Pages;
  private failedRead?: ReadFailure;
  private failedPage?: ReadFailure;

  constructor(private readonly view: PagedView<T>) {}

  get pages() { return this.loaded; }
  get pending() { return this.requested; }
  get running() { return this.controller !== undefined; }
  get readFailure() { return this.failedRead; }
  get pageFailure() { return this.failedPage; }
  get hasFailure() { return !!(this.failedRead || this.failedPage); }
  // The page whose Load more row says that it is being read.
  get loading() { return this.running && !this.requested?.unfold ? this.requested?.key : undefined; }

  // Turns to another place or record, of which these pages were loaded before.
  open(pages?: Pages) {
    this.cancel();
    this.loaded = pages;
  }

  request(key: PageKey, selectAdded: boolean, unfold?: string) {
    if (this.running && this.requested) return;
    const unfinished = this.running || !!this.failedRead;
    this.requested = { key, selectAdded, selected: this.view.selected(), unfold };
    void this.load(unfinished ? "read" : "page", 0);
  }

  selectionMoved() {
    if (this.requested) {
      this.requested.selectAdded = false;
      this.requested.moved = true;
    }
    this.failedPage = undefined;
  }

  refresh() {
    void this.load("read", 0);
  }

  cancel() {
    this.interrupt();
    this.requested = undefined;
    this.failedRead = this.failedPage = undefined;
  }

  goOffline() {
    if (this.requested || this.running) this.recordFailure(this.requested ? "page" : "read");
    this.interrupt();
  }

  private interrupt() {
    clearTimeout(this.retry);
    this.controller?.abort();
    this.controller = undefined;
  }

  private async load(kind: ReadKind, attempt: number) {
    this.interrupt();
    if (!this.view.available()) {
      this.recordFailure(this.requested ? "page" : kind);
      return this.view.redraw();
    }
    const controller = new AbortController();
    const { signal } = controller;
    this.controller = controller;
    this.failedRead = undefined;
    // Refreshing loaded rows does not retry a failed continuation.
    if (this.requested || !this.failedPage?.key) this.failedPage = undefined;
    this.view.redraw();
    let delivered = kind;
    try {
      const wait = this.view.beforeRead();
      if (wait) {
        await wait;
        if (signal.aborted) return;
      }
      const result = await this.view.read(signal, {
        previous: this.loaded, more: this.requested?.key, reuse: kind === "page",
        onRestart() { delivered = "read"; },
      });
      if (signal.aborted) return;
      this.controller = undefined;
      this.accept(result, delivered);
    } catch (error) {
      if (signal.aborted) return;
      this.controller = undefined;
      this.fail(error, delivered, attempt);
    }
    this.view.redraw();
  }

  private accept(result: T, kind: ReadKind) {
    const pending = this.requested;
    // The rows of the view, and with them its selection, can depend on what is loaded.
    if (pending && pending.selected !== this.view.selected()) this.selectionMoved();
    this.loaded = result.pages;
    if (this.failedPage?.key && !hasMore(this.loaded ?? {}, this.failedPage.key)) this.failedPage = undefined;
    this.requested = undefined;
    this.view.apply(result, pending, kind);
  }

  private recordFailure(kind: ReadKind, error?: unknown) {
    const failure: ReadFailure = { kind };
    if (error !== undefined) failure.error = error;
    if (kind === "read") {
      this.failedRead = failure;
      return;
    }
    const pending = this.requested;
    if (pending && !pending.unfold && !pending.moved) failure.key = pending.key;
    this.failedPage = failure;
    this.requested = undefined;
  }

  // A refresh runs again when its failure can pass; a requested page waits for the owner to ask again.
  private fail(error: unknown, kind: ReadKind, attempt: number) {
    this.recordFailure(kind, error);
    if (kind === "read" && transient(error) && attempt < READ_RETRY_MS.length) {
      this.retry = setTimeout(() => void this.load(kind, attempt + 1), READ_RETRY_MS[attempt]);
    } else if (this.requested) this.recordFailure("page", error);
    this.view.failed?.(error, kind);
  }
}

export function hasMore(pages: Pages, key: PageKey) {
  return pages[key]?.nextCursor !== undefined;
}

export function continuation(keys: readonly (PageKey | undefined)[], index: number, focused: PageKey | undefined, retry: PageKey | undefined) {
  if (retry && keys.includes(retry)) return retry;
  if (focused && keys.includes(focused)) return focused;
  return keys.find((key, i) => key && i > index) ?? keys.find(Boolean);
}

export function formatPosition(selected: number, count: number, more: boolean) {
  return selected + "/" + count + (more ? "+" : "");
}

export function position(continuations: readonly boolean[], index: number) {
  let selected = 0;
  let count = 0;
  continuations.forEach((more, i) => {
    if (!more) count++;
    if (i === index) selected = count;
  });
  return formatPosition(selected, count, count < continuations.length);
}

// Build the replacement separately. A stale cursor invalidates even the pages before it.
export async function readPages<T>(paging: Paging, render: (reader: PageReader) => Promise<T>): Promise<T> {
  try {
    return await render(new PageReader(paging, false));
  } catch (error) {
    if (!(error instanceof Refusal) || error.failure.code !== "cursor_stale") throw error;
    paging.onRestart?.();
    return render(new PageReader(paging, true));
  }
}

export class PageReader {
  readonly pages: Pages;

  constructor(private readonly paging: Paging, readonly restart: boolean) {
    this.pages = !restart && paging.reuse ? { ...paging.previous } : {};
  }

  async read<K extends PageKey>(key: K, request: (cursor: string | undefined) => Promise<Part<Items[K]>>,
    visible?: (items: Items[K][], added: Items[K][]) => boolean): Promise<Items[K][]> {
    const prior = this.paging.previous?.[key];
    const append = this.paging.more === key;
    const reuse = !this.restart && this.paging.reuse;
    if (prior && reuse && !append) return prior.items;
    const base = reuse ? prior : undefined;
    const items = base ? [...base.items] : [];
    const warnings = new Set(base?.warnings);
    const unavailable = base ? [...base.unavailable] : [];
    let cursor = base?.nextCursor;
    let nextProject: string | undefined;
    let loaded = base?.loaded ?? 0;
    const wanted = Math.max(1, (prior?.loaded ?? 0) + Number(append));
    if (base && cursor === undefined) throw new Error("No next page for " + key);
    for (let checked = 0; ; ) {
      const part = await request(cursor);
      loaded++;
      for (const warning of part.warnings ?? []) warnings.add(warning);
      unavailable.push(...part.unavailable);
      let complete = part.nextCursor === undefined;
      if (!complete && loaded >= wanted) {
        complete = ++checked >= MAX_EMPTY_PAGES || (visible ? visible(items, part.items) : part.items.length > 0);
      }
      items.push(...part.items);
      cursor = part.nextCursor;
      nextProject = part.nextProject;
      if (complete) break;
    }
    const page: Page<Items[K]> = { items, loaded, nextCursor: cursor, nextProject, warnings: [...warnings], unavailable };
    this.pages[key] = page as Pages[K];
    return items;
  }
}
