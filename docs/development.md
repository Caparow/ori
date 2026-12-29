<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="logo/dark/ori.svg">
    <source media="(prefers-color-scheme: light)" srcset="logo/light/ori.svg">
    <img src="logo/light/ori.svg" alt="Ori" width="128" height="128">
  </picture>
</p>

# Development and measurements

## Build and verify

Run the [development actions](../.mdl/defs/main.md) from the repository root.
Nix supplies Baboon, Mudyla, Bun and TypeScript. The Rust and browser builds
use checked-in bindings. After editing the model, [regenerate](../api/README.md#generation)
with `mdl :baboon` before building or testing.

```sh
nix develop
mdl :build
mdl :check
mdl :coverage
nix build .#ori
```

`mdl :build` builds the debug executable. `mdl :check` runs formatting checks,
Clippy and Rust tests. Run `mdl :baboon` before running individual Python
service or TUI tests. `mdl :coverage` regenerates the bindings automatically.

Python suites import `Mcp` and `invoke` from `support/harness.py` and `start_daemon` from `support/daemon.py`.

The coverage runner builds instrumented Rust binaries, then drives private daemons, a real terminal and Chrome or Chromium. Set `CHROME_BIN` for a nonstandard browser location and `TUI_TMUX` for a specific tmux executable. The daemon lifecycle test observes open files through `/proc` or `lsof`. The release gate requires at least 90% of distinct executable production Rust and first-party JavaScript lines. LLVM maps Rust lines across the test and application binaries. Chrome captures JavaScript across navigations and Node reports V8 line coverage. The report includes source and executable hashes and missed lines under `target/coverage/`.

The [admin refresh check](../tests/check-admin-refresh.mjs) and [design mock check](../tests/check-admin-design-mock.mjs) use `node:test` for unit tests and take no binary.

## Verify the Pi workspace

The daemon coverage gate measures Rust and JavaScript under `src/`. Run the Pi checks separately with Node 24. The [workspace](../pi/package.json) builds the standalone [ori-api toolkit](../pi/ori-api/README.md) before the [ori extension](../pi/README.md). Use a daemon from the same revision.

```sh
mdl :pi
```

The [consumer test](../pi/ori-api/tests/consumer.test.mjs) compiles TypeScript outside the workspace against a packed toolkit. The [host tests](../pi/ori/tests/host.test.mjs) use stock Pi 1.10.0, private daemons and scripted model responses. The terminal check uses tmux in regular and fullscreen modes. Set `TUI_TMUX` to select another tmux executable.

For packaged builds run `npm --prefix pi test` directly with `ORI_API_PACKAGE` set to the absolute toolkit directory and `ORI_PI_PACKAGE` set to the absolute extension directory. Run `node --test pi/ori/tests/ui-terminal.mjs` with `ORI_PI_EXTENSION` set to the extension’s absolute `dist/index.js` path. The `mdl :pi` action does not declare these overrides for passthrough.

## Portal and terminal checks

The portal suites accept the absolute path to a built Ori binary. The [admin API suite](../tests/check-admin-api.py) checks packaged assets and HTTP behavior. The browser suites start an isolated daemon and cover the [shell](../tests/check-admin-browser.mjs), [project layout](../tests/check-admin-layout.mjs), [decisions](../tests/check-admin-decisions.mjs), [timeline](../tests/check-admin-timeline.mjs), [workspace views](../tests/check-admin-workspace.mjs), [Tree and Swimlanes](../tests/check-admin-swimlanes.mjs), [Table and Kanban](../tests/check-admin-task-views.mjs), [search](../tests/check-admin-search.mjs), [task dialog](../tests/check-admin-dialog.mjs), and [rails and Timeline tab refresh](../tests/check-admin-rails.mjs).

The TUI suites take the absolute path to a built Ori binary and use isolated daemon registries and private tmux servers. Run [check-tui.py](../tests/check-tui.py) for navigation, search, live refresh, terminal restoration, retired source identifiers and documented CLI commands. Run [check-tui-workflows.py](../tests/check-tui-workflows.py) for task writes and read-only Flow and Files tabs, [check-tui-colors.py](../tests/check-tui-colors.py) for default theme, palette and selection checks, and [check-flow-history.py](../tests/check-flow-history.py) for flow paging and history. [render-tui.py](../tests/render-tui.py) captures the design screens at 80×24, 120×36 and 160×48 in terminal, light and dark themes.

## Implementation paths

| Change | Source | Verification |
| --- | --- | --- |
| Baboon models and transports | [Model](../models/current.baboon), [generation](../.mdl/defs/main.md), [transport](../src/transport.rs), [service](../src/rpc.rs) | [Operation registry](../tests/check-operation-registry.py), [client parity](../tests/check-baboon-service.mjs) |
| Node.js toolkit | [Public exports](../pi/ori-api/src/index.ts), [RPC](../pi/ori-api/src/client.ts), [change stream](../pi/ori-api/src/events.ts) | [Isolated consumer](../pi/ori-api/tests/consumer.test.mjs), [events](../pi/ori-api/tests/events.test.mjs) |
| Pi extension | [Session](../pi/ori/index.ts), [delivery](../pi/ori/wake.ts), [workbench](../pi/ori/ui/index.ts) | [Host](../pi/ori/tests/host.test.mjs), [workbench](../pi/ori/tests/ui.test.mjs), [terminal](../pi/ori/tests/ui-terminal.mjs) |
| CLI and MCP operations | [Registry](../src/operations/registry.rs), [field definitions](../src/operations/fields.rs) | [CLI and MCP capability tests](../tests/check-operation-registry.py) |
| Bulk edits and deletion | [Batch transactions](../src/ledger/native/cleanup.rs), [file cleanup](../src/ledger/artifacts/cleanup.rs), [portal selection](../src/admin/selection.js) | [Public transports](../tests/check-cleanup.py), [portal actions](../tests/check-admin-cleanup.mjs), [interactive reference](../tests/check-admin-design-mock.mjs) |
| [Selected task exports](../README.md#export-selected-tasks) | [Selection](../src/admin/selection.js), [download controls](../src/admin/export.js), [HTTP transfer](../src/browser/transfer.rs), [Store](../src/store.rs), [ledger and writers](../src/ledger/export.rs) | [HTTP and snapshot import](../tests/check-admin-export.py), [browser downloads and cancellation](../tests/check-admin-export.mjs). Pass the binary path to both suites and an optional capture directory after it to the browser suite. |
| Task identity, decisions and relations | [Task operations](../src/ledger/work/tasks.rs), [decision operations](../src/ledger/work/decisions.rs), [links](../src/ledger/work/links.rs) | Task models, decision histories and cross-project move checks |
| Static snapshots | [Importer](../src/ledger/import.rs), [schema](../src/ledger/snapshot_schema.rs), [validation](../src/ledger/work/snapshot.rs) | [CLI and storage example tests](../tests/check-project-import.py), isolated SQLite preparation, one generation per import. Every record that writes an event requires `author`. |
| Daemon lifecycle | [State directory](../src/ledger.rs), [connection shutdown](../src/browser/shutdown.rs) | [State paths, signals, stalled requests and writer drain](../tests/check-daemon-lifecycle.py) |
| Registration and immutable files | [Header validation](../src/ledger/database.rs), [project registration](../src/ledger.rs), [metadata](../src/ledger/metadata.rs) | Private .ori directory, interrupted registration and backup restore |
| Dashboard, timeline, recap and client updates | [Dashboard](../src/ledger/dashboard.rs), [timeline](../src/ledger/timeline.rs), [event stream](../src/browser.rs) | Nested attention, notifications, reconnect and cursor tests |
| Search | [Engine](../src/search.rs), [factory](../src/search/factory.rs), [source](../src/search/source.rs) | [Configuration](../tests/check-search-config.py), [client behavior](../tests/check-unified-search.py), [recovery](../tests/check-search-recovery.py) |

The [portal](../src/admin/api.js) and [terminal](../src/tui/service/http.rs) use generated Baboon clients over HTTP JSON. The [transport](../src/transport.rs) handles HTTP and WebSocket framing. The [dispatcher](../src/rpc.rs) routes each [service and method](../api/README.md#ori-service-bindings), validates typed messages and adapts them to the public Store operations. It retains the same cursor, replay and revision checks as MCP. The transport supports calls in either direction on a socket through `Invoke::connected`. Ori sends live changes over SSE.

The browser-only route `POST /admin/api/tasks/export` requires a matching Origin. The portal sends the registered project path and original task revisions as JSON, for example `{"project":"/absolute/project","format":"summary","items":[{"task":"ORI-T-1","if_revision":7}]}`. In one read, the ledger checks the revision of every explicitly selected task before including all descendants and decisions. Overlapping subtrees contribute each entry once. On success the handler streams `ori-summary.md` as a `200 OK` attachment with `Content-Type: text/markdown; charset=utf-8`. The `handoff` and `snapshot` formats return ZIP attachments. A stale revision returns `409 Conflict` with a JSON error.

[Operations](../src/operations.rs) define the input schema used by the CLI and MCP and the destructive flag used by MCP. `GET /admin/api/commands` uses `operations::catalog()` to return names, descriptions and input schemas in registry order. Only [the project import test](../tests/check-project-import.py) calls this route. Only [MCP](../src/mcp.rs) builds tools with titles, annotations and output schemas for `tools/list`.

## Follow an operation

For the [README artifact example](../README.md#attach-and-find-evidence), list only files and links owned by the task itself. Replace the path and ID with a registered project and task.

```sh
ori artifact list --project /absolute/project --task ORI-T-1 --direct --limit 2 --json
```

The equivalent MCP `artifact_list` arguments are `{"project":"/absolute/project","task":"ORI-T-1","direct":true,"limit":2}`. Without `direct` the list includes descendants. Pass each non-null `next_cursor` back as `--cursor` or `cursor` until null, even after an empty page. Preserve the operation, project, task and filters. This list excludes `limit` from its scope, so the page size may change. Dropping `direct` returns `cursor_stale`.

[Store::call_operation](../src/store.rs) validates arguments and schedules [Ledger::execute_operation](../src/ledger/operation.rs). The ledger handles `project_resolve`, `project_add` and `project_remove` before ordinary project resolution. For other operations, `Ledger::resolve_project` maps a supplied `project` to the deepest registered root containing the canonical path without crossing an unregistered project root. Registration, `to_project` and the separate import path use exact canonical paths. The ledger checks the operation name on page cursors, routes requests and wraps outgoing cursors. `task_read` branches before that check to decode field or timeline detail continuations. Supply the task except for a project artifact event. The dashboard shares the default timeline projection and ordering. Run `python3 tests/check-timeline.py ./result/bin/ori` to check event selection for both timeline and recap, concurrent appends and detail reads. A [search hit](../README.md#search) pins a source for `search_read`. An artifact revision pins a version by owner and name. Each serves a different purpose from a list position. See [cursor tests](../tests/check-cursor-scope.py) and [restore tests](../tests/check-cursor-restore.py).

The read-only `project_resolve` operation checks an absolute directory before ordinary project resolution. It canonicalizes symlinks and stops at the nearest registered root or unregistered ledger. `task_projects` checks the public ID in each scoped ledger without inferring ownership from a prefix. A single-project request propagates the read error. With `all:true`, the response lists unreadable projects in `unavailable`.

[Task lists](../src/ledger/work/records.rs) distinguish direct text hits from ancestors. With `tree_context`, combined filters select the direct rows before expansion through the visible tree. Only the added rows have `context:true`. `tree_context` requires a type, status, flow state, tag, text or words filter and rejects root, children and parent selectors. [Listed links](../src/ledger/work/links.rs) join the peer before byte admission. Archived root detail uses the restore lookup after field bounding. An imported root without an archive event has previous status `closed` and no provenance.

Timeline groups filter normalized actions before ordering and limiting. The task kind distinguishes decision creation from other creation. Project events remain eligible. The cursor binds the sorted distinct group keys. Decision summaries inspect one scalar beyond the 512-scalar limit to detect truncation.

### Ledger and artifact invariants

- [Database](../src/ledger/database.rs) `project_generation` requires a state row. `registered_generation` also checks the database role, move availability, project identity and minimum registered generation. `commit_stamp` reads the current generation's commit stamp. Native page scopes include that stamp so different histories at the same generation can invalidate a cursor. See [ledger tests](../src/ledger/tests.rs).
- [Native paging](../src/ledger/paging.rs) validates scope and generation. `paged` trims the extra row and computes the next offset from the number of rows kept. When a byte stop applies, it ends the page before adding a row that would take the total encoded row bytes over the stop. It always keeps the first row so the cursor advances. For `flow_list`, the stop is 64 KiB per page, including with `all=true`. `project_page` only assembles the result. [Decisions](../src/ledger/work/decisions.rs) and [links](../src/ledger/work/links.rs) supply their own items and continuation.
- [Workspace paging](../src/ledger/operation.rs) returns a non-null `next_cursor` only when another row exists. The 64 KiB limit can end a page before the row limit. [Merged lists](../src/ledger/dashboard.rs) combine rows across projects for `flow_list`, interleaved open decisions and root tasks. A merged list reports a project in `unavailable` once, on the page that first fails to read its rows, and skips that project's rows on later pages while still checking its version.
- Every successful `flow_list` page includes `unavailable`. A single-project request returns `unavailable: []` on success and propagates the project error on failure.
- Sequential task and decision pages identify the project of the first remaining row in `next_project`, skipping empty projects. With or without `project_order`, the traversal lists unreadable projects in `unavailable` in traversal order and skips their rows, even when continuing within a project.
- Both cursor forms bind the registry, effective order and filters. Each continuation checks every project’s generation and commit stamp. The daemon returns `cursor_stale` if a version changes, becomes unreadable or becomes readable again. Repairing a project through a ledger write changes its version. Restart from the first page.
- Current [artifact lists](../src/ledger/artifacts.rs) pass the internal revision from `artifact_names` to `pin_value`. A move can give that row a different public revision through `artifact_move_ids`. Use the public number for requests and revision guards. See [transfer history](../tests/check-ledger-transfer-history.py).
- [Browser uploads](../src/browser/transfer.rs) stream binary chunks through the store. MCP decodes base64 first. Both use [the same chunk checks](../src/ledger/artifacts.rs) and accept a replayed chunk only when offset, size and digest match the acknowledgement. Before appending, recheck status under the staging file lock. Inline additions reuse decoded bytes and their digest. Finalization checks size and digest, verifies staged content and rechecks ownership, active state and destination revision before binding a new version. A replay can return the existing receipt or finished pin. See [large artifacts](../tests/check-large-artifact.py) and [storage recovery](../tests/check-storage-recovery.py).

### Check a cleanup operation

Follow a deletion through [native dispatch](../src/ledger/native.rs) and [batch handling](../src/ledger/native/cleanup.rs). Preview runs through a reader. Apply validates revisions and dependencies in a single writer after checking for an exact keyed replay. A snapshot binds the method, canonical project, project token, commit stamp, ordered targets and modes. Test an unrelated intervening write, restored history at the same generation and an upload started after preview. The last case needs a fresh upload check even if the stamp did not change.

Use the same public revision guards for current and retired files. [File cleanup](../src/ledger/artifacts/cleanup.rs) selects the latest internal revision before comparing the public number. Verify removal of old unpinned revisions with the current revision unchanged. Inspect the file list, version count, download links, dashboard, search and retained Log drafts. A stale task search hit must never identify another task after a move or deletion reuses an internal ID. Requery after a conflict.

Test [disk recovery](storage.md#permanent-cleanup) with a shared managed object, a pending upload and an interrupted postcommit drain. Check both the receipt and physical files on restart. Compare API JSON and UEBA requests with generated clients. Test unknown fields using raw JSON as well. Include explicit false mode bits and omitted, set and cleared assignees.

### Terminal client

[`into_arguments`](../src/operations.rs) consumes an owned JSON object. The [worker](../src/tui/service.rs) handles file transfers separately and keeps an argument copy for field completion only when `edit_fields` is present. An empty slice requests all continued fields. The [app](../src/tui/app.rs), [tree](../src/tui/app/tree.rs) and [inspector](../src/tui/app/inspector.rs) move received rows and cursors into view state. [Search](../src/tui/app/search.rs) groups hits by project and task, keeps up to two non-title fields per task and lists stored and linked files separately, including task-owned files. See [TUI tests](../src/tui/tests.rs) and [workflows](../tests/check-tui-workflows.py).

## Extend search

Implement `SearchEngine` with `start`, `query` and `read`. Add a typed `Backend` choice and register supported vector settings in `SearchOptions::factory`. Reject unsupported settings before opening storage. [Store::with_search](../src/store.rs) supplies the factory with a weak `SearchSource` and the cache directory. Keep backend dependencies inside search. Exercise the shared contract with the [in-memory implementation](../src/search/memory_tests.rs) and [Store tests](../src/store/search_tests.rs).

Use `SearchSource::collect` to resume from a checkpoint and `live` to compare the indexed position with the ledger. Treat change notifications as hints. Resolve fields, log windows and files through `SourceReader` and validate their identity and revision before returning bytes. Preserve filter scope, ranking, UTF-8 byte ranges and [generation checks](storage.md#restart-and-recovery). For example, SQLite verifies whole-field equality against the source before limiting ranked candidates and scans pending substring jobs for exact matches.

The source read supplies the nearest 16 ancestors in root-first order with the same title bounds as task detail. Verbose task hits carry this path. For artifacts, map resolved storage to `source` without parsing the location. The `storage` filter still distinguishes managed files, linked paths and URLs.

Commit ledger changes with their change feed. In the [SQLite engine](../src/search/sqlite.rs), publish postings, progress and any vector jobs transactionally. Install the full schema when creating the cache. Startup checks its tables, indexes and triggers against a fresh schema for the stored vector setting. Keep lexical invalidation in the common schema. With vectors off, omit semantic tables, model, graph and worker. With USearch enabled, checkpoint the mutable graph separately. On shutdown or startup failure, stop accepting work and drain cache writers before releasing the home lock. Blocked extraction may finish later but cannot publish into the next generation.

## Measure search

Observe a fresh empty daemon separately from indexing, first and repeated queries, and warm idle after indexing, querying or reopening. Count an interval as idle only when workers wait and no requests or background work run. Record [scheduled checks](storage.md#when-changes-appear), startup and graph restoration separately. Report whole-daemon RSS, CPU time and wakeups per configuration. SQLite page cache settings and bounded work queues do not cap process RSS. Regex can read a whole source. With USearch enabled, measure mapped reads separately from updates that load a mutable graph. Include the first edit after restart and the return to a mapped checkpoint.

## Compare client and ledger operations

Register independent disposable projects for comparison. Use identical input bytes and scenarios, run the reference and candidate in alternating order, and retain individual timings alongside medians and spread. Run startup acceptance with the packaged executable, the deployment palette and the expected project workload. Use a separate run for SQL tracing so instrumentation overhead stays out of startup timings.

Run the [registration benchmark](../tests/benchmark-registration.py) separately for each binary with the same frozen [static snapshot](storage.md#import-a-static-project-snapshot) directory and worker counts. Use fresh output directories outside the source. Compare corresponding `result.json` files across runs. The harness checks `namespace` within each run. It covers task count and a hash of sorted title, kind, status and archive state. Check relationships and artifact bytes separately.

```sh
python3 tests/benchmark-registration.py --ori /absolute/reference/bin/ori --source /absolute/frozen/snapshot --workers 1 2 4 --output /absolute/run-a
python3 tests/benchmark-registration.py --ori /absolute/candidate/bin/ori --source /absolute/frozen/snapshot --workers 1 2 4 --output /absolute/run-b
```

Use an absolute executable path for concurrent log appends and client renders. Run the capture scripts in the development environment with Chrome and tmux available. Use fresh output directories when comparing inventories.

```sh
binary="$PWD/result/bin/ori"
python3 tests/benchmark-log-append.py "$binary"
python3 tests/render-tui.py "$binary" "$PWD/target/render-tui"
node tests/render-portal.mjs "$binary" "$PWD/target/render-portal"
```

[render-portal.mjs](../tests/render-portal.mjs) captures the live portal and drives the [interactive reference](ui/design-mock.html) through its controls. Open the generated `index.html` for paired comparisons at each width and color scheme. The names end in `-portal.png` or `-mock.png`. Browse, drawer, form, search and toast pairs include JSON with measured geometry, styles, visible text, hit targets and deviations. Fixed dimensions and alignments must match within one CSS pixel. The matched decision uses the reference question and choices, including a selected option and an answer retained in Needs you. Other pairs retain live fixture content. Paths wrap in full. Comparisons record raw rectangles and account for additional path lines and a stacked tablet summary. Work, status, decisions, log, running, waiting and closed flow, conflict, help and search result overlays include middle, content boundary and end comparisons, retaining each scroll range in JSON. Timeline pairs also show the middle, a date boundary and the end of the scroll range. The live capture loads older events through the third date, then checks the second heading at the sticky boundary with a pointer hit test. JSON records the requested and actual offsets, maximum, heading and date count. A reference list that fits in its viewport has a maximum of zero and the same image at each position. Desktop and tablet cover workspace, project, inspector, form and search states. Phone captures cover the navigation sheet, all browse views, flow segments, empty, calm, loading, read error, offline, the task and decision drawers, Files, Timeline, Log, Flow, Search, actions, forms, commands, help and artifact preview. The reference simulator covers live, calm, loading, read error and edit conflict. The `bulk-` pairs show selection across all four task views and both file lists, archived and retired records, edit conflicts, refreshed drafts, approval counts and blocked deletion. The real daemon supplies the full workflow checks, including stale links, offline recovery and retained drafts. Some captures have no matching prototype state. See the [design book](ui/design-book.md) for the interaction model and measurements.

Terminal captures include text and ANSI cells, SVG renders and optional PNG renders when `rsvg-convert` is installed. The terminal theme renders against both light and dark backgrounds. The fixture includes nested work, duplicate decision options, multiline logs and non-ASCII text. Verify the focused row, readable contrast, page navigation, persisted answer and draft retention on each supported viewport.

[firetether-transport.mjs](../tests/firetether-transport.mjs) checks the HTTP and WebSocket transports with FireTether's Baboon clients (JSON and UEBA calls, 403 for foreign Host and Origin headers) and needs a FireTether checkout outside this repository: `bun tests/firetether-transport.mjs http://127.0.0.1:PORT /absolute/path/to/FireTether`, against a running `ori serve`.
