import { existsSync, lstatSync, mkdirSync, statSync } from "node:fs";
import { join } from "node:path";
import type { ExtensionAPI, ExtensionContext } from "@earendil-works/pi-coding-agent";
import { Changes, input, ProjectService, type Daemon } from "ori-api";
import type { Inbox, Questions } from "./inbox.js";
import { sanitize, SkippedProjects } from "./skipped.js";
import type { Sync } from "./sync.js";
import { contains, worktrees } from "./worktrees.js";

const POLL_MS = 1000; // Same cadence as /inbox.
const PRIVATE = 0o700;
const FAINT_OFF = "\x1b[22m"; // Pi's system theme makes the entire info status faint.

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

function permissionDenied(error: unknown): error is NodeJS.ErrnoException {
  return error instanceof Error && "code" in error && (error.code === "EPERM" || error.code === "EACCES");
}

function lookupDenied(error: unknown) {
  if (permissionDenied(error)) return true;
  // Native Git discovery wraps filesystem errors after git rev-parse. A failed Git process is not a denied root.
  if (!(error instanceof Error) || "code" in error || !permissionDenied(error.cause)) return false;
  const { path, syscall } = error.cause;
  return typeof path === "string" && (syscall === "stat" || syscall === "lstat" || syscall === "realpath" || syscall === "readlink");
}

export function notify(ctx: ExtensionContext, message: string) {
  ctx.ui.notify("Ori Inbox: " + sanitize(message), "warning");
}

export function watch(ctx: ExtensionContext, daemon: Daemon, inbox: Inbox, agentDir: string, Mirror: typeof Sync, events: ExtensionAPI["events"]) {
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
  let working: string | undefined;
  let owner: { store: Questions; native: string } | undefined;
  const skipped = new SkippedProjects();
  const previouslySkipped = new Set<string>();
  const accessible = new Map<string, string | undefined>();
  const identities = new Map<string, string>();
  let layout: ReturnType<typeof worktrees> | undefined;

  function clearIdentities() {
    identities.clear();
    layout = undefined;
  }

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
    skipped.stale();
    const message = String(error);
    if (message !== failure) warn(message);
    failure = message;
  }

  function release() {
    const previous = binding;
    binding = undefined;
    previous?.sync.close();
  }

  function clearSkipped() {
    owner = undefined;
    previouslySkipped.clear();
    accessible.clear();
    skipped.clear();
  }

  function changeProject(root: string | undefined) {
    if (root === working) return;
    working = root;
    clearSkipped();
    release();
    clearIdentities();
  }

  function pause(message: string) {
    release();
    failed(message);
    return undefined;
  }

  function lookup(path: string) {
    if (statSync(path, { throwIfNoEntry: false })) return inbox.projectFor(path);
  }

  // A recovered root can pause sync on a conflict. Recheck that binding only if access changes again.
  function accessChanged() {
    let changed = false;
    for (const path of skipped.paths) {
      try {
        const identity = lookup(path);
        if (accessible.has(path) && accessible.get(path) === identity) continue;
        accessible.set(path, identity);
      } catch (error) {
        if (lookupDenied(error) && !accessible.delete(path)) continue;
      }
      changed = true;
    }
    return changed;
  }

  function bind(project: string) {
    const nativeProject = inbox.projectFor(cwd);
    if (owner && owner.native !== nativeProject) clearSkipped();
    if (cwd !== project && inbox.projectFor(project) !== nativeProject)
      return pause("The working directory and Ori root belong to different Inbox projects: " + project);
    if (nativeProject !== project && !existsSync(join(project, ".git")))
      return pause("Register the Git worktree root in Ori before syncing " + project);
    const denied: string[] = [];
    for (const path of previouslySkipped) {
      if (registry.includes(path)) identities.delete(path);
      else previouslySkipped.delete(path);
    }
    for (const other of registry) {
      if (other === project) continue;
      // Native Git discovery starts a process. Cache only roots with stable access.
      if (!identities.has(other)) {
        try {
          const identity = lookup(other);
          if (identity === undefined) continue;
          identities.set(other, identity);
        } catch (error) {
          if (!lookupDenied(error)) throw error;
          denied.push(other);
          continue;
        }
      }
      if (identities.get(other) === nativeProject)
        return pause("Multiple Ori projects share one Inbox: " + project + " and " + other);
    }
    if (denied.length) {
      let conflict;
      try {
        const current = layout?.project === project && layout.common === nativeProject ? layout : worktrees(project, nativeProject);
        conflict = denied.find(path => current.roots.some(root => contains(root, path)));
        if (!conflict && current !== layout) {
          current.verify(denied);
          layout = current;
        }
      } catch (error) {
        if (permissionDenied(error))
          return pause(`Sync paused for ${project}. Pi cannot read ${error.path ?? project} to verify Git worktrees. Check access and run /reload.`);
        return pause(`Cannot verify Git worktrees for ${project}: ${error}. Check the Git layout and run /reload.`);
      }
      if (conflict) return pause("Multiple Ori projects share one Inbox: " + project + " and " + conflict);
    }
    const store = inbox.questions();
    if (owner && (owner.store !== store || owner.native !== store.project)) clearSkipped();
    if (store.project !== nativeProject)
      return pause("The Inbox project changed. Use /reload before syncing " + project);
    if (!binding || binding.project !== project || binding.store !== store) {
      release();
      const sync = new Mirror({ project, store, path: metadataPath(agentDir), warn });
      binding = { project, store, sync };
    }
    return { ...binding, denied };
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
        changeProject(undefined);
        if (root) failed("Register the Ori project to sync Inbox: " + root);
        return;
      }
      changeProject(root);
      const bound = bind(root);
      if (!bound) return;
      const before = bound.store.generation();
      const completed = await bound.sync.run(client, signal);
      if (signal.aborted || !current()) return;
      if (!completed) {
        retry = true;
        skipped.stale();
        return;
      }
      generation = before;
      failure = undefined;
      owner = bound.denied.length ? { store: bound.store, native: bound.store.project } : undefined;
      accessible.clear();
      for (const path of bound.denied) previouslySkipped.add(path);
      const newlySkipped = skipped.synced(root, bound.denied);
      if (newlySkipped.length && current()) {
        const { theme } = ctx.ui;
        const body = sanitize(`  Sync continued for ${root}. Skipped inaccessible Ori projects: ${newlySkipped.join(", ")}.`);
        // Pi prefixes warning notifications with “Warning:”; use one status for the whole section.
        ctx.ui.notify(FAINT_OFF + theme.fg("warning", "[Ori]") + "\n" + theme.fg("dim", body), "info");
      }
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
      clearIdentities();
      if (online) {
        if (working && !changes.projects.includes(working)) clearSkipped();
        refresh();
      } else {
        active?.abort();
        skipped.stale();
        if (error !== undefined) failed("Ori offline: " + error);
      }
    },
    invalidate() {
      const projects = changes.projects;
      if (projects.length !== registry.length || projects.some((root, i) => root !== registry[i])) {
        clearIdentities();
        active?.abort();
        if (working && !projects.includes(working)) clearSkipped();
        else skipped.stale();
      }
    },
    changed: refresh,
  });

  const unsubscribe = skipped.listen(events, cwd, session, current, root => {
    if (root !== working) return;
    clearIdentities();
    refresh();
  });
  const poll = setInterval(() => {
    if (!current() || !changes.online || running) return;
    try {
      if (retry || (binding && generation !== binding.store.generation()) || (skipped.watched && accessChanged())) refresh();
    } catch (error) {
      failed(error);
    }
  }, POLL_MS);
  poll.unref();
  changes.setActive(true);

  async function stop() {
    stopped = true;
    clearSkipped();
    unsubscribe();
    clearInterval(poll);
    changes.setActive(false);
    active?.abort();
    await running;
    release();
  }
  return stop;
}
