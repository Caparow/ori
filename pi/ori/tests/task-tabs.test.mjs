import assert from "node:assert/strict";
import test from "node:test";
import { stripTerminalSequences, visibleWidth } from "@earendil-works/pi-tui";
import { input, TaskService } from "ori-api";
import { fixture } from "../../tests/fixture.mjs";
import { add, addFile, back, clickCell, down, end, enter, fakeTheme, isSelected, left, owner, pageDown, right, shiftTab, startFlow, tab, trackedUI, up } from "./ui-support.mjs";

async function inspectBranch(t, theme) {
  const fx = await fixture(t);
  const { client, project } = fx;
  const { task } = await startFlow(client, project, "Port", undefined, { desc: "Work description" });
  const pier = await add(client, project, "Pier", { parent: task.id });
  await add(client, project, "Which berth?", { parent: pier.id, type: "decision", options: ["Left", "Right"] });
  await addFile(client, project, "map.md", pier.id, "map");
  for (const text of ["Old note", Array.from({ length: 25 }, (_, i) => "Paragraph " + i).join("\n\n")]) {
    await client.tasks.taskLogJson(input(TaskService.methods.tasklog.In, { project, task: task.id, author: owner, text }));
  }
  const v = trackedUI(t, fx, { theme });
  v.screen();
  await v.idle();
  v.send("4");
  await v.idle();
  assert.match(stripTerminalSequences(v.screen()), /PREVIEW/);
  v.send(enter);
  return v;
}

function click(v, text, width) {
  const lines = v.pane.render(width).map(stripTerminalSequences);
  const y = lines.findLastIndex(line => line.includes(text));
  assert(y >= 0, lines.join("\n"));
  clickCell(v.pane, { x: visibleWidth(lines[y].slice(0, lines[y].indexOf(text))), y, width, height: lines.length, button: "left" });
}

test("task tabs share one read, wrap and restore focus through nested decision and file detail", async t => {
  const v = await inspectBranch(t, fakeTheme("plain"));
  const before = v.reads.length;
  assert.match(v.screen(), /\[Work\] Decisions \(1\) Files \(1\) Log \(2\) Flow Timeline/);
  assert.doesNotMatch(v.screen(), /Tab project|Which berth|map\.md|Old note|Flow timeline/);
  v.send(shiftTab);
  assert.match(v.screen(), /\[Timeline\].*\n.*Timeline +\d\d:/);
  v.send(shiftTab);
  assert.match(v.screen(), /\[Flow\]/);
  assert.match(v.screen(), /Flow timeline/);
  v.send(tab, tab);
  assert.match(v.screen(), /Work description/);
  click(v, "Tab next tab", 140);
  v.send("}");
  assert(isSelected(v.screen(), "Which berth?"));
  assert.equal(v.reads.length, before);
  v.send(right);
  await v.idle();
  assert.match(v.screen(), /1–9 choose/);
  assert.doesNotMatch(v.screen(), /\[Work\]/);
  v.send(left);
  await v.idle();
  assert(isSelected(v.screen(), "Which berth?"));
  click(v, "Files (1)", 80);
  assert(isSelected(v.screen(), /map\.md.*ORI-T-2/));
  click(v, "sha256:", 80);
  await v.idle();
  assert.match(v.screen(), /Location/);
  v.send(back);
  await v.idle();
  assert(isSelected(v.screen(), "map.md"));
  v.send(back);
  assert.match(v.screen(), /PREVIEW/);
  v.send(enter, "}", right);
  await v.idle();
  assert.match(v.screen(), /\[Work\] Decisions \(1\) Files \(1\) Timeline/);
  v.send(back);
  await v.idle();
  assert(isSelected(v.screen(), "Pier"));
  click(v, "All Projects", 140);
  await v.idle();
  assert.match(v.screen(), /\[All Projects\]/);
});

test("compact reader keeps the strip and reaches every line of a tall log before the next entry", async t => {
  const v = await inspectBranch(t, fakeTheme("plain"));
  v.tui.terminal.rows = 12;
  const small = () => {
    const lines = v.pane.render(24);
    assert.equal(lines.length, 8);
    assert(lines.every(line => visibleWidth(line) === 24));
    return lines.join("\n");
  };
  assert.match(small(), /\[Wk\]/);
  click(v, "›", 24);
  assert.match(small(), /\[Log\]/);
  const seen = new Set();
  for (let i = 0; i < 80; i++) {
    const text = small();
    if (text.includes("Old note")) break;
    for (const match of text.matchAll(/Paragraph (\d+)/g)) {
      assert(isSelected(text, match[0]));
      seen.add(Number(match[1]));
    }
    v.send(down);
  }
  assert.deepEqual([...seen], Array.from({ length: 25 }, (_, i) => i));
  assert(isSelected(small(), "Old note"));
  v.send(tab, shiftTab);
  assert(isSelected(small(), "Old note"));
  v.send(up);
  assert.match(small(), /\[Log\]/);
  v.send(shiftTab);
  assert.match(small(), /\[Fil\]/);
  v.send(shiftTab, shiftTab);
  const paths = [];
  for (let i = 0; i < 12; i++) {
    paths.push(small());
    v.send(pageDown);
  }
  assert.match(paths.join("\n"), /Work description/);
});

test("selection fills both file lines and every visible log line, with plain separators", async t => {
  const theme = fakeTheme("256color");
  const v = await inspectBranch(t, theme);
  v.send(tab, tab);
  const selected = () => v.pane.render(80).filter(line => line.includes("▌"));
  const fill = line => {
    assert(line.includes(theme.getBgAnsi("selectedBg") + theme.getFgAnsi("text")), JSON.stringify(line));
    const content = line.slice(line.indexOf("▌"), line.indexOf("\x1b[49m"));
    assert.equal(visibleWidth(content), 76);
    assert(!content.includes(theme.getFgAnsi("muted")), JSON.stringify(line));
  };
  assert.equal(selected().length, 2);
  selected().forEach(fill);
  v.send(tab);
  const entries = selected();
  assert(entries.length > 5);
  entries.forEach(fill);
  v.send(end);
  const last = v.pane.render(80);
  const row = last.findIndex(line => line.includes("Old note"));
  assert(row >= 2);
  fill(last[row]);
  assert(!last[row - 2].includes("▌"));
  click(v, "Paragraph 24", 80);
  assert(!isSelected(stripTerminalSequences(v.screen()), "Old note"));
});
