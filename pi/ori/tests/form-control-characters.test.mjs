import assert from "node:assert/strict";
import test from "node:test";
import { input, TaskService, TextChange } from "ori-api";
import { fixture, until } from "../../tests/fixture.mjs";
import { readTask } from "../dist/ui/ledger.js";
import { add, ctrlR, enter, isSelected, owner, tab, down, saveReviewed, ui } from "./ui-support.mjs";

// A form pre-fills its editors from stored text, which may hold escape sequences, tabs and newlines.
const POISON = "a\x1b[2Jb\tc\nd";
// The editor turns each tab of a pre-fill into four spaces.
const CLEANED = "ab    c\nd";
const CONTROL = /[\x00-\x1f\x7f-\x9f]/;
// Pi's editor emits its cursor and focus markers as APC sequences, and the frame resets styles when it cuts a line.
const EDITOR_MARKER = /\x1b_pi:[^\x07]*\x07|\x1b\[[0-9;]*m/g;
// A line the editor shows for the field.
const FIELDS = [["Title", "Edit me"], ["Description"], ["Next step"], ["Assignee"], ["Tags"], ["Acceptance"]];

function assertPlain(view, context) {
  for (const width of [60, 106]) {
    for (const line of view.pane.render(width)) assert(!CONTROL.test(line.replace(EDITOR_MARKER, "")), context + " at " + width + ": " + JSON.stringify(line));
  }
}

// The editor's lines under the form header; the reader above shows the stored text separately.
function editorLines(view) {
  const lines = view.pane.render(106).map(row => row.replace(EDITOR_MARKER, "").replace(/^│ | *│$/g, "").trimEnd());
  return lines.slice(lines.findIndex(row => row.startsWith("Edit task  ·")) + 1);
}

async function world(t) {
  const fx = await fixture(t);
  const { client, project } = fx;
  const task = await add(client, project, "Edit me", {
    status: "in-progress", desc: POISON, acceptance: POISON, next: new TextChange(POISON), assignee: new TextChange(POISON),
  });
  await add(client, project, "Which?", { type: "decision", options: [POISON, "second"] });
  const stored = (await readTask(client, project, task.id)).task;
  for (const key of ["desc", "acceptance", "next", "assignee"]) assert.equal(stored[key], POISON, key);
  return { fx, task };
}

async function openEdit(t, fx) {
  const view = ui(t, fx);
  await view.ready("Edit me");
  view.send("4");
  await view.ready("[4 Tasks]");
  for (let i = 0; i < 4 && !isSelected(view.screen(), "Edit me"); i++) view.send(down);
  view.send("e");
  await view.ready("Edit task");
  return view;
}

test("the edit form renders no control character in any field", async t => {
  const { fx } = await world(t);
  const view = await openEdit(t, fx);
  for (const [index, [label, line]] of FIELDS.entries()) {
    await view.ready("Edit task  ·  " + (index + 1) + "/9  " + label);
    assertPlain(view, label);
    if (line) assert(editorLines(view).some(row => row.includes(line)), label + "\n" + view.screen());
    view.send(tab);
  }
});

test("saving an edit of the title leaves the other stored text untouched", async t => {
  const { fx, task } = await world(t);
  const view = await openEdit(t, fx);
  await saveReviewed(view, "!");
  await until(async () => (await readTask(fx.client, fx.project, task.id)).task.title === "Edit me!", "title saved");
  const stored = (await readTask(fx.client, fx.project, task.id)).task;
  for (const key of ["desc", "acceptance", "next", "assignee"]) assert.equal(stored[key], POISON, key);
});

test("saving an edit of the description stores the cleaned text with the edit", async t => {
  const { fx, task } = await world(t);
  const view = await openEdit(t, fx);
  await saveReviewed(view, tab, "Z");
  await until(async () => (await readTask(fx.client, fx.project, task.id)).task.desc === CLEANED + "Z", "description saved");
  const stored = (await readTask(fx.client, fx.project, task.id)).task;
  for (const key of ["acceptance", "next", "assignee"]) assert.equal(stored[key], POISON, key);
});

for (const [name, option, answer] of [["poisoned", POISON, "ab\tc\nd"], ["plain", "Ship\nnow", "Ship\nnow"]]) {
  test("a written answer pre-filled from a " + name + " decision option renders plain and stores its line breaks", async t => {
    const fx = await fixture(t);
    const decision = await add(fx.client, fx.project, "Which?", { type: "decision", options: [option, "second"] });
    const view = ui(t, fx);
    await view.ready("Which?");
    view.send("2");
    await view.ready("[2 Decisions (1)]");
    view.send(enter);
    await view.ready("1–9 choose");
    view.send("1", "e");
    await view.ready("Written answer");
    assertPlain(view, "Write answer");
    await saveReviewed(view);
    await until(async () => (await readTask(fx.client, fx.project, decision.id)).task.answer === answer, "answer saved");
  });
}

const SEQUENCE = "\x1b[2J";
const TABBED = "Steps:\n\tindented\r\nend";

async function setDescription(fx, task, desc) {
  const { revision } = (await readTask(fx.client, fx.project, task.id)).task;
  await fx.client.tasks.taskUpdateJson(input(TaskService.methods.taskupdate.In, { project: fx.project, task: task.id, author: owner, ifRevision: revision, desc }));
}

test("an edited description keeps its indentation and line breaks, and loses CRLF, sequences and control characters", async t => {
  const { fx, task } = await world(t);
  await setDescription(fx, task, TABBED + SEQUENCE + "\x01");
  const view = await openEdit(t, fx);
  view.send(tab);
  await view.ready("Description");
  assertPlain(view, "tabbed description");
  await saveReviewed(view, "Z");
  await until(async () => (await readTask(fx.client, fx.project, task.id)).task.desc === "Steps:\n    indented\nendZ", "description saved");
});

test("an untouched description keeps its tabs, CRLF and escape sequences after another field is saved", async t => {
  const { fx, task } = await world(t);
  const text = TABBED + SEQUENCE;
  await setDescription(fx, task, text);
  const view = await openEdit(t, fx);
  await saveReviewed(view, "!");
  await until(async () => (await readTask(fx.client, fx.project, task.id)).task.title === "Edit me!", "title saved");
  assert.equal((await readTask(fx.client, fx.project, task.id)).task.desc, text);
});

test("a poisoned field is not written when another field is saved after an edit conflict was adopted", async t => {
  const { fx, task } = await world(t);
  const view = await openEdit(t, fx);
  const { revision } = (await readTask(fx.client, fx.project, task.id)).task;
  await fx.client.tasks.taskUpdateJson(input(TaskService.methods.taskupdate.In, {
    project: fx.project, task: task.id, author: owner, ifRevision: revision, title: "Edit me again",
  }));
  view.pane.refresh();
  await view.ready("Changed elsewhere");
  view.send(ctrlR);
  await until(() => !view.screen().includes("Changed elsewhere"), "latest adopted");
  await saveReviewed(view, "!");
  await until(async () => (await readTask(fx.client, fx.project, task.id)).task.title === "Edit me again!", "title saved");
  const stored = (await readTask(fx.client, fx.project, task.id)).task;
  for (const key of ["desc", "acceptance", "next", "assignee"]) assert.equal(stored[key], POISON, key);
});

const TEXT_FIELDS = [["desc", "Description"], ["next", "Next step"], ["assignee", "Assignee"], ["acceptance", "Acceptance"],
  ["evidence", "Evidence"], ["prUrl", "PR URL"], ["position", "Position"], ["workingRevision", "Working revision"]];
const MULTI_LINE = "first line\nsecond line";

for (const [key, label] of TEXT_FIELDS) {
  test("the " + label + " field of the edit form pre-fills and saves line breaks as stored", async t => {
    const fx = await fixture(t);
    const task = await add(fx.client, fx.project, "Finding", { type: "defect", status: "in-progress" });
    const { revision } = (await readTask(fx.client, fx.project, task.id)).task;
    await fx.client.tasks.taskUpdateJson(input(TaskService.methods.taskupdate.In, {
      project: fx.project, task: task.id, author: owner, ifRevision: revision, desc: MULTI_LINE, acceptance: MULTI_LINE, evidence: MULTI_LINE,
      next: new TextChange(MULTI_LINE), assignee: new TextChange(MULTI_LINE), prUrl: new TextChange(MULTI_LINE),
      position: new TextChange(MULTI_LINE), workingRevision: MULTI_LINE,
    }));
    const seeded = (await readTask(fx.client, fx.project, task.id)).task;
    for (const [name] of TEXT_FIELDS) assert.equal(seeded[name], MULTI_LINE, name);
    const view = ui(t, fx);
    await view.ready("Finding");
    view.send("4");
    await view.ready("[4 Tasks]");
    view.send("e");
    await view.ready("Edit task");
    const header = new RegExp("Edit task  ·  \\d+/\\d+  " + label + " *│?$", "m");
    for (let i = 0; i < 12 && !header.test(view.pane.render(106).join("\n").replaceAll("│", "")); i++) view.send(tab);
    await saveReviewed(view, "Z");
    await until(async () => (await readTask(fx.client, fx.project, task.id)).task[key] === MULTI_LINE + "Z", key + " saved");
    const stored = (await readTask(fx.client, fx.project, task.id)).task;
    for (const [name] of TEXT_FIELDS) if (name !== key) assert.equal(stored[name], MULTI_LINE, name);
  });
}

const MIXED_BREAKS = "a\r\nb\rc";

test("a description with CRLF and a lone CR is stored with line feeds after an edit and untouched otherwise", async t => {
  const { fx, task } = await world(t);
  await setDescription(fx, task, MIXED_BREAKS);
  const view = await openEdit(t, fx);
  await saveReviewed(view, "!");
  await until(async () => (await readTask(fx.client, fx.project, task.id)).task.title === "Edit me!", "title saved");
  assert.equal((await readTask(fx.client, fx.project, task.id)).task.desc, MIXED_BREAKS);
  const again = await openEdit(t, fx);
  await saveReviewed(again, tab, "Z");
  await until(async () => (await readTask(fx.client, fx.project, task.id)).task.desc === "a\nb\ncZ", "description saved");
});
