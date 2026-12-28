import assert from "node:assert/strict";
import test from "node:test";
import { join } from "node:path";
import { input, Answer_Choice, Answer_Literal, DecisionService } from "ori-api";
import { surveyFlow, add, enter, listPane, owner, registerProject, startFlow, ui } from "./ui-support.mjs";
import { fixture } from "../../tests/fixture.mjs";


async function answered(t, answer) {
  const fx = await fixture(t);
  const decision = await add(fx.client, fx.project, "Which way?", { type: "decision", options: ["north", "south"] });
  await fx.client.decisions.taskAnswerJson(input(DecisionService.methods.taskanswer.In, {
    project: fx.project, task: decision.id, author: owner, answer, ifRevision: undefined, requestKey: undefined,
  }));
  const view = ui(t, fx);
  await view.ready("Nothing needs you right now");
  view.send("2");
  await view.ready("Decisions");
  view.send("v");
  await view.ready("Answered · Decision");
  view.send(enter);
  await view.ready("south");
  return view.screen().split("\n");
}

// Once answered, the chosen option is marked instead of Recommended.
test("an answered decision marks the chosen option", async t => {
  const lines = await answered(t, new Answer_Choice(2n));
  assert(lines.find(line => line.includes("2  south")).includes("Chosen"), lines.join("\n"));
  assert(!lines.find(line => line.includes("1  north")).includes("Chosen"), lines.join("\n"));
  assert(!lines.some(line => line.includes("Recommended")), lines.join("\n"));
});

test("a written answer marks no option", async t => {
  const lines = await answered(t, new Answer_Literal("east"));
  assert(!lines.some(line => line.includes("Chosen") || line.includes("Recommended")), lines.join("\n"));
});

// A flow row keeps its state when the title leaves no room for the full form.
test("flow rows keep a state at 80 and 60 columns", async t => {
  const fx = await fixture(t);
  const running = await startFlow(fx.client, fx.project, "Inspect the second approach light and report back");
  const waiting = await startFlow(fx.client, fx.project, "Confirm the light characteristic with the harbour master", "harbour-master-reply");
  const view = ui(t, fx);
  await view.ready("Inspect the second");
  view.send("5");
  await view.ready("Confirm the light");
  for (const width of [80, 60]) {
    const rows = listPane(view, width).filter(line => /[●◐] \S+-T-\d/.test(line));
    assert.equal(rows.length, 2, width + "\n" + rows.join("\n"));
    assert(rows.some(line => line.includes("● " + running.task.id)), width + "\n" + rows.join("\n"));
    assert(rows.some(line => line.includes("◐ " + waiting.task.id)), width + "\n" + rows.join("\n"));
  }
});

// A shared label wider than the cap stays whole while the state leaves room for it.
test("a shared label wider than the cap stays whole", async t => {
  const fx = await fixture(t);
  for (const [parent, key] of [["alphabetical", "ALA"], ["alphanumeric", "ALN"]]) {
    const path = await registerProject(fx, join(fx.dir, parent, "harbour"), key);
    await surveyFlow(fx.client, path);
  }
  const view = ui(t, fx, { currentProject: () => undefined });
  await view.ready("Survey run");
  view.send("5");
  await view.ready("await: access");
  for (const width of [117, 124]) {
    const rows = listPane(view, width).filter(left => left.includes("await"));
    assert.equal(rows.length, 2, width + "\n" + rows.join("\n"));
    const labels = rows.map(left => left.match(/\S*\/harbour|harbour/)?.[0]);
    for (const [id, label] of [["ALA-T-1", width === 117 ? "alphabet…" : "alphabetic…"], ["ALN-T-1", width === 117 ? "alphanum…" : "alphanumer…"]]) {
      assert.equal(labels[rows.findIndex(row => row.includes(id))], label + "/harbour");
    }
    assert.equal(new Set(labels).size, 2, width + "\n" + rows.join("\n"));
    assert(labels.every(label => label.startsWith("alpha") && label !== "harbour" && label.length > "alpha…/harbour".length), width + "\n" + rows.join("\n"));
  }
});
