# Ori service bindings

[The contract](../models/current.baboon) defines a single `ori.api` model at
`1.0.0`. Edit this model in place. Distribute the generated bindings and the
daemon from the same revision. `getVersionInfo` reports the current and minimum
version, which cannot distinguish different edits to version 1.

The model includes [shared records](../models/models-shared.bmo) and eight services.
The service and method together identify a call.

| Service | Operations |
| --- | --- |
| [StatusService](../models/service-status.bmo) | Model version, search settings and stream URLs |
| [ProjectService](../models/service-project.bmo) | Register, unregister, resolve, list and summarize projects |
| [ActivityService](../models/service-activity.bmo) | Recap and timeline |
| [TaskService](../models/service-task.bmo) | Tasks, tags, history, links and reopening |
| [DecisionService](../models/service-decision.bmo) | `taskDecisions` and `taskAnswer` |
| [SearchService](../models/service-search.bmo) | Queries and source reads |
| [ArtifactService](../models/service-artifact.bmo) | Artifact metadata, bytes and uploads |
| [FlowService](../models/service-flow.bmo) | Flow state, budgets and passes |

## Reading project work

- `ProjectService.projectResolve({directory:"/work/app/src"})` returns the nearest canonical `root` and `registered` flag without writing to the project. Outside a project it returns null and false.
- `TaskService.taskProjects({task:"APP-T-1",all:true})` finds exact IDs in registry order. Check `unavailable` for failures. For `taskList` and `taskDecisions`, `all:true, projectOrder:["/work/app"]` visits that project first. An empty prefix follows registry order, including for roots. Keep the same order on continuation. Sequential pages with a cursor name `nextProject`. Omit the order with `interleave:true`.
- `taskList` accepts `treeContext:true` with text alone. Each summary has a boolean `context` for ancestors added solely to display matches. `taskLinks` pairs each `edge` with a `peer` including status, resolution, disposition and up to 512 title characters.
- `TaskService.taskList({project:"/work/app",includeStatusHistory:true})` adds `statusHistory` to each summary. Its `changes` contain the last 32 recorded statuses in insertion order, including the initial status when retained. Each has a `status` and nullable `recordedAt`. `truncated` means older records were omitted. `current` means the task and all its ancestors are open and unarchived. History counts toward the page byte limit. Omission and `false` share cursors. Keep `true` on every page when enabled. Regenerate and deploy Compact UEBA clients with the daemon when these records change.
- `taskShow` exposes `branchCounts.tasks` including the selected task. Archived roots include `archive.previousStatus`, disposition and available author and time. Decision detail uses `author`, `answeredAt`, `optionsTotal` and full `options` subject to field continuations. Summary and pending decision records retain `asker`.
- Decision summaries expose `descTruncated` and at most 20 `optionPreviews` with `label` and `truncated`. Both flags indicate more than 512 Unicode scalars. Compare the preview count with `optionsTotal` to detect omitted choices.
- `timeline({project:"/work/app",groups:["decisions","flows"]})` selects groups before paging. Use either `event` or `groups`. Empty groups select nothing. Omission of both excludes logs. Recap accepts only exact events.
- Artifact search hits identify `source` as `stored` or `linked`. Verbose task hits include `ancestors` and `ancestorsOmitted`, including an empty array and zero at a root. Artifact hits omit both.

## Task context

`TaskService.taskContext({project,task,limit?,cursor?})` reads a single project generation. `task` includes the task revision, ordered requirements and the current blocked reason and time when available. `flow` includes state, revision, wait, checkpoint, `budgetRoot`, `budgetRevision` and the shared `budget` (null before adoption). `task.next` and `flow.next` are independent. No current flow yields `state: "absent"` with a usable revision. Missing tasks and unavailable projects are failures.

The five sections share a page cursor. Append each section separately and pass `nextCursor` unchanged until null. Empty sections can occur before the last page. `limit` is per section, default 3, maximum 200. The native page is at most 64 KiB. On a stale cursor, restart rather than joining snapshots. `historyCursor` starts unfiltered `taskHistory` for the same project and task from this snapshot.

- `decisions` covers the subtree, open first. Check `status`, `archived` and `ancestorHistorical` alongside `resolution`: an unanswered question in a closed or archived branch is historical. `blockers` contains active incoming block links. `findings` includes external open findings targeting the active subtree; `affected` is the effective target. Follow truncated titles or answers with `taskShow` on the corresponding ID. Use `taskHistory` for a truncated blocked reason.
- `openPasses` lists local passes by round. `flow.budget.open` counts the whole budget. Use `flowStatus` before acting on a truncated key or assignment.
- `evidence` lists recent task notes, review and artifact evidence and root logs, newest first. These are historical records. Use `task.verdict` for the current task verdict, not the last non-null verdict in the list. For a truncated record, page `timeline` with the row's `taskId` as `task` and `event: [row.type]` (include logs explicitly). Match `eventId` in the results; it is not a filter. If that event is truncated, follow its detail cursor with `taskRead` and parse the complete JSON.

Pass field continuations under `task` or `flow` to `taskRead` with the same project and task. Append text to the inline prefix. For `encoding: "json"` start at byte zero and parse the joined chunks, not the preview. Follow `nextCursor` through `eof`.

## Atomic pass transitions

`FlowService.flowStartPass` starts an absent root flow, adopts `used`, optional `cap` and UTC `deadline`, and reserves `key` with `assignment`. Existing adoption terms must match. `flowPassAdvance` finishes the open `key` with `outcome`, optional `note` and task `next`, then reserves a fresh `nextKey` with `assignment` on that same running task. `deadline` and `next` use `TextChange`. Both operations take `project`, `task`, `author` and optional `requestKey`. Unknown JSON input fields, including nested fields, are refused.

Guard the pre-state with `ifFlowRevision`, `ifBudgetRevision` and `ifTaskRevision` from `flow.revision`, `flow.budgetRevision` (zero before adoption) and `task.revision` in the same context. Each guard is optional and independent. A successful call returns `{project, flow, receipt}` with final flow status and the new reservation's `BudgetReceipt`, including `taskRevision`. On an uncertain response, replay the exact request with its original key. A different payload conflicts. A refusal rolls back every step, including task edits; if another pass is not possible, use `flowPassFinish` alone.

## Guarded pass writes

`TaskService.taskShow` and `FlowService.flowStatus` expose `flowStartEvent` when the ledger can verify the current flow's local start. The final `flow` in each atomic pass transition carries the same field. Keep the ID from the task snapshot when linking work. A flow imported without a verifiable start or moved into the project requires manual accounting.

Pass this ID as `ifFlowStartEvent` to `flowPassReserve` and `flowPassFinish` alongside the budget revision guard. A guarded write requires an active top-level task and the same verified flow. An existing pass must belong to that flow. Mismatches cause a conflict without a debit or completion. This distinguishes different starts, not two restores sharing the same start. Omission preserves manual pass semantics and existing request keys. Exact keyed retries return the original receipt before evaluating guards. Recheck the live task, flow and open pass before dispatch.

The current JSON endpoints for `flowPassReserve` and `flowPassFinish` reject unknown input fields, including nested fields, even when the guard is omitted.

**Use Compact UEBA for every automatic reserve, finish and retry.** Never fall back to JSON or an unguarded request. Earlier JSON decoders can silently discard a new field. The guard is the last field in each Compact request so the previous daemon rejects the trailing bytes. Use matching daemon and client builds even though the model version is unchanged.

## Generation

Run from the repository root. The [Baboon action](../.mdl/defs/main.md) uses the
tools in the Nix development shell.

```sh
nix develop
mdl :baboon
mdl :check
```

`mdl :baboon` generates Rust, TypeScript, Python and OpenAPI from the same model,
then emits TypeScript declarations and bundles the browser module. The Python
test clients live in the ignored `tests/ori_api/` directory.
`mdl :coverage` regenerates the bindings and runs the [live service checks](../tests/check-baboon-service.mjs).

## Consumers

A Rust crate can depend on `ori-api = { path = "/path/to/ori/api" }`.
Construct a client with two asynchronous transport functions. Each accepts a
service name, method name and encoded request and returns an encoded response
in the same format.

```rust
use ori_api::baboon_runtime::BaboonCodecContext;
use ori_api::ori::api::{projectservice, project_service_client::ProjectServiceClient};

let client = ProjectServiceClient::new(transport_ueba, transport_json, BaboonCodecContext::Compact);
let page = client.project_list_json(projectservice::projectlist::input::In {}).await?;
```

TypeScript consumers can install the local package at `api/`. A browser can
import the same symbols from the bundled ES module `browser.mjs`.

```ts
import { ProjectService } from "@ori/api";

const client = new ProjectService.ProjectServiceClient(transportUeba, transportJson);
const page = await client.projectListJson(new ProjectService.methods.projectlist.In());
```

Methods with a `Json` or `_json` suffix use JSON. The corresponding unsuffixed
method uses UEBA. Keep 64-bit integers as `bigint` in TypeScript. Pass cursors
unchanged. For a nullable change, omit the change to preserve the old value,
send a `TextChange` without a value to clear it and supply its value to set it.
`new Answer_Choice(1n)` selects the first option in TypeScript.
`new Answer_Literal("1")` records the literal text.

## Batch changes and permanent deletion

Use one project and one or more distinct items. Read current revisions from
`taskList`, `taskShow` or `artifactList`. For a retired name use the last public
revision from `artifactList` with `retired:true`. Include the actual owning
`task` on file targets, even in a branch listing. Omit it for a project file.
Unknown JSON fields on these four writes cause refusal, including nested
`taskId` in place of `task`. Always check the generated wire payload because
a client decoder can drop misspelled fields before transmission.

These independent TypeScript examples assume configured transports and
illustrative revisions. The two edits write immediately. The two deletions
only preview.

```ts
import { ArtifactService, ArtifactTarget, ArtifactUpdate, Author,
  TaskService, TaskTarget, TextChange } from "@ori/api";

const tasks = new TaskService.TaskServiceClient(transportUeba, transportJson);
const files = new ArtifactService.ArtifactServiceClient(transportUeba, transportJson);
const project = "/work/app";
const author = new Author("agent", "reviewer", "s3");
const edits = [new TaskTarget("APP-T-1", 7n), new TaskTarget("APP-T-2", 9n)];
await tasks.taskUpdateBulkJson(new TaskService.methods.taskupdatebulk.In(
  ["release"], new TextChange("Pat"), author, undefined, edits, project,
  "Waiting for tests", undefined, undefined, "blocked"));
await files.artifactUpdateJson(new ArtifactService.methods.artifactupdate.In(
  author, [new ArtifactUpdate("APP-T-1", "report", 4n, "report.md")], project, undefined));
const retired = await files.artifactListJson(new ArtifactService.methods.artifactlist.In(
  undefined, undefined, 50n, project, true, undefined));
const branch = await tasks.taskDeleteJson(new TaskService.methods.taskdelete.In(
  author, true, [new TaskTarget("APP-T-3", 12n)], project, true, undefined, undefined));
const prune = new ArtifactService.methods.artifactdelete.In(
  author, true, [new ArtifactTarget(undefined, "trace", 5n)], true, project, undefined, undefined);
const preview = await files.artifactDeleteJson(prune);
```

- `taskUpdateBulk` applies a common patch in item order. Supply `addTags`,
  `removeTags`, `assignee` or `status`. The same tag cannot occur in both lists.
  Omit a JSON assignee or pass null to keep it. `{}` or `{"value":null}`
  clears it. `{"value":"Pat"}` assigns Pat. A reason requires a status.
  Only `closed` accepts a disposition of `completed` or `rejected`.
- `artifactUpdate` binds the same content to an unused `newName` on the same
  owner and retires the old name. Both edits return `project` and `updated`,
  counting every accepted target, including unchanged values.
- Both deletes require an explicit `dryRun` boolean. `taskDelete` requires
  `recursive:true` for parents. `artifactDelete` also requires `keepCurrent`.
  True selects older unpinned versions of current names. False selects whole
  names, including retired history. See the [guards](../docs/storage.md#permanent-cleanup).
- The response contains `project`, `dryRun`, unique counts `tasks`, `artifacts`
  (owner/name pairs), `versions`, and `cleanupPending`. A preview also returns
  `snapshot`. Omit the request key and snapshot from previews.

**With dryRun false, deletion executes directly.** Web confirmation belongs
to the portal. A client can guard an apply against intervening changes with
`prune.with({dryRun:false, snapshot:preview.snapshot, requestKey:key})`
after checking a nonempty preview and its snapshot. Submit it through
`files.artifactDeleteJson`. Keep ordered items and modes identical. An
expired snapshot requires a new preview. Reuse a key only to retry the exact
request. A pending cleanup flag means the logical deletion committed and
disk reclamation remains outstanding. Deploy the daemon and clients together,
including UEBA consumers whose positional records changed.

## Implementation

The Rust crate re-exports the generated module through `lib.rs`.
`index.ts` exports the generated service namespaces, method types, shared models and codec
runtime. The application supplies transport functions and implements each
generated service trait. Keep application behavior outside generated files.

## Transport

POST `/api/{service}/{method}` (for example `/api/ProjectService/projectList`) with `application/json` or `application/octet-stream` for Compact UEBA. Replies use the request encoding. The portal serves the TypeScript bundle at `/api/browser.mjs`. The daemon binds to IPv4 loopback and checks the host and any supplied origin. Browser POST requests need a supported content type.

Open `ws://127.0.0.1:7319/api/ws` for WebSocket calls. A JSON request uses a text frame like this one.

```json
{"kind":0,"messageId":"92001023-38b8-4e4f-9b76-72ed4481ffb1","serviceName":"StatusService","methodName":"getVersionInfo","payload":"{}"}
```

Correlate replies by UUID. A success has kind 1 and an encoded payload. An error has kind 2 and a message. For binary frames the [example transport](../examples/transport.ts) writes the kind, mixed-endian UUID, service and method strings, and length-prefixed UEBA bytes using Baboon's runtime. A binary error carries a string after the UUID.

For both encodings, the HTTP error body or WebSocket error message contains a JSON `Failure` for domain refusals. Decode it with `Failure::from_json` or `decodeFailure()`. Handle framing, connection and media type errors separately. For an uncertain write, reuse its request key only for the identical request. For a stale revision, reload the record before submitting a new edit.

Call `StatusService`’s `streams` method for relative SSE, upload and download URLs. Preserve SSE snapshot and generation handling across reconnects. The upload endpoint takes a binary request body and query parameters such as `project`, `task`, `name` and `filename`. Include the local origin for uploads. The download endpoint takes the owning scope, name and revision and accepts HTTP byte ranges. Snapshot import remains a CLI operation.

## Run the examples

The [Rust](../examples/ledger.rs) and [TypeScript](../examples/ledger.ts) examples each **change a task title** and verify a stale edit fails. The following check runs both examples against disposable projects on private daemons across HTTP and WebSocket, JSON and UEBA. It also compares all ledger operations with MCP.

```sh
mdl :build
node tests/check-baboon-service.mjs target/debug/ori
```

Run `python3 tests/check-flow-guard.py "$PWD/target/debug/ori"` to check restore and reparenting. To also compare the guarded Compact requests with the previous generated codecs and verify refusal by a daemon predating the guard, pass that binary and its matching `browser.mjs` as the second and third arguments to `tests/check-baboon-service.mjs`.

For an existing **disposable** task, the Rust example takes the daemon origin, transport, encoding, project and task.

```sh
cargo run --locked --example ledger -- http://127.0.0.1:7319 ws ueba /absolute/project ORI-T-1
```

For TypeScript, install the local `api/` directory as `@ori/api` in a project with ES modules and bundler resolution. Copy both example TypeScript files, compile them for ES2022 and run with Node 24 or later.

```ts
import { edit } from "./ledger.js";

await edit("http://127.0.0.1:7319", "http", "json", "/absolute/project", "ORI-T-1");
```

The examples issue one request at a time per connection. They use the generated failure decoder to inspect the current revision and changed fields. They never retry a write automatically.

## OpenAPI

The [generated schemas](openapi/ori_api/v1_0_0/openapi.json) describe service
inputs, outputs and shared records. The terminal follows
these schemas to distinguish 64-bit integers from strings in JSON responses.
