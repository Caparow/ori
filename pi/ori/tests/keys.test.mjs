import assert from "node:assert/strict";
import test from "node:test";
import { input, DecisionService, TaskService, Answer_Choice } from "ori-api";
import { add, enter, left, owner, right, startFlow, ui } from "./ui-support.mjs";
import { fixture } from "../../tests/fixture.mjs";


test("digit keys open views", async t => {
  const fx = await fixture(t);
  await add(fx.client, fx.project, "Alpha", { status: "in-progress" });
  const view = ui(t, fx);
  await view.ready("Alpha");
  for (const [key, tab] of [["4", "[Tasks]"], ["5", "[Flows]"], ["2", "[Decisions]"], ["3", "[Timeline]"], ["6", "[Files]"], ["1", "[Needs you]"]]) {
    view.send(key);
    await view.ready(tab);
  }
  const all = ui(t, fx, { currentProject: () => undefined });
  await all.ready("Alpha");
  all.send("4");
  await all.ready("[All tasks]");
  all.send("5");
  await all.ready("[All flows]");
  all.send("6");
  await all.ready("[All projects]");
});

test("slash opens the Search page", async t => {
  const fx = await fixture(t);
  await add(fx.client, fx.project, "Alpha", { status: "in-progress" });
  const view = ui(t, fx);
  await view.ready("Alpha");
  assert(!view.screen().split("\n")[3].includes("Search"), view.screen());
  view.send("/", ..."Alpha", enter);
  await view.ready("‹ Search ›");
});

test("arrows go back and open in lists", async t => {
  const fx = await fixture(t);
  await add(fx.client, fx.project, "Alpha", { status: "in-progress", desc: "Detail text" });
  const view = ui(t, fx);
  await view.ready("Alpha");
  view.send("4");
  await view.ready("[Tasks]");
  await view.ready("e edit");
  view.send(right);
  await view.ready("←/⌫ back");
  assert(view.screen().includes("Detail text"), view.screen());
  view.send(left);
  await view.ready("↵ detail");
  view.send(left);
  assert(view.screen().includes("[Tasks]"), view.screen());
  view.send("\t");
  await view.ready("[All tasks]");
});

test("Right does nothing on a row without a target", async t => {
  const fx = await fixture(t);
  const view = ui(t, fx);
  await view.ready("Nothing needs you right now");
  view.send("4");
  await view.ready("[Tasks]");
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
  await view.ready("Active (2)");
  view.send("v");
  await view.ready("Waiting (1)");
  view.send("v");
  await view.ready("Running (1)");
  view.send("V");
  await view.ready("Waiting (1)");
  view.send("f");
  assert(!view.screen().includes("Filter"), view.screen());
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
  await view.ready("[Tasks]");
  await view.ready("e edit");
  for (const [key, heading] of [["e", "Edit task"], ["s", "Change status"], ["c", "Add note"], ["n", "New child"], ["l", "Link to another task"],
    ["x", "Archive branch"], ["L", "Append root log"], ["N", "New task"]]) {
    view.send(key);
    assert(view.screen().includes(heading + "  ·"), key + "\n" + view.screen());
    view.send("\x1bOQ");
    await view.ready("e edit");
  }
  view.send("a");
  assert(view.screen().includes("Actions"), view.screen());
  view.send("\x1bOP");
  const reader = ui(t, fx);
  await reader.ready("Which?");
  reader.send(enter);
  await reader.ready("1–9 choose");
  reader.send("a");
  assert(reader.screen().includes("w  Write answer"), reader.screen());
  reader.send("\x7f", "w");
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
  assert(project.screen().includes("[Needs you]  Decisions  Timeline  Tasks  Flows  Files"), project.screen());
  const all = ui(t, fx, { currentProject: () => undefined });
  await all.ready("Alpha");
  assert(all.screen().includes("[Needs you]  Decisions  Timeline  All tasks  All flows  All projects"), all.screen());
});
