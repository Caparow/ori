import { READ_RETRY_MS, Refusal, transient, type Clients } from "ori-api";
import { tabCounts, unreadableProjects, workspaceAttention } from "./attention.js";
import { describe } from "./ledger.js";
import { UNREADABLE_TAB, type List } from "./page.js";

const UNREADABLE_CODES = ["unregistered_project", "project_unavailable"];

export function createAttention(host: {
  client(signal: AbortSignal): Clients;
  currentProject(): string | undefined;
  workspaceAttention(): ReturnType<typeof workspaceAttention>;
  activeProject(): string | undefined;
  projectTabs(): (string | undefined)[];
  syncPaletteCommands(change: () => void): void;
  redraw(): void;
}) {
  const { activeProject, projectTabs, syncPaletteCommands, redraw } = host;
  let counting: AbortController | undefined;
  let countsRetry: NodeJS.Timeout | undefined;
  // Why the counts of the page could not be read; the messages of other reads and actions stand before it.
  let countsFailure: string | undefined;

  function stopCounting() {
    clearTimeout(countsRetry);
    counting?.abort();
  }

  let attention: Record<string, string> = {};
  let decisions: Record<string, string> = {};
  let unreadable: ReadonlySet<string> = new Set();

  // The badge's read covers the working project, or every project when there is none. When the page's project is not
  // the working project, or another tab is open, the tabs need the read of all projects.
  function attentionReads(client: Clients, restart: boolean) {
    const scope = host.currentProject();
    const wide = scope === undefined || activeProject() !== scope
      || projectTabs().some(path => path !== undefined && path !== scope);
    // Share within this attempt. A badge read still in flight when a cursor went stale belongs to the previous one.
    let current: ReturnType<typeof workspaceAttention> | undefined;
    let everything: ReturnType<typeof workspaceAttention> | undefined;
    // The session cancels its shared read when the working project changes. That is no failure of this read,
    // which reads its own counts then.
    const shared = () => host.workspaceAttention().catch(error => {
      if (!(error instanceof DOMException && error.name === "AbortError")) throw error;
      return workspaceAttention(client, scope);
    });
    const working = () => current ??= restart ? workspaceAttention(client, scope) : shared();
    const all = scope === undefined ? working : () => everything ??= workspaceAttention(client);
    return { working, all, tabs: wide ? all : working };
  }

  function applyCounts(read: Awaited<ReturnType<typeof workspaceAttention>>, list?: List) {
    const unavailable = unreadableProjects(read);
    for (const path of list?.unreadablePaths ?? []) unavailable.add(path);
    syncPaletteCommands(() => {
      unreadable = unavailable;
      ({ attention, decisions } = tabCounts(read, unavailable));
    });
  }

  // A refusal that says the project cannot be read marks its tab until the next read of the counts.
  function markRefused(error: unknown, project: string | undefined) {
    if (project === undefined || !(error instanceof Refusal) || !UNREADABLE_CODES.includes(error.failure.code)) return false;
    attention = { ...attention, [project]: UNREADABLE_TAB };
    syncPaletteCommands(() => { unreadable = new Set([...unreadable, project]); });
    return true;
  }

  // A read of counts that failed says why and runs again when the failure can pass.
  function countsFailed(error: unknown, attempt: number, again: (attempt: number) => Promise<void>) {
    countsFailure = describe(error);
    if (transient(error) && attempt < READ_RETRY_MS.length) countsRetry = setTimeout(() => void again(attempt + 1), READ_RETRY_MS[attempt]);
  }

  // The counts of a page without a list are read beside its task, so they neither delay it nor fail it.
  async function readCounts(attempt: number) {
    const controller = new AbortController();
    counting = controller;
    const { signal } = controller;
    const client = host.client(signal);
    try {
      const tabs = await attentionReads(client, false).tabs();
      if (signal.aborted) return;
      applyCounts(tabs);
      countsFailure = undefined;
    } catch (error) {
      if (signal.aborted) return;
      markRefused(error, activeProject());
      countsFailed(error, attempt, readCounts);
    }
    redraw();
  }

  return {
    attentionReads, applyCounts, markRefused, stopCounting, readCounts,
    get tabs() { return { attention, decisions, unreadable }; },
    get failure() { return countsFailure; },
    clearFailure() { countsFailure = undefined; },
  };
}
