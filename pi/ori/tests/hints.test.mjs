import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import test from "node:test";
import { initialRoute } from "../dist/ui/browse.js";
import { drawPreview, previewOf } from "../dist/ui/preview.js";
import { branchCounts, fakeTheme, frame } from "./ui-support.mjs";
import * as keys from "../dist/ui/keys.js";

const fixture = JSON.parse(await readFile(new URL("../../../tests/fixtures/footers.json", import.meta.url), "utf8"));
const expected = fixture.hints.filter(hint => hint.ui !== "tui").map(h =>
  [h.id, h.key, h.short_key, h.label, h.short_label, h.tier, h.group, h.help, h.help_key]);

test("Pi hint order, chords, variants, tiers and help match the shared fixture", () => {
  const rows = Object.entries(keys.HINTS).map(([id, h]) =>
    [id, h.key, h.shortKey ?? null, h.label, h.short ?? null, h.tier, h.group, h.help ?? null, h.helpKey ?? h.key]);
  assert.deepEqual(rows, expected);
});

function checkBindings(row, shown) {
  assert.ok(row.ids?.length, "Missing action for " + shown + " " + row.label);
  const labels = row.ids.map(id => {
    const input = keys.inputFor(id);
    assert(keys.bound(input, id), id + " does not accept " + JSON.stringify(input));
    return keys.keyLabel(id);
  });
  const chords = shown.replace("↑↓", "↑ ↓").replace("←→", "← →").replace("1–9", "1 2 3 4 5 6 7 8 9");
  assert.deepEqual(labels, chords === "/" ? [chords] : chords.split(/[ /]/), row.label);
}

test("every Keys help row resolves to its bound actions", () => {
  for (const row of keys.helpRows) checkBindings(row, row.key);
});

test("every footer hint sends the input of a displayed binding", () => {
  for (const [id, row] of Object.entries(keys.HINTS)) {
    checkBindings(row, row.key);
    const hint = keys.hint(id);
    assert(row.ids.some(action => keys.bound(hint.input, action)), id);
    if (row.shortKey) assert.equal(keys.keyLabel(row.ids.find(action => keys.bound(hint.input, action))), row.shortKey);
  }
});

test("record hints keep open first and distinguish register from reopen and restore", () => {
  const hints = ["register", "answer", "reopen", "restore", "register-here", "open", "actions"].map(id => keys.hint(id));
  assert.deepEqual(keys.recordHints(hints).map(i => hints[i].id), ["open", "answer", "reopen", "restore", "actions"]);
});

test("every Pi binding appears once in its help group", () => {
  const groups = {
    Views: "1 2 3 4 5 6 p P Tab Shift+Tab W / : Ctrl+K R",
    Lists: "↑ ↓ j k g G Home End PgUp PgDn Enter ← → ] f X v V d L } {",
    Tasks: "Tab Shift+Tab a F1 s e c N n l u m x L R o 1–9 w",
    Forms: "Ctrl+S Ctrl+R Enter Alt+Enter Shift+Enter Ctrl+J Tab Shift+Tab ↑ ↓ ← → Space Ctrl+U x Del F2 Ctrl+G ! d e",
    Global: "? Bksp r Esc F4",
  };
  assert.ok(keys.helpRows);
  for (const [group, chords] of Object.entries(groups)) {
    const shown = keys.helpRows.filter(row => row.group === group).flatMap(row =>
      row.key.replace("↑↓", "↑ ↓").replace("←→", "← →").split(" "));
    assert.deepEqual(shown.sort(), chords.split(" ").sort(), group);
  }
});

// Help rows for keys that no footer shows; the footer fixture does not list them.
const extraHelp = {
  Views: ["1 2 3 4 5 6 open a view", "Tab Shift+Tab next / previous project outside task detail", "Ctrl+K commands", "P all projects"],
  Lists: ["j k move", "g G first / last row", "Home End first / last row",
    "PgUp PgDn ten rows, or scroll an open record", "V previous segment"],
  Tasks: ["Tab Shift+Tab next / previous task tab", "n add a subtask", "l add a link", "m move", "x archive the branch",
    "u remove a link", "L append a root log", "F1 actions"],
  Forms: ["Shift+Tab previous field", "↑↓ line up or down (multiline) / previous or next field",
    "Alt+Enter Shift+Enter new line", "Ctrl+J new line", "Ctrl+U delete to line start",
    "Del clear a multi-value Search filter", "Ctrl+G leave a form, search, filters, palette or picker"],
  Global: ["F4 maximize"],
};

for (const [group, entries] of Object.entries(extraHelp)) {
  for (const entry of entries) test("Keys shows " + group + " · " + entry, () => {
    const { rows } = frame({
      projects: [undefined], registered: [], attention: {}, decisions: {}, unreadable: new Set(),
      page: { route: initialRoute(undefined), list: { rows: [], warnings: [] }, index: 0, reader: { scroll: 0 }, expanded: false },
      online: true, busy: false, message: "", footer: [], keysHelp: { scroll: 0 },
    }, 99, 100);
    const lines = rows.map(row => row.slice(2, -2).trimEnd());
    const start = lines.indexOf(group);
    assert(start >= 0, group);
    const end = lines.findIndex((line, i) => i > start && Object.hasOwn(extraHelp, line));
    assert(lines.slice(start + 1, end).includes(entry), entry);
  });
}

test("the open hint after truncated decision options accents only the key", () => {
  const task = { id: "B-D-1", title: "Which?", type_: "decision", status: "planned", resolution: "open",
    ancestors: [], tags: [], counts: {}, branchCounts: branchCounts(1n, 1n, 1n, 0n) };
  const preview = previewOf({
    row: { ...task, target: { kind: "task" }, type: "decision" },
    detail: { record: { task, options: ["a", "b", "c", "d", "e", "f"] }, sections: [] },
    project: "one", rows: 20, open: { key: "Enter", label: "open", index: 0 },
  });
  const theme = fakeTheme("truecolor");
  const { lines } = drawPreview(theme, preview, 80);
  assert(lines.some(line => line.includes(theme.fg("accent", theme.bold("Enter")) + theme.fg("muted", " open"))), lines.join("\n"));
});
