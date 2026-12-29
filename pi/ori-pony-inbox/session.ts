import { existsSync, lstatSync, mkdirSync, statSync } from "node:fs";
import { join } from "node:path";
import type { ExtensionContext } from "@earendil-works/pi-coding-agent";
import { Changes, input, ProjectService, type Daemon } from "ori-api";
import type { Inbox, Questions } from "./inbox.js";
import type { Sync } from "./sync.js";

const POLL_MS = 1000; // Same cadence as /inbox.
const PRIVATE = 0o700;

function metadataPath(agentDir: string) {
  const dir = join(agentDir, "ori-pony-inbox");
  mkdirSync(dir, { recursive: true, mode: PRIVATE });
  const info = lstatSync(dir);
  if (!info.isDirectory() || info.uid !== process.getuid!() || (info.mode & 0o077))
    throw new Error("Expected a private directory owned by the current user at " + dir);
  return join(dir, "links.sqlite");
}

interface Binding {
  project: string;
  store: Questions;
  sync: Sync;
}

export function notify(ctx: ExtensionContext, message: string) {
  ctx.ui.notify("Ori Inbox: " + message.replace(/[\p{Cc}\p{Cf}]/gu, " "), "warning");
}

export function watch(ctx: ExtensionContext, daemon: Daemon, inbox: Inbox, agentDir: string, Mirror: typeof Sync) {
  const { cwd, sessionManager } = ctx;
  const session = sessionManager.getSessionId();
  let stopped = false;
  let binding: Binding | undefined;
  let active: AbortController | undefined;
  let running: Promise<void> | undefined;
  let queued = false;
  let retry = false;
  let generation: string | undefined;
  let failure: string | undefined;
  let registry: readonly string[] = [];
  const identities = new Map<string, string>();

  function current() {
    if (stopped) return false;
    try {
      if (ctx.mode === "tui" && ctx.hasUI && ctx.cwd === cwd && ctx.sessionManager === sessionManager &&
          sessionManager.getSessionId() === session) return true;
    } catch (error) {
      // Pi can dispose a context without a session_shutdown event.
      if (!(error instanceof Error && error.message.includes("This extension ctx is stale"))) throw error;
    }
    void stop();
    return false;
  }

  function warn(message: string) {
    if (current()) notify(ctx, message);
  }

  function failed(error: unknown) {
    const message = String(error);
    if (message !== failure) warn(message);
    failure = message;
  }

  function release() {
    const previous = binding;
    binding = undefined;
    previous?.sync.close();
  }

  function pause(message: string) {
    release();
    failed(message);
    return undefined;
  }

  function bind(project: string) {
    const nativeProject = inbox.projectFor(cwd);
    if (cwd !== project && inbox.projectFor(project) !== nativeProject)
      return pause("The working directory and Ori root belong to different Inbox projects: " + project);
    if (nativeProject !== project && !existsSync(join(project, ".git")))
      return pause("Register the Git worktree root in Ori before syncing " + project);
    for (const other of registry) {
      if (other === project) continue;
      // Native Git discovery starts a process. Reuse other roots' identities until the registry changes.
      if (!identities.has(other)) {
        if (!statSync(other, { throwIfNoEntry: false })) continue;
        identities.set(other, inbox.projectFor(other));
      }
      if (identities.get(other) === nativeProject)
        return pause("Multiple Ori projects share one Inbox: " + project + " and " + other);
    }
    const store = inbox.questions();
    if (store.project !== nativeProject)
      return pause("The Inbox project changed. Use /reload before syncing " + project);
    if (binding && binding.project === project && binding.store === store) return binding;
    release();
    const sync = new Mirror({ project, store, path: metadataPath(agentDir), warn });
    return binding = { project, store, sync };
  }

  async function run() {
    active = new AbortController();
    const { signal } = active;
    const client = daemon.client(signal);
    registry = changes.projects;
    retry = false;
    try {
      const { root, registered } = await client.projects.projectResolveJson(
        input(ProjectService.methods.projectresolve.In, { directory: cwd }));
      if (signal.aborted || !current()) return;
      if (!registered || !root || !registry.includes(root)) {
        release();
        if (root) failed("Register the Ori project to sync Inbox: " + root);
        return;
      }
      const bound = bind(root);
      if (!bound) return;
      const before = bound.store.generation();
      await bound.sync.run(client, signal);
      generation = before;
      failure = undefined;
    } catch (error) {
      if (!signal.aborted) {
        retry = true;
        failed(error);
      }
    } finally {
      active = undefined;
    }
  }

  function refresh() {
    if (!current() || !changes.online) return;
    if (running) { queued = true; return; }
    running = run().finally(() => {
      running = undefined;
      if (queued) { queued = false; refresh(); }
    });
  }

  const changes = new Changes(daemon, {
    online(online, error) {
      identities.clear();
      if (online) refresh();
      else {
        active?.abort();
        failed("Ori offline: " + error);
      }
    },
    invalidate() {
      const projects = changes.projects;
      if (projects.length !== registry.length || projects.some((root, i) => root !== registry[i])) {
        identities.clear();
        active?.abort();
      }
    },
    changed: refresh,
  });

  const poll = setInterval(() => {
    if (!current() || !changes.online || running) return;
    try {
      if (retry || (binding && generation !== binding.store.generation())) refresh();
    } catch (error) {
      failed(error);
    }
  }, POLL_MS);
  poll.unref();
  changes.setActive(true);

  async function stop() {
    stopped = true;
    clearInterval(poll);
    changes.setActive(false);
    active?.abort();
    await running;
    release();
  }
  return stop;
}
