import assert from "node:assert/strict";
import test from "node:test";
import { stripTerminalSequences } from "@earendil-works/pi-tui";
import { paintSpans, stateSpans } from "../dist/ui/paint.js";
import { SPIN_FRAMES, statusChip } from "../dist/ui/vocabulary.js";
import { ANIMATION_INTERVAL_MS } from "../dist/ui/index.js";
import { fixture } from "../../tests/fixture.mjs";
import { SELECTION, add, down, fakeClock, fakeTheme, listPane, startFlow, ui } from "./ui-support.mjs";

const animatedTheme = fakeTheme("truecolor");

function foreground(line, glyph) {
  const at = line.indexOf(glyph);
  assert(at >= 0, line);
  return line.slice(0, at).match(/\x1b\[(?:38;[\d;]+|39|0)m/g).at(-1);
}

test("task rows show a glyph before the word of a blocked state only and the glyph in brackets when tight", async t => {
  const fx = await fixture(t);
  const { project, client } = fx;
  await add(client, project, "Stuck", { status: "blocked" });
  await add(client, project, "A title long enough that the narrow pane has no room for the word", { status: "planned" });
  const view = ui(t, fx);
  await view.ready("Stuck");
  view.send("4");
  await view.ready("[4 Tasks]");
  const wide = listPane(view, 106);
  assert(wide.some(line => line.includes("  ■ Blocked")), wide.join("\n"));
  assert(wide.some(line => line.includes("  Planned")), wide.join("\n"));
  assert(wide.some(line => line.includes("◌ Stuck")), wide.join("\n"));
  assert(listPane(view, 28).some(line => line.includes("Stuck") && line.includes("[■]")), listPane(view, 28).join("\n"));
  const narrow = listPane(view, 34);
  assert(narrow.some(line => /\[○\]/.test(line)), narrow.join("\n"));
  assert(narrow.every(line => !/ ○\s*$/.test(line)), narrow.join("\n"));
});

test("decision rows lead with their glyph, end with their word and never take the bracket form", async t => {
  const fx = await fixture(t);
  const { project, client } = fx;
  await add(client, project, "Which way?", { type: "decision", options: ["north", "south"] });
  const view = ui(t, fx);
  await view.ready("Which way?");
  view.send("2");
  await view.ready("[2 Decisions (1)]");
  for (const width of [106, 40, 30]) {
    const lines = listPane(view, width);
    assert(!lines.some(line => line.includes("[?]")), width + "\n" + lines.join("\n"));
  }
  const wide = listPane(view, 106);
  assert(wide.some(line => /\? \S+ Which way\? +Open/.test(line)), wide.join("\n"));
});

test("the fake theme refuses a role the host does not know, in every mode", () => {
  for (const mode of ["plain", "256color", "truecolor", "system"]) {
    const theme = fakeTheme(mode);
    assert.throws(() => theme.fg("unknown", "x"), /Unknown theme color/, mode);
    assert.throws(() => theme.getFgAnsi("unknown"), /Unknown theme color/, mode);
    for (const method of ["fg", "bg", "bold", "italic", "underline", "strikethrough", "getFgAnsi", "getBgAnsi", "getColorMode"]) {
      assert.equal(typeof theme[method], "function", mode + " " + method);
    }
  }
});

test("a selected task glows the glyph of its status and keeps the selection colours", async t => {
  const fx = await fixture(t);
  const { project, client } = fx;
  await add(client, project, "Stuck", { status: "blocked" });
  const clock = fakeClock();
  const selection = { bg: SELECTION.background, fg: animatedTheme.getFgAnsi("text") };
  const view = ui(t, fx, { animate: true, clock, theme: animatedTheme });
  await view.ready("Stuck");
  view.send("4");
  await view.ready(" Blocked  ");
  assert.equal(clock.callbacks.length, 1);
  const raw = [];
  for (let i = 0; i < 3; i++) {
    raw.push(view.pane.render(106).find(text => text.includes(selection.bg) && text.includes("Blocked")));
    clock.tick();
  }
  assert(new Set(raw.map(line => foreground(line, "■"))).size > 1, raw.join("\n"));
  assert.equal(new Set(raw.map(stripTerminalSequences)).size, 1);
  for (const line of raw) {
    assert(line.includes(selection.bg), line);
    assert(line.includes("■" + selection.fg + " Blocked"), JSON.stringify(line));
    assert(!line.includes("\x1b[0m"), line);
  }
});

test("a truecolor terminal on the system theme glows roles that have no RGB colour", async t => {
  const fx = await fixture(t);
  const { project, client } = fx;
  await add(client, project, "Stuck", { status: "blocked" });
  await startFlow(client, project, "Waiting task", "crew");
  const clock = fakeClock();
  const theme = fakeTheme("system");
  const view = ui(t, fx, { animate: true, clock, theme });
  await view.ready("Stuck");
  view.send("4");
  await view.ready("[4 Tasks]");
  const frames = [];
  for (let i = 0; i < 4; i++) {
    frames.push(view.pane.render(106).join("\n"));
    clock.tick();
  }
  for (const mark of ["◐", "■"]) {
    const emphasis = frames.map(frame => {
      const at = frame.indexOf(mark);
      assert(at >= 0);
      return frame.slice(0, at).match(/\x1b\[([12])m\x1b\[38;5;\d+m$/)[1];
    });
    assert.deepEqual(new Set(emphasis), new Set(["1", "2"]));
  }
  for (const frame of frames) {
    assert(frame.includes("Blocked") && frame.includes("Waiting task"), frame);
    assert(frame.includes(theme.getFgAnsi("error")), JSON.stringify(frame));
  }
});

test("on a 256-colour terminal the selected row takes the selection colour on its marks and a bold title", async t => {
  const fx = await fixture(t);
  const { project, client } = fx;
  await startFlow(client, project, "Waiting task", "crew");
  const clock = fakeClock();
  const theme = fakeTheme("256color");
  const view = ui(t, fx, { animate: true, clock, theme });
  await view.ready("Waiting task");
  view.send("4");
  await view.ready("[4 Tasks]");
  const boldAt = (line, at) => {
    let bold = false;
    for (const [code] of line.slice(0, at).matchAll(/\x1b\[(\d+(?:;\d+)*)m/g)) {
      for (const part of code.slice(2, -1).split(";")) {
        if (part === "1") bold = true;
        else if (part === "22" || part === "0") bold = false;
      }
    }
    return bold;
  };
  for (let i = 0; i < 4; i++) {
    const line = view.pane.render(106).find(text => text.includes("▌") && text.includes("Waiting task"));
    assert(line, view.pane.render(106).join("\n"));
    assert(boldAt(line, line.indexOf("Waiting task")), "tick " + i + ": " + JSON.stringify(line));
    const fill = line.split(SELECTION.background)[1].split("\x1b[49m")[0];
    assert(!fill.includes(theme.getFgAnsi("accent")), JSON.stringify(fill));
    assert.equal(foreground(fill, "◐"), theme.getFgAnsi("text"));
    clock.tick();
  }
});

test("running spins, waiting glows, and the timer runs only while one is on screen", async t => {
  const fx = await fixture(t);
  const { project, client } = fx;
  await startFlow(client, project, "Running task");
  await startFlow(client, project, "Waiting task", "crew");
  const clock = fakeClock();
  const view = ui(t, fx, { animate: true, clock, theme: animatedTheme });
  await view.ready("Running task");
  view.send("4");
  await view.ready("[4 Tasks]");
  view.send(down);
  assert.equal(clock.callbacks.length, 1);
  assert.equal(clock.intervals[0], ANIMATION_INTERVAL_MS);
  const marks = [];
  const waiting = [];
  for (let i = 0; i < 4; i++) {
    const lines = listPane(view, 106);
    marks.push(/(\S) Running task/.exec(stripTerminalSequences(lines.find(line => line.includes("Running task"))))[1]);
    waiting.push(lines.find(line => line.includes("Waiting task")));
    clock.tick();
  }
  assert.deepEqual(marks, SPIN_FRAMES);
  assert(new Set(waiting.map(line => foreground(line, "◐"))).size > 1, waiting.join("\n"));
  assert(waiting.every(line => stripTerminalSequences(line).includes("◐ Waiting task")), waiting.join("\n"));
  view.pane.dispose();
  assert.equal(clock.callbacks.length, 0);
});

test("no timer runs without an animated state or with animation off", async t => {
  const fx = await fixture(t);
  const { project, client } = fx;
  await add(client, project, "Plain task", { status: "planned" });
  const clock = fakeClock();
  const view = ui(t, fx, { animate: true, clock, theme: animatedTheme });
  await view.ready("Nothing needs you");
  view.send("4");
  await view.ready("Plain task");
  assert.equal(clock.callbacks.length, 0);
  await startFlow(client, project, "Running task");
  const off = fakeClock();
  const still = ui(t, fx, { animate: false, clock: off });
  await still.ready("Running task");
  still.send("4");
  await still.ready("[4 Tasks]");
  assert.equal(off.callbacks.length, 0);
  assert(listPane(still, 106).some(line => line.includes("● Running task")));
});

test("a state shown as its glyph alone is one span", () => {
  assert.deepEqual(stateSpans(statusChip("blocked"), "■").map(span => span.text), ["■"]);
  assert.deepEqual(stateSpans(statusChip("blocked"), "■ Blocked").map(span => span.text), ["■", " Blocked"]);
});

test("a glowing mark leaves the colour alone in a theme without colours", () => {
  const theme = fakeTheme("plain");
  const spans = stateSpans(statusChip("blocked"), "■ Blocked");
  for (const frame of [undefined, 0, 1]) {
    const text = paintSpans(theme, spans, frame);
    assert.equal(text.replace(/\x1b\[(?:1|2|22)m/g, ""), "■ Blocked", String(frame));
  }
});
