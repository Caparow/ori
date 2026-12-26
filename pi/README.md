# Ori in Pi

Use `/ori` in the interactive terminal to inspect projects and write as the owner. The [ori extension](ori/index.ts) uses [ori-api](ori-api/README.md) for loopback Baboon RPC. MCP is optional for the interface. Only the extension registers a Pi command.

Ori opens inline. Stock Pi shows 🧙 and `/ori` in the status line. On hosts with ordered editor borders, click 🧙 on the lower left border to open or close Ori. The number counts open decisions and waiting flows in the deepest registered project containing your working directory, or across all projects if none matches. Switching tabs leaves that scope unchanged. The count disappears at zero, when totals are incomplete or offline, or when space runs out. The badge and workbench share one change stream while the interactive session runs.

## Start

Use Node 24 and Pi 1.10.0. Build the [daemon](../README.md#start) and extension from the same Ori checkout. The v1 wire model changes in place, so a version string alone cannot verify compatibility. Upgrade or roll back both together.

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

## Navigate

All Projects is the first tab. If your working directory matches a registered project, Ori pins that project beside it and opens Needs you there. Otherwise Ori opens All Projects. Additional tabs stay available for the Pi session. Reopen Ori to pin a working project that was registered or registered again while the pane was open. A project removed from Ori loses its tab when the workbench next reads its lists; if its page or editor is open, Ori says so, and a modified draft is kept for the session. Each project shows the shortest path suffix that no other registered project shares, for example `x/beacon` and `y/beacon`. Check the full path in detail or when staging a choice.

The shortcut labels use ⎋ for Esc, ↵ for Enter, ⌫ for Backspace, ⇥ for Tab, ⇧ for Shift, ⌃ for Ctrl and ⇞ ⇟ for Page Up and Page Down.

| Key | Action |
| --- | --- |
| Esc | Close the workbench from any view and return to the Pi prompt |
| F4 | Maximize or restore the panel without losing your place |
| F1 or ? | Open actions while browsing. Use ↑ ↓ and Enter to run one |
| Backspace | Go back from detail, a picker, a choice or a review, or return across view and project switches |
| F2 | Leave a form or search input |
| Tab / Shift+Tab | Cycle project tabs while browsing, in Projects or in expanded detail. A project tab shows `(n)`, its open decisions, blocked tasks and waiting flows together, or `(!)` when the project cannot be read; zero shows nothing |
| : | Open the command palette: the views, Search, New task, Register project, every project and the active tasks. Type to filter, ↑ ↓ and Enter to run, F2 or Esc to leave |
| s | In the reader of a stored file, save a copy to a local path |
| p / Shift+P | Open the project picker, whose last row is Register project…, or close the active extra tab. All Projects and the working project stay pinned |
| 1–6 | Open a view: Needs you, Decisions, Timeline, Tasks, Flows and a sixth that is Files in a project tab or All projects otherwise. In All Projects the Tasks and Flows tabs read All tasks and All flows. In the reader of an open decision, `1`–`9` choose an option instead |
| ← → | In lists, ← goes back and → opens the selected row. In the picker, actions menu or expanded detail, ← goes back and → runs the selected entry or opens the related task. A direction with nothing to do does nothing, and → never confirms a write |
| a | Open the actions menu (same as F1) |
| v / V | Cycle the next or previous segment of Tasks, Decisions or Flows |
| f | Open the filter sheet of the current view |
| ↑ ↓ or k j | Select a row or scroll expanded detail |
| Home / End or g / G | Jump to the first or last loaded row, or the start or end of detail |
| Enter | Expand the selected row or open a related task where offered |
| PgUp / PgDn | Scroll the preview, including while editing, or page the list when details are hidden |
| d | Hide/show details while browsing; when a write reply was lost, abandon the retry |
| / | Open Search, then Enter to run the query. Search is a page, not a numbered view. Filters set mode, closed and archived tasks, type, status, field and tags |
| ] | Load older events in Timeline |
| r | Refresh the view |

In the picker, select a registered project and press Enter to open its tab or focus an existing one. The last row, Register project…, registers a directory (see Projects, files and moves).

When the host supports mouse input, click tabs, rows, actions, options and shortcut labels. Click a selected row to open it. Click `+N` to open Projects, a view segment to select it, `v/V` to advance, or `d hide details` / `d show details` to toggle the reader. Use the wheel over the list to change selection or over the reader to scroll. Click the F4 button to resize. Stock Pi supports mouse controls in fullscreen terminal mode. On hosts that support mouse input in regular mode, enable `regularMouse` to use it there. Hosts with a separate prompt in the maximized view use F6 to switch focus.

If the pane asks for more space, press F4 or resize the terminal. Esc always closes Ori when the panel has focus.

The list takes 50% of the wide split; `d` hides details for a full-width list with single-line rows. Task trees show `│ ` guides. The numbered `1`–`6` view tabs leave room for right-aligned segments.

A task row carries one flow mark between its ID and title (`◌` no flow, `●` Running, `◐` Waiting, `◇` Paused, `✓` Closed) and its status as a coloured word (`Planned`, `In progress`, `Blocked`, `Paused`, `Closed`, `Rejected`); the status shows as its glyph in brackets (`[○]`, `[◐]`, `[■]`, `[◇]`, `[✓]`, `[✕]`) when the word does not fit. The reader's Flow line names the state and the wait key. Decision rows keep `? Open` and `✓ Answered`. Rows about flows keep glyph and word (`● Running`, `◐ Waiting` with `await: <key>`, `◇ Paused`, `✓ Closed`). Running spins (`◐ ◓ ◑ ◒`), and Waiting, Blocked and Paused glow in their colour; a still form shows when animation is off. A parent shows `[done/total]` over its direct work items. Needs you lists Decisions, Blocked, Waiting on a reply and In progress under headings, and says "Nothing needs you right now" when the first three are empty. Flow segments show their counts and flows are ordered waiting, running, paused, closed. Timeline rows read local `HH:MM`, the actor ("You" for the owner) and a sentence, then the task title, under a heading per local date; file events read "stored <name> on <task>", "replaced", "linked" or "removed … from", and a project file says "on the project"; the Timeline header names the time zone, and the filter groups are Status, Notes, Logs, Decisions, Files, Flows and Lifecycle. Files show `r12`, sizes in B, KB and MB, and a short `sha256:` in lists with the full hash in detail. A file row has a second line with its author and the hash, or the link address; the author is never shortened and the hash or address ends in an ellipsis when it does not fit. A task reader lists Work, Decisions, Files, Log (top-level tasks only), Flow and Timeline in that order. Narrow rows keep the status chip when it fits and never shorten the title to nothing. Resetting search filters keeps the mode.

Timeline, Flows, Search and Files are read-only. Open a related task to see its current title and status. File detail shows the current location and the available revision history. Opening files from a row does not select that project for creation. Check partial coverage and unavailable-project notices before relying on a result.

Timeline starts with up to 25 events. A `+` after the count means more are available. Press `]` or move down from the last row to load the next page. Press Enter to read the full event, including any truncated text and technical details. Backspace returns to the preview.

Choose **Filters** in the actions menu to show event groups (Status, Notes, Decisions, Files, Flows, Lifecycle, Logs; Logs start off), one task ID in a project tab, and a period. Enter local dates as YYYY-MM-DD or YYYY-MM-DD HH:MM; the end is exclusive. **Clear filters** restores the default. The sheet applies with Ctrl-S and F2 leaves it; Backspace edits the text fields.

In Search, **Filters** sets Mode (Best match, Exact text, Pattern, Similar meaning), Closed (closed tasks shown by default; Closed hidden hides closed and archived branches; Archived shown adds archived ones), Type, Status, Field and Tags. Type, Status and Field each take several values: ← → move over the values, Space toggles the one shown, Delete or `x` clears the field, and the line `Chosen:` lists the choice or Any. Tags takes comma-separated tags, and a result carries all of them. Hiding closed tasks removes Closed from the status choice, and choosing the status Closed while they are hidden shows them. Ctrl-R in the sheet resets Closed, Type, Status, Field and Tags and keeps the mode. The header names the closed state (`closed shown`, `closed hidden`, `archived shown`) and the number of matches. Results sit under "Tasks & decisions (n)" and "Stored & linked files (n)"; a task appears once however many fields match, and every row has a status column (the task's status, or Archived). Similar meaning needs semantic search in the daemon; otherwise Ori shows the daemon's fix and does not search.

The newest page updates automatically at the top. If more changes arrive during a background refresh or while you read older events or expanded detail, **New activity** appears. Press `r` to return to the newest page. If the snapshot expires, Ori restarts once from the newest page.

## Change a record

* In Tasks, `v` and `V` cycle Open, All and Archived. In a project tab, use `N` to create a root task. From All Projects, choose a project with `p` first. Select an active task and use `n` for a child, `e` to edit, `c` for a note, `s` for status, `l` to link, `u` to remove a link, `x` to archive the branch and `L` to append a root log entry. New decision is in the menu. Creation forms also choose the type and status and take optional comma-separated tags. The edit form covers title, description, next step, assignee, tags, acceptance, finding severity, evidence and blocking, PR URL, position and working revision. Enter one decision option per line or leave options empty for a written response.
* Actions that have no key appear only in the F1 or ? menu. On a top-level task: Archive branch (`x`), Append root log (`L`). On any editable task: Link to another task (`l`), and Remove a link… (`u`) when the task has links. On an archived top-level task: Restore branch (`R`). Project files and Task files are menu entries. In Tasks the menu also has Filters, a sheet for type, status, flow state, tags (all must match) and top-level only (Ctrl-S applies it, F2 leaves it), and Clear filters; Timeline and Search have their own Filters sheet. Archived descendants show "Read only"; open the top-level task to restore the branch. Links read as Blocks, Blocked by, Duplicates, Duplicated by or Relates to. For a Blocked by or Duplicated by link, enter the one source task ID.
* In Decisions, `v` and `V` cycle Open, Answered and All. In Flows, they cycle Active, Waiting, Running, Paused, Closed and All. From a list, Enter opens the decision first; then use `1`–`9` or `o` and arrows to select by position. Ctrl-S submits that option. Use `e` on a staged choice to edit its text as a written answer. Use `w` for a written reply, including literal digits. Edited choices and written replies keep separate drafts. Use `R` to reopen an eligible answered decision.
* In forms, Tab moves between fields. Use arrows for type, status, severity, blocking, disposition, relation and link. Reasons are optional for status changes and reopened decisions. Enter adds a line in text fields. Ctrl-S shows the review, then Ctrl-S confirms. Backspace returns from review to editing. F2 leaves the editor. Both F2 and Esc retain modified text in the current session.
* If the record changes, compare your draft with the refreshed preview. Ctrl-R adopts the latest revision when eligible. Review again. A reordered decision drops its staged choice. Closed branches cannot accept answers.
* If a reply is lost or you close during a save, check the record and timeline, then press `!` to review the request. Ctrl-S retries the identical payload and request key. To abandon the retry, press `d` then Ctrl-S. This sends no request and cannot undo an earlier save. Typed drafts remain available. A new submission uses a new key and can duplicate a change that already succeeded.
* Transient read failures retry up to four times. Writes require confirmation and stay disabled while offline or awaiting fresh data.

## Answer notifications

To receive notices, add the `ori` server to Pi’s `~/.pi/agent/mcp.json` or a trusted project’s `.pi/mcp.json`. Merge the entry with existing servers.

```json
{"mcpServers":{"ori":{"type":"http","url":"http://127.0.0.1:7319/mcp","exposure":"deferred"}}}
```

With `deferred` exposure Pi discovers Ori tools through `tool_search`. Keep the MCP URL on the same daemon as the extension. If you use `ORI_PORT=7431`, set the URL to `http://127.0.0.1:7431/mcp`. Run `/reload` in Pi after editing the file and check the connection with `/mcp`.

Pi supplies the current session ID in its decision guidance. The extension watches successful local `mcp__ori__task_add` decisions whose stored agent and session match the call and this session. It does not claim decisions created through manual actions, unrelated sessions or forks.

A verified owner answer can wake an idle session or continue a successful turn. The notice names the decision and asks for a fresh read. It omits answer text. Waking can cause a model request. Closing the pane leaves watches active. The extension adds no model tools and makes no flow transitions.

* `/ori wake off` stops new submissions for this session. Already submitted messages may still arrive.
* `/ori wake on` checks for missed answers, including after an abort or error. Automatic wakes resume for answers recorded after the millisecond when the run ended. Reopening alone sends nothing. A new owner answer is a new event.
* Unconfirmed wake attempts are never retried automatically. Use `/ori wake retry` while idle and confirm only if a duplicate notice is acceptable.

Delivery is best effort. A journaled notice records submission to the conversation, without proving the model acted. During final settlement Pi can commit a staged notice before reporting a late abort. The notice can remain in the journal without a model response. A crash or queue clear can lose pending messages. Sessions without a saved file cannot recover after restart.

If another extension replaces Pi’s entire system prompt after Ori runs, retain Ori’s guidance in the replacement or supply the session ID manually.

## Verification

Set `ORI_BIN` to an absolute path to the matching executable. Tests use private daemons, isolated sessions and scripted model responses.

```sh
export ORI_BIN="$PWD/result/bin/ori"
npm --prefix pi test
node --test pi/ori/tests/ui-terminal.mjs
```

The terminal check uses `tmux` and stock Pi. Set `TUI_TMUX` to select a different tmux executable. It runs fullscreen without MCP and regular mode with Ori MCP. Set `ORI_TEST_CAPTURES` to a directory for text and ANSI snapshots. Set `ORI_PI_EXTENSION` to the absolute packaged entry point to exercise a Nix build.

The [host adapter](ori/index.ts) owns session lifecycle and shares a change stream between the pane and watches. The [workbench](ori/ui/index.ts) owns navigation and drafts. [Ledger reads](ori/ui/ledger.ts) project complete fields for the pane and [writes](ori/ui/edit.ts) bind reviewed values to the request key and to the revision of the record shown. Links and unlinks whose source is another task bind only the request key, because Pi has not read that task's revision. [Watch verification](ori/watches.ts) and [delivery](ori/wake.ts) use the session journal independently of the pane.

## Projects, files and moves

* **Register project…** is the last row of the picker (`p`). The path defaults to the working directory, or to the nearest directory above it that already holds a ledger; inside a registered project nothing is prefilled and a note names the project. An optional key is the second field. Ctrl-S shows the review, a second Ctrl-S registers the directory and opens the tab for the path the daemon returns, with the previous page one Backspace away. Esc or F2 before the second Ctrl-S registers nothing.
* **Save a copy:** open a stored file in Files and press `s`. The path defaults to the file name in the working directory. The review names the target and says when it replaces an existing file; Ctrl-S confirms. Linked files have no copy to save and offer no `s`. The bytes go to a temporary file beside the target, are checked against the stored SHA-256 and then renamed over the target; a failed or mismatched copy leaves an existing file unchanged and removes the temporary file.
* **Move task:** press `m` on a task. Type in "Find a parent" to narrow the list (by ID or title), Tab to "New parent", choose a task or "(top level)", review with Ctrl-S and confirm with a second Ctrl-S. A task cannot move under itself or its descendants, and archived branches offer no move.
* **Command palette:** `:` lists the views, Search, New task, Register project, every registered project and up to 30 active tasks, each task with its project. Offline, New task and Register project are not listed. Each word you type must appear in an entry. Enter runs the selected entry.
* **Badge:** the badge outside the workbench counts open decisions, blocked tasks and waiting flows, the same count as a project tab.
* **Failed reads:** a list read that fails keeps the failure on the page in place of the calm or empty text, in every view. When the daemon reports the project as unreadable (`project_unavailable`, `unregistered_project`) the page reads "<project> could not be read", the reason and `r retry` on three separate parts (long paths in the reason wrap at `/`), and the tab reads `(!)`. Any other error reads "<view> could not be loaded" with the reason and `r retry` the same way, without `(!)`. A refused search shows its refusal only.
* **Project files:** the Files view of a project lists the files of the project and of its tasks; the row names the owning task or "Project".
* **Search:** a search without a match names the controls that could widen it. Choosing Closed in the Status filter switches the closed state to shown at once and the sheet says so. With a choice staged in an open decision, `w` opens the written answer. Event details list the UTC time and the revision.
* **Save a copy errors:** a local failure (permissions, checksum mismatch) shows its text and leaves writes enabled; only daemon write failures are "Delivery uncertain". Where hard links are unsupported the copy is created exclusively instead. Replacing a symbolic link writes through to its target and keeps the target's mode.
* **Lists:** a project-level file row uses the empty ID column for its state, and when the state does not fit it keeps owner, kind and size; a wait state shortens the project label to the project key before it cuts the wait key; the projects page shows each label once; a single-project Files list shows no project label; a shortened wait state reads `◐ await: <key>` with the key whole; the project picker lists project labels and the reader shows the full path; a label that ends in the same project key as another project's label stays whole and never shrinks to the key; a linked file has no size, so its row leaves the size out and keeps revision and age.
* **Wording as in the web and the TUI:** a status change to a rejected task reads "to Rejected"; timeline day headings read Today, Yesterday, then the weekday and date; a flow budget counts finished rounds ("3 of 8 rounds used", plus ", 1 in progress" only while a round is open) and shows the deadline as a local date and time; a partial search names a project only when it could not be searched, adds "Indexing incomplete" and counts unread sources as "Unavailable sources: N"; the first option of an open decision is marked Recommended, and the chosen option of an answered decision is marked chosen (a written answer marks none); a list row never loses its state: it shortens to the state word, then the glyph, and the title gives way first.
