import assert from "node:assert/strict";
import { mkdir, symlink, writeFile } from "node:fs/promises";
import { join } from "node:path";
import test from "node:test";
import { Changes, Daemon, TaskService, suggestedProject, Refusal } from "ori-api";
import { fixture, until } from "../../tests/fixture.mjs";

test("deepest registered ancestor uses path boundaries and the actual working tree", async t => {
  const { project } = await fixture(t);
  const nested = join(project, "nested");
  const here = join(nested, "inside");
  const link = join(project, "link");
  await mkdir(here, { recursive: true });
  await symlink(here, link);
  assert.deepEqual(suggestedProject(link, [nested, project]), { project: nested });
  assert.deepEqual(suggestedProject(link, [join(project, "nest")]), { unregistered: project });
  assert.deepEqual(suggestedProject(link, [join(project, "other-tree")]), { unregistered: project });
});

test("the nearest directory that is registered or holds a ledger decides the project", async t => {
  const { project } = await fixture(t);
  const nested = join(project, "nested");
  const here = join(nested, "inside");
  await mkdir(join(nested, ".ori"), { recursive: true });
  await writeFile(join(nested, ".ori", "ledger.db"), "");
  await mkdir(here, { recursive: true });
  assert.deepEqual(suggestedProject(here, [project]), { unregistered: nested });
  assert.deepEqual(suggestedProject(here, [project, nested]), { project: nested });
  assert.deepEqual(suggestedProject(nested, [project]), { unregistered: nested });
  assert.deepEqual(suggestedProject(project, [project]), { project });
  assert.deepEqual(suggestedProject(here, []), { unregistered: nested });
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
