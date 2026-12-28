import assert from "node:assert/strict";
import test from "node:test";
import { visibleWidth } from "@earendil-works/pi-tui";
import { input, Refusal, TaskService } from "ori-api";
import { visibleIndex } from "../dist/ui/browse.js";
import { createWorkbenchSession } from "../dist/ui/index.js";
import { fixture } from "../../tests/fixture.mjs";
import { add, clickCell, counted, down, f2, isSelected, left, listPane, owner, registerProject, right, save, tab, ui } from "./ui-support.mjs";

const WIDTH = 106;

// The tree rows of the list, from the disclosure on: indent, disclosure and title.
const tree = view => listPane(view, WIDTH).map(line => line.match(/^[ │▌]*(?:[├└] )?([▾▸·]) \S+ ◌ (\S+)/)).filter(Boolean).map(([, mark, title]) => mark + title);

// Pier holds Deck, which holds Plank, and Rail; Lamp stands beside Pier; Wreck is closed and holds Mast.
async function harbour(t, overrides = () => ({})) {
  const fx = await fixture(t);
  const { client, project } = fx;
  const task = (title, parent, extra) => add(client, project, title, { parent: parent?.id, ...extra });
  const pier = await task("Pier");
  const deck = await task("Deck", pier);
  const plank = await task("Plank", deck);
  const rail = await task("Rail", pier);
  const lamp = await task("Lamp");
  const wreck = await task("Wreck", undefined, { status: "in-progress" });
  const mast = await task("Mast", wreck);
  for (const { id } of [mast, wreck]) await close(fx, id);
  const reads = counted(fx, "/taskList");
  const view = ui(t, fx, { ...reads, ...overrides(fx) });
  async function refresh() {
    const previous = reads.bodies.length;
    view.send("r");
    await view.ready("Lamp");
    assert(reads.bodies.length > previous, "task list refreshed");
  }
  await view.ready("Nothing needs you right now");
  view.send("4");
  await view.ready("Lamp");
  return { fx, view, refresh, pier, deck, plank, rail, lamp, wreck };
}

const close = (fx, task) => fx.client.tasks.taskUpdateJson(input(TaskService.methods.taskupdate.In, { project: fx.project, task, status: "closed", disposition: "completed", author: owner }));

async function select(view, title) {
  view.send("g");
  for (let i = 0; i < 10 && !isSelected(listPane(view, WIDTH).join("\n"), title); i++) view.send(down);
  assert(isSelected(listPane(view, WIDTH).join("\n"), title), view.screen());
}

// The newest root stands first.
const OPEN_TREE = ["·Lamp", "▾Pier", "▾Deck", "·Plank", "·Rail"];
const DECK_FOLDED = ["·Lamp", "▾Pier", "▸Deck", "·Rail"];
const PIER_FOLDED = ["·Lamp", "▸Pier"];

test("Left folds a branch, then goes to the parent, then back; Right unfolds, then goes to the first child, then opens", async t => {
  const { view } = await harbour(t);
  assert.deepEqual(tree(view), OPEN_TREE);
  await select(view, "Plank");
  view.send(left);
  assert(isSelected(view.screen(), "Deck"), view.screen());
  view.send(left);
  assert.deepEqual(tree(view), DECK_FOLDED);
  assert(isSelected(view.screen(), "Deck"));
  view.send(left);
  assert(isSelected(view.screen(), "Pier"), view.screen());
  view.send(left);
  assert.deepEqual(tree(view), PIER_FOLDED);
  await view.ready(" 2/2 ");
  view.send(right);
  assert.deepEqual(tree(view), DECK_FOLDED);
  assert(isSelected(view.screen(), "Pier"));
  view.send(right, right);
  assert.deepEqual(tree(view), OPEN_TREE);
  view.send(right);
  assert(isSelected(view.screen(), "Plank"), view.screen());
  await view.ready("e edit");
  view.send(right);
  await view.ready("←/Bksp back");
  view.send(left);
  await view.ready("Enter open");
  await select(view, "Pier");
  view.send(left, left);
  await view.ready("[1 Needs you]");
});

test("a click on the disclosure selects the branch and folds or unfolds it", async t => {
  const { view } = await harbour(t);
  await select(view, "Lamp");
  const at = (title, offset) => {
    const lines = view.pane.render(WIDTH);
    const y = lines.findIndex(line => line.includes("◌ " + title));
    const mark = lines[y].match(/[▾▸]/);
    return { x: visibleWidth(lines[y].slice(0, mark.index)) + offset, y, width: WIDTH, height: lines.length, button: "left" };
  };
  for (const offset of [-1, 0, 1]) {
    clickCell(view.pane, at("Deck", offset));
    assert.deepEqual(tree(view), DECK_FOLDED, String(offset));
    clickCell(view.pane, at("Deck", offset));
    assert.deepEqual(tree(view), OPEN_TREE, String(offset));
  }
  assert(isSelected(view.screen(), "Deck"), view.screen());
  await select(view, "Lamp");
  clickCell(view.pane, at("Deck", 2));
  assert(isSelected(view.screen(), "Deck"), view.screen());
  assert.deepEqual(tree(view), OPEN_TREE);
  await select(view, "Plank");
  clickCell(view.pane, at("Pier", 0));
  assert(isSelected(view.screen(), "Pier"), view.screen());
  assert.deepEqual(tree(view), PIER_FOLDED);
  await view.ready("progress    [0/2]");
});

test("a folded branch stays folded after a refresh, a live update, a change of view and in a new pane", async t => {
  const session = createWorkbenchSession();
  const { fx, view, refresh } = await harbour(t, () => ({ session }));
  await select(view, "Deck");
  view.send(left);
  await refresh();
  assert.deepEqual(tree(view), DECK_FOLDED);
  await add(fx.client, fx.project, "Buoy");
  view.pane.refresh();
  await view.ready("Buoy");
  assert.deepEqual(tree(view), ["·Buoy", ...DECK_FOLDED]);
  assert(isSelected(view.screen(), "Deck"));
  view.send("2");
  await view.ready("[2 Decisions]");
  view.send("4");
  await view.ready("Lamp");
  assert.deepEqual(tree(view), ["·Buoy", ...DECK_FOLDED]);
  const reopened = ui(t, fx, { session });
  await reopened.ready("Nothing needs you right now");
  reopened.send("4");
  await reopened.ready("Lamp");
  assert.deepEqual(tree(reopened), ["·Buoy", ...DECK_FOLDED]);
});

test("a project's tree starts with closed and archived branches folded, and a branch that closes later stays as it was", async t => {
  const { fx, view, refresh, plank, deck } = await harbour(t);
  view.send("v");
  await view.ready("Wreck");
  assert.deepEqual(tree(view), [...OPEN_TREE, "▸Wreck"]);
  for (const { id } of [plank, deck]) await close(fx, id);
  await refresh();
  assert.deepEqual(tree(view), [...OPEN_TREE, "▸Wreck"]);
  await fx.client.tasks.taskArchiveJson(input(TaskService.methods.taskarchive.In, { project: fx.project, task: (await add(fx.client, fx.project, "Hull")).id, author: owner, archiveDisposition: "cancelled" }));
  view.send("v");
  await view.ready("Hull");
  assert.deepEqual(tree(view), ["·Hull"]);
});

test("All Projects starts unfolded and keeps its own folds; its headings count the folded tasks", async t => {
  const { fx, view } = await harbour(t);
  const other = await registerProject(fx, fx.dir + "/beacon", "BCN");
  await add(fx.client, other, "Relay");
  await select(view, "Pier");
  view.send(left);
  assert.deepEqual(tree(view), PIER_FOLDED);
  view.send(tab);
  await view.ready("Relay");
  view.send("v");
  await view.ready("Mast");
  assert.deepEqual(tree(view), [...OPEN_TREE, "▾Wreck", "·Mast", "·Relay"]);
  assert(view.screen().includes("project · 7 tasks · all"), view.screen());
  await select(view, "Wreck");
  view.send(left);
  assert.deepEqual(tree(view), [...OPEN_TREE, "▸Wreck", "·Relay"]);
  assert(view.screen().includes("project · 7 tasks · all"), view.screen());
});

test("a filtered tree is shown in full, folds nothing and moves between parent and first child", async t => {
  const { view } = await harbour(t);
  await select(view, "Pier");
  view.send(left);
  assert.deepEqual(tree(view), PIER_FOLDED);
  view.send("f", right, save);
  await view.ready("Plank");
  assert.deepEqual(tree(view), OPEN_TREE);
  await select(view, "Pier");
  view.send(right);
  assert(isSelected(view.screen(), "Deck"), view.screen());
  view.send(left);
  assert(isSelected(view.screen(), "Pier"), view.screen());
  await select(view, "Lamp");
  const lines = view.pane.render(WIDTH);
  const y = lines.findIndex(line => line.includes("▾"));
  clickCell(view.pane, { x: lines[y].indexOf("▾"), y, width: WIDTH, height: lines.length, button: "left" });
  assert(isSelected(view.screen(), "Pier"), view.screen());
  assert.deepEqual(tree(view), OPEN_TREE);
});

test("a remembered task inside a folded branch gives the selection to its nearest visible ancestor", async t => {
  const session = createWorkbenchSession();
  const { fx, view, pier, deck } = await harbour(t, () => ({ session }));
  await select(view, "Plank");
  view.send("2");
  await view.ready("[2 Decisions]");
  for (const { id } of [deck, pier]) session.folds.project.set(JSON.stringify([fx.project, id, "task", id]), true);
  view.send("4");
  await view.ready("Lamp");
  assert.deepEqual(tree(view), PIER_FOLDED);
  assert(isSelected(view.screen(), "Pier"), view.screen());
  await view.ready("progress    [0/2]");
});

test("the folds of a project that is no longer listed are dropped", async t => {
  const session = createWorkbenchSession();
  const { fx, view } = await harbour(t, () => ({ session }));
  await select(view, "Pier");
  view.send(left);
  session.folds.project.set(JSON.stringify(["/gone", "GONE-T-1", "task", "GONE-T-1"]), true);
  view.send("r");
  await view.ready("Lamp");
  assert.deepEqual([...session.folds.project.keys()].filter(key => JSON.parse(key)[0] !== fx.project), []);
  assert.deepEqual(tree(view), PIER_FOLDED);
});

test("a task hidden more than one level deep gives its place to the nearest visible ancestor", () => {
  const row = (key, depth) => ({ key, depth });
  const all = [row("pier", 0), row("deck", 1), row("plank", 2), row("nail", 3), row("lamp", 0)];
  assert.equal(visibleIndex({ rows: [all[0], all[4]], all }, "nail"), 0);
  assert.equal(visibleIndex({ rows: [all[0], all[1], all[4]], all }, "nail"), 1);
  assert.equal(visibleIndex({ rows: all, all }, "gone"), -1);
});

test("inside an archived branch the subtasks that hold others start folded too, whatever their status", async t => {
  const fx = await fixture(t);
  const { client, project } = fx;
  const root = await add(client, project, "Wreck", { status: "in-progress" });
  const mast = await add(client, project, "Mast", { parent: root.id });
  await add(client, project, "Sail", { parent: mast.id });
  await client.tasks.taskArchiveJson(input(TaskService.methods.taskarchive.In, { project, task: root.id, author: owner, archiveDisposition: "cancelled" }));
  const view = ui(t, fx);
  await view.ready("Nothing needs you right now");
  view.send("4", "V");
  await view.ready("Wreck");
  assert.deepEqual(tree(view), ["▸Wreck"]);
  view.send(right);
  await view.ready("Mast");
  assert.deepEqual(tree(view), ["▾Wreck", "▸Mast"]);
});

test("a task that left the list while it was edited stays listed when another branch is folded", async t => {
  let refused = false;
  const refuse = async () => { throw new Refusal({ code: "internal", message: "Refused", fix: "" }, 400); };
  const refusing = new Proxy({}, { get: () => new Proxy({}, { get: () => refuse }) });
  const { fx, view, lamp } = await harbour(t, fixture => ({ client: signal => refused ? refusing : fixture.daemon.client(signal) }));
  await select(view, "Lamp");
  await view.ready("e edit");
  view.send("e");
  await view.ready("Edit");
  await close(fx, lamp.id);
  view.pane.refresh();
  await view.ready("Changed elsewhere");
  refused = true;
  view.send(f2);
  await view.ready("Pier");
  assert.deepEqual(tree(view), OPEN_TREE);
  view.send(down, left);
  assert.deepEqual(tree(view), PIER_FOLDED);
});
