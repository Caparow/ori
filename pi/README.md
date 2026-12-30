# Ori in Pi

Use `/ori` or Ctrl+Alt+O in the interactive terminal to inspect projects and write as the owner. The [ori extension](ori/index.ts) uses [ori-api](ori-api/README.md) for loopback Baboon RPC. MCP is optional for the interface.

Ori opens inline. Stock Pi shows the 🧙 badge followed by `/ori` in the status line. On hosts with ordered editor borders, click the badge on the lower left border to open or close Ori. From 120 columns, the badge also shows the shortcut: `🧙 3 💬 2 · ⌃⌥O`. Pending decisions change the badge background and highlight only the `💬` count.

`🧙 3 💬 2` means three active top-level tasks and two pending decisions on active branches at any depth. Ori counts only the nearest project root resolved from your working directory, and only if it’s registered. A nearer unregistered ledger hides a registered ancestor. Switching tabs leaves that scope unchanged. Zero counts disappear independently. Neither count appears while offline or after a failed read. `(!)` means a successful status read reported unreadable projects, even if no counts appear. The badge and workbench share one change stream while the interactive session runs.

After 45 seconds without stream activity, for example while the machine sleeps, Ori goes offline and reconnects without a warning. Writes stay disabled until a fresh snapshot arrives. A failed reconnect or a timeout waiting for the snapshot still warns.

## Start

Use Node 24 and Pi 1.10.0. Build the [daemon](../README.md#start) and extension from the same Ori checkout. The v1 wire model changes in place, so a version string alone cannot verify compatibility. Upgrade or roll back both together. [Back up](../docs/storage.md#back-up-and-restore) before opening older projects. A rollback to a daemon that cannot read format 3 also requires a compatible project backup.

From the repository root, start `ori serve` once. In a second terminal run

```sh
npm --prefix pi install --no-package-lock
npm --prefix pi run build
pi -e "$PWD/pi/ori/dist/index.js"
```

Pi connects to `127.0.0.1:7319` by default. For a private port use `ori --port 7431 serve` and `ORI_PORT=7431 pi -e "$PWD/pi/ori/dist/index.js"`. Set `ORI_ANIMATION=off` to show every state in its still form and run no redraw timer. For persistent installation add the absolute extension path to Pi's `settings.json` extensions list.

## Nix

From a checkout, build the extension with `extension=$(nix build .#ori-pi --no-link --print-out-paths)` and launch `pi -e "$extension/dist/index.js"`. The extension bundles the toolkit. Pi supplies the SDK and terminal UI at runtime.

To use Ori from another flake, add this input alongside your existing `nixpkgs` input.

```nix
inputs.ori = {
  url = "github:Caparow/ori";
  inputs.nixpkgs.follows = "nixpkgs";
};
```

Pass `inputs` through Home Manager’s `extraSpecialArgs`. With Pi 1.10.0 configured, add the daemon to your profile and the extension to Pi’s settings.

```nix
{ inputs, pkgs, ... }:
let
  packages = inputs.ori.packages.${pkgs.stdenv.hostPlatform.system};
in {
  home.packages = [ packages.ori ];
  programs.pi.settings.extensions = [ "${packages.ori-pi}/dist/index.js" ];
}
```

Run `ori serve` or use `${packages.ori}/bin/ori` in your service definition with the `serve` argument. The flake keeps a separate nixpkgs pin for Intel macOS. For another plugin, link `${packages.ori-api}` as `node_modules/ori-api` during build and at runtime. Only `ori-pi` registers `/ori`.

For a direct import use `import ./pi/package.nix { inherit pkgs; }`.

## Ponygirls

Start interactive Pi in a registered Ori project with the matching daemon running. The adapters use the working directory, independent of the selected `/ori` tab. None falls back to All Projects.

* **`ori-pony-cuckoo`** adds a read-only `ori` row before the checkpoints in `/cuckoo`. Press Enter to see open decisions at any depth, current top-level tasks and observed flow activity. When the table is empty, look in the introduction. A `stale` label marks cached results. Checkpoint history and comments stay separate.
* **`ori-pony-inbox`** publishes open Ori decisions as questions in `/inbox`, with the decision ID first. Choose with `1`–`9`, optionally edit with `e`, or write an answer with `a`. Press Ctrl+S to save. Ori records the text as an owner answer, even a literal digit. A verified owner answer in Ori also resolves a matching pending question. Use `/ori` for decisions exceeding Inbox limits.
* **`ori-pony-campaign`** adds [`/ori-campaign`](#campaign) to link a coordinator session to one task and record evidence from available native extensions.

When the Inbox tool is active, the adapter tells the agent to ask once. For decisions on an Ori task, use `mcp__ori__task_add` with `type=decision` and the task as parent when available. Use `inbox ask` for other user decisions and `inbox request` for actions only the user can perform.

Inbox sync starts automatically. The first sync imports pending and blocked questions as top-level decisions. It skips previously resolved questions, then tracks new questions even if answered between syncs. Model answers (`A`), operator actions (`OA`) and follow-ups stay in Inbox. Ori offers numbered choices only when Inbox recommends the first option alone. Otherwise the description lists the options and recommendations for a written reply.

Dismissing a question in Inbox leaves the Ori decision open. Sync does not republish the unchanged question. Reopening a question in Inbox leaves any answer already recorded in Ori intact. To request a fresh answer, reopen the decision in Ori. If a new Inbox question reopens before its first sync, an owner answer in Ori can still resolve it.

When the owner edits the title, description or options of a decision imported from Inbox, sync verifies the change and dismisses the open original before publishing the updated question. The original session can receive a dismissal notice. Review the new wording in `/inbox` and answer there. A draft for the original cannot answer the replacement.

Editing only the title or options in `/ori` leaves the imported description unchanged. When `/inbox` shows **Options**, those are the current choices even if the description lists earlier ones.

If you reopen the original before publication, sync holds the replacement until you close the original. If you reopen it later, both questions can appear in Inbox. Only the replacement can answer the revised Ori decision. If sync cannot verify the edit or the answers conflict, compare both records in `/inbox` and `/ori` before answering again.

Inbox shares one project across Git worktrees. Sync requires a single Ori registration for the repository, at the worktree root. After changing the Git repository or worktree layout, run `/reload` in each affected Pi session. Sync caches repository identities for other Ori roots while registrations stay unchanged, except for previously skipped roots, which it checks again on ordinary sync. Outside Git, start Pi at the project root.

Each Pi session syncs only its current project. If inspecting another registration reports a filesystem permission denial (`EPERM` or `EACCES`), directly or through Git discovery, Pi checks the current repository’s Git common directory and linked worktree paths, including their subdirectories. Other discovery failures, including a failed Git command, stop sync. When the projects are independent, sync continues and one warning lists newly skipped registrations. Refreshes do not repeat the warning while the same registrations stay inaccessible.

A later Pi status can replace the `[Ori]` notice. To see the paths again, open `/ori` on the working project and press `a` or `F1`, then select **Skipped Inbox projects**. `Bksp` returns to Actions. The list stays in memory for that session and project. While the pane is open, Inbox rechecks denied paths and updates the list on successful sync. A stale list describes the last successful sync, not current access.

This check supports non-Git projects, main checkouts with their own `.git` directory and verified bare repositories. A root without `.git` but with both `objects/` and `refs/` must pass the bare repository check, even if `HEAD` is missing. Each linked worktree must point back to its metadata and its `commondir` must resolve to the same Git common directory. Conflicts, unreadable or incomplete worktree metadata, and uncertain main checkouts pause that session before it opens Inbox storage. Check the reported path and run `/reload` after restoring access. Git metadata cannot identify arbitrary aliases for inaccessible checkouts.

Sync uses Inbox’s SQLite store or its configured PostgreSQL database (`PI_INBOX_POSTGRES_CONFIG`). Keep `ori-pony-inbox/links.sqlite` in Pi’s agent directory across restarts. It holds link metadata without question or answer text. To stop sync, remove the adapter and restart Pi. `/inbox off` controls Inbox’s own automation.

### Flow activity in Cuckoo

`/cuckoo` shows up to eight active flows. **Partial** means discovery cannot certify a complete project-wide snapshot. The detail for each task uses its own pinned history. An em dash means the available pages or timestamps do not establish a value. A disconnected snapshot is marked stale and its times stop advancing.

Elapsed, waiting and paused times use wall-clock timestamps. **Pass activity** counts the time with at least one local reservation open. Overlaps count once, including open passes up to observation time. A pass may span a pause or wait; these times are not additive and do not measure CPU or worker execution. Local rounds exclude previously adopted usage; the budget can be shared with other tasks. Review counts use recorded verdicts, not free-form comments.

### Campaign

Use `ori task list` or the `/ori` workbench to find an active top-level task in the working project. In the interactive coordinator, replace the example ID with that task’s public ID. Decisions and subtasks cannot serve as the campaign task.

| Command | Effect |
| --- | --- |
| `/ori-campaign ORI-T-1` | Link this session to the task and associate the current Pi goal, if present. Pass accounting stays manual. |
| `/ori-campaign ORI-T-1 --passes` | Opt this link into automatic pass accounting for coordinator dispatches. |
| `/ori-campaign` | Check the full project path, task, flow, goal and retryable or held writes by project and task. While linked, check which sources are available and whether `verify_review` has a receipt. |
| `/ori-campaign --revision REV --authors 2,3` | Check whether an earlier reviewer can review `REV` again. Supply all current author IDs, including test and fix authors. |
| `/ori-campaign off` | Stop collection and submission. Hold pending writes for their original task. Already submitted writes may have committed. |
| `/ori-campaign retry` | Retry pending writes for the selected task, including unconfirmed submissions. |

Use `--passes` only in a saved session with the native runs source and an active root task with a running flow, a verifiable flow start and an adopted budget. Linking never starts the flow or allocates a budget. The adapter reserves before dispatch. One assistant message that starts one or more assignments counts as one round, including nested work. Do not reserve or finish that same round manually. A review vote is not a terminal outcome or approval.

If reservation cannot be confirmed, dispatch is held. Check `/ori-campaign` before continuing. `retry` submits eligible queued writes with their original keys; it does not launch workers. Incomplete coverage, a changed task or flow, and unverifiable requests require reconciliation in Ori. Check open passes and recorded outcomes before taking action. A new flow needs a new opt-in. If the start cannot be verified, use manual accounting. Automatic writes use Compact UEBA and never retry as unguarded JSON.

Even without a campaign link, guidance in a registered project directs the coordinator to use Ori for project work and outcomes. Cuckoo tracks session objectives. Check assignments and reuse existing tasks. When authorized, create a task if needed and record the outcome in Ori. Pure Q&A needs no task. Linking remains explicit.

After selection, prompts include the task, available flow checkpoint, next step or wait condition and open passes. Configure [Ori MCP](#answer-notifications) on the same daemon for full recap, history, decisions and logs. Use direct tools or discover deferred tools with `tool_search`. Give workers explicit briefs under the same parent task. Workers receive no campaign hooks.

Pi can defer saving a new session until conversation starts. An unsaved link cannot survive restart. When resuming or navigating the session tree, check status before dispatch. A fork needs its own explicit link. To continue in a different session, select the same task and check its latest goal evidence and current flow checkpoint. The link grants no budget or permission to dispatch work.

The adapter appends guarded task logs through `ori-api`. Only `--passes` reserves or finishes passes. The adapter never claims or creates tasks, changes flow state, changes verdicts or dispatches work. Each native source is optional for evidence-only links.

To request a reviewer suggestion, record an [assignment in supplemental evidence](ori-api/README.md#supplemental-evidence-across-revisions) on the campaign root. Set the reviewed task’s working revision to the current candidate. Ask the coordinator to refresh the original reader’s status with `read_agent` or the full `list_agents` result, then use `--revision` with `--authors`. The IDs are the coordinator’s short agent IDs. A suggestion is not a dispatch or approval. If history, authorship or availability cannot be verified, the campaign offers a handoff instead. Gate decisions are historical only. A busy project can invalidate a partially read history; retry status when the ledger is quiet.

* **Runs and gates.** `ponygirls-subagents:runs-v1` supplies committed assignments, follow-ups, checks, reviews, repairs and outcomes. A review vote does not establish the terminal outcome. Individual approval reruns lack separate receipts. Collection starts at selection. Late evidence for a proven run stays with its original task after a switch. Turning collection off interrupts coverage. Re-enabling skips the disabled interval.
* **Goals.** `ponygirls-codex-goals:state-v1` supplies committed goal changes. Logs include the objective text and status with the existing flow and checkpoint when available. After interruption the latest snapshot may omit intermediate edits. Switching tasks with a linked live goal leaves the original link intact. To move the goal deliberately, use `/ori-campaign off` before selecting the other task.
* **Verification.** `ponygirls-verify-review` supplies historical `verify_review` receipts for a specific revision, including matching follow-ups in the same agent run. If steering interrupts a follow-up, only a matching retry that returns a receipt can confirm the result. Set `plan.worktree` to the registered project root. It defaults to Pi’s working directory and relative paths resolve there. The adapter trusts installed extensions and uses structured results. It runs no extra commands. Edits, shell activity, concurrent writers, newer revisions or lost observation can make the receipt stale. Verify again before relying on the current checkout.

Goal objectives and bounded reviewer findings can contain sensitive text. They enter the project log. Raw check output and transcripts stay out of the log. Keep `ori-pony-campaign/delivery.sqlite` private in Pi’s agent directory. It stores pending evidence, request arguments, associations and cursors.

After a lost reply or restart, use the original profile, Pi session, daemon and project. Select the original task (include `--passes` for pass writes to the same verified flow) and run `/ori-campaign retry`. The adapter reuses the original request key and arguments for unconfirmed writes. A deferred evidence delivery holds later evidence for that task until retry. A pass held for reconciliation does not block independent evidence deliveries. While a stale warning is queued locally, `/ori-campaign` and the coordinator prompt identify the affected revision even after you switch away and reselect the task. Reselecting alone leaves the writes queued.

A confirmed change in project or task identity stops collection. Inspect the current task with `ori task list` or `/ori` and select it explicitly. Evidence for the old task stays held even if a new task reuses the ID.

### Installation

Use Node 24 and a matching Pi and [Ponygirls](https://github.com/Caparow/ponygirls) build. The standalone campaign adapter targets stock Pi 1.10.0. For all campaign sources, use patched Pi 1.11.0 with the three native extensions and interfaces listed above. Inbox must provide `ponygirls-inbox:questions:v1` and Cuckoo must request `ponygirls-cuckoo:project:v1` for their respective adapters.

Replacing an imported Inbox question requires `askIfUnchanged` on the v1 questions interface. Older versions still sync ordinary questions and answers. They leave the original untouched and hold its replacement. Update `ponygirls-inbox` to a matching build and restart Pi to resume.

If Ponygirls supplies the extension list, add this Home Manager module alongside the [Nix setup](#nix). All switches default to false. Enable only the adapters you want. Inbox and Cuckoo each require exactly one matching native extension in the list. Campaign can run alone.

```nix
{ inputs, lib, pkgs, ... }:
{
  options.programs.pi.settings = lib.mkOption {
    apply = settings: settings // {
      extensions = inputs.ori.lib.ponyExtensions {
        system = pkgs.stdenv.hostPlatform.system;
        inherit (settings) extensions;
        inbox = true;
        cuckoo = true;
        campaign = true;
      };
    };
  };
}
```

The helper appends the selected adapters once and preserves the native extensions and their order. It rejects a selected adapter entry already in the list. To build campaign separately, run `nix build .#ori-pony-campaign` and load `result/dist/index.js`.

For a [local build](#start), use absolute paths in Pi’s user settings or pass each with `-e`.

* Load `ponygirls-inbox/index.ts` and `pi/ori-pony-inbox/dist/index.js`.
* Load `ponygirls-cuckoo/index.ts` and `pi/ori-pony-cuckoo/dist/index.js`.
* Load `pi/ori-pony-campaign/dist/index.js` with any of `ponygirls-subagents/index.ts`, `ponygirls-codex-goals/index.ts` and `ponygirls-verify-review/index.ts`. To try the adapter alone, run `pi -e "$PWD/pi/ori-pony-campaign/dist/index.js"` from the Ori checkout.

## Navigate

All Projects is the first tab. If your working directory matches a registered project, Ori pins that project beside it and opens Needs you there. Otherwise Ori opens All Projects. Additional tabs stay available for the Pi session. Reopen Ori to pin a working project that was registered or registered again while the pane was open. A project removed from Ori loses its tab when the workbench next reads its lists; if its page or editor is open, Ori says so, and a modified draft is kept for the session. Each project shows the shortest path suffix that no other registered project shares, for example `x/beacon` and `y/beacon`. Check the full path in detail or when staging a choice.

| Key | Action |
| --- | --- |
| Esc | Close Ori and return to the Pi prompt |
| F4 | Maximize or restore the panel without losing your place |
| ? | Show the key list |
| a or F1 | Open Actions. Use ↑ ↓ and Enter to run an action |
| Bksp | Go back from detail, a choice or a review, or retrace view and project switches |
| F2 or Ctrl+G | Leave a form, filter sheet, search input, picker or command palette |
| Tab / Shift+Tab | Cycle task tabs in expanded task detail. Elsewhere while browsing or reading, cycle project tabs. In forms, move to the next or previous field. A project tab shows `(n)`, its open decisions, blocked tasks and waiting flows together, or `(!)` when the project cannot be read. Zero shows nothing |
| : or Ctrl+K | Open the command palette. Type to filter views, Search, New task, Register project, projects and active tasks. Use ↑ ↓ and Enter to run an entry |
| p or P | Open Projects. The last row is Register project… |
| W | Close the active extra tab. All Projects and the working project stay pinned |
| R | Register a project in Projects or when an online read finds no registered projects. On an answered decision or archived branch, reopen or restore it |
| 1–6 | Open Needs you, Decisions, Timeline, Tasks, Flows or Files. In All Projects the last three tabs read All tasks, All flows and All projects |
| 1–9 | Press Enter to expand an open decision, then choose an option with its number |
| w | Write a decision answer |
| e | Edit fields or edit a chosen option as a written answer |
| N / n | Create a task or add a subtask |
| c | Add a note |
| l / u | Add or remove a link |
| m / x | Move a task or archive its branch |
| o | Open the owning task or the root of a shared budget, including from a Flows row |
| s | Change task status or save a copy of a stored file |
| ← → | In lists, ← goes back and → opens the selected row. In the task tree, ← folds a branch, then goes to the parent, then goes back, and → unfolds a branch, then goes to its first child, then opens the row. In the picker, actions menu or expanded detail, ← goes back and → runs the selected entry or opens the related task. A direction with nothing to do does nothing, and → never confirms a write |
| v / V | Cycle the next or previous segment of Tasks, Decisions or Flows |
| f / X | Open the filter sheet or clear the view’s filters |
| L | Toggle logs in Timeline or append a log entry on a root task |
| x or Del | Clear a multi-value Search filter (Type, Status or Field) |
| Ctrl+R | Reset the filter sheet or adopt the latest revision of a record |
| Ctrl+S | Apply filters, review a change or confirm it |
| Space | Toggle a filter value |
| Enter / Shift+Enter / Alt+Enter / Ctrl+J | Insert a new line in a multiline field |
| Ctrl+U | Delete text back to the start of the line |
| ! | Review a write whose result is unknown |
| ↑ ↓ or k j | Select a row or scroll expanded detail |
| Home / End or g / G | Jump to the first or last loaded row, or the start or end of detail |
| Enter | Expand the selected row, open a reference or load a page from Load more. In an expanded record with no focused section, link or task to open, return to the list |
| PgUp / PgDn | Move ten rows in a list or scroll the expanded reader |
| d | Hide/show details while browsing; when a write reply was lost, abandon the retry |
| / | Open Search, then Enter to run the query. Search is a page, not a numbered view. Filters set mode, closed and archived tasks, type, status, field and tags |
| ] | Load the next page and keep the current record selected. On **Load more**, `]` acts like `Enter`. In a text field, `]` types a bracket |
| } / { | Focus the next or previous reference, file, log entry or Load more row in the expanded reader. In task detail, stay within the active tab |
| r | Refresh the view |

If you close Ori with Esc, it keeps your Search and Filters drafts for the session. Search remembers the query for each project scope. The filter sheet remembers unapplied changes for each scope and view. Reopen Ori and press `/` or `f` to restore the draft. Leaving Search or Filters with F2 or Ctrl+G discards that draft. Running Search with Enter clears only the interrupted draft. On the results page, `/` reopens Search with the current query and the cursor at the end. Applying filters with Ctrl+S, clearing them with `X` or toggling Timeline logs with `L` clears the saved filter draft.

In the picker, select a registered project and press Enter to open its tab or focus an existing one. The last row, Register project…, registers a directory (see Projects, files and moves).

When the host supports mouse input, click tabs, rows, actions, options and shortcut labels. A press acts when the button is released on the same control, and each control also takes the free cell beside its text and the border or rule next to its bar. Click a selected row to open it, and click `▾` or `▸` before a task to fold or unfold its branch. In the details, click the path or the Parent line to open the parent, and an option of an open or answered decision to open the decision. Click `+N` to open Projects, a view segment to select it, `v/V` to advance, or `d hide details` / `d show details` to toggle the reader. Use the wheel over the list to change selection or over the reader to scroll. Click the F4 button to resize. Stock Pi supports mouse controls in fullscreen terminal mode. On hosts that support mouse input in regular mode, enable `regularMouse` to use it there.

If the pane asks for more space, press F4 or resize the terminal. Esc always closes Ori when the panel has focus.

From 100 columns the details stand beside the list and take a third of the width, from 38 to 60 columns, in every view. Below 100 columns they stand under the list and take the rows they need, up to a third of the height and more where the list leaves rows free; when there are fewer than five rows for both, only the list shows, and PgUp and PgDn move the selection. `d` hides details for a full-width list. The numbered `1`–`6` view tabs leave room for right-aligned segments.

In the browse list, each row takes one line at every width except files, which take two.

* A task row reads from left to right: branch guides, a disclosure (`▾` unfolded, `▸` folded, `·` no subtasks), the ID, the flow mark (`◌` no flow, `●` Running, `◐` Waiting, `◇` Paused, `✓` Closed), the title, the severity, what it blocks, `[done/total]` over its direct work items, and the status. A list under 90 columns leaves out what the task blocks, under 60 the severity, and under 50 the status becomes its glyph in brackets (`[○]`, `[◐]`, `[■]`, `[◇]`, `[✓]`, `[✕]`). All Projects shows each project's tasks together under a heading with their number; a narrow heading leaves out the segment, then the number, before it shortens the project name.
* A project's tree starts with its closed and archived branches folded; All Projects starts unfolded. A fold lasts for the Pi session, also when the list is read again. A filtered tree is always shown in full.
* A decision row reads `?` or `✓`, the ID, the question and `Open` or `Answered`, all in the colour of its state; the word goes in a list under 50 columns. Decisions stand under a heading with their number for each project.
* In Needs you the ID and the title take the colour of their section. A question leads with `?` and a waiting task with `◐`; on the right stand the severity of blocked work, the assignee of work in progress or `unassigned`, the age of a question in a project tab, and the project in All Projects. A waiting task reads `◐ Waiting · await: <key>`, with its own budget. Short of room the title shortens to 24 cells, the budget goes, then `◐ Waiting`, which the first glyph also shows; then the project, the key and the title shorten, and the project goes last, when 5 cells of the key are left.
* A flow row reads the glyph of its state, the ID, the title, the key it waits for, the project in All Projects, the state (`● Running`, `◐ Waiting`, `◇ Paused`, `✓ Closed`) and the budget: `3/8r`, `3r` without a cap, `→<ID>` for the task whose budget it shares, or `—` for none. A cap of 0 is a cap and reads `2/0r`. Short of room the title shortens to 24 cells and the key to 12, then the title to 12; then the state goes, the key shortens to 5 cells, the project goes, and then the budget.
* A search result reads the ID, the flow mark, the title, the project in All Projects and the status; a file reads `<owner> · <name>`.
* A project row reads `[KEY]`, the name, the path and `2 open · 1 dec · 3 flows`. The flows are those not closed; all counts come with the list. Short of room the path goes first, then the name shortens to 20 cells, then the flows go, then the decisions; the open count goes last, in a pane of about 24 columns. A project that cannot be read ends with `! Unreadable`, or `!` when the words do not fit.
* A file row reads the name, then the owning task or "Project", `stored` or `linked`, the revision, the age and the size; its second line holds the author and the hash or the link address. When the name has fewer than 12 cells the facts move to the second line.
* A Timeline row reads local `HH:MM`, the actor ("You" for the owner), what they did, the record and its title. A change of status shows both states with their glyphs and shortens to `[◐] → [■]`. A link names both tasks, for example "linked BCN-T-1 blocks BCN-T-2". File events read "stored <name> on <task>", "replaced", "linked" or "removed … from", and a project file says "on Project". The right column holds the project in All Projects and the kind of the event in a project tab from 60 columns. Events stand under a heading for each local date; the Timeline header names the time zone, and the filter groups are Status, Notes, Logs, Decisions, Files, Flows and Lifecycle.

While you browse, the details of a task or decision open with `── PREVIEW · <ID> ──`, the title and the facts of the record in one order: status and kind, project, path, who asked, assignee, tags, whether a decision is needed, severity, blocking, reason, description, next step, progress, flow, wait key and open decisions. An archived branch says so after its status. Decision previews list the first three options, or five in a pane of more than 36 rows. Answered decisions also show the answer, who gave it and the reason. A choice is marked when its option appears in the preview. What the facts leave out follows below a line. Under the list one fact comes first, the first of these that the record has: how to retry an unreadable project, the options of an open decision, the reason, the wait key, the budget, the open passes, the number of revisions, the next step, the path of a subtask, the status. A flow opens with `── FLOW · <ID> ──`: state, budget with a meter when it has a cap above 0, deadline, open passes, wait key, checkpoint, next step, outcome and project. A long file or project name is cut inside its heading. A file opens with `── FILE · <name> ──`: storage, revision, versions, size, task and the source of a linked file. A project opens with `── PROJECT · <name> ──`: open root tasks, decisions, blocked tasks, flows and path, or the error and how to retry. A search result opens with the heading of its record, then the status, or the owning task of a file, and the project, with the match below the line. An event opens with `── EVENT · <ID> ──`, its sentence, project and kind. A description reads as its source text with line breaks as spaces; the full reader renders it. Enter opens the full reader.

Running spins (`◐ ◓ ◑ ◒`), and Waiting, Blocked and Paused glow in their colour; a still form shows when animation is off. Needs you lists Decisions, Blocked, Waiting on a reply and In progress under headings, each task once under the first that applies, and says "Nothing needs you right now" when the first three are empty. Flow segments show their counts and flows are ordered waiting, running, paused, closed. Files show `r12`, sizes in B, KB and MB, and a short `sha256:` in lists with the full hash in detail. In a file row the hash or address is cut with an ellipsis before the author. An expanded task opens on Work. Tab and Shift+Tab cycle through Work, Decisions, Files, Log (top-level tasks only), Flow (when present) and Timeline. Each tab remembers its position. Decisions and Files include descendants. Use ↑ and ↓ to select a file or log entry. If an entry is clipped in the direction you move, it scrolls before the selection moves. When you page or use the wheel, the selection stays on a visible log entry or file name when possible. Enter or → opens the selected file. Log pins are plain text. To switch projects from a task, click a project tab or press p. Resetting search filters keeps the mode.

Timeline, Flows, Search and Files are read-only. In Search, select a file to preview the match. Enter opens it in the Files reader, where `s` saves a copy of a stored file. Bksp returns to the match. Open a related task to see its current title and status. File detail shows the current location and the available revision history. Opening files from a row does not select that project for creation. Check partial coverage and unavailable-project notices before relying on a result.

In **Work**, a link shows the other task’s ID and its relation to this task, then up to two lines of its title. Press `}` or `{` to cycle references and `Enter` or `→` to open the selected task. Notes show the author and age above the full text. Use `↑` and `↓` to scroll through them.

In the reader, `▌` marks every visible line of the selected entry, including a wrapped title, a note selected after paging or the details of a file revision. If you scroll past the heading, the remaining lines stay highlighted.

The position `3/25+` means row 3 of 25 loaded, with another page available. Move to **Load more** and press `Enter` or click it once to select the first added row. Press `]` on a record to load a page and keep that record selected. On **Load more**, `]` acts like `Enter`. Moving or scrolling alone never loads a page. If a read fails, the rows stay visible and the same controls retry it.

Lists load 50 rows at a time, including each open task branch, palette tasks and picker choices. Timeline and Search load 25, file revisions 20, each reader section 16 and each Needs you section 10. Projects stays whole. In All Projects, Tasks and Decisions follow open tabs first and then the remaining registered projects.

In Timeline, press Enter to read the full event, including any truncated text and technical details. Bksp returns to the preview.

Choose **Filters** in the actions menu to show event groups (Status, Notes, Decisions, Files, Flows, Lifecycle, Logs; Logs start off), one task ID in a project tab, and a period. In All Projects, choose a project after the period fields to reveal Task ID. Applying the filters opens that project. Enter local dates as YYYY-MM-DD or YYYY-MM-DD HH:MM; the end is exclusive. **Clear filters** restores the default. The sheet applies with Ctrl+S and F2 or Ctrl+G leaves it; Bksp edits the text fields.

In Search, **Filters** sets Mode (Best match, Exact text, Pattern, Similar meaning), Closed (closed tasks shown by default; Closed hidden hides closed and archived branches; Archived shown adds archived ones), Type, Status, Field and Tags. Type, Status and Field each take several values: ← → move over the values, Space toggles the one shown, Del or `x` clears the field, and the line `Chosen:` lists the choice or Any. Tags takes comma-separated tags, and a result carries all of them. Hiding closed tasks removes Closed from the status choice, and choosing the status Closed while they are hidden shows them. Ctrl+R in the sheet resets Closed, Type, Status, Field and Tags and keeps the mode. The header names the closed state (`closed shown`, `closed hidden`, `archived shown`) and the number of matches, with `+` while more pages remain. Results sit under "Tasks & decisions (n)" and "Stored & linked files (n)"; a task appears once however many fields match. Tasks and decisions show their status or Archived. A file shows its owning task or `Project`, then `·` and the file name, with no status. Similar meaning needs semantic search in the daemon; otherwise Ori shows the daemon's fix and does not search.

The newest page updates automatically at the top. If more changes arrive during a background refresh or while you read older events or expanded detail, **New activity** appears. Press `r` to return to the newest page. When a cursor expires, Ori reads the loaded pages again from the start and includes the requested page.

## Change a record

For bulk edits, file renames or permanent deletion, use [Select in the web portal or the cleanup commands](../README.md#edit-and-clean-up-a-project). The portal asks for approval before deleting. In Pi, `x` archives a task branch and `R` restores it.

* In Tasks, `v` and `V` cycle Open, All and Archived. In a project tab, use `N` to create a root task. From All Projects, choose a project with `p` first. Select an active task and use `n` for a child, `e` to edit, `c` for a note, `s` for status, `l` to link, `u` to remove a link, `x` to archive the branch and `L` to append a root log entry. New task and New child let you choose type and status and add comma-separated tags. In the menu, New decision takes a question, options, description and tags. Enter one option per line or leave options empty for a written response. The edit form covers title, description, next step, assignee, tags, acceptance, finding severity, evidence and blocking, PR URL, position and working revision.
* The Actions menu (`a` or F1) lists every action that applies, including those the footer does not name. On a top-level task: Archive branch (`x`), Append root log (`L`). On any editable task: Link to another task (`l`), and Remove a link… (`u`) when the task has links. On an archived top-level task: Restore branch (`R`). Project files and Task files are menu entries. In Tasks the menu also has Filters, a sheet for type, status, flow state, tags (all must match) and top-level only (Ctrl+S applies it, F2 or Ctrl+G leaves it), and Clear filters; Timeline and Search have their own Filters sheet. Archived descendants show "Read only"; open the top-level task to restore the branch. Links read as Blocks, Blocked by, Duplicates, Duplicated by or Relates to. For a Blocked by or Duplicated by link, enter the one source task ID.
* In Decisions, `v` and `V` cycle Open, Answered and All. In Flows, they cycle Active, Waiting, Running, Paused, Closed and All. From a list, Enter opens the decision first; then press `1`–`9` or click an option to choose it. Press Ctrl+S to review the choice and again to record it. Use `e` on a staged choice to edit its text as a written answer. Use `w` for a written reply, including literal digits. Edited choices and written replies keep separate drafts. Use `R` to reopen an eligible answered decision.
* In forms, Tab and Shift+Tab move between fields. Use arrows for type, status, severity, blocking, disposition, relation and link. Reasons are optional for status changes and reopened decisions. In a multiline field, ↑ and ↓ move between visual lines without leaving the field. Enter, Shift+Enter, Alt+Enter or Ctrl+J inserts a new line. On single-line and choice fields, Enter advances to the next field and does nothing on the last. Enter never submits a form. Ctrl+S shows the review, then Ctrl+S confirms. Bksp returns from review to editing. F2 or Ctrl+G leaves the editor. Ori keeps modified write drafts for the session whether you leave with F2, Ctrl+G or Esc.
* If the record changes, compare your draft with the refreshed preview. Ctrl+R adopts the latest revision when eligible. Review again. A reordered decision drops its staged choice. Closed branches cannot accept answers.
* If a reply is lost or you close during a save, check the record and timeline, then press `!` in any view to review the request. Once writes are available, Ctrl+S retries the identical payload and request key. To abandon the retry, even offline, press `d` then Ctrl+S. This sends no request and cannot undo an earlier save. Typed drafts remain available. A new submission uses a new key and can duplicate a change that already succeeded.
* Transient read failures retry up to four times. Writes require confirmation and stay disabled while offline or awaiting fresh data.

## Answer notifications

To receive notices, add the `ori` server to Pi’s `~/.pi/agent/mcp.json` or a trusted project’s `.pi/mcp.json`. Merge the entry with existing servers.

```json
{"mcpServers":{"ori":{"type":"http","url":"http://127.0.0.1:7319/mcp","exposure":"deferred"}}}
```

With `deferred` exposure Pi discovers Ori tools through `tool_search`. Keep the MCP URL on the same daemon as the extension. If you use `ORI_PORT=7431`, set the URL to `http://127.0.0.1:7431/mcp`. Run `/reload` in Pi after editing the file and check the connection with `/mcp`.

Pi supplies the current session ID in its decision guidance. The extension watches successful local `mcp__ori__task_add` decisions whose stored agent and session match the call and this session. It does not claim decisions created through manual actions, unrelated sessions or forks.

A verified owner answer can wake an idle session or continue a successful turn. The notice names the decision and asks for a fresh read. It omits answer text. Waking can cause a model request. Closing the pane leaves watches active. The extension adds no model tools and makes no flow transitions.

If another extension has already requested a continuation with a custom message, Ori waits for the next ordinary turn. This keeps decision reads separate from Cuckoo checkpoints.

The patched Pi 1.10.0 and 1.11.0 builds use `enqueueMessage`. If Pi is preparing your prompt, for example expanding inline Bash, the notice can join that prompt without starting a competing turn. Stock npm Pi 1.10.0 uses `sendMessage` for idle wakes, including `/ori wake retry`. It reports idle during prompt preparation, so a wake can start first and Pi may reject your prompt. Resubmit it once Pi is idle.

* `/ori wake off` stops new submissions for this session. Already submitted messages may still arrive.
* `/ori wake on` checks for missed answers, including after an abort or error. Automatic wakes resume for answers recorded after the millisecond when the run ended. Reopening alone sends nothing. A new owner answer is a new event.
* Unconfirmed wake attempts are never retried automatically. Use `/ori wake retry` while idle and confirm only if a duplicate notice is acceptable.

Delivery is best effort. A journaled notice records submission to the conversation, without proving the model acted. During final settlement Pi can commit a staged notice before reporting a late abort. The notice can remain in the journal without a model response. A crash can lose pending messages. Clearing the queue on patched Pi keeps accepted notices. Sessions without a saved file cannot recover after restart.

If another extension replaces Pi’s entire system prompt after Ori runs, retain Ori’s guidance in the replacement or supply the session ID manually.

## Verification

Set `ORI_BIN` to an absolute path to the matching executable. Tests require Git on PATH with `git worktree add --orphan` support. They use private daemons, isolated sessions and scripted model responses.

```sh
export ORI_BIN="$PWD/result/bin/ori"
npm --prefix pi test
node --test pi/ori/tests/ui-terminal.mjs
```

For the optional Ponygirls checks, keep `ORI_BIN` set and supply the packaged extension tree with both interfaces and the matching Pi SDK containing `dist/index.js`. Run from the repository root after building the Pi workspace, with Git on PATH.

```sh
PONYGIRLS_EXTENSIONS=/absolute/path/to/pi-extensions \
PONY_PI_ROOT=/absolute/path/to/pi-monorepo \
node --test pi/tests/ponygirls.mjs
```

For the campaign integration check, keep `ORI_BIN` set and supply the packaged patched Pi 1.11.0 SDK, native extensions and built adapter as absolute paths.

```sh
PI_SDK_ROOT=/absolute/path/to/pi-monorepo \
PI_PONY_EXTENSIONS=/absolute/path/to/pi-extensions \
ORI_PONY_CAMPAIGN="$PWD/pi/ori-pony-campaign/dist/index.js" \
node --test pi/tests/campaign.mjs
```

With the same campaign environment, `node --test pi/tests/pony-terminal.mjs` exercises all three companions in private terminals at 60 and 140 columns. Set `TUI_TMUX` to a private-socket-capable tmux executable. To check refusal of guarded writes by a pre-guard daemon, set `ORI_LEGACY_BIN` to that older executable and run `node --test pi/ori-pony-campaign/tests/guard-legacy.mjs`.

The workbench terminal check uses `tmux` and stock Pi. Set `TUI_TMUX` to select a different tmux executable. It runs fullscreen without MCP and regular mode with Ori MCP. Set `ORI_TEST_CAPTURES` to a directory for text and ANSI snapshots. Set `ORI_PI_EXTENSION` to the absolute packaged entry point to exercise a Nix build.

The [host adapter](ori/index.ts) owns session lifecycle and shares a change stream between the pane and watches. The [workbench](ori/ui/index.ts) owns navigation and drafts. [Ledger reads](ori/ui/ledger.ts) project complete fields for the pane and [writes](ori/ui/edit.ts) bind reviewed values to the request key and to the revision of the record shown. Links and unlinks whose source is another task bind only the request key, because Pi has not read that task's revision. [Watch verification](ori/watches.ts) and [delivery](ori/wake.ts) use the session journal independently of the pane.

## Projects, files and moves

* **Register project…** is the last row of the picker (`p`). The path defaults to the working directory, or to the nearest directory above it that already holds a ledger; inside a registered project nothing is prefilled and a note names the project. An optional key is the second field. Ctrl+S shows the review, a second Ctrl+S registers the directory and opens the tab for the path the daemon returns, with the previous page one Bksp away. Nothing is registered before the second Ctrl+S: Esc closes Ori, and F2 or Ctrl+G leaves the form. From the review, Bksp returns to the form first.
* **Save a copy:** open a stored file in Files and press `s`. The path defaults to the file name. Relative paths use Pi’s working directory at review time. The review names the target and says when it replaces an existing file; Ctrl+S confirms. Linked files have no copy to save and offer no `s`. The bytes go to a temporary file beside the target, are checked against the stored SHA-256 and then renamed over the target; a failed or mismatched copy leaves an existing file unchanged and removes the temporary file.
* **Move task** opens with `m`. Type in "Find a parent" to narrow the list by ID or title. Select a task or "(top level)", press Enter to review and Ctrl+S to confirm. A task cannot move under itself or its descendants, and archived branches offer no move.
* **Remove a link** opens with `u`. Select a link, press Enter to review the relation and its other endpoint, then Ctrl+S to confirm.
* **Command palette** opens with `:` or Ctrl+K and lists the views, Search, New task, Register project, every registered project and active tasks with their projects. The palette searches active tasks across all projects. When available, the details entry is labelled `d`. Offline, New task and Register project are unavailable. Type to filter: an entry matches when it contains every word you type, in any order, and the words of a task may come from its ID, its title or its project label. Press Enter to run the selected entry. When two or more projects cannot be read, open the unavailable projects row to see each reason and fix. Press `r` there to retry the search.
* **Badge:** the first number counts open top-level tasks, including blocked tasks and tasks with waiting flows, but not decisions, subtasks or archived tasks. `💬 2` means two pending decisions. Tight borders keep the decision count when both numbers won’t fit.
* **Tab counts:** a project tab and the Needs you tab read `name (n)`, where n counts open decisions, blocked tasks and waiting flows. The Decisions tab counts open decisions. The two view tabs count the current scope, which in All Projects is the total; the All Projects tab itself has no count. Zero is left out. An unreadable project's tab reads `(!)` and the view tabs show no count while it is the scope. The Open segment of Decisions leaves out questions under a closed or archived branch; All lists them.
* **Failed reads:** a list read that fails keeps the failure on the page in place of the calm or empty text, in every view. When the daemon reports the project as unreadable (`project_unavailable`, `unregistered_project`) the page reads "<project> could not be read", the reason and `r retry` on three separate parts (long paths in the reason wrap at `/`), and the tab reads `(!)`. Any other error reads "<view> could not be loaded" with the reason and `r retry` the same way, without `(!)`. A refused search shows its refusal only.
* **Project files:** the Files view of a project lists the files of the project and of its tasks; the row names the owning task or "Project".
* **Search:** a search without a match names the controls that could widen it. Choosing Closed in the Status filter switches the closed state to shown at once and the sheet says so. With a choice staged in an open decision, `w` opens the written answer. Event details list the UTC time and the revision.
* **Save a copy errors:** a local failure (permissions, checksum mismatch) shows its text and leaves writes enabled; only daemon write failures are "Delivery uncertain". Where hard links are unsupported the copy is created exclusively instead. Replacing a symbolic link writes through to its target and keeps the target's mode.
* **Lists:** a project label takes up to a quarter of the row, or more where two projects share a key and would read the same; a longer one shortens its leading path before the project key; the project picker lists project labels and the reader shows the full path; a label that ends in the same project key as another project's label stays whole and never shrinks to the key; a linked file has no size, so its row shows `—` there.
* **Wording as in the web and the TUI:** a status change to a rejected task reads "to Rejected"; timeline day headings read Today, Yesterday, then the weekday and date; a flow budget counts finished rounds ("3 of 8 rounds used", plus ", 1 in progress" only while a round is open) and shows the deadline as a local date and time; a partial search names a project only when it could not be searched, adds "Indexing incomplete" and counts unread sources as "Unavailable sources: N"; the first option of an open decision is marked Recommended, and the chosen option of an answered decision is marked chosen when shown (a written answer marks none).
