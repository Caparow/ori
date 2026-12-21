# Ori in Pi

Use `/ori` in the interactive terminal to inspect projects and write as the owner. The [ori extension](ori/index.ts) uses [ori-api](ori-api/README.md) for loopback Baboon RPC. MCP is optional for the interface. Only the extension registers a Pi command.

Ori opens inline. Stock Pi shows 🧙 and `/ori` in the status line. On hosts with ordered editor borders, click 🧙 on the lower left border to open or close Ori. The number counts open decisions and waiting flows in the deepest registered project containing your working directory, or across all projects if none matches. Switching tabs leaves that scope unchanged. The count disappears at zero, when totals are incomplete or offline, or when space runs out. The badge and workbench share one change stream while the interactive session runs.

## Start

Use Node 24 and Pi 1.10.0. Build the [daemon](../README.md#start) and extension from the same Ori checkout. The v1 wire model changes in place, so a version string alone cannot verify compatibility. Upgrade or roll back both together.

From the repository root, start `ori serve` once. In a second terminal run

```sh
npm --prefix pi install
npm --prefix pi run build
pi -e "$PWD/pi/ori/dist/index.js"
```

Pi connects to `127.0.0.1:7319` by default. For a private port use `ori --port 7431 serve` and `ORI_PORT=7431 pi -e "$PWD/pi/ori/dist/index.js"`. For persistent installation add the absolute extension path to Pi's `settings.json` extensions list.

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

All Projects is the first tab. If your working directory matches a registered project, Ori pins that project beside it and opens Needs you there. Otherwise Ori opens All Projects. Additional tabs stay available for the Pi session. Reopen Ori to pick up a newly registered working project. Numbers distinguish matching project names. Check the full path in detail or when staging a choice.

The shortcut labels use ⎋ for Esc, ↵ for Enter, ⌫ for Backspace, ⇥ for Tab, ⇧ for Shift, ⌃ for Ctrl and ⇞ ⇟ for Page Up and Page Down.

| Key | Action |
| --- | --- |
| Esc | Close the workbench from any view and return to the Pi prompt |
| F4 | Maximize or restore the panel without losing your place |
| F1 or ? | Open actions while browsing. Use ↑ ↓ and Enter to run one |
| Backspace | Go back from detail, a picker, a choice or a review |
| F2 | Leave a form or search input |
| Tab / Shift+Tab | Cycle project tabs while browsing |
| p / Shift+P | Open the project picker or close the active extra tab. All Projects and the working project stay pinned |
| ← → | Switch views within a project. In the picker, actions menu or expanded detail, use ← to go back and → for Enter |
| ↑ ↓ or k j | Select a row or scroll expanded detail |
| Home / End | Jump to the first or last loaded row, or the start or end of detail |
| Enter | Expand the selected row or open a related task where offered |
| PgUp / PgDn | Scroll the preview, including while editing |
| / | Search, then Enter to run the query |
| v | List project files from the list or task files from expanded task detail |
| ] | Load older events in Timeline |
| r | Refresh the view |

In the picker, select a registered project and press Enter to open its tab or focus an existing one. The extension never registers directories.

When the host supports mouse input, click tabs, rows, actions, options and shortcut labels. Click a selected row to open it. Use the wheel over the list to change selection or over the reader to scroll. Click the F4 button to resize. Stock Pi supports mouse controls in fullscreen terminal mode. On hosts that support mouse input in regular mode, enable `regularMouse` to use it there. Hosts with a separate prompt in the maximized view use F6 to switch focus.

If the pane asks for more space, press F4 or resize the terminal. Esc always closes Ori when the panel has focus.

Timeline, Flows, Search and Files are read-only. Open a related task to see its current title and status. File detail shows the current location and the available revision history. Opening files from a row does not select that project for creation. Check partial coverage and unavailable-project notices before relying on a result.

Timeline starts with up to 25 events. A `+` after the count means more are available. Press `]` or move down from the last row to load the next page. Press Enter to read the full event, including any truncated text and technical details. Backspace returns to the preview.

The newest page updates automatically at the top. If more changes arrive during a background refresh or while you read older events or expanded detail, **New activity** appears. Press `r` to return to the newest page. If the snapshot expires, Ori restarts once from the newest page.

## Change a record

* In Tasks, `f` toggles finished work. In a project tab, use `n` to create a root task. From All Projects, choose a project with `p` first. Select an active task and use `c` for a child, `q` for a decision, `e` to edit, `m` for a note or `s` for status. Enter one decision option per line or leave options empty for a written response.
* In Decisions, `f` switches between open and all decisions. Use `1`–`9` or `o` and arrows to select by position. Ctrl-S submits that option. Use `e` on a staged choice to edit its text as a written answer. Use `a` for a written reply, including literal digits. Edited choices and written replies keep separate drafts. Use `u` to reopen an eligible answered decision.
* In forms, Tab moves between fields. Use arrows for status and close disposition. Reasons are optional for status changes and reopened decisions. Enter adds a line in text fields. Ctrl-S shows the review, then Ctrl-S confirms. Backspace returns from review to editing. F2 leaves the editor. Both F2 and Esc retain modified text in the current session.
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

The [host adapter](ori/index.ts) owns session lifecycle and shares a change stream between the pane and watches. The [workbench](ori/ui/index.ts) owns navigation and drafts. [Ledger reads](ori/ui/ledger.ts) project complete fields for the pane and [writes](ori/ui/edit.ts) bind reviewed values to the record revision and request key. [Watch verification](ori/watches.ts) and [delivery](ori/wake.ts) use the session journal independently of the pane.
