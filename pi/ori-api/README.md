# ori-api

Build a Node.js plugin that reads or writes an Ori ledger through the local daemon. The package includes the generated Baboon clients and declarations. Importing it registers no commands, loads no Pi SDK and opens no connection. Your plugin owns the session, permissions, author attribution and confirmation of writes.

## Install

Use Node 24, ES modules and TypeScript with `moduleResolution: "bundler"`. Build the daemon and toolkit from the same Ori revision. The v1 contract changes in place.

From the Ori repository root, run

```sh
npm --prefix pi install --no-package-lock
npm --prefix pi pack -w ori-api --pack-destination "$PWD"
```

In your plugin project, run `npm install /absolute/path/to/ori-api-1.0.0.tgz`.

With an Ori flake input use `inputs.ori.packages.${system}.ori-api`. From a checkout, `nix build .#ori-api` or `import ./pi/ori-api/package.nix { inherit pkgs; }` builds the same standalone package. Link its output as `node_modules/ori-api` for compilation and runtime. Neither installation needs the Ori source tree at runtime.

## Read a project

```ts
import { Daemon, input, ProjectService, TaskService, pages, Refusal } from "ori-api";

const daemon = new Daemon(process.env.ORI_PORT, fetch);
const stop = new AbortController();
const client = daemon.client(stop.signal);
const { root: project, registered } = await client.projects.projectResolveJson(
  input(ProjectService.methods.projectresolve.In, { directory: process.cwd() }));
if (!registered || !project) throw new Error("Choose a registered Ori project");

try {
  const results = await pages(cursor =>
    client.tasks.taskListJson(input(TaskService.methods.tasklist.In, { project, cursor })));
  for (const { items } of results) {
    for (const task of items) console.log(task.project, task.id, task.title);
  }
} catch (error) {
  if (error instanceof Refusal) console.error(error.failure.code, error.failure.fix);
  throw error;
}
```

`Daemon` uses IPv4 loopback. An `undefined` port selects 7319. An explicit string must specify an integer from 1 to 65535. An empty string fails validation. Call `stop.abort()` to cancel outstanding requests. The named clients share one transport and preserve bigint revisions. Use `client.tasks` for task edits and `client.decisions` for listing and answering decisions. `Refusal` carries a decoded ledger failure and HTTP status. Transport and protocol errors remain separate. `Clients` describes the service clients. For reads, `transient(error)` identifies failures eligible for retry and `READ_RETRY_MS` provides delays in milliseconds.

`projectResolve` takes an absolute directory and returns the nearest registered or ledger root and its `registered` flag. Outside a project, `root` is absent and `registered` is false. The call leaves registration unchanged. Identify a task by its canonical project and public ID. `input` lets you omit optional generated input fields. `pages` follows cursors through empty pages and restarts once after a stale cursor. A second stale cursor returns the daemon error to the caller. Use `complete` for a truncated field and `remainder` for a continuation token. The Ori source tree includes a TypeScript example at `pi/ori-api/tests/consumer.mts`.

For [bulk changes and permanent deletion](../../api/README.md#batch-changes-and-permanent-deletion), use `client.tasks.taskUpdateBulkJson` and `client.tasks.taskDeleteJson`, or `client.artifacts.artifactUpdateJson` and `client.artifacts.artifactDeleteJson`. Both deletes require `dryRun`. Use `true` to preview and `false` to delete directly. File deletion also requires `keepCurrent`. Set it to `true` to prune only older unpinned revisions of current files.

## Subscribe to changes

```ts
import { Changes } from "ori-api";

const subscription = new Changes(daemon, {
  online(connected, error) {
    if (connected) console.log("Refresh", subscription.projects);
    else {
      console.log("Offline: cancel pending reads");
      if (error !== undefined) console.warn(error);
    }
  },
  invalidate() { console.log("Discard pending reads"); },
  changed() { console.log("Read the latest state"); },
});
subscription.setActive(true);
// On plugin shutdown
subscription.setActive(false);
```

Share one subscription among callers. `Observer.online(true)` signals the first valid snapshot on each connection. Refresh even if project generations look unchanged. After 45 seconds of inactivity on an established stream, `online(false, undefined)` signals a disconnect without a warning. Cancel pending reads and disable writes on every disconnect. A stream error, failed reconnect or 45-second timeout waiting for the first snapshot supplies an error string. Keepalives extend only an established connection.

Read `subscription.online` for the current connection state. The `Changes.projects` getter returns the latest known project paths as a read-only array, or an empty array while disconnected. Read it again in `changed` to pick up new registrations. `invalidate` runs immediately on a changed generation, then `changed` coalesces refreshes. Deactivation cancels the stream and reconnect timers. The caller decides which records to read again.
