import assert from "node:assert/strict";
import test from "node:test";
import { ArtifactService, input, TaskService } from "ori-api";
import { inspect } from "../dist/ui/inspect.js";
import { fixture } from "../../tests/fixture.mjs";
import { add, browse, clickCell, back, enter, isSelected, left, listing, owner, right, startFlow, tab, shiftTab, ui } from "./ui-support.mjs";

async function link(client, project, task, target) {
  await client.tasks.taskLinkJson(input(TaskService.methods.tasklink.In, { project, task, relation: "block", targets: [target], author: owner }));
}

test("Work lists direct subtasks and links before notes, branch decisions, files, log, flow and timeline", async t => {
  const { client, project } = await fixture(t);
  const { task: root } = await startFlow(client, project, "Harbour");
  const child = await add(client, project, "Breakwater", { parent: root.id });
  await add(client, project, "Rocks", { parent: child.id });
  const decision = await add(client, project, "Which side?", { parent: child.id, type: "decision" });
  const peer = await add(client, project, "Ferry");
  await link(client, project, root.id, peer.id);
  await client.tasks.taskNoteJson(input(TaskService.methods.tasknote.In, { project, task: root.id, text: "Plan", author: owner }));
  await client.tasks.taskLogJson(input(TaskService.methods.tasklog.In, { project, task: root.id, text: "Started", author: owner }));
  await client.artifacts.artifactLinkJson(input(ArtifactService.methods.artifactlink.In,
    { project, task: child.id, name: "plan", location: "https://example.invalid/plan", author: owner }));
  const { rows } = await browse(client, { ...listing, project });
  const detail = async id => (await inspect(client, rows.find(row => row.id === id), true)).sections;
  const sections = await detail(root.id);
  assert.deepEqual([...new Set(sections.map(s => s.label))], ["Subtasks", "Subtask", "Links", "Blocks", "Notes", "Note",
    "Decisions", "Open decisions", "Decision", "Files", "File", "Log", "Flow", "Flow timeline", "Timeline"]);
  assert.deepEqual(sections.filter(s => s.heading).map(s => s.body), ["[0/1]", "1", "1", "1", "1", "1"]);
  assert.deepEqual(sections.filter(s => s.open).map(s => [s.open.kind, s.open.id, s.open.project]),
    [["subtask", child.id, project], ["link", peer.id, project], ["decision", decision.id, project]]);
  assert.equal((await detail(child.id))[0].open.id, root.id);
  assert.equal(sections.find(s => s.label === "Blocks").open.title, peer.title);
  assert.equal((await detail(peer.id)).find(s => s.label === "Blocked by").open.id, root.id);
});

test("historical branches retain subtasks and decision-only branches omit the heading", async t => {
  const { client, project } = await fixture(t);
  const root = await add(client, project, "Pier");
  const child = await add(client, project, "Rail", { parent: root.id });
  await add(client, project, "Colour?", { parent: child.id, type: "decision" });
  await client.tasks.taskArchiveJson(input(TaskService.methods.taskarchive.In, { project, task: root.id, author: owner, archiveDisposition: "cancelled" }));
  const folds = new Map([[JSON.stringify([project, root.id, "task", root.id]), false]]);
  const { rows } = await browse(client, { ...listing, project, tasks: "archived" }, { folds });
  const sections = async id => (await inspect(client, rows.find(row => row.id === id), true)).sections;
  assert.equal((await sections(root.id)).find(s => s.open?.kind === "subtask")?.open.id, child.id);
  assert(!(await sections(child.id)).some(s => s.label === "Subtasks"));
});

test("braces wrap, prose scrolls independently and chained hops restore reader focus and scroll", async t => {
  const fx = await fixture(t);
  const { client, project } = fx;
  const root = await add(client, project, "Harbour", { status: "in-progress", desc: "Survey the pier.\n\n".repeat(30) });
  const child = await add(client, project, "Landing", { parent: root.id });
  const { task: peer } = await startFlow(client, project, "Ferry", "crew");
  await link(client, project, child.id, peer.id);
  await client.tasks.taskNoteJson(input(TaskService.methods.tasknote.In, { project, task: root.id, text: "Survey complete", author: owner }));
  const view = ui(t, fx, { rows: 24 });
  await view.ready("Harbour");
  view.send("4");
  await view.ready("[4 Tasks]");
  if (!isSelected(view.screen(), "Harbour")) view.send("j");
  await view.ready("description");
  assert(!view.screen().includes("} next link"));
  view.send(enter, "}");
  assert(isSelected(view.screen(), child.id), view.screen());
  assert(view.screen().includes("→/Enter open"));
  view.send("g");
  assert(!isSelected(view.screen(), child.id));
  view.send("G");
  assert(isSelected(view.screen(), child.id));
  const bottom = view.screen();
  view.send("k");
  const before = view.screen();
  assert.notEqual(before, bottom);
  assert(isSelected(before, child.id), before);
  view.send(enter);
  await view.ready("Parent");
  view.send("{");
  const onLink = view.screen();
  assert(isSelected(onLink, "Blocks"));
  view.send("}");
  assert(isSelected(view.screen(), "Parent"));
  view.send("{", right);
  await view.ready("[Work]");
  view.send(shiftTab, shiftTab);
  await view.ready("await: crew");
  view.send(left, right);
  await view.ready("Landing");
  assert.equal(view.screen(), onLink, "Right waits until the previous reader's links are loaded");
  view.send(back);
  await view.ready("Subtasks");
  assert.equal(view.screen(), before);
  view.send(back, enter);
  assert(!view.screen().includes("→/Enter open"));
});

test("animation preserves manual scroll away from a focused reference; a resize recenters it", async t => {
  const fx = await fixture(t);
  const { client, project } = fx;
  const { task } = await startFlow(client, project, "Survey");
  await add(client, project, "Landing", { parent: task.id });
  await client.tasks.taskNoteJson(input(TaskService.methods.tasknote.In, { project, task: task.id, text: "Survey notes\n\n".repeat(40) + "End of note", author: owner }));
  let tick;
  const clock = { every(callback, ms) {
    assert.equal(ms, 250);
    tick = callback;
    return () => { tick = undefined; };
  } };
  const view = ui(t, fx, { animate: true, clock, rows: 24 });
  await view.ready("Landing");
  view.send(enter, "}");
  assert(isSelected(view.screen(), "Landing"));
  view.send("G");
  assert(view.screen().includes("End of note"));
  tick();
  const after = view.screen();
  assert(!isSelected(after, "Landing") && after.includes("End of note"), after);
  assert(isSelected(view.pane.render(80).join("\n"), "Landing"));
});

test("decision staging overrides link focus and leaves no active link after cancellation", async t => {
  const fx = await fixture(t);
  const parent = await add(fx.client, fx.project, "Pier");
  await add(fx.client, fx.project, "Route?", { type: "decision", parent: parent.id, options: ["North", "South"] });
  const view = ui(t, fx);
  await view.ready("Route?");
  view.send(enter);
  for (const [key, option] of [["2", "▸ 2  South"], ["1", "▸ 1  North"]]) {
    view.send("}");
    assert(isSelected(view.screen(), "Parent"));
    view.send(key, "{");
    assert(view.screen().includes(option), view.screen());
    assert(!view.screen().includes("next link"));
    view.send(back);
    await view.ready("1–9 choose");
    assert(!view.screen().includes("→/Enter open"));
  }
  view.send("o");
  await view.ready("[Work]");
  view.send(tab);
  await view.ready("Open decisions");
});

for (const width of [100, 80]) test(`link clicks open and wheels scroll the ${width === 100 ? "split preview" : "expanded reader"}`, async t => {
  const fx = await fixture(t);
  const root = await add(fx.client, fx.project, "Pier", { status: "in-progress" });
  const child = await add(fx.client, fx.project, "Railing", { parent: root.id });
  await fx.client.tasks.taskNoteJson(input(TaskService.methods.tasknote.In, { project: fx.project, task: root.id, text: "Long note\n\n".repeat(40), author: owner }));
  const view = ui(t, fx, { rows: 24 });
  await view.ready("Pier");
  if (width === 80) view.send(enter);
  const point = () => {
    const lines = view.pane.render(width);
    const y = lines.findIndex(line => line.includes("Subtask ") && line.includes(child.id));
    assert(y >= 0, lines.join("\n"));
    return { x: width - 4, y, width, height: lines.length, button: "left" };
  };
  const before = point();
  view.pane.handleMouse({ ...before, type: "wheel", wheelDelta: 1 });
  const after = point();
  assert.equal(after.y, before.y - 1);
  clickCell(view.pane, after);
  await view.ready("Parent");
  view.send(back);
  await view.ready("Subtask ");
  assert.equal(point().y, after.y);
});
