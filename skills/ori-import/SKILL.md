---
name: ori-import
description: Migrate a text ledger (Markdown task, defect and backlog files with their documents) into an Ori project through a snapshot and `ori project import`.
---

# Ori import

Ori reads no Markdown. A text ledger reaches Ori as a version 1 snapshot that you build and the CLI imports into an empty registered project. `ori project import --help` and `docs/storage.md` hold the authoritative schema.

1. Inventory the source before converting. List the index files (`tasks.md`, `defects.md`, `backlog.md`), per-task directories, the archive, and project folders such as drafts, logs, research and reviews. Record each file's size, modification time and SHA-256. Identify copies, frozen backups and generated files. Treat the source as read-only for the whole migration.
2. Agree the scope with the owner: which ledgers migrate, how old a closed task may be, which project key to register, and whether copies and frozen archives stay out. Open work always migrates with its ancestors so the tree stays valid.
3. Map records to entries. Use the types task, milestone, pull_request, sub_task, decision, defect and backlog_item, and the statuses planned, in-progress, blocked, paused and closed. Follow the source hierarchy and order. Give every entry a real title and one parent. Place findings with no identifiable task under one named top-level task. Defects and backlog items need `finding`. Map source labels to the optional `tags`. Decisions need `decision` with ordered options, and a closed decision needs its answer.
4. Keep the old identifiers as text. Ori assigns new public IDs from the project key and entry order in one sequence across all types, so the old IDs cannot be reproduced. Write the old ID at the start of the title as `OLD-ID: title` and add a note `Imported from OLD-ID`.
5. Attribute and date every record. Tasks, descriptions, requirements, notes and answers that the owner wrote or dictated carry `{"kind":"owner"}`. Agent reports, logs, findings and status changes carry the agent that made them. Use `{"kind":"owner"}` or `{"kind":"agent","agent":"name","session":"id"}`. Times are RFC3339 instants. Where the source has no author or time, use the owner and the best dated evidence nearby, and say so in a note on the entry. Count the inferred values.
6. Attach documents as managed files. Copy each plan, research report, log, handoff, review, test result and image under `files/` and list it as an artifact owned by its entry, with its size and lowercase SHA-256. Put project-level documents on the task they belong to, otherwise on one top-level entry per kind. Deduplicate by hash. List every skipped file with its reason. No source file stays unaccounted for.
7. Carry history where it exists. `history` is ordered and ends at the current status. Only root tasks set `archived`, with a disposition, and an archived branch needs closed children, closed flows and finished passes. Convert only unfinished flows, with their budget and passes.
8. Write the snapshot directory: `snapshot.jsonl` starting with `{"version":1}`, one JSON object per line, parents before children, unique local ids, no extra fields, and nothing in the directory beyond `snapshot.jsonl` and the listed files. Validate it offline against these rules before any import. Compare the source inventory again to prove the source did not change.
9. Report to the owner before importing: counts by type and status in the source and in the snapshot, the tree shape, attached and skipped files, dropped roots with their closing dates, inferred authors and dates, and anything the format cannot hold. Wait for the owner's approval.
10. Import. Run `ori project add . --key KEY` in the project, then `ori project import SNAPSHOT`. The destination must be empty. Importing the same bytes again returns the original counts and SHA-256. A different snapshot needs a pristine destination.
11. Verify. Compare the imported counts with the report. Open a sample of entries with `ori task show`, a file with `ori artifact show`, and the log with `ori timeline --event log`. Search for several old IDs.
12. Handle errors by their code. `invalid_argument` names the line and field to correct. `unregistered_project` needs `project add` on the selected daemon. `conflict` means the destination has data or a source changed. `integrity_error` means damaged managed bytes.
13. Leave the old ledger in place until the owner confirms the import. Then follow the owner's instruction for the old files. Continue the work with the `ori-ledger` and `ori-decisions` skills.

An old Ori database is not a text ledger. A project database in format 1 or 2 moves by backup and restore, and `ori project add` upgrades format 1. Any other format needs its own exporter to the same snapshot form.
