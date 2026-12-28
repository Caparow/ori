---
name: ori-import
description: Import text ledgers into Ori or restore native backups.
---

# Ori import

## Prepare

1. Inventory indexes, tasks, archives, copies, generated files and documents read-only. Record paths, sizes, mtimes and SHA-256. Confirm scope, closure cutoff, exclusions, daemon, destination and key with owner. Include open work and ancestors. Never create/claim destination tasks before import.
2. Write separate UTF-8 `snapshot.jsonl`, one object per line. Minimal snapshot

```jsonl
{"version":1}
{"record":"entry","id":"a","type":"task","title":"Feature: Bound retries","status":"planned","author":{"kind":"owner"}}
{"record":"note","owner":"a","text":"Imported from T7","recorded_at":"2026-12-16T10:00:00Z","author":{"kind":"agent","agent":"sam","session":"s3"}}
```

3. Preserve order, hierarchy, descriptions, requirements and tags. Assign unique local IDs, parents first. Roots omit `parent`. Ori renumbers entries. Prefix root and child titles once with the kind of work. Preserve attribution. Record legacy IDs only in separate notes.
4. Map `task`, `milestone`, `pull_request`, `sub_task`, `decision`, `defect` or `backlog_item` to `planned`, `in-progress`, `blocked`, `paused` or `closed`. Preserve ordered `decision.options` (`[]` for written replies). Closed decisions require `decision.answer` with text or one-based `value`, author, recorded_at and optional reason. Set `finding.kind` to defect or, for backlog items, `proposal` or `improvement`. Group orphan findings under one task.
5. Preserve authors (`{"kind":"owner"}` or `{"kind":"agent","agent":"sam","session":"s3"}`) and RFC3339 timestamps. Note and count inferred authors (owner) or dates (nearest evidence). Supplied history needs nonempty chronological transitions, distinct adjacent statuses, current last. Match answer timestamp, author and any supplied reason. Logs require top-level tasks.
6. Preserve budgets, flows and passes. Archives require closed task roots, finished passes, closed flows and disposition cancelled, superseded or completed (all descendants closed).
7. Copy evidence into `files/`. List artifacts by ID, owner (omit for project files), name, relative path, byte size, lowercase SHA-256 and author. Preserve revision order and pins. Reject links, unlisted files and extra fields.

## Approve and import

1. Validate offline against `ori project import --help`. Recheck inventory and hashes. Report source/snapshot counts by type and status, tree, attachments, skipped paths with reasons, dropped roots with closing dates, inferences and losses. Wait for owner approval.
2. `ori project list` returns paths. Confirm approved path/key even if registered via `ori project add /work/app --key APP --json`. Stop on mismatch. Require pristine destination for initial `ori project import /work/snapshot --project /work/app --json`.
3. Retry only identical bytes there. Compare receipt counts against report and SHA-256 against `snapshot.jsonl`. On `conflict` recheck source/destination. Correct `invalid_argument` fields. Changes require reapproval and pristine destination. For `unregistered_project` recheck daemon/registration. Stop on `integrity_error`.
4. Verify counts, IDs and digests from exact registered destination. Sample `ori task show APP-T-1`, `ori search query T7`, `ori artifact show proof --task APP-T-1` and `ori timeline --event log` as applicable. Report mismatches and stop. Retain originals pending disposal instructions.

## Native restore

1. Back up before replacement or format 1/2 upgrade to 3. Suspend reclamation before snapshotting until file copying finishes.
2. Use the SQLite backup API. For raw copies, close all source connections first. Copy `ledger.db` and matching WAL if present. Omit `-shm`.
3. Copy every managed file referenced by any artifact revision.
4. Quiesce the destination before authorized replacement. Restore `ledger.db`, any copied WAL and managed files at original relative paths in fresh `.ori/` without stale sidecars.
5. Register the exact root. Verify history and earlier and current revisions. Unsupported formats require a compatible exporter.
