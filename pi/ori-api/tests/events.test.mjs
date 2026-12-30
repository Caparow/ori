import assert from "node:assert/strict";
import { mkdir, symlink } from "node:fs/promises";
import { join } from "node:path";
import test from "node:test";
import { setImmediate } from "node:timers/promises";
import { Changes, Daemon, TaskService, ProjectService, input, Refusal } from "ori-api";
import { fixture, until } from "../../tests/fixture.mjs";

async function resolveProject(client, directory) {
  const { root, registered } = await client.projects.projectResolveJson(input(ProjectService.methods.projectresolve.In, { directory }));
  return { root, registered };
}

test("deepest registered ancestor uses path boundaries and the actual working tree", async t => {
  const { client, project, dir } = await fixture(t);
  const nested = join(project, "nested");
  const here = join(nested, "inside");
  const link = join(project, "link");
  await mkdir(here, { recursive: true });
  await symlink(here, link);
  const prefix = join(project, "nest");
  await mkdir(prefix);
  await client.projects.projectAddJson(new ProjectService.methods.projectadd.In("PREFIX", prefix));
  assert.deepEqual(await resolveProject(client, link), { root: project, registered: true });
  await client.projects.projectAddJson(new ProjectService.methods.projectadd.In("NESTED", nested));
  assert.deepEqual(await resolveProject(client, link), { root: nested, registered: true });
  assert.deepEqual(await resolveProject(client, dir), { root: undefined, registered: false });
  await assert.rejects(resolveProject(client, join(dir, "missing")), error => error.failure.code === "unregistered_project");
});

test("the nearest directory that is registered or holds a ledger decides the project", async t => {
  const { client, project } = await fixture(t);
  const nested = join(project, "nested");
  const here = join(nested, "inside");
  await mkdir(here, { recursive: true });
  await client.projects.projectAddJson(new ProjectService.methods.projectadd.In("NESTED", nested));
  assert.deepEqual(await resolveProject(client, here), { root: nested, registered: true });
  await client.projects.projectRemoveJson(new ProjectService.methods.projectremove.In(nested));
  assert.deepEqual(await resolveProject(client, here), { root: nested, registered: false });
  assert.deepEqual(await resolveProject(client, nested), { root: nested, registered: false });
  assert.deepEqual(await resolveProject(client, project), { root: project, registered: true });
  await client.projects.projectRemoveJson(new ProjectService.methods.projectremove.In(project));
  assert.deepEqual(await resolveProject(client, here), { root: nested, registered: false });
});

test("HTTP failures preserve typed refusals and distinguish protocol errors", async t => {
  const { client, project } = await fixture(t);
  const input = new TaskService.methods.taskshow.In(project, "ORI-Q-999");
  await assert.rejects(
    client.tasks.taskShowJson(input),
    error => error instanceof Refusal && error.failure.code === "not_found",
  );
  const old = new Daemon("7319", async () => new Response("legacy", { status: 404 }));
  await assert.rejects(old.client(new AbortController().signal).tasks.taskShowJson(input), /revisions/);
  await assert.rejects(old.events("//example.invalid", new AbortController().signal), /event URL/);
  assert.throws(() => new Daemon("7319/mcp", fetch), /ORI_PORT/);
});

test("a session shares its subscription, reconnects and ignores duplicate generations", async t => {
  const f = await fixture(t);
  const signals = [];
  const connection = [];
  const streams = [];
  let refreshed = 0;
  const server = new Daemon(f.port, async (url, options) => {
    if (options.method === "POST") return fetch(url, options);
    assert.equal(new URL(url).origin, f.origin);
    signals.push(options.signal);
    return new Response(
      new ReadableStream({
        start(controller) {
          streams.push(controller);
          options.signal.addEventListener("abort", () => controller.error(options.signal.reason), { once: true });
        },
      }),
      { headers: { "Content-Type": "text/event-stream" } },
    );
  });
  let invalidations = 0;
  const changes = new Changes(server, {
    invalidate() {
      invalidations++;
    },
    online(value) {
      connection.push(value);
    },
    changed() {
      refreshed++;
    },
  });
  t.after(() => changes.setActive(false));
  const emit = text => streams.at(-1).enqueue(Buffer.from(text));
  changes.setActive(true);
  changes.setActive(true);
  await until(() => streams.length === 1, "one active subscription");
  emit("event: snap");
  emit('shot\r\ndata: {"projects":[{"project":"/p","generation":1}]}\r\n\r\n');
  await until(() => changes.online, "online");
  assert.deepEqual(changes.projects, ["/p"]);
  emit('event: change\ndata: {"project":"/p","generation":2}\n\n');
  await until(() => refreshed === 1, "refresh");
  emit('event: change\ndata: {"project":"/p","generation":2}\n\n');
  emit("event: unavailable\ndata: {}\n\n");
  await until(() => streams.length === 2, "new subscription");
  assert(signals[0].aborted);
  assert.equal(refreshed, 1);
  assert.equal(invalidations, 1);
  emit('event: snapshot\ndata: {"projects":[]}\n\n');
  await until(() => changes.online, "reconnected");
  assert.deepEqual(changes.projects, []);
  assert.deepEqual(connection, [true, false, true]);
  changes.setActive(false);
  assert(signals[1].aborted);
  changes.setActive(true);
  await until(() => streams.length === 3, "fresh subscription");
  assert.equal(signals.filter(signal => !signal.aborted).length, 1);
});

async function subscription(t) {
  const connections = [];
  let stream, expire, refresh;
  const schedule = setTimeout;
  t.mock.method(globalThis, "setTimeout", (callback, ms, ...args) => {
    const timer = schedule(callback, ms, ...args);
    if (ms === 45_000) {
      expire = callback;
      refresh = t.mock.method(timer, "refresh");
    }
    return timer;
  });
  const changes = new Changes({
    client: () => ({ status: { streamsJson: async () => ({ events: "/events" }) } }),
    events: (_, signal) => new ReadableStream({
      start(controller) {
        stream = controller;
        signal.addEventListener("abort", () => controller.error(signal.reason), { once: true });
      },
    }),
  }, {
    online(online, error) { connections.push({ online, error, projects: changes.projects }); },
    invalidate() {}, changed() {},
  });
  t.after(() => changes.setActive(false));
  changes.setActive(true);
  await setImmediate();
  return { changes, connections, stream, expire, refresh, async emit(text) {
    stream.enqueue(Buffer.from(text));
    await setImmediate();
  } };
}

test("keepalives and partial frames cannot postpone the first snapshot indefinitely", async t => {
  const f = await subscription(t);
  await f.emit(": heartbeat\n\nevent: snap");
  assert.equal(f.refresh.mock.callCount(), 0);
  f.expire();
  await setImmediate();
  assert.equal(f.connections.length, 1);
  assert.equal(f.connections[0].online, false);
  assert.match(f.connections[0].error, /snapshot/i);
});

test("a non-array project list cannot establish a snapshot", async t => {
  const f = await subscription(t);
  await f.emit('event: snapshot\ndata: {"projects":""}\n\n');
  assert.equal(f.connections[0].online, false);
  assert(f.connections[0].error);
});

const snapshot = 'event: snapshot\ndata: {"projects":[{"project":"/p","generation":1}]}\n\n';

test("activity extends an established stream, idle clears projects and shutdown cancels backoff", async t => {
  const f = await subscription(t);
  await f.emit(snapshot);
  const before = f.refresh.mock.callCount();
  await f.emit(": heartbeat\n\nevent: cha");
  assert(f.refresh.mock.callCount() > before);
  f.expire();
  await setImmediate();
  assert.deepEqual(f.connections, [
    { online: true, error: undefined, projects: ["/p"] },
    { online: false, error: undefined, projects: [] },
  ]);
  f.changes.setActive(false);
  await setImmediate();
  assert.equal(f.connections.length, 2);
});

for (const failure of ["abort", "close", "malformed"]) test("reports an established stream failure: " + failure, async t => {
  const f = await subscription(t);
  await f.emit(snapshot);
  if (failure === "abort") f.stream.error(new DOMException("transport cancelled", "AbortError"));
  else if (failure === "close") f.stream.close();
  else await f.emit('event: change\ndata: {"project":"/p"}\n\n');
  await setImmediate();
  assert.equal(f.connections.length, 2);
  assert.equal(f.connections[1].online, false);
  assert.match(f.connections[1].error, failure === "abort" ? /transport cancelled/ : failure === "close" ? /closed/ : /generation/);
});

test("a change with generation 0 removes the project until it is registered again", async t => {
  const f = await fixture(t);
  const streams = [];
  const server = new Daemon(f.port, async (url, options) => {
    if (options.method === "POST") return fetch(url, options);
    return new Response(
      new ReadableStream({
        start(controller) {
          streams.push(controller);
          options.signal.addEventListener("abort", () => controller.error(options.signal.reason), { once: true });
        },
      }),
      { headers: { "Content-Type": "text/event-stream" } },
    );
  });
  let refreshed = 0;
  const changes = new Changes(server, {
    invalidate() {},
    online() {},
    changed() {
      refreshed++;
    },
  });
  t.after(() => changes.setActive(false));
  const emit = text => streams.at(-1).enqueue(Buffer.from(text));
  changes.setActive(true);
  await until(() => streams.length === 1, "subscription");
  emit('event: snapshot\ndata: {"projects":[{"project":"/p","generation":5}]}\n\n');
  await until(() => changes.online, "online");
  assert.deepEqual(changes.projects, ["/p"]);
  emit('event: change\ndata: {"project":"/p","generation":0}\n\n');
  await until(() => refreshed === 1, "refresh after removal");
  assert.deepEqual(changes.projects, []);
  emit('event: change\ndata: {"project":"/p","generation":3}\n\n');
  await until(() => refreshed === 2, "refresh after registration");
  assert.deepEqual(changes.projects, ["/p"]);
});
