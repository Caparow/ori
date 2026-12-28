import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import test from "node:test";
import { visibleWidth } from "@earendil-works/pi-tui";
import * as keys from "../dist/ui/keys.js";
import { initialRoute } from "../dist/ui/browse.js";
import { frame } from "./ui-support.mjs";

const fixture = JSON.parse(await readFile(new URL("../../../tests/fixtures/footers.json", import.meta.url), "utf8"));

function hints({ hints: ids, overrides = {} }) {
  return ids.map(id => {
    const override = overrides[id];
    if (override) return { id, label: override.label, short: override.short ?? undefined };
    // The workbench names the details hint by the pane's state, so it passes both forms.
    return id === "details" ? { id, label: "hide details", short: "details" } : { id };
  });
}

for (const row of fixture.footers.filter(row => row.ui === "pi")) {
  const { state, columns, rows: count } = row;
  const footer = hints(row);
  const expected = row.lines.join(" // ");
  const name = [state, columns, count].join(" ");
  test("fit " + name, () => {
    const rows = keys.fit(footer, row.width, count);
    assert.equal(rows.map(row => {
      let text = "";
      for (const { key, label, x } of row) {
        if (text) text += x - visibleWidth(text) === 2 ? "  " : " · ";
        assert.equal(x, visibleWidth(text));
        text += key + " " + label;
      }
      return text;
    }).join(" // "), expected);
  });

  test("render " + name, () => {
    const screen = {
      projects: [undefined], registered: [], attention: {}, decisions: {}, unreadable: new Set(),
      page: { route: initialRoute(undefined), list: { rows: [], warnings: [] }, index: 0, reader: { scroll: 0 }, expanded: false },
      online: true, busy: false, message: "", footer,
    };
    const { rows, hits } = frame(screen, columns, count === 1 ? 11 : 12);
    const lines = rows.filter((_, y) => hits.some(hit => hit.target.kind === "hint" && hit.y === y));
    assert.equal(lines.map(line => line.slice(2, -2).trimEnd()).join(" // "), expected);
    const targets = hits.filter(hit => hit.target.kind === "hint");
    const labels = targets.map(hit => rows[hit.y].slice(hit.x, hit.x + hit.width).trim());
    assert.deepEqual(labels, row.lines.flatMap(line => line.split(/ · |  /)));
    assert.equal(new Set(targets.map(hit => hit.target.index)).size, labels.length);
    for (const hit of targets) {
      const hint = footer[hit.target.index];
      const text = rows[hit.y].slice(hit.x, hit.x + hit.width).trim();
      assert([true, false].some(compact => {
        const { key, label } = keys.parts(hint, compact);
        return text === key + " " + label;
      }), text);
    }
  });
}
