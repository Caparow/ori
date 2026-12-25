import assert from "node:assert/strict";
import test from "node:test";
import { input, DecisionService, TaskService, Answer_Choice } from "ori-api";
import { join } from "node:path";
import { createWorkbenchSession } from "../dist/ui/index.js";
import { add, back, enter, f1, f2, isSelected, left, owner, registerProject, right, shiftTab, startFlow, tab, ui } from "./ui-support.mjs";
import { fixture } from "../../tests/fixture.mjs";


test("digit keys open views", async t => {
  const fx = await fixture(t);
  await add(fx.client, fx.project, "Alpha", { status: "in-progress" });
  const view = ui(t, fx);
  await view.ready("Alpha");
  for (const [key, tab] of [["4", "[4 Tasks]"], ["5", "[5 Flows]"], ["2", "[2 Decisions]"], ["3", "[3 Timeline]"], ["6", "[6 Files]"], ["1", "[1 Needs you]"]]) {
    view.send(key);
    await view.ready(tab);
  }
  const all = ui(t, fx, { currentProject: () => undefined });
  await all.ready("Alpha");
  all.send("4");
  await all.ready("[4 Tasks]");
  assert(all.pane.render(140).join("\n").includes("[4 All tasks]"));
  all.send("5");
  await all.ready("[5 Flows]");
  assert(all.pane.render(150).join("\n").includes("[5 All flows]"));
  all.send("6");
  await all.ready("[6 All projects]");
});

test("slash opens the Search page", async t => {
  const fx = await fixture(t);
  await add(fx.client, fx.project, "Alpha", { status: "in-progress" });
  const view = ui(t, fx);
  await view.ready("Alpha");
  assert(!view.screen().split("\n")[3].includes("Search"), view.screen());
  view.send("/", ..."Alpha", enter);
  await view.ready("Search · Alpha");
});

test("arrows go back and open in lists", async t => {
  const fx = await fixture(t);
  await add(fx.client, fx.project, "Alpha", { status: "in-progress", desc: "Detail text" });
  const view = ui(t, fx);
  await view.ready("Alpha");
  view.send("4");
  await view.ready("[4 Tasks]");
  await view.ready("e edit");
  view.send(right);
  await view.ready("←/⌫ back");
  assert(view.screen().includes("Detail text"), view.screen());
  view.send(left);
  await view.ready("↵ detail");
  await view.ready("[4 Tasks]");
  view.send(left);
  await view.ready("[1 Needs you]");
  view.send(left);
  assert(view.screen().includes("[1 Needs you]"), view.screen());
  view.send("4", tab);
  await view.ready("[4 Tasks]");
  assert(view.screen().includes("[All Projects]"), view.screen());
});

test("Right does nothing on a row without a target", async t => {
  const fx = await fixture(t);
  const view = ui(t, fx);
  await view.ready("Nothing needs you right now");
  view.send("4");
  await view.ready("[4 Tasks]");
  const before = view.screen();
  view.send(right);
  assert.equal(view.screen(), before);
  const task = await add(fx.client, fx.project, "Alpha", { status: "in-progress" });
  view.send("r");
  await view.ready("Alpha");
  view.send(right);
  await view.ready("←/⌫ back");
  const reader = view.screen();
  view.send(right);
  assert.equal(view.screen(), reader);
  assert(task.id);
});

test("segments cycle with v and show counts", async t => {
  const fx = await fixture(t);
  await startFlow(fx.client, fx.project, "Running one");
  await startFlow(fx.client, fx.project, "Waiting one", "crew");
  const view = ui(t, fx);
  await view.ready("Running one");
  view.send("5");
  await view.ready("[Active 2]");
  view.send("v");
  await view.ready("[Waiting 1]");
  view.send("v");
  await view.ready("[Running 1]");
  view.send("V");
  await view.ready("[Waiting 1]");
  view.send("f");
  assert(!view.screen().includes("Filter"), view.screen());
});

test("segments wrap from the last to the first and back", async t => {
  const fx = await fixture(t);
  await startFlow(fx.client, fx.project, "Running one");
  await startFlow(fx.client, fx.project, "Waiting one", "crew");
  const view = ui(t, fx);
  await view.ready("Running one");
  view.send("5");
  await view.ready("[Active 2]");
  view.send("V");
  await view.ready("[All 2]");
  view.send("v");
  await view.ready("[Active 2]");
});

test("project tabs wrap from the first to the last and back", async t => {
  const fx = await fixture(t);
  const second = await registerProject(fx, join(fx.dir, "second"), "SECOND");
  const session = createWorkbenchSession();
  session.projects.push(second);
  const view = ui(t, fx, { session });
  await view.ready("[project");
  view.send(shiftTab);
  await view.ready("[All Projects]");
  view.send(shiftTab);
  await view.ready("[second]");
  view.send(tab);
  await view.ready("[All Projects]");
});

test("a single choice field with no value steps from before its first choice", async t => {
  const fx = await fixture(t);
  await add(fx.client, fx.project, "Crack", { type: "defect", status: "in-progress" });
  const view = ui(t, fx);
  await view.ready("Crack");
  view.send("4");
  await view.ready("e edit");
  view.send("e", tab, tab, tab, tab, tab);
  await view.ready("Severity");
  view.send(left);
  await view.ready("←  High  →");
});

test("task keys match the web and the TUI", async t => {
  const fx = await fixture(t);
  const { project, client } = fx;
  await add(client, project, "Alpha", { status: "in-progress" });
  await add(client, project, "Bravo", { status: "in-progress" });
  const decision = await add(client, project, "Which?", { type: "decision", options: ["a", "b"] });
  const view = ui(t, fx);
  await view.ready("Which?");
  view.send("4");
  await view.ready("[4 Tasks]");
  await view.ready("e edit");
  for (const [key, heading] of [["e", "Edit task"], ["s", "Change status"], ["c", "Add note"], ["n", "New child"], ["l", "Link to another task"],
    ["x", "Archive branch"], ["L", "Append root log"], ["N", "New task"]]) {
    view.send(key);
    assert(view.screen().includes(heading + "  ·"), key + "\n" + view.screen());
    view.send(f2);
    await view.ready("e edit");
  }
  view.send("a");
  assert(view.screen().includes("Actions"), view.screen());
  view.send(f1);
  const reader = ui(t, fx);
  await reader.ready("Which?");
  reader.send(enter);
  await reader.ready("1–9 choose");
  reader.send("a");
  assert.match(reader.screen(), /w\s+Write answer/);
  reader.send(back, "w");
  await reader.ready("Write answer");
  assert(decision.id);
  await client.decisions.taskAnswerJson(input(DecisionService.methods.taskanswer.In, {
    project, task: decision.id, author: owner, answer: new Answer_Choice(1n), ifRevision: undefined, requestKey: undefined,
  }));
  assert(TaskService);
});

test("tab names follow the scope", async t => {
  const fx = await fixture(t);
  await add(fx.client, fx.project, "Alpha", { status: "in-progress" });
  const project = ui(t, fx);
  await project.ready("Alpha");
  assert(project.screen().includes("[1 Needs you]  2 Decisions  3 Timeline  4 Tasks  5 Flows  6 Files"), project.screen());
  const all = ui(t, fx, { currentProject: () => undefined });
  await all.ready("Alpha");
  assert(all.screen().includes("[1 Needs you]  2 Decisions  3 Timeline  4 All tasks  5 All flows  6 All projects"), all.screen());
});

test("Tab cycles scope in Projects and the reader; g and G jump through lists, actions and detail", async t => {
  const fx = await fixture(t);
  const desc = Array.from({ length: 45 }, (_, i) => `Paragraph ${i}`).join("\n\n");
  for (const title of ["Alpha", "Beta"]) await add(fx.client, fx.project, title, { status: "in-progress", desc });
  const { ready, send, screen } = ui(t, fx);
  await ready("Alpha");
  send("p");
  await ready("Register project…");
  send(shiftTab);
  await ready("[All Projects]");
  send(tab);
  await ready("[1 Needs you]");
  send("4", "G");
  await ready("[4 Tasks]");
  send("G");
  await ready("2/2");
  send("g");
  await ready("1/2");
  send("\x1b[103;2u");
  await ready("2/2");
  send("?", "G");
  assert.match(screen(), /Actions  ·  (\d+)\/\1/);
  send("g");
  await ready("Actions  ·  1/");
  send(back, enter, "G");
  await ready("Paragraph 44");
  send("g");
  await ready("Paragraph 0");
  send(shiftTab);
  await ready("[All Projects]");
  send(tab);
  await ready("[project");
  assert(screen().includes("←/⌫ back"));
});

test("actions list segments and key references, and palette shows view, Search and details keys", async t => {
  const fx = await fixture(t);
  await add(fx.client, fx.project, "Alpha", { status: "in-progress" });
  const view = ui(t, fx);
  const { choose, pane, ready, screen, send } = view;
  await ready("Alpha");
  send("4");
  await ready("e edit");
  send("?");
  await ready("Segment: All");
  send("G");
  await ready("Maximize or restore");
  const keys = pane.render(140).filter(line => line.trimEnd().endsWith("Keys │"));
  assert.equal(keys.length, 7);
  assert.match(keys.find(line => line.includes("Select or scroll")), /↑\/↓ {2}Select or scroll \(k\/j\)/);
  send(back);
  choose("Maximize or restore");
  await ready("F4 Maximize");
  choose("Select or scroll (k/j)");
  assert(!screen().includes("Actions  ·"));
  send(":");
  const palette = pane.render(140).join("\n");
  for (const [key, label] of [["1", "Needs you"], ["2", "Decisions"], ["3", "Timeline"], ["4", "Tasks"], ["5", "Flows"], ["6", "Files"], ["/", "Search"], ["d", "Hide details pane"]]) {
    assert.match(palette, new RegExp(`(?:▌ |  )${key} +${label}`));
  }
  assert(!isSelected(palette, "Hide details pane"));
});
