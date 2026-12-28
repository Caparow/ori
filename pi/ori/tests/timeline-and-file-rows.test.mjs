import assert from "node:assert/strict";
import test from "node:test";
import { mkdir } from "node:fs/promises";
import { join } from "node:path";
import { visibleWidth } from "@earendil-works/pi-tui";
import { input, ActivityService, ArtifactService, FlowService, ProjectService, TaskService } from "ori-api";
import { DEFAULT_SEARCH, NO_TIMELINE_FILTER } from "../dist/ui/browse.js";
import { inspect } from "../dist/ui/inspect.js";
import { FILTER_SHEETS } from "../dist/ui/filters.js";
import { listRows } from "../dist/ui/rows.js";
import { add, browse, counted, enter, fakeTheme, freezeAtLatestEvent, listPane, listing as start, owner, right, ui } from "./ui-support.mjs";
import { fixture } from "../../tests/fixture.mjs";

test("timeline caps tag edits inline and expands all tags, including pinned combined updates", async t => {
  const { client, project } = await fixture(t);
  const { id } = await add(client, project, "Dock");
  const update = patch => client.tasks.taskUpdateJson(input(TaskService.methods.taskupdate.In, { project, task: id, author: owner, ...patch }));
  await update({ tags: ["a", "b", "c", "d", "e"] });
  await update({ tags: ["f", "g", "h"] });
  await update({ removeTags: ["h"] });
  await update({ addTags: ["i"], desc: "work".repeat(500) });
  const { rows } = await browse(client, { ...start, project, view: "Timeline" });
  const [combined, removed, both, added] = rows;
  assert(added.title.includes("You added tags #a, #b, #c +2 more on " + id), added.title);
  assert(both.title.includes("You updated tags (+#f, +#g +1 more, -#a, -#b +3 more) on " + id), both.title);
  assert(removed.title.includes("You removed tag #h from " + id), removed.title);
  assert(combined.title.includes("You edited " + id), combined.title);
  const details = async row => (await inspect(client, row, true)).sections.filter(s => s.label.startsWith("Tags")).map(s => [s.label, s.body]);
  assert.deepEqual(await details(both), [["Tags added", "#f #g #h"], ["Tags removed", "#a #b #c #d #e"]]);
  assert(!(await inspect(client, both, true)).sections.some(s => s.label === "Patch" && s.body === "{}"));
  assert(combined.target.event.cursor);
  assert.deepEqual(await details(combined), [["Tags added", "#i"]]);
});

test("the timeline lists day headings", async t => {
  const fx = await fixture(t);
  await add(fx.client, fx.project, "Work", { status: "in-progress" });
  await freezeAtLatestEvent(t, fx);
  const rows = (await browse(fx.client, { ...start, project: fx.project, view: "Timeline" })).rows;
  assert(rows.length > 0);
  for (const row of rows) assert.equal(row.section, "Today");
  const view = ui(t, fx);
  await view.ready("Work");
  view.send("3");
  await view.ready("[3 Timeline]");
  await view.ready("Today");
});

test("a timeline page fills with the chosen groups when the newest server events belong to others", async t => {
  const fx = await fixture(t);
  const { project, client } = fx;
  await add(client, project, "Which?", { type: "decision", options: ["a", "b"] });
  for (let i = 0; i < 30; i++) await add(client, project, "Plain " + i, {});
  const route = { ...start, project, view: "Timeline", timeline: { ...NO_TIMELINE_FILTER, groups: ["decisions"] } };
  const sent = counted(fx, "/timeline");
  const page = await browse(sent.client(new AbortController().signal), route);
  assert.deepEqual(sent.bodies.map(body => body.groups), [["decisions"]]);
  assert.equal(page.rows.length, 1);
  assert(page.rows[0].title.includes("asked"), page.rows[0].title);
  const all = await browse(client, { ...start, project, view: "Timeline" });
  assert.equal(all.rows.length, 26);
  assert.equal(all.rows.at(-1).target.kind, "more");
  const older = await browse(client, { ...start, project, view: "Timeline" }, { previous: all.pages, reuse: true, more: "timeline" });
  assert.equal(older.rows.length, 31);
  assert(older.rows.every(row => row.target.kind === "event"));
  const history = await client.activity.timelineJson(input(ActivityService.methods.timeline.In, { project, limit: 31n }));
  const ids = rows => rows.map(row => row.target.event.eventId);
  assert.deepEqual(ids(older.rows), history.items.map(event => event.eventId));
  assert.deepEqual(ids(older.rows.slice(0, 25)), ids(all.rows.slice(0, 25)));
  assert.equal(ids(older.rows).at(-1), ids(page.rows)[0]);
});

test("timeline rows give file sentences", async t => {
  const fx = await fixture(t);
  const { project, client } = fx;
  const task = await add(client, project, "Work", { status: "in-progress" });
  const link = { project, author: owner, name: "report.md", location: "https://example.org/r" };
  const first = await client.artifacts.artifactLinkJson(input(ArtifactService.methods.artifactlink.In, { ...link, task: task.id }));
  await client.artifacts.artifactLinkJson(input(ArtifactService.methods.artifactlink.In, { ...link, name: "plan.md" }));
  const rows = (await browse(client, { ...start, project, view: "Timeline" })).rows;
  const titles = rows.map(row => row.title);
  for (const text of titles) assert.match(text, /^You /, text);
  assert(titles.some(text => text.includes("You linked report.md on " + task.id)), titles.join("\n"));
  assert(titles.some(text => text.includes("You linked plan.md on Project")), titles.join("\n"));
  assert(first.artifact.name === "report.md");
});

// The second line of a file row in a list with `room` cells beside its margin.
function sourceLine(author, address, room) {
  const row = { id: "", project: "/w/p", title: "Report", chip: { word: "", role: "muted", detail: "" }, source: { author, address }, target: { kind: "file" } };
  const page = { route: { ...start, project: "/w/p", view: "Files" }, list: { rows: [row], warnings: [] }, index: 0 };
  return listRows(page, fakeTheme("plain"), new Map(), room + 2, 4, 0, undefined).lines[1].slice(1).trim();
}

test("a cut ASCII source line keeps its exact text", () => {
  assert.equal(sourceLine("You", "https://example.org/a/very/long/address", 20), "You · https://examp…");
  assert.equal(sourceLine("You", "https://example.org/a/very/long/address", 45), "You · https://example.org/a/very/long/address");
});

for (const [source, width] of [["/報告書/報告書/報告書", 20], ["a🛟🛟🛟", 8]]) {
  test("a source line with wide characters fits " + width + " cells and ends in an ellipsis", () => {
    const line = sourceLine("You", source, width);
    assert(visibleWidth(line) <= width, JSON.stringify(line) + " is " + visibleWidth(line) + " cells wide");
    assert(line.endsWith("…"), JSON.stringify(line));
    assert(!/[\ud800-\udbff](?![\udc00-\udfff])|(?<![\ud800-\udbff])[\udc00-\udfff]/.test(line), "lone surrogate in " + JSON.stringify(line));
  });
}

test("file rows carry a source line", async t => {
  assert.equal(sourceLine("You", "sha256:0123456789abcdef", 40), "You · sha256:0123456789abcdef");
  assert.equal(sourceLine("A".repeat(30), "x", 40), "A".repeat(30) + " · x");
  assert.equal(sourceLine("A".repeat(30), "https://example.org/a", 34), "A".repeat(30));
  const fx = await fixture(t);
  await fx.client.artifacts.artifactLinkJson(input(ArtifactService.methods.artifactlink.In,
    { project: fx.project, author: owner, name: "Report", location: "https://example.org/report" }));
  const rows = (await browse(fx.client, { ...start, project: fx.project, view: "Files" })).rows;
  assert.deepEqual(rows[0].source, { author: "You", address: "https://example.org/report" });
  const view = ui(t, fx);
  await view.ready("Nothing needs you right now");
  view.choose("Project files");
  await view.ready("Report");
  assert(view.screen().includes("You · https://example.org/report"), view.screen());
});

test("a linked location with control characters reaches the terminal as plain text on one line", async t => {
  const fx = await fixture(t);
  await fx.client.artifacts.artifactLinkJson(input(ArtifactService.methods.artifactlink.In,
    { project: fx.project, author: owner, name: "Report", location: "https://example.org/\x1b[2Jone\ttwo\nthree" }));
  const view = ui(t, fx);
  await view.ready("Nothing needs you right now");
  view.choose("Project files");
  await view.ready("Report");
  const lines = listPane(view, 106);
  for (const line of lines) assert(!/[\x00-\x1f\x7f-\x9f]/.test(line), JSON.stringify(line));
  assert(lines.some(line => line.includes("You · https://example.org/one two")), lines.join("\n"));
});

test("the Location label of a file reader is styled like the other labels", async t => {
  const fx = await fixture(t);
  await fx.client.artifacts.artifactLinkJson(input(ArtifactService.methods.artifactlink.In,
    { project: fx.project, author: owner, name: "Report", location: "https://example.org/report" }));
  const theme = fakeTheme("truecolor");
  const view = ui(t, fx, { theme });
  await view.ready("Nothing needs you right now");
  view.choose("Project files");
  await view.ready("Report");
  view.send(enter);
  await view.ready("Location");
  const muted = label => theme.fg("muted", label.padEnd(8) + "  ");
  const lines = view.pane.render(106);
  for (const label of ["Size", "Location"]) assert(lines.some(line => line.includes(muted(label))), label + "\n" + JSON.stringify(lines));
});

test("task reader sections follow Work, Decisions, Files, Log, Flow, Timeline", async t => {
  const fx = await fixture(t);
  const { project, client } = fx;
  const root = await add(client, project, "Root", { status: "in-progress", desc: "Describe" });
  await add(client, project, "Which?", { parent: root.id, type: "decision", options: ["a", "b"] });
  await client.artifacts.artifactLinkJson(input(ArtifactService.methods.artifactlink.In,
    { project, task: root.id, author: owner, name: "r.md", location: "https://example.org/r" }));
  await client.tasks.taskLogJson(input(TaskService.methods.tasklog.In, { project, task: root.id, text: "Logged", author: owner }));
  await client.flows.flowStartJson(input(FlowService.methods.flowstart.In, { project, task: root.id, author: owner }));
  const rows = (await browse(client, { ...start, project })).rows;
  const detail = await inspect(client, rows.find(row => row.id === root.id), false);
  const labels = detail.sections.map(section => section.label);
  const order = ["Description", "Decision", "File", "Log", "Flow", "Timeline"].map(label => labels.indexOf(label));
  assert(order.every(index => index >= 0), labels.join(","));
  assert.deepEqual([...order].sort((a, b) => a - b), order, labels.join(","));
});

test("narrow rows keep the status chip when it fits and never lose the title", async t => {
  const fx = await fixture(t);
  const other = join(fx.dir, "other", "harbour");
  await mkdir(other, { recursive: true });
  await fx.client.projects.projectAddJson(new ProjectService.methods.projectadd.In("FIRETETHER", other));
  await add(fx.client, other, "Inspect the harbour wall", { status: "in-progress" });
  const view = ui(t, fx, { currentProject: () => undefined });
  await view.ready("Inspect the harbour wall");
  view.send("4");
  await view.ready("[4 Tasks]");
  for (const width of [48, 60, 80]) {
    const line = view.pane.render(width).find(text => text.includes("FIRETETHER") || text.includes("FIRETET"));
    assert(line, view.pane.render(width).join("\n"));
    assert(line.includes(width === 48 ? "Inspect t" : "Inspect the"), width + ": " + line);
    assert(line.includes("▌") && line.includes(width === 48 ? "[◐]" : "In progress"), line);
    if (width === 80) assert(line.includes("Inspect the harbour wall"), line);
  }
});

test("resetting search filters keeps the mode", () => {
  const sheet = FILTER_SHEETS.Search;
  const route = { ...start, view: "Search", search: { ...DEFAULT_SEARCH, mode: "exact", visibility: "hidden",
    type: ["defect"], status: ["planned"], field: ["Titles"], tags: ["quay"] } };
  assert.equal(sheet.resettable(route), true);
  sheet.clear(route);
  assert.deepEqual(route.search, { ...DEFAULT_SEARCH, mode: "exact" });
  assert.equal(sheet.resettable(route), false);
  route.search = { ...route.search, type: ["task"] };
  assert.equal(sheet.resettable(route), true);
});
