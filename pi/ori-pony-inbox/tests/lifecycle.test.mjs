import assert from "node:assert/strict";
import { execFileSync } from "node:child_process";
import fs, { existsSync, mkdirSync, mkdtempSync, realpathSync, rmSync, statSync, writeFileSync } from "node:fs";
import { syncBuiltinESMExports } from "node:module";
import { tmpdir } from "node:os";
import { dirname, join, relative } from "node:path";
import test from "node:test";
import { setImmediate } from "node:timers/promises";
import { createEventBus } from "@earendil-works/pi-coding-agent";
import { until } from "../../tests/fixture.mjs";
import { loadInbox } from "../dist/inbox.js";
import { watch } from "../dist/session.js";
import { Sync } from "../dist/sync.js";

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

function session(t, ...timers) {
  t.mock.timers.enable({ apis: ["setInterval", ...timers] });
  const dir = temporary(t);
  const root = join(dir, "repo");
  const cwd = join(root, "src");
  const other = join(dir, "worktree");
  const git = join(root, ".git");
  for (const path of [cwd, other, git]) mkdirSync(path, { recursive: true });
  const notices = [], levels = [], log = [], runs = [];
  const sessionManager = { getSessionId: () => "s" };
  const ui = {
    theme: { fg: (role, text) => `<${role}>${text}</${role}>` },
    notify(text, level) { notices.push(text); levels.push(level); },
  };
  const ctx = { mode: "tui", hasUI: true, cwd, sessionManager, ui };
  let stream;
  const f = {
    notices, levels, log, runs, root, cwd, other, git, ctx, dir, connections: 0,
    resolve: async () => ({ root, registered: true }),
    project: () => git,
    boundProject: git,
    revoked: false,
    generation: "1",
    sync: async () => true,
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
        f.connections++;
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
  f.store = store;
  const inbox = {
    projectFor: path => f.project(path),
    questions() {
      if (f.revoked) throw new Error("Inbox session revoked");
      log.push("questions");
      return f.store;
    },
  };
  class Mirror {
    constructor(scope) { this.scope = scope; }
    run(client, signal) {
      log.push("run");
      runs.push({ ...this.scope, signal });
      return f.sync(signal, this.scope);
    }
    close() { log.push("close mirror"); }
  }
  f.events = createEventBus();
  f.stop = watch(ctx, daemon, inbox, dir, Mirror, f.events);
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

function git(f, ...args) {
  execFileSync("git", ["-c", "init.defaultBranch=main", "-c", "core.hooksPath=/dev/null", ...args], {
    cwd: f.dir,
    env: { HOME: f.dir, PATH: process.env.PATH, GIT_CONFIG_NOSYSTEM: "1", GIT_TEMPLATE_DIR: "" },
  });
}

function addWorktree(f, main, linked) {
  git(f, "-C", main, "worktree", "add", "-q", "--orphan", "-b", "other", linked);
}

function denyAccess(t, operation, directory, code) {
  const stat = fs[operation];
  const mock = t.mock.method(fs, operation, (path, options) => {
    if (path === directory) throw Object.assign(new Error(`${code}: ${operation} '${path}'`), { code, path });
    return stat(path, options);
  });
  syncBuiltinESMExports();
  t.after(() => { mock.mock.restore(); syncBuiltinESMExports(); });
}

function denyStat(t, directory, code) {
  denyAccess(t, "statSync", directory, code);
}

function assertSkipped(f, current, ...skipped) {
  assert.deepEqual(f.levels, ["info"]);
  const lines = f.notices[0].split("\n");
  assert.equal(lines.length, 2);
  const faintOff = "\x1b[22m";
  assert.equal(lines[0], faintOff + "<warning>[Ori]</warning>");
  assert.match(lines[1], /^<dim>  \S.*<\/dim>$/);
  assert.doesNotMatch(lines[1], /^<dim>  (?:Ori Inbox|Warning):/);
  for (const path of [current, ...skipped]) assert(lines[1].includes(path), lines[1]);
  assert.doesNotMatch(lines[1], /EPERM|EACCES|[\p{Cc}\p{Cf}]/u);
}

function skipped(f, scope) {
  const sources = [];
  f.events.emit("ori-pony-inbox:skipped:v1", {
    cwd: f.cwd, sessionId: f.ctx.sessionManager.getSessionId(), root: f.root, ...scope,
    accept: source => sources.push(source),
  });
  assert(sources.length <= 1);
  return sources[0];
}

function inaccessible(f, root) {
  return path => {
    if (path === root) throw Object.assign(new Error("denied"), { code: "EPERM" });
    return f.git;
  };
}

test("skipped Inbox projects outlive status replacement, not a project or session switch", async t => {
  const f = session(t);
  git(f, "init", "-q", f.root);
  const sibling = join(f.dir, "sib\nling\x1b[31m\u202e\u2028");
  mkdirSync(sibling);
  f.project = inaccessible(f, sibling);
  await setImmediate();
  f.snapshot(f.root, sibling);
  await setImmediate();
  assert.equal(f.levels.at(-1), "info");
  f.ctx.ui.notify("Replacement", "info");
  const source = skipped(f);
  assert(source, "no source for the replaced Inbox notice");
  assert.deepEqual(source.read(), { paths: [join(f.dir, "sib ling [31m  ")], stale: false });
  assert(!skipped(f, { cwd: f.other }));
  assert(!skipped(f, { sessionId: "different" }));
  assert(!skipped(f, { root: f.other })?.read());
  const seen = [];
  source.subscribe(() => seen.push(source.read()));
  f.resolve = async () => ({ root: f.cwd, registered: true });
  f.snapshot(f.root, f.cwd, sibling);
  await until(() => f.notices.length === 3, "new project fails binding");
  assert.equal(source.read(), undefined);
  assert(seen.includes(undefined));
  f.resolve = async () => ({ root: f.root, registered: true });
  f.snapshot(f.root, sibling);
  await until(() => f.runs.length === 2, "original project again");
  assert.equal(f.levels.at(-1), "info");
  f.ctx.sessionManager = { getSessionId: () => "s" };
  assert.equal(source.read(), undefined);
  assert.equal(skipped(f), undefined);
});

test("only subscribed skipped registrations are probed; recovery and later denials are revalidated", async t => {
  const f = session(t);
  git(f, "init", "-q", f.root);
  const sibling = join(f.dir, "sibling");
  mkdirSync(sibling);
  let denied = true;
  const lookups = [];
  f.project = path => {
    lookups.push(path);
    if (path === sibling) return sibling;
    if (path === f.other && !denied) return f.other;
    return inaccessible(f, f.other)(path);
  };
  await setImmediate();
  f.snapshot(f.root, f.other, sibling);
  await setImmediate();
  assertSkipped(f, f.root, f.other);
  const source = skipped(f);
  lookups.length = 0;
  f.tick();
  assert.deepEqual(lookups, []);
  const seen = [];
  const unsubscribe = source.subscribe(() => seen.push(source.read()));
  f.tick();
  await setImmediate();
  assert.deepEqual(lookups, [f.other]);
  assert.equal(f.runs.length, 1);
  denied = false;
  f.tick();
  await setImmediate();
  assert.equal(f.runs.length, 2);
  assert.deepEqual(seen, [undefined]);
  denied = true;
  lookups.length = 0;
  f.tick();
  await setImmediate();
  assert.deepEqual(lookups, []);
  assert.equal(f.runs.length, 2);
  f.generation = "2";
  f.tick();
  await setImmediate();
  assert.equal(f.runs.length, 3);
  assert(!lookups.includes(sibling));
  assert.deepEqual(seen.at(-1), { paths: [f.other], stale: false });
  assert.deepEqual(f.levels, ["info", "info"]);
  f.project = path => { lookups.push(path); return f.git; };
  f.tick();
  await setImmediate();
  assert.deepEqual(source.read(), { paths: [f.other], stale: true });
  assert.equal(f.levels.at(-1), "warning");
  assert.equal(f.runs.length, 3);
  lookups.length = 0;
  f.tick();
  await setImmediate();
  assert.deepEqual(lookups, [f.other]);
  f.project = path => path === sibling ? sibling : inaccessible(f, f.other)(path);
  f.tick();
  await setImmediate();
  assert.deepEqual(source.read(), { paths: [f.other], stale: false });
  assert.equal(f.runs.length, 4);
  unsubscribe();
  f.project = () => f.git;
  f.tick();
  await setImmediate();
  assert.equal(f.notices.length, 3);
  source.refresh();
  await setImmediate();
  assert.equal(source.read().stale, true);
  assert.equal(seen.at(-1).stale, false);
});

for (const recovering of [false, true]) test("an Inbox change during the decisions read defers " +
  (recovering ? "clearing a stale diagnosis" : "the first skipped notice") + " until reconciliation", async t => {
  const f = session(t);
  git(f, "init", "-q", f.root);
  f.project = inaccessible(f, f.other);
  f.store.list = () => [];
  const page = { project: f.root, items: [], unavailable: [] };
  const pending = Promise.withResolvers();
  let hold = !recovering;
  let reads = 0;
  const decisions = { taskDecisionsJson: async () => {
    reads++;
    return hold ? pending.promise : page;
  } };
  let sync;
  f.sync = (signal, scope) => {
    sync ??= new Sync(scope);
    return sync.run({ decisions }, signal);
  };
  t.after(() => sync?.close());
  await setImmediate();
  f.snapshot(f.root, f.other);
  await setImmediate();
  const source = skipped(f);
  if (recovering) {
    assert.deepEqual(source.read(), { paths: [f.other], stale: false });
    f.project = path => path === f.other ? f.other : f.git;
    hold = true;
    f.generation = "2";
    f.tick();
    await setImmediate();
  }
  assert.equal(reads, recovering ? 2 : 1);
  f.generation = "3";
  pending.resolve(page);
  await setImmediate();
  assert.deepEqual(source.read(), recovering ? { paths: [f.other], stale: true } : undefined);
  assert.deepEqual(f.levels, recovering ? ["info"] : []);
  hold = false;
  f.tick();
  await setImmediate();
  assert.equal(reads, recovering ? 3 : 2);
  assert.deepEqual(source.read(), recovering ? undefined : { paths: [f.other], stale: false });
  assert.deepEqual(f.levels, ["info"]);
});

test("online binding and sync failures retain only the last successful diagnosis in the same scope", async t => {
  const f = session(t);
  git(f, "init", "-q", f.root);
  const sibling = join(f.dir, "sibling");
  mkdirSync(sibling);
  f.project = inaccessible(f, f.other);
  await setImmediate();
  f.snapshot(f.root, f.other);
  await setImmediate();
  const source = skipped(f);
  const stale = { paths: [f.other], stale: true };
  f.project = () => f.git;
  source.refresh();
  await setImmediate();
  assert.deepEqual(source.read(), stale);
  assert.equal(f.runs.length, 1);
  f.project = inaccessible(f, f.other);
  source.refresh();
  await setImmediate();
  assert.deepEqual(source.read(), { ...stale, stale: false });
  assert.deepEqual(f.levels, ["info", "warning"]);
  f.sync = async () => { throw new Error("sync interrupted"); };
  f.generation = "2";
  f.tick();
  await setImmediate();
  assert.deepEqual(source.read(), stale);
  f.project = inaccessible(f, sibling);
  f.snapshot(f.root, sibling);
  await until(() => f.runs.length === 4, "failed replacement");
  assert.deepEqual(source.read(), stale);
  f.sync = async () => true;
  f.tick();
  await setImmediate();
  assert.deepEqual(source.read(), { paths: [sibling], stale: false });
  assert.deepEqual(f.levels, ["info", "warning", "warning", "info"]);
  f.store = { ...f.store, storageKey: "replacement" };
  f.sync = async () => { throw new Error("replacement failed"); };
  source.refresh();
  await setImmediate();
  assert.equal(source.read(), undefined);
});

test("an offline diagnosis expires on shutdown even if the in-flight recheck finishes late", async t => {
  const f = session(t, "setTimeout");
  git(f, "init", "-q", f.root);
  denyStat(t, f.other, "EPERM");
  await setImmediate();
  f.snapshot(f.root, f.other);
  await setImmediate();
  const source = skipped(f);
  const changes = [];
  source.subscribe(() => changes.push(source.read()));
  const gate = Promise.withResolvers();
  f.sync = () => gate.promise;
  source.refresh();
  await setImmediate();
  t.mock.timers.tick(45_000);
  await setImmediate();
  assert.deepEqual(changes, [{ paths: [f.other], stale: true }]);
  const closing = f.stop();
  assert.equal(source.read(), undefined);
  assert.equal(skipped(f), undefined);
  gate.resolve();
  await closing;
  assert.deepEqual(changes, [{ paths: [f.other], stale: true }, undefined]);
  assert.deepEqual(f.levels, ["info"]);
});

test("a sandbox-denied unrelated registration does not prevent sync or hide a readable conflict", async t => {
  const f = session(t);
  git(f, "init", "-q", f.root);
  denyStat(t, f.other, "EPERM");
  f.project = path => { assert.notEqual(path, f.other); return f.git; };
  await setImmediate();
  f.snapshot(f.root, f.other);
  await setImmediate();
  assertSkipped(f, f.root, f.other);
  assert.equal(f.runs.length, 1);
  f.generation = "2";
  f.tick();
  await setImmediate();
  assert.equal(f.runs.length, 2);
  assert.equal(f.notices.length, 1);
  f.snapshot(f.root, f.other, f.cwd);
  await until(() => f.notices.length === 2, "shared project");
  assert.equal(f.levels[1], "warning");
  assert.match(f.notices[1], /^Ori Inbox: .*Multiple Ori/);
  assert.equal(f.runs.length, 2);
});

for (const wrapped of [false, true]) test((wrapped ? "wrapped" : "direct") +
  " permission failures during Git discovery and stat are reported together after independent sync", async t => {
  const f = session(t);
  git(f, "init", "-q", f.root);
  const sibling = join(f.dir, "sib\nling\x1b[31m\u202e");
  denyStat(t, sibling, "EPERM");
  f.project = path => {
    if (path === f.other) {
      const cause = Object.assign(new Error("lstat failed"), { code: "EACCES", syscall: "lstat", path: join(path, ".git") });
      throw wrapped ? new Error("Git discovery failed", { cause }) : cause;
    }
    return f.git;
  };
  await setImmediate();
  f.snapshot(f.root, f.other, sibling);
  await setImmediate();
  assert.equal(f.runs.length, 1);
  assertSkipped(f, f.root, f.other, join(f.dir, "sib ling [31m "));
  f.project = () => f.git;
  f.generation = "2";
  f.tick();
  await setImmediate();
  assert.equal(f.runs.length, 1);
  assert.match(f.notices[1], /Multiple Ori/);
});

test("denied worktree metadata pauses only this sync and identifies the inaccessible path", async t => {
  const f = session(t);
  git(f, "init", "-q", f.root);
  addWorktree(f, f.root, f.other);
  const sibling = join(f.dir, "sibling");
  denyStat(t, sibling, "EPERM");
  denyAccess(t, "lstatSync", f.other, "EACCES");
  await setImmediate();
  f.snapshot(f.root, sibling);
  await setImmediate();
  assert.deepEqual(f.log, []);
  assert.equal(f.notices.length, 1);
  assert(f.notices[0].includes(f.other));
  assert.doesNotMatch(f.notices[0], /EACCES/);
  f.snapshot(f.root);
  await until(() => f.runs.length === 1, "sync after inaccessible registration removed");
});

test("an unreadable linked worktree still prevents binding the shared Inbox", async t => {
  const f = session(t);
  git(f, "init", "-q", f.root);
  addWorktree(f, f.root, f.other);
  denyStat(t, f.other, "EACCES");
  await setImmediate();
  f.snapshot(f.root, f.other);
  await setImmediate();
  assert.deepEqual(f.log, []);
  assert.match(f.notices[0], /Multiple Ori/);
});

for (const scope of ["linked child", "common directory"]) test("a denied registration in the " + scope + " still shares Inbox", async t => {
  const f = session(t);
  git(f, "init", "-q", f.root);
  addWorktree(f, f.root, f.other);
  const denied = scope === "linked child" ? join(f.other, "child") : f.git;
  denyStat(t, denied, "EPERM");
  await setImmediate();
  f.snapshot(f.root, denied);
  await setImmediate();
  assert.deepEqual(f.log, []);
  assert.match(f.notices[0], /Multiple Ori/);
});

for (const separate of [false, true]) test("a linked checkout cannot rule out a denied main checkout" +
  (separate ? " with a separate Git directory" : ""), async t => {
  const f = session(t);
  const common = join(separate ? join(f.dir, "meta") : f.other, ".git");
  if (separate) mkdirSync(dirname(common));
  git(f, "init", "-q", ...(separate ? ["--separate-git-dir=" + common] : []), f.other);
  rmSync(f.root, { recursive: true });
  addWorktree(f, f.other, f.root);
  mkdirSync(f.cwd);
  f.project = () => common;
  f.boundProject = common;
  denyStat(t, f.other, "EACCES");
  await setImmediate();
  f.snapshot(f.root, f.other);
  await setImmediate();
  assert.deepEqual(f.log, []);
  assert.equal(f.notices.length, 1);
  assert.doesNotMatch(f.notices[0], /EACCES/);
});

for (const damage of ["missing", "malformed", "stale", "reused"]) test("a " + damage + " Git backlink pauses sync without polling", async t => {
  const f = session(t);
  git(f, "init", "-q", f.root);
  addWorktree(f, f.root, f.other);
  const backlink = join(f.git, "worktrees", "worktree", "gitdir");
  const denied = damage === "stale" || damage === "reused" ? join(f.dir, "moved") : f.other;
  if (damage === "missing") rmSync(backlink);
  else if (damage === "malformed") writeFileSync(backlink, f.other + "\n");
  else {
    fs.renameSync(f.other, denied);
    if (damage === "reused") git(f, "init", "-q", "--separate-git-dir=" + join(f.dir, "elsewhere"), f.other);
  }
  let lookups = 0;
  f.project = () => { lookups++; return f.git; };
  denyStat(t, denied, "EPERM");
  await setImmediate();
  f.snapshot(f.root, denied);
  await setImmediate();
  const before = lookups;
  f.tick();
  await setImmediate();
  assert.equal(lookups, before);
  assert.deepEqual(f.log, []);
  assert.equal(f.notices.length, 1);
  assert.doesNotMatch(f.notices[0], /EPERM/);
  if (damage === "stale" || damage === "reused") assert(f.notices[0].includes(f.other), f.notices[0]);
  f.snapshot(f.root);
  await until(() => f.runs.length === 1, "unique registration after removal");
});

for (const damage of ["missing", "unreadable", "misdirected"]) test(damage + " commondir pauses sync before opening Inbox", async t => {
  const f = session(t);
  git(f, "init", "-q", f.root);
  addWorktree(f, f.root, f.other);
  const file = join(f.git, "worktrees", "worktree", "commondir");
  if (damage === "missing") rmSync(file);
  else if (damage === "unreadable") denyAccess(t, "lstatSync", file, "EACCES");
  else {
    const other = join(f.dir, "other.git");
    git(f, "init", "--bare", "-q", other);
    writeFileSync(file, other + "\n");
  }
  const denied = join(f.dir, "denied");
  denyStat(t, denied, "EPERM");
  await setImmediate();
  f.snapshot(f.root, denied);
  await setImmediate();
  assert.deepEqual(f.log, []);
  assert(f.notices[0].includes(file), f.notices[0]);
});

for (const pointer of ["relative", "absolute"]) test(pointer + " gitdir pointers and relative backlinks respect path boundaries and registry changes", async t => {
  const f = session(t);
  git(f, "init", "-q", f.root);
  const linked = join(f.dir, "linked tree ");
  addWorktree(f, f.root, linked);
  const metadata = join(f.git, "worktrees");
  const entry = join(metadata, fs.readdirSync(metadata)[0]);
  const pointTo = path => writeFileSync(join(entry, "gitdir"), relative(entry, join(path, ".git")) + "\n");
  pointTo(linked);
  if (pointer === "relative") writeFileSync(join(linked, ".git"), "gitdir: " + relative(linked, entry) + "\n");
  else writeFileSync(join(entry, "commondir"), f.git + "\n");
  const denied = linked + "sibling";
  denyStat(t, denied, "EPERM");
  await setImmediate();
  f.snapshot(f.root, denied);
  await setImmediate();
  assertSkipped(f, f.root, denied);
  assert.equal(f.runs.length, 1);
  pointTo(denied);
  f.generation = "2";
  f.tick();
  await setImmediate();
  assert.equal(f.runs.length, 2);
  f.snapshot(f.root, denied, join(f.dir, "missing"));
  await until(() => f.notices.length === 2, "changed worktree");
  assert.match(f.notices[1], /Multiple Ori/);
  assert.equal(f.runs.length, 2);
});

test("a bare repository missing HEAD cannot share Inbox with a denied worktree", async t => {
  const f = session(t);
  git(f, "init", "--bare", "-q", f.cwd);
  addWorktree(f, f.cwd, f.other);
  rmSync(join(f.cwd, "HEAD"));
  f.resolve = async () => ({ root: f.cwd, registered: true });
  f.project = () => f.cwd;
  f.boundProject = f.cwd;
  denyStat(t, f.other, "EACCES");
  await setImmediate();
  f.snapshot(f.cwd, f.other);
  await setImmediate();
  assert.deepEqual(f.log, []);
  assert.equal(f.notices.length, 1);
});

for (const layout of ["bare Git", "non-Git", "non-Git with HEAD", "non-Git with worktrees"]) test("sync with a denied sibling: " + layout, async t => {
  const f = session(t);
  rmSync(f.git, { recursive: true });
  if (layout === "non-Git with HEAD") writeFileSync(join(f.cwd, "HEAD"), "ordinary file\n");
  if (layout === "non-Git with worktrees") mkdirSync(join(f.cwd, "worktrees"));
  if (layout === "bare Git") {
    git(f, "init", "--bare", "-q", f.cwd);
    const previous = process.env.GIT_COMMON_DIR;
    process.env.GIT_COMMON_DIR = f.other;
    t.after(() => {
      if (previous === undefined) delete process.env.GIT_COMMON_DIR;
      else process.env.GIT_COMMON_DIR = previous;
    });
  }
  f.resolve = async () => ({ root: f.cwd, registered: true });
  f.project = path => path;
  f.boundProject = f.cwd;
  denyStat(t, f.other, "EACCES");
  await setImmediate();
  f.snapshot(f.cwd, f.other);
  await setImmediate();
  assertSkipped(f, f.cwd, f.other);
  assert.equal(f.runs.length, 1);
});

for (const failure of ["stat", "native other", "native current", "wrapped EIO", "spawn"]) test("a " + failure + " error still blocks sync", async t => {
  const f = session(t);
  if (failure === "stat") denyStat(t, f.other, "EIO");
  else f.project = path => {
    if (path === f.other && (failure === "wrapped EIO" || failure === "spawn")) {
      const cause = failure === "spawn" ? { code: "EACCES", syscall: "spawnSync git", path: "git" } :
        { code: "EIO", syscall: "stat", path: join(path, ".git") };
      throw new Error("native failure", { cause: Object.assign(new Error(), cause) });
    }
    if (path === (failure === "native current" ? f.root : f.other))
      throw Object.assign(new Error("native failure"), { code: failure === "native current" ? "EPERM" : "EIO" });
    return f.git;
  };
  await setImmediate();
  f.snapshot(f.root, f.other);
  await setImmediate();
  assert.deepEqual(f.log, []);
  assert.match(f.notices[0], failure === "stat" ? /EIO/ : /native failure/);
});

test("an idle stream after suspension reconnects quietly but a stalled reconnect warns", async t => {
  const f = session(t, "setTimeout");
  const idle = 45_000;
  f.sync = signal => new Promise(resolve => signal.addEventListener("abort", resolve, { once: true }));
  await setImmediate();
  f.snapshot(f.root);
  await setImmediate();
  assert.equal(f.runs.length, 1);
  t.mock.timers.tick(idle);
  await setImmediate();
  assert(f.runs[0].signal.aborted);
  assert.deepEqual(f.notices, []);
  await until(() => f.connections === 2, "reconnect after suspension");
  f.snapshot(f.root);
  await setImmediate();
  assert.equal(f.runs.length, 2);
  assert.deepEqual(f.notices, []);
  t.mock.timers.tick(idle);
  await until(() => f.connections === 3, "retry after another idle period");
  t.mock.timers.tick(idle);
  await setImmediate();
  assert.equal(f.notices.length, 1);
  assert.doesNotMatch(f.notices[0], /AbortError/);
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
  gate.resolve(true);
  await until(() => f.notices.length === 1, "queued refresh");
  assert.equal(f.runs.length, 3);
  f.sync = async () => true;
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
