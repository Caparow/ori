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

A fresh project with that key assigns `ORI-T-1` to the first task. Use the IDs printed by your own commands. `ori project status --all` shows pending decisions, work needing input, blocked work and work in progress across projects. Each nested item identifies its owning root. `ori task list --parent ORI-T-1` lists the task's children.

Use `ori task list --text retry` to match IDs, titles, descriptions, tags, notes and imported requirements, including ancestors of matching tasks. Use `--title` and `--desc` for separate phrase filters. Read ordered requirements with `ori task show`. For long arrays follow the `/requirements` continuation and parse the combined text as JSON.

Use `ori task archive ORI-T-1 --archive-disposition cancelled` to archive a branch and `ori task list --view archived` to list archived entries. Closing a task uses `--disposition`.

## Work with a task

```sh
ori task show ORI-T-1
ori task note ORI-T-1 "Keep the original evidence."
ori task update ORI-T-1 --status in-progress --reason "Review started"
ori task log ORI-T-1 "Verified the release manifest."
ori timeline --task ORI-T-1 --event log
```

A note adds context to any task. A log records progress on a top-level task and can pin a specific artifact revision. Task history lists changes to one task, newest first. The timeline combines changes across tasks. Logs require explicit selection. The CLI, portal and terminal attribute human actions to the owner. An agent supplies both its name and session. On commands that support them, pass the current revision as `--if-revision` and reuse `--request-key` only to retry the identical write. Re-read after a conflict.

Record a review on a non-decision task with `ori task update ORI-T-1 --lens correctness --verdict pass --revision-reviewed abc123`. Each field is optional; an empty update value clears it. Verdicts are `pass`, `fail`, `changes_requested` and `blocked`. `task add` accepts the same fields. On `task log` they describe only that log entry. `project status` lists active reviews and counts open blocking findings. The count covers the reviewed task and its active descendants. A finding counts toward its affected task, or its parent if none is set; it is not counted while that task is closed. `lens` and `revision_reviewed` hold at most 512 characters each. `project status` shows up to `--limit` reviews and prints `More available` when others exist; JSON reports this as `more.reviews`.

Tag a task with repeated `--tag` on `task add`. `task update` replaces the tags with `--tag`, changes them with `--add-tag` and `--remove-tag`, or removes all with `--clear-tags`. `--tag` and `--clear-tags` cannot be combined with `--add-tag` or `--remove-tag`, and one call cannot add and remove the same tag. MCP uses `tags`, `add_tags` and `remove_tags`, and `tags:[]` clears. Ori trims, lowercases, sorts and deduplicates tags. A task holds at most 16, each 1–48 ASCII letters, digits, dots, underscores or hyphens, starting with a letter or digit. `ori task list --tag api --tag release-2` and `ori search query` with `--tag` return tasks carrying every listed tag. `ori task tags` counts tags, most common first.

Create a decision under the task it concerns. Repeat `--option` with one nonblank choice per flag, recommended choice first. For a written answer, omit the options when creating the decision. On update, omitting options keeps existing choices. Use `--clear-options` or MCP `options:[]` to switch to written answers.

```sh
ori task add --type decision --parent ORI-T-1 --title "Which report should ship?" --option Full --option Summary
ori task decisions ORI-T-1 --open
ori task answer ORI-Q-2 2 --reason "The summary covers the release checks."
ori task history ORI-Q-2
ori task reopen ORI-Q-2 --reason "New measurements arrived"
```

A positive integer selects a one-based option. Literal text records a written answer. Use `--answer "2"` to record the literal digit. Reopening clears the current answer and retains its history.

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

Open **Timeline** in the portal to browse the current scope. In the terminal, `3` opens the timeline for the selected project or all projects. Press `f` to toggle logs or `F` to set event, task and date filters, then press Ctrl-S to apply the filters. Press `x` to clear the filters. Press `]` for older events. Press `i` to see event details and Enter to open the affected task or project file. Esc returns to the previous view. In the portal, the Period control offers Any time, the last 24 hours, the last 7 days or Custom range…, which shows From and To fields in local time. Select **Logs** in the portal or enable log entries in the terminal filter to include logs. Back restores the portal's timeline filters.

The MCP operation `timeline` accepts `{"project":"/absolute/project","task":"ORI-T-1","event":["note","log"],"limit":10}` or use `all:true` in place of the project and task. The default includes every event except logs. An explicit nonempty set selects exactly those types. For pauses, select `status` and inspect `previous_status` and `new_status`; a status event that leaves `closed` also carries `previous_disposition` when the task had a disposition. `task` matches the exact public ID. Repeat `--event` to match any listed action. Combine it with `--since` (inclusive) and `--until` (exclusive) using RFC3339 timestamps. Date-only imports sort at midnight UTC and undated events appear last outside time-filtered results. Run `ori timeline --help` for event names.

Pages contain `items`, `unavailable` and `next_cursor`. Request 1–100 rows, default 25. Repeat the filters with the page cursor until it is null. Later appends appear on a fresh traversal. A moved history, changed project coverage, divergent restore or expired snapshot can produce `cursor_stale`. Restart from the first page. If a workspace changes during a read and Ori reports a conflict, retry that page.

For a truncated row use its separate `cursor` with `ori task read ORI-T-1 --cursor "$cursor" --json` or MCP `task_read` with the same project and task. For a project-owned artifact event omit the task. Concatenate the returned `text` chunks, following each `next_cursor`, then parse the resulting event JSON. An older entry may lack its original title or reason. On attributed CLI writes, agents supply `--author AGENT --session SESSION`. Human actions default to the owner. The optional `--owner` flag makes this explicit.

## Attach and find evidence

```sh
printf '%s\n' 'Release manifest verified.' | tee report.md
ori artifact add report.md --task ORI-T-1 --name reviews/report.md
ori artifact show reviews/report.md --task ORI-T-1
ori artifact save reviews/report.md --task ORI-T-1 -o restored-report.md
cmp report.md restored-report.md
ori search query "Release manifest" --task ORI-T-1 --mode exact
```

`ori artifact add --file report.md` uploads a local file just like the positional form. MCP `artifact_add` takes either `bytes_base64` (up to 256 KiB decoded; supply `name` or `filename`) or `file` (an absolute daemon path, defaulting the name and filename to its basename). Use a regular file under the canonical project root, without symlinks, `..` or `.ori` components. The source must not change size or content while Ori reads it; otherwise the call fails with `conflict`. To allow additional directories, repeat `ori serve --allow-artifact-root PATH` with an absolute path, or set `ORI_ARTIFACT_ROOTS` to a colon-separated list of absolute paths. A relative path or entry stops the daemon at startup; empty entries are ignored. A retry with the same `request_key` and matching `sha256` can return the receipt after the source is gone.

Managed artifacts have immutable revisions, SHA-256 digests and a logical name. Omit `--task` for project evidence. `ori artifact link LOCATION` stores an external reference. Search reads individual fields and text extracted from files. URL artifacts contribute their reference text only.

## Search

`ori serve` defaults to `ori serve --search-engine sqlite --search-vectors off`. To enable semantic queries, restart the daemon with `ori serve --search-vectors usearch`. Changing the vector setting rebuilds the index and invalidates search cursors and hits. [Storage and recovery](docs/storage.md#search-cache) covers retained private data and indexing delays.

The Nix build supplies a local embedding model. Set `ORI_MODEL_DIR` when starting the daemon to override the build-time path or supply a model for a build without one. A missing model leaves lexical search available. With vectors enabled, Ori maps complete USearch checkpoints for reads. Edits can temporarily increase memory use while Ori updates a mutable copy.

| CLI `--mode` or MCP `mode` | Results |
| --- | --- |
| `ranked` (default) | Whole-word matches. Exact IDs, titles, questions and artifact names come first, then phrases, all words and partial matches. |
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

Indexing runs in the background. Repeat the query if a recent write is missing. Check `partial` and `unavailable_count` before relying on the results. With vectors enabled, try `ori search query "retry timeout" --mode semantic --task ORI-T-1 --owner-only --verbose --json`. Only semantic queries depend on model availability and vector progress. Check `semantic_ready`, `semantic_pending` and `semantic_error` in each project's coverage if results are partial.

The CLI defaults to the registered project containing the current directory, the deepest one when projects are nested. `--project` and MCP `project` accept the project directory or any directory inside it, and results name the project directory. A directory containing an unregistered `.ori/ledger.db` ends the lookup with `unregistered_project`. `ori init`, `ori project add`, `ori project remove` and `ori project import` take the exact project directory. The first example corresponds to MCP `search_query` with `{"all":true,"text":"retry timeout","field":["title","description"]}`. Supply either `project` or `all:true`. A task scope includes descendants unless you set `owner_only`. Repeat list flags or use nonempty MCP arrays to accept any listed value. `--tag` is the exception: a result carries every listed tag. Different filters must all match. For example, combine `--status planned --status blocked` with `--history=false`. Date filters use RFC3339, include `--since`, exclude `--until` and skip undated sources.

Query text takes 1–4096 UTF-8 bytes. Set `--limit` to 1–100 results (default 10) and `--context` to 0–256 characters per side (default 32). MCP and CLI `--json` return bounded text and a pinned `hit`. Use `--verbose` for ownership, byte ranges, highlights and coverage. Use `--archived=false` or `--blocking=true` to narrow the query. `--archived=false` keeps project files and other sources without a task.

Pass the hit and owning project to MCP `search_read` with `{"project":"/absolute/project","hit":"HIT"}`. Replace `HIT` with the returned token. Omitting the offset centers the window on the match. Use `--offset 0` for the beginning and `next_offset` to continue. Reads default to 8192 bytes and accept a limit of 1–65536 bytes. Restart the query after a stale hit or cursor.

## Interactive clients

The portal opens on **Needs you**. Open decisions come first, followed by blocked work, flows waiting on a reply and top-level tasks in progress. The rail previews recent changes and flow budgets. Select a project to browse its tasks, decisions, timeline and files, or open a task to read its history, edit its fields, add a child or answer a decision. Task rows show up to two tags; select a tag, or use the Tag filter in Tasks and Search, to keep the tasks that carry every selected tag. Task forms add and remove tags.

Each dot between a task ID and title shows the current flow. Gray means inactive, green means running, a purple ring means waiting, amber means paused and blue means closed. Hover over the dot, focus the row with the keyboard or tap the dot for the state and full wait key. Use Page Up and Page Down to scroll a long key and Esc to dismiss it.

The portal shows dates and times in the browser's local time and labels the time zone on pages and dialogs that display times. Progress counts include direct, unarchived children other than decisions. A closed child counts as done regardless of disposition. Filters, paging and collapsed branches leave the totals unchanged.

Press `1` through `6` for the numbered workspace views or `p` for All projects. Press `/` for Search and use the arrows and Enter to open a result in a new tab. Press `:`, Ctrl-K or Cmd-K to filter commands, projects and active tasks. Use `N` for a new task, `R` to register a project and `?` for help. Esc dismisses the top layer; the browser's Back button or Alt+Left returns to the previous portal view.

In a task drawer, press `a` to see available actions. Use `j` and `k` or the arrows to move through the menu and Enter to choose. Outside the menu use `e` to edit, `s` for status, `c` for a note, `L` for a root log, `n` for a subtask, `l` to link, `u` to unlink, `m` to move and `x` to archive a root. Use `w` for a written decision answer. On an answered decision or archived root, `R` reopens or restores it. With a link focused, `u` requests removal. In filters `x` clears the active filters. With a stored file focused, `s` saves a copy. Editors retain normal typing. Submit a form with Ctrl-S or Cmd-Enter. If an edit conflicts, Ctrl-R loads the saved version and Ctrl-O submits your changes against the latest revision.

### Terminal

Started inside a registered project, the TUI opens that project’s tab on **Needs you**; inside an unregistered ledger root it scopes to that root; elsewhere it opens **Needs you** for all projects. Use `1` through `6` for Needs you, Decisions, Timeline, Tasks, Flows and All projects. Tab and Shift-Tab cycle project scope. In one project, `6` opens Files. Press `p` for all projects, `P` for the picker and `v` and `V` for segments. Use `j` and `k` or arrows to move, `g` and `G` to jump, Enter to inspect, `d` to toggle the details/preview pane and Tab or Shift-Tab inside the inspector. In Tasks, `f` opens the filters, where Tags takes comma-separated tags that must all match; task forms have the same Tags field. Press `f` to toggle timeline logs, `F` for event filters and `i` for details including local and UTC timestamps. Press `N` for a task, `R` to register a project (the picker and All registered list also end with a “Register project…” row), `a` for actions, `e` to edit, `s` for status or to save a stored file, `c` for a note and `L` for a root log. Use `w` and Ctrl-S to record a written answer, or `R` to reopen an answered decision or restore an archived branch. On a task, `l` adds a link directly, `u` removes one, `m` moves the task and `x` archives its branch. Esc or Backspace goes back one layer and `?` shows keys. Writes are disabled while the daemon is unreachable. Press `:` or Ctrl-K to filter commands, projects and active tasks. Press `/` to search. Tab moves between the query and the filters for scope, mode, closed visibility, type, status, field and tag. Space enters a filter and toggles choices inside it, the arrow keys change a value, `x` clears the focused filter and Ctrl-R resets all filters. Esc leaves a filter first. Enter opens a result and Esc restores the query and selection. Run `ori tui PATH` to open a particular project directory. `ori tui PATH` opens the Tasks view of PATH, or of the registered project containing PATH. Choose `--theme terminal`, `--theme light` or `--theme dark`; nonempty `NO_COLOR` uses the terminal palette. The TUI displays local times and labels the time zone. Terminals configured to treat East Asian ambiguous-width characters as wide are unsupported. A task row shows its flow mark after the ID (`◌` no flow, `●` running, `◐` waiting, `◇` paused, `✓` closed) and its status as a coloured word; in tight space the status becomes a glyph in brackets, such as `[◐]`. A running flow spins `◐ ◓ ◑ ◒`, and waiting flows (`◐`), blocked tasks (`■ Blocked`) and paused work (`◇ Paused`) glow on the glyph only, with their words at full colour; set `ORI_ANIMATION=off` for still glyphs. The TUI uses single cells for ○ ◐ ◓ ◑ ◒ ● ◌ ◇ ▌ █ ▾ ▸ · … ← → ↑ ↓ ─ │ ├ └ ▒ ▏ • ■ — “ ” � ░ ‹ › ↵ ✓ ✕. To ask a decision, use `ori task add --type decision`. Use `ori task update` to amend it and `ori task reopen` to reopen it. Manage flows with `ori flow start`, `ori flow pause`, `ori flow await`, `ori flow resume` and `ori flow close`. Store a file with `ori artifact add`, or use the same name and `--if-revision` to add a replacement revision. Use `ori artifact link` to link a file and `ori artifact remove` to remove one. Removal requires `--if-revision` with the current revision, for example `ori artifact remove report.txt --task BCN-T-3 --if-revision 2`.

### Pi

Open [the Ori extension](pi/README.md) with `/ori` in Pi 1.10.0 or click 🧙 on supported editor borders. Ori opens the registered project containing your working directory, or All Projects if none matches. Press `p` to open another project and Tab to switch projects. Stage an answer by number or write one with `w`, then use Ctrl-S to save. When Pi creates a decision through Ori MCP, a verified owner answer can wake the originating session. Use `/ori wake off` to stop new notifications for that session.

The flake exports `ori` (also `default`), `ori-pi` and `ori-api` on Linux and macOS for x86_64 and aarch64. [Use one flake input](pi/README.md#nix) for the daemon and extension.

For your own Node.js plugin, use [ori-api](pi/ori-api/README.md). It packages the generated Baboon clients, loopback transport and change subscriptions independently of Pi. Use the lower-level [`@ori/api`](api/README.md#consumers) package to supply your own transport.

## Baboon services

Use the [generated Rust or TypeScript clients](api/README.md) from the same revision as your daemon. The [Baboon contract](models/current.baboon) stays at version `1.0.0` and changes in place. It exposes the 46 ledger operations with camelCase names, plus `getVersionInfo`, `settings` and `streams`.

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

Use `ori mcp tools` to inspect the running catalog. The CLI and MCP share the project, task, search, artifact and flow operations. For example, `ori task show ORI-T-1` corresponds to `task_show` with `{"project":"/absolute/project","task":"ORI-T-1"}`. For paginated results, pass each non-null `next_cursor` with the original scope and filters, even after an empty page. For a bounded task field or event, call `task_read` using the owning task and its continuation. Stop when `eof` is true and `next_cursor` is null. Offsets and limits count UTF-8 bytes.

MCP requires an explicit `author` on task and flow writes and artifact publication or removal. Project registration, removal and upload staging have no author field. Supply the publishing actor to `artifact_upload_finish`. An agent acting in its own capacity supplies `{"kind":"agent","agent":"reviewer","session":"release-17"}`. Use `{"kind":"owner"}` for an action by the owner. A write returns a compact receipt. Use `task_show` for the full task. [Ledger skill](skills/ori-ledger/SKILL.md) · [Decision skill](skills/ori-decisions/SKILL.md) · [Import skill](skills/ori-import/SKILL.md)

A flow tracks work on a task across sessions. Start with `ori flow start ORI-T-1`. Pause to leave a checkpoint, or use `flow await` with a wait key when the next action depends on a particular reply. A pass records one assigned round of work and its outcome. Its budget tracks rounds used across the owning task and its descendants, with an optional cap and deadline. `flow_status` includes `budget_revision` and the root `budget` with `adopted`, `used`, `cap` and `deadline`. Before adoption, the budget is null and its revision is zero. Adopt once on the root. Retries must use identical terms. Deadlines use UTC `YYYY-MM-DDTHH:MM:SSZ`. For `if_revision`, use the flow revision on state changes and `budget_revision` on budget or pass writes.

`ori flow pass finish` can append `--note TEXT` and set `--next TEXT` (or clear with `--next ''`) in the same transaction. Use `--if-task-revision` for a separate task guard. The receipt includes `task_revision`. Finishing the same pass again with the same outcome does not repeat the edits.

```sh
ori flow start ORI-T-1
ori flow budget adopt ORI-T-1 --used 0
ori flow pass reserve ORI-T-1 --key evidence --assignment "Verify the report"
ori flow pass finish ORI-T-1 --key evidence --outcome "Verified the SHA-256 digest"
ori flow pass assert-idle ORI-T-1
ori flow close ORI-T-1 --outcome "Release verified"
```

## Storage and development

The daemon binds to IPv4 loopback and runs with the local user's permissions. Use `--port` to select another port. The daemon stores its registry and search data under `$XDG_STATE_HOME/ori` or `$HOME/.local/state/ori`. An absolute `ORI_HOME` overrides that directory. Registration creates or opens a v2 project database at `.ori/ledger.db`. Ori upgrades a v1 database in place when it first opens it; back up first, because earlier releases cannot open it afterwards. Ori writes `*` to `.ori/.gitignore` and leaves existing Markdown files untouched. To migrate existing work, convert it to the [static snapshot format](docs/storage.md#import-a-static-project-snapshot), register an empty project and run `ori project import SNAPSHOT`. This CLI-only command documents its input with `--help`. The database and managed files together form a complete backup. [Storage and recovery](docs/storage.md) · [Development and measurements](docs/development.md)
