import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import test from "node:test";
import { createApi, DAEMON_UNREACHABLE } from "../src/admin/api.js";

// Exercise the shell's private queue without starting the DOM or EventSource.
const app = await readFile(new URL("../src/admin/app.js", import.meta.url), "utf8");
const queue = app.slice(app.indexOf("  function enqueue("), app.indexOf("  function onSnapshot("));
const createQueue = new Function("state", "api", "DAEMON_UNREACHABLE", "viewRoot", "drafts",
  "idle", "loadOverview", "renderNav", queue + "\nreturn enqueue;");

for (const owner of ["project", "task", "task with failed read", "opening task"]) {
  test(owner + " applies a queued timeline filter once", async () => {
    const project = "BCN";
    const calls = [];
    const held = Promise.withResolvers();
    const started = Promise.withResolvers();
    const api = createApi(async (path, init) => {
      if (path.endsWith("/task_show")) {
        if (owner === "task with failed read" && calls.length) return new Response("failed", { status: 500 });
        return Response.json({});
      }
      assert(path.endsWith("/timeline"));
      calls.push(JSON.parse(init.body));
      if (calls.length === 1) {
        started.resolve();
        await held.promise;
      }
      return Response.json({ items: [] });
    }, { host: "localhost" });
    let filter = {};
    const panel = { el: { isConnected: true }, refresh: () => api.call("timeline", filter) };
    const root = { contains: (el) => el === panel.el };
    const task = owner !== "project";
    const view = { refresh: async (change) => {
      if (change.initial) return;
      if (task) await api.call("task_show", { project, task: "BCN-T-1" });
      await panel.refresh(change);
    } };
    const state = {
      queue: { pending: null, running: null }, route: { project }, overview: { status: { projects: [{ project }] } },
      mounted: task ? null : { view, stale: new Set() },
      layers: task ? [{ kind: "dialog", object: view, ref: { project }, handle: { root: () => root }, stale: new Set() }] : [],
    };
    const enqueue = createQueue(state, api, DAEMON_UNREACHABLE, root, { dirty: () => false },
      async () => {}, async () => true, () => {});
    const live = () => enqueue({ fetch: true, projects: new Set([project]), view: false, layers: new Set() });
    if (owner === "opening task") {
      held.resolve();
      await enqueue({ fetch: false, projects: new Set([project]), view: false, layers: new Set(state.layers), panels: new Set([panel]) });
      assert.deepEqual(calls, [{}], "The opener skips its initial refresh, so the panel still needs its first read");
      return;
    }
    const done = live();
    await started.promise;
    filter = { event: ["note"] };
    enqueue({ fetch: false, projects: new Set(), view: false, layers: new Set(), panels: new Set([panel]) });
    live();
    held.resolve();
    if (owner === "task with failed read") await assert.rejects(done, (error) => api.isError(error, "internal") && error.status === 500);
    else await done;
    assert.deepEqual(calls, [{}, filter]);
  });
}
