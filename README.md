<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="docs/logo/dark/ori.svg">
    <source media="(prefers-color-scheme: light)" srcset="docs/logo/light/ori.svg">
    <img src="docs/logo/light/ori.svg" alt="Ori" width="128" height="128">
  </picture>
</p>

# Ori

Ori keeps a task ledger for each project. It provides a CLI, a custom MCP server and Baboon services shared by the browser, terminal workbench and external tools. A project's canonical directory identifies it. Task IDs are local to that project.

## Start

With Nix flakes enabled, run `nix build .#ori`. From the checkout, run `export PATH="$PWD/result/bin:$PATH"` in each terminal. Start the daemon with `ori serve` in the first terminal.

In a second terminal run `ori status` to check the connection and find the [dashboard](http://127.0.0.1:7319/), MCP and Baboon links. For another port use `ori status --port 7431`. The version shown belongs to the CLI. Semantic search shows the daemon’s configured setting.

`ori status --json` reports registered and readable projects, open root tasks, open decisions and running flows. A partial workspace has `counts_complete: false`. Counts cover readable projects only. If every registered project is unavailable, `counts` is null. An empty workspace reports zero counts. Run bare `ori` for the workspace attention list or `ori project status` for one project.

`ori init` registers the current directory. It is a shortcut for `ori project add` and accepts the same arguments, including a path or `--project PATH`, `--key` and `--json`. The examples use an empty project directory and `jq` for JSON. Run the command blocks in order. Exit the terminal workbench with `q`.

```sh
ori init --key ORI
ori task add --type task --title "Verify release evidence" --desc "Check retry timeout handling."
ori project status
ori tui
```

`ori project remove PATH` (or `ori project remove --project PATH`) unregisters only the specified root. It leaves the project and `.ori` intact. Use the path shown by `ori project list` if the directory has already been deleted.

A fresh project with that key assigns `ORI-T-1` to the first task. Use the IDs printed by your own commands. `ori project status --all` shows pending decisions, work needing input, blocked work and work in progress across projects. Each nested item identifies its owning root. Add `--json` for `counts.answered_decisions`, `counts.all_decisions` and counts of current flows by state in `flow_states`. Both decision totals include archived and closed branches. `ori task list --parent ORI-T-1` lists its direct children. `--task ORI-T-1` selects the subtree including that task. Add `--children` for just its direct children. `--children` without a task selects the children of the project root, the top-level entries.

Use `ori task list --text retry` to match IDs, titles, descriptions, tags, notes and imported requirements, including ancestors of matching tasks. Use `--title` and `--desc` for separate phrase filters. With `ori task list --words "retry client"`, every word must occur in the ID or title, in any order and ignoring case. With `--all`, each word can also match the project’s shortest distinct path suffix. Add `--tree-context` to include ancestors marked as context. Read ordered requirements with `ori task show`. For long arrays follow the `/requirements` continuation and parse the combined text as JSON.

Use `ori task archive ORI-T-1 --archive-disposition cancelled` to archive a branch and `ori task list --view archived` to list archived entries. Closing a task uses `--disposition`.

Run `ori project resolve "$PWD" --json` to find the nearest project without registering it. The result contains `root` and `registered`. An unregistered ledger takes precedence over any enclosing project. Outside a project, `root` is null. A missing directory returns `unregistered_project`.

## Work with a task

Use `-` to read UTF-8 text from stdin for text arguments such as titles, notes and logs. For example, `ori task note ORI-T-1 -` reads the note up to EOF. To pass a literal argument beginning with `-`, use `--title=-draft` or put `--` before positional arguments.

```sh
ori task context ORI-T-1
ori task show ORI-T-1
ori task note ORI-T-1 "Keep the original evidence."
ori task update ORI-T-1 --status in-progress --reason "Review started"
ori task log ORI-T-1 "Verified the release manifest."
ori timeline --task ORI-T-1 --event log
```

`ori task context ORI-T-1 --json` (MCP `task_context`) reads one project snapshot. It returns the task, ordered requirements, assignment and blocked reason, flow and shared budget, subtree decisions, active tasks blocking this task, open findings affecting the active subtree, local open passes and recent evidence including root logs. `task.next` and `flow.next` are separate. `flow.state: "absent"` means no current flow. An unreadable project or missing task returns an error.

The CLI shows one page, normally three rows per section (`--limit` accepts 1–200). The 64 KiB page limit can shorten previews or return fewer rows. Pass `next_cursor` to `task context --cursor` until null. Use `history_cursor` with `task history` for the same task without status filters. Restart the read on `cursor_stale`. Use `task read` for task and flow field continuations. For other truncated previews, open the [full record or timeline event](api/README.md#task-context). Never use a shortened key in a write.

A note adds context to any task. A log records progress on a top-level task and can pin a specific artifact revision. Task history lists changes to one task, newest first. The timeline combines changes across tasks. Logs require explicit selection. The CLI, portal and terminal attribute human actions to the owner. An agent supplies both its name and session. On commands that support them, pass the current revision as `--if-revision` and reuse `--request-key` only to retry the identical write. Re-read after a conflict.

Record a review on a non-decision task with `ori task update ORI-T-1 --lens correctness --verdict pass --revision-reviewed abc123`. Each field is optional; an empty update value clears it. Verdicts are `pass`, `fail`, `changes_requested` and `blocked`. `task add` accepts the same fields. On `task log` they describe only that log entry. `project status` lists active reviews and counts open blocking findings. The count covers the reviewed task and its active descendants. A finding counts toward its affected task, or its parent if none is set; it is not counted while that task is closed. `lens` and `revision_reviewed` hold at most 512 characters each. `project status` shows up to `--limit` reviews and prints `More available` when others exist; JSON reports this as `more.reviews`.

Tag a task with repeated `--tag` on `task add`. `task update` replaces the tags with `--tag`, changes them with `--add-tag` and `--remove-tag`, or removes all with `--clear-tags`. `--tag` and `--clear-tags` cannot be combined with `--add-tag` or `--remove-tag`, and one call cannot add and remove the same tag. MCP uses `tags`, `add_tags` and `remove_tags`, and `tags:[]` clears. Ori trims surrounding whitespace and converts ASCII uppercase letters to lowercase. Each tag must then match `[a-z0-9][a-z0-9._-]{0,47}`. Ori sorts and deduplicates the tags. A task holds at most 16 distinct tags after normalization. Filters and removals can list more than 16. `ori task list --tag api --tag release-2` and `ori search query` with `--tag` return tasks carrying every listed tag. `ori task tags` counts tags, most common first.

Create a decision under the task it concerns. Repeat `--option` with one nonblank choice per flag, recommended choice first. For a written answer, omit the options when creating the decision. On update, omitting options keeps existing choices. Use `--clear-options` or MCP `options:[]` to switch to written answers.

```sh
ori task add --type decision --parent ORI-T-1 --title "Which report should ship?" --option Full --option Summary
ori task decisions ORI-T-1 --open
ori task decisions --all --open --interleave
ori task answer ORI-Q-2 2 --reason "The summary covers the release checks."
ori task history ORI-Q-2
ori task reopen ORI-Q-2 --reason "New measurements arrived"
```

Use `--all --open --interleave` without a task to list open questions across projects, oldest first.

A positive integer selects a one-based option. Literal text records a written answer. Use `--answer "2"` to record the literal digit. Reopening clears the current answer and retains its history.

In `ori task list --text report --tree-context --json`, only rows added for ancestry have `context:true`. Direct matches and unfiltered rows have `context:false`. Text alone includes ancestors implicitly. With `--tree-context`, all filters apply to matches before adding ancestors.

`ori task links ORI-T-1 --json` returns each directed `edge` with the opposite `peer`. Link and unlink receipts and historical events retain the original triples. Task details include the owner in `branch_counts.tasks`. An archived root has `archive` with the previous status, disposition and available provenance.

Decision summaries give up to 20 `option_previews` with a label and a truncation flag. Check `desc_truncated` and `options_total` too. Use `task_show` for the full decision, including its `author` and the current answer time when available. Follow any `/options` continuation.

## Restore context with recap and the timeline

When starting or resuming work, or after a context compaction, run `ori recap` first to restore prioritized context. It lists every owner event except imports, newest first, along with these agent events — `created`, `status`, `task_answer`, `task_reopen`, `archive`, `reopen`, `move`, `flow_close` and `flow_await` — plus agent updates that change a review verdict. The `event` filter only narrows this selection. For a task and its descendants, call MCP `recap` with `{"project":"/absolute/project","task":"ORI-T-1","descendants":true}`. For the latest events, run `ori timeline` in a project or use `--all` across projects.

```sh
ori recap --task ORI-T-1 --descendants
ori recap --all --since 2026-12-16T00:00:00Z --json
ori timeline --limit 10
ori timeline --all --event status --event task_answer --since 2026-12-16T00:00:00Z
page=$(ori timeline --task ORI-T-1 --limit 1 --json)
printf '%s\n' "$page" | jq '.items'
next_cursor=$(printf '%s\n' "$page" | jq -r '.next_cursor // empty')
if [ -n "$next_cursor" ]; then
  ori timeline --task ORI-T-1 --limit 1 --cursor "$next_cursor" --json
fi
```

Open **Timeline** in the portal to browse the current scope. In the terminal, `3` opens the timeline for the selected project or all projects. Press `L` to toggle logs or `f` to set event, task and date filters. Apply them with `Ctrl+S` or clear them with `X`. When the footer shows `] load more`, press `]` for older events. Press `i` for event details and `Enter` to open the affected task or project file. `Esc` returns to the previous view. In the portal, the Period control offers Any time, the last 24 hours, the last 7 days or Custom range…, which shows From and To fields in local time. Select **Logs** in the portal or enable log entries in the terminal filter to include logs. Back restores the portal's timeline filters.

The MCP operation `timeline` accepts `{"project":"/absolute/project","task":"ORI-T-1","event":["note","log"],"limit":10}` or use `all:true` in place of the project and task. The default includes every event except logs. An explicit nonempty `event` array selects exactly those types. Alternatively, repeat `--groups` or pass `groups` with any of `status`, `notes`, `logs`, `decisions`, `files`, `flows` and `lifecycle`. An empty group list (`--groups=` on the CLI) selects nothing. Decision creation belongs to decisions. Other creation belongs to lifecycle. Use `ori task projects ORI-T-1 --all` to find every project with that ID before opening a scoped timeline. For pauses, select `status` and inspect `previous_status` and `new_status`; a status event that leaves `closed` also carries `previous_disposition` when the task had a disposition. `task` matches the exact public ID. Repeat `--event` to match any listed action. Combine it with `--since` (inclusive) and `--until` (exclusive) using RFC3339 timestamps. Date-only imports sort at midnight UTC and undated events appear last outside time-filtered results. Run `ori timeline --help` for event names.

Pages contain `items`, `unavailable` and `next_cursor`. Request 1–100 rows, default 25. Repeat the filters with the page cursor until it is null. Later appends appear on a fresh traversal. A moved history, changed project coverage, divergent restore or expired snapshot can produce `cursor_stale`. Restart from the first page. If a workspace changes during a read and Ori reports a conflict, retry that page.

For a truncated row use its separate `cursor` with `ori task read ORI-T-1 --cursor "$cursor" --json` or MCP `task_read` with the same project and task. For a project-owned artifact event omit the task. Concatenate the returned `text` chunks, following each `next_cursor`, then parse the resulting event JSON. An older entry may lack its original title or reason. On attributed CLI writes, agents supply `--author AGENT --session SESSION`. Human actions default to the owner. The optional `--owner` flag makes this explicit.

## Attach and find evidence

```sh
printf '%s\n' 'Release manifest verified.' | tee report.md
ori artifact add report.md --task ORI-T-1 --name reviews/report.md
ori artifact show reviews/report.md --task ORI-T-1 --versions
ori artifact save reviews/report.md --task ORI-T-1 -o restored-report.md
cmp report.md restored-report.md
ori search query "Release manifest" --task ORI-T-1 --mode exact
```

`ori artifact add --file report.md` uploads a local file just like the positional form. MCP `artifact_add` takes either `bytes_base64` (up to 256 KiB decoded; supply `name` or `filename`) or `file` (an absolute daemon path, defaulting the name and filename to its basename). Use a regular file under the canonical project root, without symlinks, `..` or `.ori` components. The source must not change size or content while Ori reads it; otherwise the call fails with `conflict`. To allow additional directories, repeat `ori serve --allow-artifact-root PATH` with an absolute path, or set `ORI_ARTIFACT_ROOTS` to a colon-separated list of absolute paths. A relative path or entry stops the daemon at startup; empty entries are ignored. A retry with the same `request_key` and matching `sha256` can return the receipt after the source is gone.

With `--versions`, the CLI prints one `Revision N` line per revision, newest first. Pages default to 20 revisions (`--limit` accepts 1–200). If the CLI prints `Next cursor`, pass its value as `CURSOR` in `ori artifact show reviews/report.md --task ORI-T-1 --versions --limit 20 --cursor CURSOR`.

Managed artifacts have immutable revisions, SHA-256 digests and a logical name. Omit `--task` for project evidence. `ori artifact link LOCATION` stores an external reference. Search reads individual fields and text extracted from files. URL artifacts contribute their reference text only.

## Edit and clean up a project

**Deletion is permanent.** In the web portal, choose **Select** in any Tasks view or in Files. Check one or more rows, then choose **Edit**, **Rename** or **Delete**. Only Delete asks for approval. Check the project, owners, included descendants and revision counts before confirming. The CLI, MCP and generated clients execute directly unless you request a preview.

For automation, list the tasks or files first. Keep the project, task ID and public revision from each row. For files, use the actual owning task, even in a subtree, and omit `task` for project files. Each command below illustrates a separate operation with example revisions. Repeat `--item` for each target in one project. A refusal leaves the whole batch unchanged.

```sh
ori task update-bulk --item '{"task":"APP-T-1","if_revision":7}' --item '{"task":"APP-T-2","if_revision":9}' --status blocked --reason "Waiting for tests" --add-tag release --assignee Pat
ori task delete --item '{"task":"APP-T-3","if_revision":12}' --recursive --dry-run --json
ori artifact update --item '{"task":"APP-T-1","name":"report","if_revision":4,"new_name":"report.md"}'
ori artifact list --retired --json
ori artifact delete --item '{"task":"APP-T-1","name":"trace","if_revision":5}' --keep-current --dry-run --json
ori artifact delete --item '{"name":"draft","if_revision":6}' --dry-run --json
```

- Use `--remove-tag` to drop a tag and `--assignee=` to clear the assignee. A status change records the transition and optional reason in task history. Only `--status closed` accepts `--disposition completed` or `--disposition rejected`. Use the ordinary `task update` for other fields on one task.
- Task deletion includes history and owned files. Parents require `--recursive`. Overlapping branches count once. Finish active passes, close flows and resolve links crossing the selection, surviving references and pinned evidence first. Archive instead if you may need to restore the work.
- `ori artifact remove NAME --if-revision N` retires a name. Rename also retires the original and preserves its revisions. Read retired evidence with `ori artifact show NAME --revision N` and the same owner. Use `--retired` to list retired names only.
- **Keep current, delete older** (`--keep-current`) deletes only older unpinned revisions of current files. If nothing qualifies, the preview reports zero and deletion is refused. Without this switch, deletion removes the whole current or retired name and history, subject to evidence and upload guards. Linked targets remain untouched.

To apply a preview, repeat the same command with the same ordered items and switches, replacing `--dry-run` with `--snapshot "$snapshot" --request-key "$key"`. Use the returned snapshot and a fresh unique key. If the project changed, read the latest rows and preview again. After a lost reply, reuse the key only with the identical request. A successful result with `cleanup_pending: true` means the records are gone and disk cleanup is pending. See [storage and recovery](docs/storage.md#permanent-cleanup).

## Search

`ori serve` defaults to `ori serve --search-engine sqlite --search-vectors off`. To enable semantic queries, restart the daemon with `ori serve --search-vectors usearch`. Changing the vector setting rebuilds the index and invalidates search cursors and hits. [Storage and recovery](docs/storage.md#search-cache) covers retained private data and indexing delays.

The Nix build supplies a local embedding model. Set `ORI_MODEL_DIR` when starting the daemon to override the build-time path or supply a model for a build without one. A missing model leaves lexical search available. With vectors enabled, Ori maps complete USearch checkpoints for reads. Edits can temporarily increase memory use while Ori updates a mutable copy.

| CLI `--mode` or MCP `mode` | Results |
| --- | --- |
| `ranked` (default) | Whole-word matches. Exact matches on IDs, titles, questions, artifact names or the whole tag field (for example `#api #auth`) come first, then phrases, all words and partial matches. |
| `words` | Whole-word matches in BM25 order. |
| `exact` | Individual occurrences of a case-sensitive substring. |
| `regex` | Individual matches of a Rust regular expression over a whole field or file. |
| `semantic` | Word matches combined with local vector matches. With vectors off, the request returns `invalid_argument`. |

```sh
results=$(ori search query "retry timeout" --all --field title --field description --json)
printf '%s\n' "$results" | jq '{partial, unavailable_count, items}'
hit=$(printf '%s\n' "$results" | jq -r '.items[0].hit // empty')
if [ -n "$hit" ]; then
  project=$(printf '%s\n' "$results" | jq -r '.items[0].project')
  ori search read "$hit" --project "$project"
fi
ori search query 'retry\s+timeout' --mode regex --task ORI-T-1
```

Artifact hits report `source` as `stored` for managed content and `linked` for paths and URLs. Verbose task hits include `ancestors` and `ancestors_omitted`. Artifact hits omit these even when a task owns the file.

Indexing runs in the background. Repeat the query if a recent write is missing. Check `partial` and `unavailable_count` before relying on the results. With vectors enabled, try `ori search query "retry timeout" --mode semantic --task ORI-T-1 --owner-only --verbose --json`. Only semantic queries depend on model availability and vector progress. Check `semantic_ready`, `semantic_pending` and `semantic_error` in each project's coverage if results are partial.

The CLI defaults to the registered project containing the current directory, the deepest one when projects are nested. `--project` and MCP `project` accept the project directory or any directory inside it, and results name the project directory. A directory containing an unregistered `.ori/ledger.db` ends the lookup with `unregistered_project`. `ori init`, `ori project add`, `ori project remove`, `ori project import` and the destination of `ori task move --to-project` take the exact project directory. The first example corresponds to MCP `search_query` with `{"all":true,"text":"retry timeout","field":["title","description"]}`. Supply either `project` or `all:true`. A task scope includes descendants unless you set `owner_only`. Repeat list flags or use nonempty MCP arrays to accept any listed value. `--tag` is the exception: a result carries every listed tag. Different filters must all match. For example, combine `--status planned --status blocked` with `--history=false`. Date filters use RFC3339, include `--since`, exclude `--until` and skip undated sources.

Query text takes 1–4096 UTF-8 bytes. Set `--limit` to 1–100 results (default 10) and `--context` to 0–256 characters per side (default 32). MCP and CLI `--json` return bounded text and a pinned `hit`. Use `--verbose` for ownership, byte ranges, highlights and coverage. Use `--archived=false` or `--blocking=true` to narrow the query. `--archived=false` keeps project files and other sources without a task.

Pass the hit and owning project to MCP `search_read` with `{"project":"/absolute/project","hit":"HIT"}`. Replace `HIT` with the returned token. Omitting the offset centers the window on the match. Use `--offset 0` for the beginning and `next_offset` to continue. Reads default to 8192 bytes and accept a limit of 1–65536 bytes. Restart the query after a stale hit or cursor.

## Export selected tasks

In **All tasks** or a project's **Tasks** tab, choose **Select**, check rows in one project and choose **Export**. Each download includes every selected task and all its descendants and decisions, even if collapsed, filtered out or not yet loaded. Selecting both a parent and a descendant includes each entry once. You can select archived rows. If a selected task changed, refresh and select it again. File changes can leave task revisions unchanged. Ori uses the current file list in the same read as the task data.

- **Summary** downloads `ori-summary.md`. The report gives separate counts for selected tasks, included tasks and included decisions. Numbered headings show the hierarchy, IDs and titles. The report includes requirements, next steps, decision options and answers, links, current flows and an evidence inventory. Ori reads no attached file contents.
- **Handoff** downloads `ori-handoff.zip`. Open `handoff.md` for the same sections plus full fields, findings, reviews, notes, history, flows and passes. Events and logs follow the evidence index, grouped by task. The index maps generated paths under `files/` to owners, names, revisions, authors, sizes, SHA-256 hashes and pins. It includes current files and older pinned versions. URLs stay text. Linked files contain the bytes available at export time.
- **Snapshot** downloads `ori-snapshot.zip` in the [version 1 import format](docs/storage.md#import-a-static-project-snapshot). Extract the entire ZIP into a fresh physical directory. Register an empty project separately, then import the directory containing `snapshot.jsonl`.

```bash
mkdir snapshot destination
unzip ori-snapshot.zip -d snapshot
ori project add destination --key DEST
ori project import snapshot --project destination
```

Ori assigns new IDs and revisions on import. Snapshot preserves authors, requirements, tags, supported finding fields, affected targets included in the export, decisions, notes and attributable chronological status history. Closed decisions use the answer event's author, time and reason. Optional history without a reliable source or chronological order is omitted. Top-level task logs retain exact evidence pins. Timed logs on other entries become attributed notes. Only current flows transfer. A budget transfers when its owner is an exported root and every required round belongs to a current flow in that subtree. Use Handoff for other fields, links, review data, log metadata, previous flows and partial budgets.

Snapshot detaches entries whose parents are absent. For archived work, select the archived root so the entire path to each descendant is included. Ori refuses a projection that would reactivate hidden work, produce an invalid archive, disposition or completed branch, or lose required attribution or a pin. A rejected parent can retain open decisions. See `ori project import --help` for the full format.

Local links become stored files in Snapshot. Unpinned URLs are omitted. Older stored pins keep their original owner and name when the current version also transfers. Retired names, replacements by URLs and evidence from owners outside the exported hierarchy use distinct project names under `export/OWNER/rREVISION/` with the original logical name. Ori splits owner IDs longer than 255 bytes across path components. Join the components between `export/` and the revision without separators to recover the ID. Snapshot refuses linked pins because Ori cannot verify their original bytes. Choose Handoff for current linked content.

Both ZIP formats require verifiable evidence. Ori refuses unavailable, ambiguous, unsafe or changed files. Local links must resolve to single-link regular files inside the selected project, outside nested projects, daemon data and `.ori` directories, without symlinks or parent traversal. Restore the named file or choose Summary.

## Interactive clients

In each new web portal document, **All tasks** and a project's **Tasks** tab default to **Tree**. Type to filter tasks or choose **Open**, **All** or **Archived**. Expand **Filters** for status, type, flow, tags and top-level tasks. The number beside Filters counts active categories, with all selected tags counting as one. Clear returns to Open and resets the filters. **Select** adds a sticky selection bar below the toolbar or at the bottom on phones. You can still search, filter and change views while selecting tasks.

Switching views reuses the loaded pages without fetching more data. It preserves filters, checked tasks and tree expansion. A `+` after a count means more rows are available.

- **Table** compares tasks by title, status, severity, assignee and, in All tasks, project. Select a column heading to sort the loaded tasks in ascending order, again for descending order and once more for Tree order. Narrow panels offer the same choices in a menu.
- **Kanban** groups tasks by status on one board. In All tasks each card names its project.
- **Swimlanes** compares task status histories on one time scale. Expand a project or, within a project, a root task to see matches in order of their earliest retained timestamp. Tasks without timestamps come last. The separate **Timeline** view lists events.

In Swimlanes, each bar shows the time between recorded status changes. Filled diamonds mark instants, including a final closure. Hollow diamonds mark intervals narrower than one pixel at the current zoom. Only current tasks extend to **Now**. An end cap marks the last recorded change for other tasks, including archived work and tasks under a closed parent. **History truncated** means older changes precede the 32 shown. **Missing timestamps** marks gaps, and **No timestamps** marks an undated task.

Click the task legend beside the chart to open a task. Hover over a bar or diamond to see its status and timing. Click or tap the mark to pin the details for copying. Click outside or press `Esc` to dismiss them. From a task title, press `→` to inspect the first visible mark, `←` or `→` to step through marks and `Esc` to return to the title.

Scroll the wheel or pinch the trackpad over the chart or ruler to zoom around the pointer. Drag horizontally, swipe sideways on the trackpad or hold `Shift` while scrolling to pan. Double-click the ruler or empty chart space to fit the loaded history. With the ruler focused, use `+` or `-` to zoom, `←` or `→` to pan, `Home` or `End` to jump to either edge and `0` to fit.

Use `↑` and `↓` or `k` and `j` to move through visible rows or along a Kanban column. `Home` and `End` reach the first and last task. In Kanban, use `←` and `→` to move across columns. On narrow screens, choose a status above Kanban to focus on it without changing your filters. Swimlanes stacks each task above its strip on narrow screens. Press `Space` to see a task's flow and `Enter` to open the task.

The portal opens on **Needs you**. Open decisions come first, followed by blocked work, flows waiting on a reply and top-level tasks in progress. The rail previews recent changes and flow budgets. Select a project to browse its tasks, decisions, timeline and files, or open a task to read its history, edit its fields, add a child or answer a decision. Task rows show up to two tags; select a tag, or use the Tag filter in Tasks and Search, to keep the tasks that carry every selected tag. Task forms add and remove tags.

Each dot between a task ID and title shows the current flow. Gray means inactive, green means running, a purple ring means waiting, amber means paused and blue means closed. Hover over the dot, focus the row with the keyboard or tap the dot for the state and full wait key. Use Page Up and Page Down to scroll a long key and Esc to dismiss it.

The portal shows dates and times in the browser's local time and labels the time zone on pages and dialogs that display times. Progress counts include direct, unarchived children other than decisions. A closed child counts as done regardless of disposition. Filters, paging and collapsed branches leave the totals unchanged.

Press `1` through `6` for the numbered workspace views or `p` for All projects. Press `/` for Search and use the arrows and Enter to open a result in a new tab. Press `:`, Ctrl-K or Cmd-K to filter commands, projects and active tasks. Use `N` for a new task, `R` to register a project and `?` for help. Esc dismisses the top layer; the browser's Back button or Alt+Left returns to the previous portal view.

In a task drawer, press `a` to see available actions. Use `j` and `k` or the arrows to move through the menu and Enter to choose. Outside the menu use `e` to edit, `s` for status, `c` for a note, `L` for a root log, `n` for a subtask, `l` to link, `u` to unlink, `m` to move and `x` to archive a root. Use `w` for a written decision answer. On an answered decision or archived root, `R` reopens or restores it. With a link focused, `x` requests removal of that link. `R` stays within a drawer or focused decision card even when reopening and restoring are unavailable. In filters `x` clears the active filters. With a stored file focused, `s` saves a copy. Editors retain normal typing. Submit a form with Ctrl-S or Cmd-Enter. If an edit conflicts, Ctrl-R loads the saved version and Ctrl-O submits your changes against the latest revision.

In **Select**, Space toggles the focused checkbox. The first checked row locks the project. **Select visible** picks only loaded, expanded matches. Resolve hidden or stale picks before writing. **Clear** keeps selection mode open and **Done** exits it. In Files, switch between **Current** and **Retired** to review history. If there are no current files, use **Review retired**. Use the explicit action buttons in bulk dialogs. After an edit conflict, compare saved values with your draft before saving again.

In the Note and Log composers, press Enter to save or Shift+Enter to insert a line break. In Log, choose **Pin a file** to attach a specific revision. After a move to another project, the portal shows the mapping between old and new task IDs.

### Terminal

The TUI needs at least 28 columns and 9 rows. Started inside a registered project, it opens that project’s tab on **Needs you**; inside an unregistered ledger root it scopes to that root; elsewhere it opens **Needs you** for all projects. Use `1` through `6` for Needs you, Decisions, Timeline, Tasks, Flows and All projects. In a project, `6` opens Files. Use `Tab` and `Shift+Tab` to cycle projects, `p` for All projects, `P` for the project picker and `v` and `V` to cycle segments. Press `R` to register a project in Projects, in the picker, in an unregistered folder or when no projects are registered. In the picker, `4`, `5` and `6` open All tasks, All flows and All projects (With open work), even from a project. The picker and All registered list also end with “Register project…”.

Use `↑` and `↓` or `k` and `j` to move. `g` and `G` or `Home` and `End` jump to the first and last loaded rows. `PgUp` and `PgDn` move ten rows in a list or scroll an open record. `↑ N new` counts new rows above the visible list. Return to the top to clear it. When more rows are available, press `Enter` on **Load more** or click it once to load a page and select the first added row. Press `]` on a record to load a page and keep that record selected. On **Load more**, `]` acts like `Enter`. In a text field, `]` types a bracket.

Press `Enter` to inspect a row and `Tab` or `Shift+Tab` to cycle inspector tabs. In Files and Log the highlight follows the whole entry. `Enter` opens a file. Use `↑` and `↓` to read a long log entry before moving to the next one. Use `←` and `→` to fold or unfold branches and move through the tree. Elsewhere they go back or open a row when available. Press `d` to toggle the preview, `i` for technical details and `o` to open the owning task or the root of a shared budget, including from a Flows row. `Esc` or `Bksp` goes back one layer. Press `?` for keys, `r` to retry a failed read and `q` or `Ctrl+C` to quit.

Press `f` for filters and `X` to clear them. In Tasks, Tags takes comma-separated tags that must all match. Task forms have the same Tags field. In the All Projects Timeline filter, choose a project before entering a task ID. In Timeline, `L` toggles logs and `i` shows event details including local and UTC timestamps.

Press `N` for a new task and `a` for actions. On a task, use `e` to edit, `s` for status, `c` for a note, `L` for a root log entry and `n` for a subtask. Use `l` to add a link, `u` to remove one, `m` to move the task and `x` to archive its branch. On a stored file, `s` saves a copy. On a decision, `+` shows the whole context and `h` shows the history. Press `Enter` on an option to review it or `w` to write an answer. Record the answer with `Ctrl+S`. Use `Ctrl+R` to reload a stale review. Press `R` to reopen an answered decision or restore an archived branch. Writes are disabled while the daemon is unreachable.

In forms, `Tab` and `Shift+Tab` move between fields. In a multiline field, `↑` and `↓` stay inside the field and `Enter`, `Alt+Enter` or `Shift+Enter` inserts a new line. On single-line and choice fields, `↑` and `↓` move between fields unless a list or grid uses them. `Enter` advances to the next field and does nothing on the last. In a parent list it chooses the parent. In these fields, `Enter` never submits the form. Use `Ctrl+S` to save or apply filters. `Enter` can confirm Status, Remove link or Discard. `Ctrl+U` clears the field. If an edit conflicts, `Ctrl+R` loads the saved version and `Ctrl+O` saves your changes over it. If `Ctrl+S` freezes a nested terminal, run `stty -ixon`.

Press `:` or `Ctrl+K` to filter commands, projects and active tasks. Press `/` to search. `Tab` moves between the query and the filters for scope, mode, closed visibility, type, status, field and tag. `Space` enters a filter and toggles choices inside it. Use `←` and `→` to change a value, `x` to clear the focused filter and `Ctrl+R` to reset the filters. `Esc` leaves a filter first. `Enter` opens a result and `Esc` restores the query and selection.

Run `ori tui PATH` or `ori --project PATH tui` to open the Tasks view of PATH or of the registered project containing PATH. Choose `--theme auto`, `--theme terminal`, `--theme light` or `--theme dark`, or set `ORI_THEME` to one of these values. The flag wins, an empty `ORI_THEME` counts as unset, an invalid value stops start-up, and the default is `auto`. `auto` uses the terminal palette unless `TERM` or `COLORTERM` includes `256color`, `direct`, `truecolor` or `24bit` as a whole value or a hyphen-separated part, or `TERM` is `xterm-kitty`, `xterm-ghostty`, `alacritty`, `foot`, `foot-extra` or `wezterm`. Other terminals over ssh may need `ORI_THEME`. It then picks light or dark from `COLORFGBG`, or else from the background colour the terminal reports; a terminal that does not answer within about 100 ms gets dark. `COLORFGBG` is inherited and can be out of date, for example in a tmux session started from another terminal; `ORI_THEME` or `--theme` overrides it. A nonempty `NO_COLOR` keeps the terminal palette visible even when you cycle themes. The TUI displays local times and labels the time zone. Terminals configured to treat East Asian ambiguous-width characters as wide are unsupported. A task row shows its flow mark after the ID (`◌` no flow, `●` running, `◐` waiting, `◇` paused, `✓` closed) and its status as a coloured word; in tight space the status becomes a glyph in brackets, such as `[◐]`. A running flow spins `◐ ◓ ◑ ◒`, and waiting flows (`◐`), blocked tasks (`■ Blocked`) and paused work (`◇ Paused`) glow on the glyph only, with their words at full colour; set `ORI_ANIMATION=off` for still glyphs. The TUI expects glyphs such as ○ ◐ ◓ ◑ ◒ ● ◌ ◇ ▌ █ ▾ ▸ · … ← → ↑ ↓ ─ │ ├ ┌ ┐ └ ┘ ▒ ▏ • ■ — “ ” � ░ ‹ › ↵ ✓ ✕ to occupy one cell each. To ask a decision, use `ori task add --type decision`. Use `ori task update` to amend it and `ori task reopen` to reopen it. Manage flows with `ori flow start`, `ori flow pause`, `ori flow await`, `ori flow resume` and `ori flow close`. Store a file with `ori artifact add`, or use the same name and `--if-revision` to add a replacement revision. Use `ori artifact link` to link a file and `ori artifact remove` to remove one. Removal requires `--if-revision` with the current revision, for example `ori artifact remove report.txt --task BCN-T-3 --if-revision 2`.

### Pi

Open [the Ori extension](pi/README.md) with `/ori` or Ctrl+Alt+O in Pi 1.10.0, or click 🧙 on supported editor borders. Ori opens the registered project containing your working directory, or All Projects if none matches. While browsing, `Tab` and `Shift+Tab` switch projects.

Press `Enter` on a task to open Work. `Tab` and `Shift+Tab` now cycle Work, Decisions, Files, Log (top-level tasks), Flow (when present) and Timeline. Click a project tab or press `p` or `P` to switch projects. `←` or `Bksp` returns to the previous reader or list.

Press `Enter` to expand a decision, then choose an answer by number or write one with `w`. Press `Ctrl+S` to review and again to record it. When Pi creates a decision through Ori MCP, a verified owner answer can wake the originating session. Use `/ori wake off` to stop new notifications for that session.

The flake exports `ori` (also `default`), `ori-pi` and `ori-api` on Linux and macOS for x86_64 and aarch64. [Use one flake input](pi/README.md#nix) for the daemon and extension.

Enable [Ponygirls adapters](pi/README.md#ponygirls) independently. `ori-pony-cuckoo` shows top-level tasks and open decisions in `/cuckoo`. `ori-pony-inbox` syncs questions and owner answers between `/inbox` and Ori.

With [`ori-pony-campaign`](pi/README.md#campaign), use `/ori-campaign ORI-T-1` to link the coordinator session to an existing task. Pi can then resume from its flow checkpoint and record subagent runs, gate outcomes, goal changes and `verify_review` evidence in the task log. This leaves task verdicts and flow transitions under your control.

For your own Node.js plugin, use [ori-api](pi/ori-api/README.md). It packages the generated Baboon clients, loopback transport and change subscriptions independently of Pi. Use the lower-level [`@ori/api`](api/README.md#consumers) package to supply your own transport.

## Baboon services

Use the [generated Rust or TypeScript clients](api/README.md) from the same revision as your daemon. The [Baboon contract](models/current.baboon) stays at version `1.0.0` and changes in place. It exposes the 55 ledger operations with camelCase names, plus `getVersionInfo`, `settings` and `streams`.

The HTTP base is `/api/`. POST to `/api/{service}/{method}` using the [service for that method](api/README.md#ori-service-bindings). For a JSON request, replace the project path and task ID with your own.

```sh
curl --json '{"project":"/absolute/project","task":"ORI-T-1"}' http://127.0.0.1:7319/api/TaskService/taskShow
```

HTTP POST and WebSocket (`/api/ws`) support both JSON and Compact UEBA. Use `StatusService.streams` for relative URLs for live updates over server-sent events, upload and download. The [Rust](examples/ledger.rs) and [TypeScript](examples/ledger.ts) examples show how to guard writes and handle revision conflicts.

## MCP and automation

The default Streamable HTTP endpoint is `http://127.0.0.1:7319/mcp`. Configure the client with the following server entry.

```json
{"mcpServers":{"ori":{"url":"http://127.0.0.1:7319/mcp"}}}
```

Use `ori mcp tools` to inspect the running catalog. `ori mcp call task_show -` reads its JSON arguments from stdin. The CLI and MCP share the project, task, search, artifact and flow operations. For example, `ori task show ORI-T-1` corresponds to `task_show` with `{"project":"/absolute/project","task":"ORI-T-1"}`. For paginated results, pass each non-null `next_cursor` with the original scope and filters, even after an empty page. For workspace task, decision and flow lists, a commit in any project invalidates the cursor, including a write that repairs an unreadable project. On `cursor_stale`, restart from the first page. For a bounded task field or event, call `task_read` using the owning task and its continuation. Stop when `eof` is true and `next_cursor` is null. Offsets and limits count UTF-8 bytes.

MCP `task_update_bulk`, `task_delete`, `artifact_update` and `artifact_delete` take a nonempty `items` array of the same objects as the [CLI examples](#edit-and-clean-up-a-project). For example, preview a branch deletion with `{"project":"/work/app","author":{"kind":"agent","agent":"reviewer","session":"s3"},"items":[{"task":"APP-T-3","if_revision":12}],"recursive":true,"dry_run":true}`. Omit `request_key` and `snapshot` during preview. Use `keep_current:true` to prune file history. Use `artifact_list` with `retired:true` to find retired names. Bulk edits accept `add_tags`, `remove_tags`, `assignee` (null clears), `status`, `reason` and `disposition`.

By default, a project task list or task history page holds up to 64 rows. Workspace task lists, decisions, links, artifacts and flows default to 50. Project status defaults to 25 per list. A page can end earlier when the response reaches its byte limit. The CLI follows task, history, decision, link and artifact list cursors automatically unless you pass `--json`, `--limit` or `--cursor`. For `task_read`, the default is 4096 bytes for a field or 8192 for a Timeline event. The CLI writes the text to stdout and the next cursor to stderr.

For `task_list` or `task_decisions` with `all:true`, `project_order` lists distinct canonical registered paths to visit first. Remaining projects follow in registry order. Repeat `--project-order PATH` on the CLI. An explicit order disables root merging for `task_list`. Use `--project-order=` alone for registry order. To interleave decisions, pass `all:true`, `state:"open"` and `interleave:true` without `task` or `project_order`. Sequential continuations identify the next project in `next_project`. Check `unavailable` on every page. Both sequential and merged lists report a project when its rows first fail to load and skip its rows for the rest of the traversal.

To compare status changes across tasks, call MCP `task_list` with `{"project":"/work/app","include_status_history":true}` or `{"all":true,"include_status_history":true}`. Each task's `status_history.changes` contains up to 32 recent entries in recording order, oldest first. Each entry has a `status` and may have a `recorded_at` timestamp. `truncated` flags omitted earlier changes. `current` means the task and its ancestors are active. History counts towards the page byte limit. Keep the option unchanged on subsequent pages. Omission and `false` both skip history.

MCP requires an explicit `author` on task and flow writes and artifact publication, updates or removal. Project registration, removal and upload staging have no author field. Supply the publishing actor to `artifact_upload_finish`. An agent acting in its own capacity supplies `{"kind":"agent","agent":"reviewer","session":"release-17"}`. Use `{"kind":"owner"}` for an action by the owner. A write returns a compact receipt. Use `task_show` for the full task. [Ledger skill](skills/ori-ledger/SKILL.md) · [Decision skill](skills/ori-decisions/SKILL.md) · [Import skill](skills/ori-import/SKILL.md)

A flow tracks work on a task across sessions. Start with `ori flow start ORI-T-1`. Pause to leave a checkpoint, or use `flow await` with a wait key when the next action depends on a particular reply. A pass records one assigned round of work and its outcome. Its budget tracks rounds used across the owning task and its descendants, with an optional cap and deadline. `flow_status` includes `budget_revision` and the root `budget` with `adopted`, `used`, `cap` and `deadline`. Before adoption, the budget is null and its revision is zero. Adopt once on the root. Retries must use identical terms. Deadlines use UTC `YYYY-MM-DDTHH:MM:SSZ`. For `if_revision`, use the flow revision on state changes and `budget_revision` on budget or pass writes.

`ori flow list` orders flows by state (waiting, running, paused, closed), newest transition first within each state. Use `ori flow list --state active` to exclude closed flows. Use `ori flow list --attention waiting` for waiting flows whose tasks do not already appear under Decisions or Blocked. The same rule applies to `counts.waiting_flows`. Use `ori task list --root --attention in_progress_roots --exclude-decisions` for active work in progress without a waiting flow. In JSON, `task_blocked` is true only for a blocked non-decision task outside archived and closed branches.

On an active top-level task, `ori flow pass reserve` and `ori flow pass finish` accept `--if-flow-start-event ID` (MCP `if_flow_start_event`). Keep the `flow_start_event` from `task show` or `flow status` when linking work. The guard checks the same flow is still current even if a restored project reuses the task ID and revisions. It cannot distinguish two copies that share the original flow start. Keep the budget revision guard too.

If the start cannot be verified, for example after a project transfer, use manual accounting. Never drop or replace a guard to retry a failed automatic write. An exact keyed replay returns its original receipt, not proof that dispatch is still safe. See [guarded pass writes](api/README.md#guarded-pass-writes) for the required automatic transport.

`ori flow pass finish` can append `--note TEXT` and set `--next TEXT` (or clear with `--next ''`) in the same transaction. Use `--if-task-revision` for a separate task guard. The receipt includes `task_revision`. Finishing the same pass again with the same outcome does not repeat the edits.

```sh
ori flow start ORI-T-1
ori flow budget adopt ORI-T-1 --used 0
ori flow pass reserve ORI-T-1 --key evidence --assignment "Verify the report"
ori flow pass finish ORI-T-1 --key evidence --outcome "Verified the SHA-256 digest"
ori flow pass assert-idle ORI-T-1
ori flow close ORI-T-1 --outcome "Release verified"
```

Alternatively, on a root without a current flow, start it, adopt the budget and reserve the first pass together. Then finish the open pass and reserve another on the same running task. Each command below commits all its changes or none.

```sh
ori flow start-pass ORI-T-2 --used 0 --cap 2 --key draft --assignment "Prepare the report" --request-key report-start
ori flow pass advance ORI-T-2 --key draft --outcome "Report ready" --next-key check --assignment "Verify the report" --request-key report-check
ori flow pass finish ORI-T-2 --key check --outcome "Report verified"
```

MCP `flow_start_pass` and `flow_pass_advance` return `project`, final `flow` and the new reservation `receipt` with `task_revision`. Instead of `if_revision`, each accepts independent guards from `task_context`: `if_flow_revision` (`flow.revision`), `if_budget_revision` (`flow.budget_revision`) and `if_task_revision` (`task.revision`). Use the corresponding `--if-flow-revision`, `--if-budget-revision` and `--if-task-revision` flags on the CLI. Retry an uncertain write with its original `request_key` and identical arguments. A pass key alone does not replay these commands.

Existing adoption terms must match. Each reservation charges one round and needs a fresh key in the root budget. `advance` accepts the same `--note` and `--next` edits as `finish`. A failed reservation, including an expired deadline or exhausted cap, leaves the source open and the task unchanged. Use `finish` separately for the last pass.

## Storage and development

Set `ORI_WORKERS` to an integer from 1 to 16 when starting the daemon to limit parallel bulk work. An invalid value prevents startup. The default is the smaller of four and the available CPU parallelism.

The daemon binds to IPv4 loopback and runs with the local user's permissions. Use `--port` to select another port. The daemon stores its registry and search data under `$XDG_STATE_HOME/ori` or `$HOME/.local/state/ori`. An absolute `ORI_HOME` overrides that directory. Registration creates or opens a v3 project database at `.ori/ledger.db`. Back up before opening v1 or v2 projects. Ori upgrades them in place and earlier releases cannot open the upgraded database. Ori writes `*` to `.ori/.gitignore` and leaves existing Markdown files untouched. To migrate existing work, convert it to the [static snapshot format](docs/storage.md#import-a-static-project-snapshot), register an empty project and run `ori project import SNAPSHOT`. This CLI-only command documents its input with `--help`. The database and managed files together form a complete backup. [Storage and recovery](docs/storage.md) · [Development and measurements](docs/development.md)
