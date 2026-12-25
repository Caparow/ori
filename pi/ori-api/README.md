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
import { Daemon, input, ProjectService, TaskService, pages, Refusal, suggestedProject } from "ori-api";

const daemon = new Daemon(process.env.ORI_PORT, fetch);
const stop = new AbortController();
const client = daemon.client(stop.signal);
const { projects } = await client.projects.projectListJson(input(ProjectService.methods.projectlist.In, {}));
const found = suggestedProject(process.cwd(), projects);
if (!found || !("project" in found)) throw new Error("Choose a registered Ori project");
const { project } = found;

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

`Daemon` uses IPv4 loopback on port 7319 by default. Pass an explicit port string to override it. Call `stop.abort()` to cancel outstanding requests. The named clients share one transport and preserve bigint revisions. Use `client.tasks` for task edits and `client.decisions` for listing and answering decisions. `Refusal` carries a decoded ledger failure and HTTP status. Transport and protocol errors remain separate.

`suggestedProject` applies the daemon's rule without registering anything: the nearest ancestor of a directory that is registered or holds a ledger decides. It returns `{ project }` for a registered directory, `{ unregistered }` for a ledger that is not registered, and nothing when no ancestor qualifies. Identify a task by its canonical project and public ID. `input` lets you omit optional generated input fields. `pages` follows cursors through empty pages and restarts once after a stale cursor. A second stale cursor returns the daemon error to the caller. Use `complete` for a truncated field and `remainder` for a continuation token. The Ori source tree includes a TypeScript example at `pi/ori-api/tests/consumer.mts`.

## Subscribe to changes

```ts
import { Changes } from "ori-api";

const subscription = new Changes(daemon, {
  online(connected, error) { console.log(connected ? subscription.projects : error); },
  invalidate() { console.log("Discard pending reads"); },
  changed() { console.log("Read the latest state"); },
});
subscription.setActive(true);
// On plugin shutdown
subscription.setActive(false);
```

Share one subscription among callers. `online` reports snapshots and disconnections. The `Changes.projects` getter returns the latest known project paths as a read-only array, or an empty array while disconnected. Read it again in `changed` to pick up new registrations. `invalidate` runs immediately on a changed generation, then `changed` coalesces refreshes. Deactivation cancels the stream and reconnect timers. The caller decides which records to read again.
