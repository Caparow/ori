import { basename } from "node:path";
import { isDeepStrictEqual } from "node:util";
import type { ExtensionAPI, ExtensionContext } from "@earendil-works/pi-coding-agent";
import { Changes, Daemon, DecisionService, ProjectService, READ_RETRY_MS, Refusal, TaskService,
  input, pages, transient, type Clients } from "ori-api";
import { flowSection } from "./flows.js";

interface ProjectSnapshot {
  label: string;
  title: string;
  summary: string;
  counts: string;
  stale: boolean;
  sections: readonly { heading: string; lines: readonly string[] }[];
}

const REQUEST = "ponygirls-cuckoo:project:v1";
const SESSION_CHECK_MS = 1000;
const URGENCY = ["BLOCKED", "IN-PROGRESS", "PLANNED", "PAUSED", "CLOSED"];
const ids = new Intl.Collator("en", { numeric: true });

function counted(count: number, noun: string) {
  return `${count.toLocaleString("en-US")} ${noun}${count === 1 ? "" : "s"}`;
}

async function baseSnapshot(client: Clients, project: string) {
  const [roots, open] = await Promise.all([
    pages(cursor => client.tasks.taskListJson(input(TaskService.methods.tasklist.In,
      { project, root: true, view: "current", cursor }))),
    pages(cursor => client.decisions.taskDecisionsJson(input(DecisionService.methods.taskdecisions.In,
      { project, state: "open", cursor }))),
  ]);
  // Each cursor pins one list. The two lists must also agree with each other.
  for (const page of [...roots, ...open]) {
    if (page.project !== project || page.unavailable.length || page.items.some(item => item.project !== project))
      throw new Error("Expected a single available Ori project");
    if (page.generation !== roots[0].generation) throw new Error("Ori changed during refresh");
  }
  const decisions = open.flatMap(page => page.items)
    .sort((a, b) => ids.compare(a.id, b.id))
    .map(item => `${item.id} DECISION ${item.title}`);
  const tasks = roots.flatMap(page => page.items)
    .filter(item => item.parent === undefined && item.type_ !== "decision")
    .map(({ id, title, status }) => ({ id, title, status: status.toUpperCase() }))
    .sort((a, b) => URGENCY.indexOf(a.status) - URGENCY.indexOf(b.status) || ids.compare(a.id, b.id))
    .map(item => `${item.id} ${item.status} ${item.title}`);
  const sections = [{ heading: "Decisions", lines: decisions }, { heading: "Tasks", lines: tasks }]
    .filter(section => section.lines.length);
  const summary = basename(project) || project;
  const value: ProjectSnapshot = {
    label: "ori", title: "Ori · " + summary, summary, stale: false,
    counts: counted(tasks.length, "task") + " · " + counted(decisions.length, "decision"),
    sections,
  };
  return { value, generation: roots[0].generation };
}

function start(pi: ExtensionAPI, ctx: ExtensionContext, request: typeof fetch) {
  const { cwd, sessionManager } = ctx;
  const sessionId = sessionManager.getSessionId();
  const listeners = new Set<() => void>();
  let stopped = false;
  let current: ProjectSnapshot | undefined;
  let project: string | undefined;
  let reading: AbortController | undefined;
  let retry: NodeJS.Timeout | undefined;
  let failures = 0;
  const source = {
    read: () => active() ? current : undefined,
    subscribe(changed: () => void) {
      if (active()) listeners.add(changed);
      return () => listeners.delete(changed);
    },
  };

  function active() {
    if (stopped) return false;
    try {
      if (ctx.mode === "tui" && ctx.cwd === cwd && ctx.sessionManager === sessionManager &&
          sessionManager.getSessionId() === sessionId) return true;
    } catch (error) {
      // SDK disposal can invalidate the context without session_shutdown.
      if (!(error instanceof Error && error.message.includes("This extension ctx is stale"))) throw error;
    }
    listeners.clear();
    stop();
    return false;
  }

  // Pagination and stream reconnection can start requests between observer callbacks.
  const daemon = new Daemon(process.env.ORI_PORT, async (url, init) => {
    if (!active()) throw new DOMException("Cuckoo session ended", "AbortError");
    init?.signal?.throwIfAborted();
    return request(url, init);
  });

  function publish(value: ProjectSnapshot | undefined) {
    if (value === current) return;
    current = value;
    for (const changed of listeners) changed();
  }

  function stale() {
    if (current && !current.stale) publish({ ...current, stale: true });
  }

  function cancel() {
    reading?.abort();
    reading = undefined;
    clearTimeout(retry);
  }

  async function refresh() {
    if (!active() || reading || !changes.online) return;
    clearTimeout(retry);
    reading = new AbortController();
    const { signal } = reading;
    const client = daemon.client(signal);
    try {
      const { root, registered } = await client.projects.projectResolveJson(
        input(ProjectService.methods.projectresolve.In, { directory: cwd }));
      if (signal.aborted || !active()) return;
      const resolved = registered ? root : undefined;
      if (project !== resolved) publish(undefined);
      project = resolved;
      if (!project) return;
      const { value, generation } = await baseSnapshot(client, project);
      if (signal.aborted || !active()) return;
      failures = 0;
      // Keep existing observations on screen when the base hasn't changed.
      if (!current || current.counts !== value.counts || !isDeepStrictEqual(current.sections.slice(0, value.sections.length), value.sections))
        publish(value);
      const flows = await flowSection({ client, project, generation, signal, populated: value.sections.length > 0 });
      if (signal.aborted || !active()) return;
      publish(flows ? { ...value, sections: [...value.sections, flows] } : value);
    } catch (error) {
      if (signal.aborted || !active()) return;
      cancel();
      if (error instanceof Refusal && error.failure.code === "unregistered_project") {
        project = undefined;
        publish(undefined);
        return;
      }
      stale();
      if (transient(error) || failures < READ_RETRY_MS.length)
        retry = setTimeout(refresh, READ_RETRY_MS[Math.min(failures++, READ_RETRY_MS.length - 1)]);
    } finally {
      if (!signal.aborted) reading = undefined;
    }
  }

  const changes = new Changes(daemon, {
    online(online) {
      if (!active()) return;
      if (online) void refresh();
      else {
        cancel();
        stale();
      }
    },
    invalidate() {
      if (!active()) return;
      cancel();
      if (project && !changes.projects.includes(project)) publish(undefined);
      else stale();
    },
    changed: refresh,
  });
  const unsubscribe = pi.events.on(REQUEST, request => {
    if (active() && request && typeof request === "object" && "cwd" in request && request.cwd === cwd &&
        "sessionId" in request && request.sessionId === sessionId && "accept" in request && typeof request.accept === "function") {
      request.accept(source);
      void refresh();
    }
  });
  const check = setInterval(active, SESSION_CHECK_MS);
  check.unref();
  changes.setActive(true);
  function stop() {
    if (stopped) return;
    stopped = true;
    clearInterval(check);
    unsubscribe();
    changes.setActive(false);
    cancel();
    publish(undefined);
    listeners.clear();
  }
  return stop;
}

export default function oriPonyCuckoo(pi: ExtensionAPI) {
  let stop: (() => void) | undefined;
  function shutdown() {
    stop?.();
    stop = undefined;
  }
  pi.on("session_start", (_event, ctx) => {
    shutdown();
    if (ctx.mode === "tui") stop = start(pi, ctx, fetch);
  });
  pi.on("session_shutdown", shutdown);
}
