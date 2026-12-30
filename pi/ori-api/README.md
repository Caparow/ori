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

## Supplemental evidence across revisions

Use `encodeEvidence(manifest)` in `taskLogJson.evidence` on the root task. The version 1 manifest names the canonical `project`, `root`, `subject` and candidate `revision`. Set `workingRevision` to the same candidate revision. The log's bigint `revision` is a separate ledger revision. Supply an explicit `ifRevision` guard and `requestKey`; retry an uncertain write only with the same key and inputs.

The manifest's `inputs` are identified by `(kind, name)`, with a digest per input. The input kinds are `source`, `test`, `config`, `dependency` and `toolchain`. Each claim has a unique `id`, `kind` (`check` or `verdict`), `definitionDigest`, `scopeDigest`, `coverageComplete`, `inputIds`, `prerequisiteIds` and `outcome` (`passed`, `failed` or `unknown`). The caller defines and measures the digests; use the same digest scheme for both observations and current data. `coverageComplete: true` attests that the claim lists **all** its relevant inputs and prerequisite claims; an empty list attests that there are none. Historical inputs and claims are observations, not instructions to run anything.

A verdict claim can carry a `ReviewAssignment`. Record `agentId` and `taskRunId` as the positive decimal **short IDs** visible to the coordinator from the original `spawn_agent` or `send_message` task dispatch, and `rootSessionId` as the native root session ID, not a display alias. Reviewer continuity requires the campaign to maintain a durable map from `(rootSessionId, short agentId, short taskRunId)` through the original dispatch request to the corresponding native agent/run identity in the same session's runs feed. Short IDs are not native IDs. If the mapping is absent or ambiguous, treat continuity as unknown. Record the `lens`, `revisionReviewed` (equal to the manifest revision), and historical `findings` with an `id` and `disposition` per finding. Resolve each finding and reviewer against current state separately. Assignment data does not attest current eligibility, independence, findings, or approval.

Read `client.activity.timelineJson` with `event: ["log"]`, `project`, `task: root` and subsequent cursors. `readEvidence(client, project, root, event)` recognizes the reserved evidence tag, returns `undefined` for ordinary logs, and reads truncated matching logs via typed `taskReadJson` through EOF. It throws on malformed tagged evidence, failed hydration or mismatched identity. Do not parse a preview or treat unavailable or incomplete history as an empty history. `decodeEvidence(text)` accepts complete strings produced by `encodeEvidence`, not plain manifest JSON or prose. Unknown versions, duplicate identities and cyclic prerequisites are errors. A manifest or current inventory allows up to 128 claims, with at most 128 prerequisite IDs per claim, to bound graph processing and the returned dependency paths.

For comparison, supply `compareEvidence(record, current, trustedProvenance)`. The caller must independently verify and retain the trusted event anchor: canonical project and task, immutable native `eventId`, author, recorded time, bigint ledger revision and exact encoded evidence. Do not use a fresh read as its own trust anchor. A restore may recreate the same task ID or reuse revision numbers; neither is a substitute for the exact event identity and bytes. Restoring the same immutable event preserves its historical identity; it does not establish current contents or authority.

`current` carries the same project/root/subject identity, the current candidate revision, complete current `inputs`, and the current `claims` **definitions** (without historical outcomes or assignments). Set `current.complete` only when the supplied inventory and definitions are complete for the comparison. Update each claim's relevant input IDs and prerequisites as well as file digests; the API cannot infer whether an added file is relevant. The comparison ignores input order and does not require equal candidate revisions. Only a verified successful claim with complete, unchanged relevant dependencies is `reusable`. Other results are `invalid` or `unknown` and include a reason, dependency path and recheck target. No result substitutes for native receipts, required checks, or the existing review policy.

### Run the standalone example

After building the workspace, run `ORI_PORT=7319 node pi/ori-api/examples/evidence.mjs manifest.json IF_REVISION REQUEST_KEY`, replacing the port, guard and key. This example makes an owner-attributed write to the selected daemon, then reads that event through the typed timeline and, when necessary, its detail pin. Use it only as the ledger owner against a project you intend to write to. `manifest.json` is a plain v1 manifest; replace the identity, revision, coverage, digests and outcome with your actual observation, for example:

```json
{
  "version": 1,
  "project": "/absolute/registered/project",
  "root": "APP-T-1",
  "subject": "APP-T-1",
  "revision": "candidate-a",
  "inputs": [{"kind": "source", "name": "src/check.ts", "digest": "source-digest"}],
  "claims": [{
    "id": "check",
    "kind": "check",
    "definitionDigest": "check-definition-digest",
    "scopeDigest": "check-scope-digest",
    "coverageComplete": true,
    "inputIds": [{"kind": "source", "name": "src/check.ts"}],
    "prerequisiteIds": [],
    "outcome": "passed"
  }]
}
```

`IF_REVISION` is the root task's ledger revision before the write. `REQUEST_KEY` is a caller-chosen unique key for that write. The example stops at the receipt's event and makes at most eight timeline requests, including any stale-cursor restart. If an older keyed replay is outside that scan, it reports incomplete readback and exits unsuccessfully even though the daemon acknowledged the write. The example does not calculate digests, run checks or dispatch work.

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
