import assert from "node:assert/strict";
import test from "node:test";
import { stripTerminalSequences } from "@earendil-works/pi-tui";
import { initialRoute } from "../dist/ui/browse.js";
import { presentDetail } from "../dist/ui/render.js";
import { inspect } from "../dist/ui/inspect.js";
import { flowRole } from "../dist/ui/vocabulary.js";
import { fixture, until } from "../../tests/fixture.mjs";
import { createWorkbenchSession } from "../dist/ui/index.js";
import { activeTask, projectStatus, add, back, browsedScreen, down, enter, fakeTheme, frame, isSelected, listPane, lostProject, unwrapped, pageDown, startFlow, ui, up } from "./ui-support.mjs";

test("the status shortens to its bracket form before the title is cut, selected row included", async t => {
  const fx = await fixture(t);
  const parent = await add(fx.client, fx.project, "Replace the harbour beacon lamp", { status: "in-progress" });
  await add(fx.client, fx.project, "Lamp housing", { parent: parent.id, status: "planned" });
  await add(fx.client, fx.project, "Lamp wiring", { parent: parent.id, status: "planned" });
  const view = ui(t, fx);
  await view.ready(parent.id);
  view.send("4");
  await view.ready("[4 Tasks]");
  for (const width of [40, 50]) {
    const row = listPane(view, width).find(line => line.includes(parent.id));
    assert(row.includes("▌") && row.includes(width === 40 ? "Replace the harb…" : "Replace the harbour …"), row);
    assert(row.includes("[◐]") && !row.includes("In progress"), width + "\n" + listPane(view, width).join("\n"));
  }
});

test("Tab from a project's Files view opens the All projects view", async t => {
  const fx = await fixture(t);
  const view = ui(t, fx);
  await view.ready("Nothing needs you right now");
  view.send("6");
  await view.ready("[6 Files]");
  view.send("\t");
  await view.ready("[All Projects]");
  await view.ready("All projects");
  const screen = view.screen();
  assert(!screen.includes("[6 Files]") && !screen.includes("No items in this view"), screen);
});

test("a selected row keeps the colour of its flow mark", async t => {
  const fx = await fixture(t);
  await startFlow(fx.client, fx.project, "Pearl");
  const theme = fakeTheme("truecolor");
  const view = ui(t, fx, { theme });
  await view.ready("Pearl");
  view.send("4");
  await view.ready("[4 Tasks]");
  const row = view.pane.render(106).find(line => line.includes("▌") && line.includes("Pearl"));
  const beforeTitle = row.slice(0, row.indexOf("Pearl"));
  assert(beforeTitle.includes(theme.getFgAnsi(flowRole("running")) + "●"), JSON.stringify(row));
});

test("a selected row's faint flow mark does not leave the title faint", async t => {
  const fx = await fixture(t);
  await add(fx.client, fx.project, "Plain", { status: "in-progress" });
  const theme = fakeTheme("system");
  const view = ui(t, fx, { theme });
  await view.ready("Plain");
  view.send("4");
  await view.ready("[4 Tasks]");
  const row = view.pane.render(106).find(line => line.includes("▌") && line.includes("Plain"));
  const mark = row.indexOf("◌");
  assert(mark > 0, JSON.stringify(row));
  const between = row.slice(mark, row.indexOf("Plain"));
  assert(between.includes("\x1b[22m"), JSON.stringify(row));
});

test("the project list marks an unreadable project at every width and its reader gives cause, fix and retry", async t => {
  const fx = await fixture(t);
  const lost = await lostProject(fx, "lostone", "LOST");
  const session = createWorkbenchSession();
  session.projects.push(lost);
  const view = ui(t, fx, { session });
  await view.ready("Nothing needs you right now");
  view.send("p");
  await view.ready("Register project…");
  for (const width of [50, 80]) {
    const row = listPane(view, width).find(line => line.includes("lostone"));
    assert(row?.includes("!"), width + "\n" + view.pane.render(width).join("\n"));
  }
  for (let i = 0; i < 4 && !isSelected(view.screen(), "lostone"); i++) view.send(up);
  await until(() => view.pane.render(80).join("\n").includes("retry  "), "reader of the unreadable project");
  const reader = view.pane.render(80).join("\n");
  assert(reader.includes("the project folder is missing"), reader);
  assert(reader.includes("Check the project folder and restore access"), reader);
  assert(unwrapped(reader).includes("path        " + lost), reader);
  for (const label of ["retry", "error", "path"]) assert(reader.includes(label), label + "\n" + reader);
});

const LOST = ["lostone", "losttwo", "lostthree"];

test("the All Projects search footer counts the unavailable sources and names every one while the width allows", async t => {
  const { fx } = await activeTask(t, "Pearl");
  for (const name of LOST) await lostProject(fx, name, "LOST");
  const view = ui(t, fx, { currentProject: () => undefined });
  await view.ready("Pearl");
  view.send("/", ..."Pearl", enter);
  await view.ready("Partial search");
  const footer = width => view.pane.render(width).map(stripTerminalSequences).find(line => line.includes("Partial search"));
  const wide = footer(106);
  assert(wide.includes("Unavailable sources: 3"), wide);
  for (const name of LOST) assert(wide.includes(name), name + "\n" + wide);
  const narrow = footer(60);
  assert(narrow.includes("Unavailable sources: 3") && narrow.includes("…"), narrow);
});

async function threeLost(t, rows) {
  const fx = await fixture(t);
  await add(fx.client, fx.project, "Pearl question", { type: "decision", options: ["a", "b"] });
  for (const name of LOST) await lostProject(fx, name, "LOST");
  const view = ui(t, fx, { currentProject: () => undefined, rows });
  await view.ready("Unavailable projects: 3");
  return view;
}

const failures = ["/x/beacon", "/y/beacon"].map(project => ({ project, error: { cause: "Missing", fix: "Restore the folder" } }));
const timeline = { ...initialRoute(undefined), view: "Timeline" };

function timelineClient(unavailable) {
  return {
    projects: { projectStatusJson: async () => projectStatus({ counts: { attention: 0n }, projects: failures.map(({ project }) => ({ project })) }) },
    activity: { timelineJson: async () => ({ items: [], unavailable }) },
  };
}

test("a single failure keeps its distinct suffix, cause, fix and retry", async () => {
  const client = timelineClient(failures.slice(0, 1));
  const screen = await browsedScreen(timeline, [], failures.map(item => item.project), client);
  const text = frame(screen, 140, 32).rows.join("\n");
  for (const part of ["x/beacon could not be read", "Missing", "Restore the folder", "r retry"]) assert(text.includes(part), text);
});

test("unavailable projects keep distinct suffixes in the summary and reader", async () => {
  const client = timelineClient(failures);
  const screen = await browsedScreen(timeline, [], ["/x/beacon"], client);
  const row = screen.page.list.rows[0];
  const detail = presentDetail(await inspect(client, row, true));
  assert.deepEqual([row.title, ...detail.sections.map(section => section.body)], [
    "Unavailable projects: 2 · x/beacon, y/beacon",
    "x/beacon Missing.", "Restore the folder", "Press r to retry.", "",
    "y/beacon Missing.", "Restore the folder", "Press r to retry.",
  ]);
});

test("partial search names only failed projects by distinct suffix", async () => {
  const client = { search: { searchQueryJson: async () => ({ items: [], partial: true, unavailableCount: 2n, coverage: failures }) } };
  const screen = await browsedScreen({ ...initialRoute(undefined), view: "Search", query: "port" }, [], ["/x/beacon"], client);
  assert.deepEqual(screen.page.list.warnings, ["Partial search · Unavailable sources: 2 · x/beacon, y/beacon"]);
});

test("two or more unreadable projects collapse to one line that opens a list with cause, fix and retry", async t => {
  const view = await threeLost(t, 24);
  const list = view.pane.render(80).map(stripTerminalSequences);
  assert.equal(list.filter(line => line.includes("Unavailable projects: 3")).length, 1, list.join("\n"));
  assert(list.some(line => LOST.every(name => line.includes(name))), list.join("\n"));
  assert(!list.some(line => line.includes("could not be read")), list.join("\n"));
  assert(list.some(line => line.includes("▌") && line.includes("Unavailable projects")), list.join("\n"));
  view.send(down);
  assert(view.pane.render(80).length <= 24);
  await until(() => view.pane.render(80).map(stripTerminalSequences).some(line => line.includes("▌") && line.includes("Pearl question")), "the record selected");
  view.send(up, enter);
  await until(() => view.pane.render(80).map(stripTerminalSequences).join("\n").includes("Press r to retry."), "reader of the unavailable projects");
  const first = view.pane.render(80);
  view.send(pageDown);
  assert.notDeepEqual(view.pane.render(80), first);
  view.send("g");
  view.tui.terminal.rows = 64;
  const reader = view.pane.render(80).map(stripTerminalSequences).join("\n");
  view.tui.terminal.rows = 24;
  const blocks = reader.split("Press r to retry.");
  assert.equal(blocks.length, LOST.length + 1, reader);
  for (const name of LOST) {
    const block = blocks.find(text => text.includes(name + " the project folder is missing"));
    assert(block?.includes("Check the project folder"), reader);
  }
  for (const name of LOST) assert(reader.includes(name), name + "\n" + reader);
  assert(reader.split("Press r to retry.").length >= 4, reader);
  assert(reader.split("Check the project folder").length >= 4, reader);
  assert(list.some(line => line.includes("! Unavailable projects: 3 · lostone")), list.join("\n"));
  view.send(back);
  assert(view.pane.render(80).map(stripTerminalSequences).some(line => line.includes("Pearl question")), view.pane.render(80).join("\n"));
});

test("one unreadable project keeps its note", async t => {
  const fx = await fixture(t);
  await add(fx.client, fx.project, "Pearl question", { type: "decision", options: ["a", "b"] });
  await lostProject(fx, "lostone", "LOST");
  const view = ui(t, fx, { currentProject: () => undefined });
  await view.ready("lostone could not be read");
  assert(!view.screen().includes("Unavailable projects: 1 ·"), view.screen());
});
