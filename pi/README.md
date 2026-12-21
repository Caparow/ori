# Ori in Pi

Use `/ori` in the interactive terminal to inspect projects and write as the owner. The [ori extension](ori/index.ts) uses [ori-api](ori-api/README.md) for loopback Baboon RPC. MCP is optional for the interface. Only the extension registers a Pi command.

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

| Key | Action |
| --- | --- |
| ← → | Switch views from a list |
| ↑ ↓ | Select a row or scroll expanded detail |
| Enter | Expand the selected row or open a related task where offered |
| PgUp / PgDn | Scroll the preview, including while editing |
| p | Choose a registered project or the workspace |
| / | Search, then Enter to run the query |
| v | List project files from the list or task files from expanded task detail |
| r | Refresh |
| F1 | Show available keys |
| Esc | Go back or close |

Needs you opens across all projects. Selecting a project is explicit, even if the current directory matches one. The extension never registers directories. Numbers distinguish matching project names in a list. Check the full project path in detail or when staging a choice.

If the pane says to enlarge the terminal, resize it to resume. Only Esc to dismiss works while the pane is too small.

Timeline, Flows, Search and Files are read-only. Open a related task to see its current title and status. File detail shows the current location and the available revision history. Opening files from a row does not select that project for creation. Check partial coverage and unavailable-project notices before relying on a result.

## Change a record

* In Tasks, `f` toggles finished work. Choose a project with `p` before creating a root task with `n`. Select an active task and use `c` for a child, `q` for a decision, `e` to edit, `m` for a note or `s` for status. Enter one decision option per line or leave options empty for a written response.
* In Decisions, Tab switches open/all. Use `1`–`9` or `o` and arrows to select by position. Ctrl-S submits that option. Use `e` on a staged choice to edit its text as a written answer. Use `a` for a written reply, including literal digits. Edited choices and written replies keep separate drafts. Use `u` to reopen an eligible answered decision.
* In forms, Tab moves between fields. Use arrows for status and close disposition. Reasons are optional for status changes and reopened decisions. Enter adds a line in text fields. Ctrl-S shows the review, then Ctrl-S confirms. Esc returns to editing. Press Esc twice to leave modified text and retain it in the current session.
* If the record changes, compare your draft with the refreshed preview. Ctrl-R adopts the latest revision when eligible. Review again. A reordered decision drops its staged choice. Closed branches cannot accept answers.
* If a reply is lost, check the record and timeline, then press `!` to review the request. Ctrl-S retries the identical payload and request key. To abandon the retry, press `d` then Ctrl-S. This sends no request and cannot undo an earlier save. Typed drafts remain available. A new submission uses a new key and can duplicate a change that already succeeded.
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
