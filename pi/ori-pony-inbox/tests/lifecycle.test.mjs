import assert from "node:assert/strict";
import { existsSync, mkdirSync, mkdtempSync, realpathSync, rmSync, statSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import test from "node:test";
import { setImmediate } from "node:timers/promises";
import { createEventBus } from "@earendil-works/pi-coding-agent";
import { until } from "../../tests/fixture.mjs";
import { loadInbox } from "../dist/inbox.js";
import { watch } from "../dist/session.js";

function temporary(t) {
  const dir = realpathSync(mkdtempSync(join(tmpdir(), "ori-inbox-")));
  t.after(() => rmSync(dir, { recursive: true }));
  return dir;
}

const channel = "ponygirls-inbox:questions:v1";

function discovery(t) {
  const dir = temporary(t);
  const root = join(dir, "ponygirls-inbox");
  mkdirSync(root);
  const path = join(root, "index.ts");
  writeFileSync(path, "");
  const manifest = join(root, "package.json");
  writeFileSync(manifest, '{"name":"ponygirls-inbox"}');
  const events = createEventBus();
  const ctx = { cwd: dir, sessionManager: { getSessionId: () => "session" } };
  const load = scope => loadInbox({ events, getCommands: () => scope ?
    [{ name: "inbox", source: "extension", sourceInfo: { path, scope } }] : [] }, ctx);
  const api = { projectFor: path => path, questions: () => assert.fail("premature access") };
  return { dir, manifest, api, events, load };
}

test("requests questions only from an active user or explicit Ponygirls Inbox package", t => {
  const { dir, manifest, api, events, load } = discovery(t);
  const requests = [];
  events.on(channel, ({ cwd, sessionId, accept }) => {
    requests.push([cwd, sessionId]);
    accept(api);
  });
  assert.throws(() => load(), /Load the ponygirls-inbox/);
  assert.throws(() => load("project"), /user or explicit/);
  writeFileSync(manifest, '{"name":"different"}');
  assert.throws(() => load("user"), /active \/inbox/);
  assert.deepEqual(requests, []);
  writeFileSync(manifest, '{"name":"ponygirls-inbox"}');
  assert.equal(load("user"), api);
  assert.equal(load("temporary"), api);
  assert.deepEqual(requests, [[dir, "session"], [dir, "session"]]);
});

test("discovery requires exactly one synchronous response from the current provider", async t => {
  const { api, events, load } = discovery(t);
  const request = () => load("user");
  assert.throws(request, /supporting ponygirls-inbox:questions:v1/);
  const late = events.on(channel, ({ accept }) => queueMicrotask(() => accept(api)));
  assert.throws(request, /supporting ponygirls-inbox:questions:v1/);
  await setImmediate();
  late();
  const invalid = events.on(channel, ({ accept }) => accept({}));
  assert.throws(request, /Invalid response/);
  invalid();
  const revoke = events.on(channel, ({ accept }) => accept(api));
  const duplicate = events.on(channel, ({ accept }) => accept(api));
  assert.throws(request, /Multiple providers/);
  duplicate();
  assert.equal(request(), api);
  revoke();
  assert.throws(request, /supporting ponygirls-inbox:questions:v1/);
});

function session(t) {
  t.mock.timers.enable({ apis: ["setInterval"] });
  const dir = temporary(t);
  const root = join(dir, "repo");
  const cwd = join(root, "src");
  const other = join(dir, "worktree");
  const git = join(root, ".git");
  for (const path of [cwd, other, git]) mkdirSync(path, { recursive: true });
  const notices = [], log = [], runs = [];
  const sessionManager = { getSessionId: () => "s" };
  const ctx = { mode: "tui", hasUI: true, cwd, sessionManager, ui: { notify: text => notices.push(text) } };
  let stream;
  const f = {
    notices, log, runs, root, cwd, other, git, ctx, dir,
    resolve: async () => ({ root, registered: true }),
    project: () => git,
    boundProject: git,
    revoked: false,
    generation: "1",
    sync: async () => {},
    snapshot(...projects) {
      const data = { projects: projects.map(project => ({ project, generation: 1 })) };
      stream.enqueue(Buffer.from("event: snapshot\ndata: " + JSON.stringify(data) + "\n\n"));
    },
    tick() { t.mock.timers.tick(1000); },
  };
  const daemon = {
    client: () => ({
      status: { streamsJson: async () => ({ events: "/feed" }) },
      projects: { projectResolveJson: input => f.resolve(input.directory) },
    }),
    events: (_, signal) => new ReadableStream({
      start(controller) {
        stream = controller;
        signal.addEventListener("abort", () => controller.error(signal.reason));
      },
    }),
  };
  const store = {
    storageKey: "native",
    get project() { return f.boundProject; },
    generation() {
      if (f.revoked) throw new Error("Inbox session revoked");
      log.push("generation");
      return f.generation;
    },
    close() { assert.fail("Inbox owns the store"); },
  };
  const inbox = {
    projectFor: path => f.project(path),
    questions() {
      if (f.revoked) throw new Error("Inbox session revoked");
      log.push("questions");
      return store;
    },
  };
  class Mirror {
    constructor(scope) { this.scope = scope; }
    run(client, signal) {
      log.push("run");
      runs.push({ ...this.scope, signal });
      return f.sync(signal);
    }
    close() { log.push("close mirror"); }
  }
  f.stop = watch(ctx, daemon, inbox, dir, Mirror);
  t.after(f.stop);
  return f;
}

test("unregistered and ambiguous projects never open Inbox, including a ledger inside a Git subdirectory", async t => {
  const f = session(t);
  f.resolve = async () => ({ registered: false });
  await setImmediate();
  f.snapshot();
  await setImmediate();
  assert.deepEqual(f.log, []);
  f.resolve = async () => ({ root: f.cwd, registered: true });
  f.snapshot(f.cwd);
  await until(() => f.notices.length === 1, "subdirectory warning");
  assert.match(f.notices[0], /Git worktree root/);
  f.resolve = async () => ({ root: f.root, registered: true });
  f.snapshot(f.root, f.other);
  await until(() => f.notices.length === 2, "shared identity warning");
  assert.match(f.notices[1], /Multiple Ori/);
  f.tick();
  await setImmediate();
  assert.equal(f.notices.length, 2);
  assert.deepEqual(f.log, []);
  f.snapshot(f.root);
  await until(() => f.runs.length === 1, "unique registration");
  assert.equal(f.runs[0].project, f.root);
  assert.equal(f.runs[0].store.project, f.git);
  assert.equal(statSync(join(f.runs[0].path, "..")).mode & 0o777, 0o700);
});

test("non-Git subdirectories and nested checkouts never import questions from another native project", async t => {
  const f = session(t);
  rmSync(f.git, { recursive: true });
  f.project = path => path;
  await setImmediate();
  f.snapshot(f.root);
  await until(() => f.notices.length === 1, "project mismatch");
  assert.match(f.notices[0], /different Inbox projects/);
  assert.deepEqual(f.log, []);
});

test("initializing Git at the same cwd requires /reload before sync can write", async t => {
  const f = session(t);
  rmSync(f.git, { recursive: true });
  f.resolve = async () => ({ root: f.cwd, registered: true });
  f.boundProject = f.cwd;
  const git = join(f.cwd, ".git");
  mkdirSync(git);
  f.project = () => git;
  await setImmediate();
  f.snapshot(f.cwd);
  await until(() => f.notices.length || f.runs.length, "project change");
  assert.equal(f.runs.length, 0);
  assert.match(f.notices[0], /\/reload/);
  assert.deepEqual(f.log, ["questions"]);
  assert.equal(existsSync(join(f.dir, "ori-pony-inbox")), false);
});

test("a persistent scope mismatch waits for an Ori change without accessing native storage or polling Git", async t => {
  const f = session(t);
  let lookups = 0;
  f.project = () => { lookups++; return f.git; };
  await setImmediate();
  f.snapshot(f.root, f.other);
  await until(() => f.notices.length === 1, "shared project");
  const before = lookups;
  f.tick();
  await setImmediate();
  assert.equal(lookups, before);
  assert.deepEqual(f.log, []);
});

test("a registry change rechecks cached Git identities before further imports", async t => {
  const f = session(t);
  writeFileSync(join(f.other, ".git"), "gitdir: external");
  f.project = path => path === f.other ? "external" : f.git;
  await setImmediate();
  f.snapshot(f.root, f.other);
  await until(() => f.runs.length === 1, "first run");
  writeFileSync(join(f.other, ".git"), "gitdir: same");
  f.project = () => f.git;
  f.snapshot(f.root, f.other, f.cwd);
  await until(() => f.notices.length === 1, "worktree conflict");
  assert.equal(f.runs.length, 1);
  assert.match(f.notices[0], /Multiple Ori/);
});

test("polls generation before the run, coalesces refreshes, and retries failed writes without new activity", async t => {
  const f = session(t);
  await setImmediate();
  f.snapshot(f.root);
  await until(() => f.runs.length === 1, "first run");
  assert.deepEqual(f.log, ["questions", "generation", "run"]);
  f.tick();
  await setImmediate();
  assert.equal(f.runs.length, 1);
  const gate = Promise.withResolvers();
  f.sync = () => gate.promise;
  f.generation = "2";
  f.tick();
  await until(() => f.runs.length === 2, "changed generation");
  f.snapshot(f.root);
  f.snapshot(f.root);
  f.tick();
  assert.equal(f.runs.length, 2);
  f.sync = async () => { throw new Error("interrupted"); };
  gate.resolve();
  await until(() => f.notices.length === 1, "queued refresh");
  assert.equal(f.runs.length, 3);
  f.sync = async () => {};
  f.tick();
  await until(() => f.runs.length === 4, "retry");
  f.ctx.sessionManager = { getSessionId: () => "replacement" };
  f.tick();
  await setImmediate();
  assert.equal(f.log.at(-1), "close mirror");
});

test("revocation at the same cwd and session ID stops both polling and refresh from syncing", async t => {
  const f = session(t);
  await setImmediate();
  f.snapshot(f.root);
  await until(() => f.runs.length === 1, "first run");
  f.revoked = true;
  f.tick();
  assert.match(f.notices[0], /Inbox session revoked/);
  f.snapshot(f.root);
  await setImmediate();
  assert.equal(f.runs.length, 1);
  assert.equal(f.notices.length, 1);
});

test("a second registration aborts the active run and shutdown drains it before closing the mirror", async t => {
  const f = session(t);
  const gate = Promise.withResolvers();
  f.sync = () => gate.promise;
  await setImmediate();
  f.snapshot(f.root);
  await until(() => f.runs.length === 1, "first run");
  f.snapshot(f.root, f.other);
  await until(() => f.runs[0].signal.aborted, "registration invalidation");
  const closing = f.stop();
  await setImmediate();
  assert.equal(f.log.at(-1), "run");
  gate.resolve();
  await closing;
  f.tick();
  assert.equal(f.log.at(-1), "close mirror");
  assert.equal(f.runs.length, 1);
});

test("a stale resolve cannot access the store after the session ends", async t => {
  const f = session(t);
  const pending = Promise.withResolvers();
  const started = Promise.withResolvers();
  f.resolve = cwd => {
    assert.equal(cwd, f.cwd);
    started.resolve();
    return pending.promise;
  };
  await setImmediate();
  f.snapshot(f.root);
  await started.promise;
  const closing = f.stop();
  pending.resolve({ root: f.root, registered: true });
  await closing;
  assert.deepEqual(f.log, []);
  assert.deepEqual(f.notices, []);
});
