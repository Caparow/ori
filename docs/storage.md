<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="logo/dark/ori.svg">
    <source media="(prefers-color-scheme: light)" srcset="logo/light/ori.svg">
    <img src="logo/light/ori.svg" alt="Ori" width="128" height="128">
  </picture>
</p>

# Storage and recovery

## Project and registry

The project stores its task tree, decisions, history, flows, artifact revisions and receipts in `.ori/ledger.db`. Managed artifact bytes live under `.ori/storage/`. The home registry and project databases use SQLite write-ahead logging.

The daemon uses one state directory for `ledger.db` (registry and pending moves), `daemon.lock`, `search.meta` and `search/`. An explicit `ORI_HOME` must be absolute. Otherwise Ori uses `$XDG_STATE_HOME/ori` when that variable is absolute, falling back to `$HOME/.local/state/ori` with an absolute home. Paths below use `$ORI_HOME` for the resolved directory. Ori never scans or migrates the user cache directory.

Only one daemon may use a state directory. SIGINT and SIGTERM stop new requests, close event streams and interrupt incomplete requests. Ori drains admitted writes and search writers before releasing the home lock. Wait for exit before replacing data or starting another daemon.

Project creation installs `project_events` for project artifact changes and `project_import` for the snapshot receipt. Registration verifies the columns of both tables and compares the stored definitions of `project_events` and `work_events`, including their author `CHECK` constraints, with the creation SQL. The timeline reads task events with their linked status transitions and project events. An imported initial status without supplied history can lack a linked event. Original log bytes stay in `task_log_messages`. Reading logs requires explicit selection, for example `ori timeline --event log`. Transfers carry task history and event identities to the destination. Restart pagination when a move or restore invalidates the cursor.

Ori recognizes project databases at version 3 with the application ID `0x4F525031` and the registry at version 1 with `0x4F524831`. The file's role determines the expected pair. Back up before opening a version 1 or 2 project. Ori upgrades version 1 through version 2 (adding `task_tags`) and installs the persistent cleanup queue in version 3. It checks the database identity and existing metadata before migration and publishes `ledger.meta` after commit. Earlier releases reject version 3. Registration reports the path and header values when a file needs separate manual conversion. The project sidecar `.ori/ledger.meta` derives from the committed database. For key `ORI` its fields look like this.

```json
{"meta_version":1,"ori_version":"0.3.0","application_id":1330794545,"database_format":3,"project_key":"ORI"}
```

Registration checks the committed header, including changes in an active WAL. It leaves unsupported database files and their sidecars intact. A WAL containing only its header has no committed pages. If SQLite needs to recover a rollback journal or rebuild missing shared memory for a WAL containing frames, Ori checks a private copy. A concurrent change to those files interrupts that check. Retry registration after the writer finishes.

Ori checks the registry at daemon startup and each project at registration or first access. Each database role has an ordered chain of migrations. The registry chain is empty at version 1. For an older supported project, Ori runs the remaining steps in one immediate transaction. Each step advances SQLite’s `user_version` by one. If a step or final schema validation fails, SQLite rolls back the entire upgrade.

To add a migration, append the schema function to the role’s chain in `src/ledger/database/migrations.rs`, increment the corresponding format constant and update admission checks and the schema for newly created databases. The runner writes `user_version`.

## Register a project

Run `ori project add . --key ORI` in the project. Ori opens an existing native ledger or creates an empty one. Registration leaves `agents/` and other source directories untouched. It creates `.ori/.gitignore` with a single `*` line to keep all project data, including the ignore file, out of Git. If an existing ignore file conflicts, registration preserves it and reports the conflict.

A project already listed in the home registry needs its registered database. If the file or directory disappears, restore a consistent backup to `.ori/` and retry registration. Repeating registration with the same key repairs missing metadata and ignore files.

A cross-project task move records its progress in both project databases and the registry. If the destination was installed before an interruption, the next read, write or move on either project can finish the transfer. Retrying the original move returns the committed ID mapping.

## Import a static project snapshot

Run `ori project import SNAPSHOT [--project PATH] [--port PORT] [--json]`. The same schema appears in `ori project import --help`.

Import a static snapshot into an empty registered project. Only the CLI offers
this command. Both paths resolve from the working directory. Ori reads the
directory through the selected local daemon. Register the project first.
Importing identical bytes again returns the original counts and SHA-256.
A different snapshot requires a pristine destination.

Version 1 consists of snapshot.jsonl and optional evidence under files/.
Use UTF-8, one JSON object per line, starting with {"version":1}. Include at
least one entry or artifact. Convert other formats yourself. Markdown files
can be attached as opaque evidence. A native database needs backup restore.

Each subsequent line has a record field. Required fields follow each name.
Fields in brackets are optional. Every local id is a unique nonblank string.
Omit parent on roots. List parents before children. Other references can
point forward. Ori assigns public IDs using the project key and entry order.

```text
entry     id type title status author [parent desc requirements tags archived
          disposition decision finding history]
artifact  id name path size sha256 author [owner]
note      owner text recorded_at author
log       owner text author [recorded_at artifact]
flow      owner state [checkpoint next wait outcome]
budget    owner initial used [cap deadline]
pass      owner round key assignment [outcome]
```

Entry types are task, milestone, pull_request, sub_task, decision, defect
and backlog_item. Status is planned, in-progress, blocked, paused or closed.
Requirements are strings in an array. Optional tags are an array of strings,
for example "tags":["api","release-2"]. Ori trims and lowercases each tag,
then sorts and deduplicates them. Use at most 16 distinct tags, each 1–48
ASCII letters, digits, dots, underscores or hyphens, starting with a letter
or digit. Omit the # prefix.

Use {"kind":"owner"} or
{"kind":"agent","agent":"name","session":"id"} for author. Agent and
session must both be nonblank. Event times are RFC3339 instants with at most
nine fractional digits. Log records require a top-level entry of type task and can
use YYYY-MM-DD or omit recorded_at. Date-only logs sort at UTC midnight,
undated logs last.

Only roots can set archived. An archived root must be a closed entry of
type task with disposition completed, cancelled or superseded. Descendants
inherit the archive flag. Only completed requires every descendant to be
closed. Restoring an archived branch leaves the root closed until its
status changes. Other closed entries can specify completed or rejected.

History is optional. If supplied, it is a nonempty array of {status,
recorded_at, author, [reason]} in nondecreasing time order with distinct
adjacent statuses, ending at the current status. Decision entries require
decision with options (an ordered string array, empty for free response).
A closed decision includes
answer inside decision with value (text or a one-based option number), author,
recorded_at and optional reason. Its final history row must match the answer
time and author. Its reason must match if supplied and otherwise inherits the
answer reason.

Defects and backlog items require finding with kind defect or
proposal/improvement respectively. Optional finding fields are status
(Open or Closed), blocking (boolean), severity (low, medium, high or
critical), evidence (text), affected (entry id) and artifact (artifact id).

Every regular evidence file needs a relative path under files/, its size
in bytes and its lowercase SHA-256. Links and unlisted files are rejected.
Omit owner for project evidence. For one owner and name, revisions follow
file order. Logs and findings pin an exact artifact id.

A flow belongs to one entry. Its state is running, paused, waiting (requires
wait with reason and optional key) or closed (requires outcome). Checkpoint
and next are strings. A top-level budget has nonnegative integer totals,
optional cap and optional deadline in UTC as YYYY-MM-DDTHH:MM:SSZ.
Passes identify their flow owner. Assign
each round from initial + 1 through used once per budget, with unique keys.
An unfinished pass omits outcome. Archived branches need closed flows and
finished passes.

Errors

- invalid_argument indicates an invalid snapshot. Check the reported line
  and field, IDs, source paths, sizes and hashes. Remove extra fields.
- unregistered_project requires project add on the selected daemon.
- conflict means the project has data or the source or destination changed.
  Check both before retrying. Use a fresh destination for different data.
- integrity_error indicates damaged managed bytes. Restore them from backup.

Example for a new project with a separate snapshot directory

```bash
set -eo pipefail
mkdir -p ../snapshot/files
printf 'abc' | tee ../snapshot/files/proof.txt
printf '%s\n' '{"version":1}' \
  '{"record":"entry","author":{"kind":"owner"},"id":"build","type":"task","title":"Verify build","status":"planned"}' \
  '{"record":"artifact","author":{"kind":"owner"},"id":"proof","owner":"build","name":"report","path":"files/proof.txt","size":3,"sha256":"ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"}' \
  '{"record":"log","author":{"kind":"owner"},"owner":"build","recorded_at":"2026-12-16T10:00:00Z","text":"Report received","artifact":"proof"}' |
  tee ../snapshot/snapshot.jsonl
ori project add . --key QA
ori project import ../snapshot
ori task show QA-T-1
ori artifact show report --task QA-T-1
ori timeline --event log
```

## Back up and restore

1. Take a SQLite snapshot of the project database using SQLite's backup API, or stop writers and copy a consistent database. Copying just the main database while a writer uses WAL can miss committed changes.
2. Copy the managed files referenced by every stored artifact revision in the snapshot. Retain the relative paths, sizes and SHA-256 digests. Coordinate with writers and reclamation while copying. An external reference retains its location. Back up any external data separately.
3. Restore the database to `.ori/ledger.db` under the destination project, and the managed bytes to their original relative paths. Run `ori project add PATH`. Ori reconstructs a missing metadata sidecar. Verify task history, an earlier artifact revision and the current revision using the CLI.
4. To resume an unfinished upload in place, retain its staging bytes and handle. Start a fresh upload for unfinished evidence after relocation. The portal discards interrupted private uploads. To resume an MCP upload in place, use `artifact_upload_status` and continue at `next_offset`.

After restoring a different task history, search withholds that project's old passages while it indexes the restored history. The backup and registration checks exercise fresh projects, relocated databases, immutable bytes and interruption recovery. [Backup test](../tests/check-backup-restore.py) · [Registration test](../tests/check-registration.py)

## Permanent cleanup

Archive and file retirement retain history. Rename binds the same managed content or external location to an unused name on the same owner and retires the old name. It preserves prior versions and pins without copying bytes. Active and retired destinations, overlapping renames, archived owners and pending uploads can prevent a rename. Use [explicit cleanup commands](../README.md#edit-and-clean-up-a-project) to remove data.

Deleting a branch removes its history and its current and retired files. Finish outstanding passes and close active flows first. Links crossing the boundary in either direction, surviving references to affected tasks, viable uploads and surviving local log or finding pins can block deletion. A branch may remove its own evidence holders. After moving a holder to another project, a description pointing back to the original project has no reverse constraint there. That evidence can become unavailable. Keep a separate backup when it must survive.

Deleting an entire file removes all its revisions or fails as a unit. With `keep_current`, Ori retains current and pinned versions and skips names without eligible older versions. All names must be current. For example, with r3 pinned, r4 unpinned and r5 current, pruning removes only r4. If nothing qualifies, the preview reports zero and applying it fails.

The database transaction commits the logical deletion, keyed receipt and pending cleanup records together. After commit Ori checks remaining references and file identities before unlinking unreferenced managed files or abandoned staging data. Publication or a move can temporarily hold the storage lock. On contention or I/O failure, `cleanup_pending` reports outstanding work. An identical keyed retry checks the receipt and retries cleanup. Startup recovers moves before retrying queued work on available registered projects. Registration also retries pending work.

Different names and revisions can share the same bytes, so revision sizes cannot predict freed space. Ori never prunes history automatically, removes linked targets or deletes backups. Deletion does not guarantee secure erasure.

## Search cache

Ori rebuilds `$ORI_HOME/search/` from registered projects. The contentless word and trigram indexes store postings alongside source identities, byte ranges, digests and filter metadata. Ori reads structured fields from the ledger and managed UTF-8 text from immutable artifact revisions. Two cases need snapshots in `search/text/`. PDFs retain extracted text with page boundaries recorded in the index. Mutable local links retain text for the indexed revision. A changed source can yield partial results or invalidate a pinned read.

### Restart and recovery

While holding `daemon.lock`, Ori compares `$ORI_HOME/search.meta` with `cache_identity` in `search/corpus.db`. The marker records metadata version 1, the Ori package version, engine, vector setting, cache format (currently 3) and a random generation. The package version is recorded for diagnosis only. An index written by another package version with the same cache format is reused. An index in cache format 2 is discarded and rebuilt. The registry uses format 1 and project databases format 3. The project `ledger.meta` stays with its ledger.

- Matching settings and identities resume checkpoints. Cursors and hits remain usable while their query and source revisions remain valid.
- First use, a missing marker or database, changed search settings or a generation mismatch starts a fresh index. Ori syncs the new database and atomically publishes the marker before starting workers. Restart normally after an interruption. Ori rechecks both identities. Expect `partial` during indexing and repeat old queries after `cursor_stale` or `cursor_invalid`.
- Ori rejects unsupported metadata or format versions, database roles, schema definitions and unsafe cache paths before opening an active index for writes. Preserve the files and check the reported path, role and version before retrying with a compatible binary. An unavailable registered project can appear separately in query coverage.

Ori removes verified inactive generations under `.ori-search-<generation>`. It retains incomplete stages and directories whose generation it cannot verify. These directories can retain indexed text, extracted files, embeddings and graphs even with vectors off. Treat them as private project data and budget space for both retained files and the new index.

Vectors default to `off`. With `--search-vectors usearch`, Ori loads a local model. The daemon reads `ORI_MODEL_DIR` at startup, then uses the build-time path only when the variable is unset. Nix supplies that path. Other builds can set `ORI_MODEL_DIR` to a compatible local model directory at runtime. If loading fails, semantic queries report `partial` with `semantic_error` in verbose coverage. Ori rebuilds a missing or mismatched `semantic.usearch` checkpoint from committed SQLite embeddings. A changed model identifier queues fresh embeddings. Lexical queries remain independent of this work.

Ori memory-maps a complete, verified USearch checkpoint for read-only queries. The first edit that needs a graph update loads a mutable copy. This can delay indexing and temporarily increase resident memory. If SQLite contains newer vectors at restart, Ori replays them into a mutable graph before reporting semantic readiness. During sustained indexing Ori periodically saves the graph. After the queue drains and indexing has been idle for three seconds, Ori publishes any remaining changes and maps the checkpoint again. Queries can bring more mapped pages into resident memory.

Leave the cache exclusively under daemon control. Replacing or truncating a mapped file while Ori runs can interrupt the daemon. Ori writes each checkpoint to a new file and replaces the previous file atomically before recording its digest in SQLite. If publication or mapping fails during indexing, semantic coverage reports the error while the worker retries with the current graph.

### When changes appear

Commits wake the indexer. It schedules registry and project reconciliation every 10 seconds to catch missed notifications, restored databases and unavailable projects. Checks of linked files and missing, unreadable or mismatched objects resume three seconds after each pass. A read that detects a changed file can request an immediate check.

New managed revisions enter the indexing queue directly. Background verification rotates through up to 128 managed objects per project at startup and per 10-second interval. For 29,207 unchanged objects, one rotation needs 229 batches. Processing, retries and contention can extend these intervals. A complete query reports the indexed state and does not force a fresh scan of every file.
