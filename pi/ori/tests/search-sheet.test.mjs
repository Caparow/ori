import assert from "node:assert/strict";
import test from "node:test";
import { Answer_Choice, input, ArtifactService, DecisionService, TaskService } from "ori-api";
import { browse, hitStatus, initialRoute, DEFAULT_SEARCH } from "../dist/ui/browse.js";
import { FILTER_SHEETS } from "../dist/ui/filters.js";
import { KIND_LABELS } from "../dist/ui/vocabulary.js";
import { add, counted, ctrlR, enter, listing as start, owner, right, save, search, shiftTab, ui } from "./ui-support.mjs";
import { fixture, until } from "../../tests/fixture.mjs";

async function indexed(client, route, count) {
  await until(async () => (await browse(client, route)).rows.length >= count, "indexed");
  return (await browse(client, route)).rows;
}

const field = (sheet, label) => sheet.fields.find(item => item.label === label);

test("a hit's status reads archived or the task status", () => {
  assert.equal(hitStatus({ type_: "artifact" }), undefined);
  assert.equal(hitStatus({ taskId: "ORI-T-1", taskArchived: true, taskStatus: "closed", taskType: "task" }), "archived");
  assert.equal(hitStatus({ taskId: "ORI-T-1", taskStatus: "in-progress", taskType: "task" }), "in-progress");
  assert.equal(hitStatus({ taskId: "ORI-Q-1", taskStatus: "planned", taskType: "decision" }), "open");
});

test("search rows carry a status column", async t => {
  const fx = await fixture(t);
  const { project, client } = fx;
  await add(client, project, "Quartz working", { status: "in-progress" });
  await add(client, project, "Quartz finished", { status: "closed", disposition: "completed" });
  await add(client, project, "Quartz question?", { type: "decision", options: ["a", "b"] });
  const shelved = await add(client, project, "Quartz shelved", {});
  await client.tasks.taskArchiveJson(input(TaskService.methods.taskarchive.In, {
    project, task: shelved.id, author: owner, archiveDisposition: "cancelled",
  }));
  const route = { ...start, project, view: "Search", query: "Quartz", search: { ...DEFAULT_SEARCH, visibility: "archived" } };
  const rows = await indexed(client, route, 4);
  const words = Object.fromEntries(rows.map(row => [row.title, row.chip.word]));
  assert.deepEqual(words, {
    "Quartz working": "In progress", "Quartz finished": "Closed", "Quartz question?": "Open", "Quartz shelved": "Archived",
  });
  const view = ui(t, fx);
  await view.ready("Quartz question?");
  await search(view, "Quartz");
  await view.ready("Quartz working");
  for (const word of ["In progress", "Closed", "? Open"]) assert(view.screen().includes(word), word + "\n" + view.screen());
});

test("search groups results once per task and counts matches", async t => {
  const fx = await fixture(t);
  const { project, client } = fx;
  const task = await add(client, project, "Anchor chain", { desc: "Anchor weight", status: "in-progress" });
  const link = { project, author: owner, location: "https://example.org/anchor" };
  await client.artifacts.artifactLinkJson(input(ArtifactService.methods.artifactlink.In, { ...link, task: task.id, name: "anchor-task.md" }));
  await client.artifacts.artifactLinkJson(input(ArtifactService.methods.artifactlink.In, { ...link, name: "anchor-project.md" }));
  const route = { ...start, project, view: "Search", query: "anchor" };
  await until(async () => (await browse(client, route)).rows.some(row => row.target.kind === "hit" && row.title.startsWith("anchor-project")), "files indexed");
  const rows = (await browse(client, route)).rows;
  const tasks = rows.filter(row => row.section.startsWith("Tasks & decisions"));
  const files = rows.filter(row => row.section.startsWith("Stored & linked files"));
  assert.equal(tasks.length, 1);
  assert.equal(files.length, 2);
  assert.equal(rows.length, 3);
  assert.deepEqual(rows.map(row => row.section), [...tasks, ...files].map(row => row.section));
  assert(tasks.every(row => row.section === "Tasks & decisions (1)"));
  assert(files.every(row => row.section === "Stored & linked files (2)"));
  assert.equal(files.find(row => row.title.startsWith("anchor-project")).chip.word, "");
  assert.equal(files.find(row => row.title.startsWith("anchor-task")).chip.word, "In progress");
  const view = ui(t, fx);
  await view.ready("Anchor");
  await search(view, "anchor");
  await view.ready("3 matches");
  assert(view.screen().includes("Tasks & decisions (1)") && view.screen().includes("Stored & linked files (2)"), view.screen());
});

test("the search header names the closed state", async t => {
  const fx = await fixture(t);
  await add(fx.client, fx.project, "Opal", { status: "in-progress" });
  const route = (visibility, status) => ({ search: { ...DEFAULT_SEARCH, visibility, status: status ?? [] } });
  assert(FILTER_SHEETS.Search.labels(route("shown")).includes("closed shown"));
  assert(FILTER_SHEETS.Search.labels(route("hidden")).includes("closed hidden"));
  assert(FILTER_SHEETS.Search.labels(route("archived")).includes("archived shown"));
  const view = ui(t, fx);
  await view.ready("Opal");
  await search(view, "Opal");
  await view.ready("Opal · closed shown");
});

test("hiding closed drops the Closed status and choosing it shows closed tasks", () => {
  const sheetFor = (search, closed, status) => {
    const route = { search };
    const sheet = FILTER_SHEETS.Search.open(route);
    field(sheet, "Closed").value = closed;
    field(sheet, "Status").value = status;
    FILTER_SHEETS.Search.apply(route, sheet);
    return route.search;
  };
  const chosen = sheetFor(DEFAULT_SEARCH, "hidden", "closed");
  assert.equal(chosen.visibility, "shown");
  assert.deepEqual(chosen.status, ["closed"]);
  const hidden = sheetFor({ ...DEFAULT_SEARCH, status: ["closed", "planned"] }, "hidden", "closed,planned");
  assert.equal(hidden.visibility, "hidden");
  assert.deepEqual(hidden.status, ["planned"]);
  const unrelated = sheetFor(DEFAULT_SEARCH, "hidden", "planned");
  assert.equal(unrelated.visibility, "hidden");
});

test("Ctrl+R resets closed state, type, status and field but keeps the mode", async t => {
  const fx = await fixture(t);
  await add(fx.client, fx.project, "Pearl", { status: "in-progress" });
  const view = ui(t, fx);
  await view.ready("Pearl");
  await search(view, "Pearl");
  view.choose("Filters");
  view.send(right, "\t", right, save);
  await view.ready("Exact text");
  await view.ready("closed hidden");
  view.choose("Filters");
  view.send(ctrlR, save);
  await view.ready("closed shown");
  assert(view.screen().includes("Exact text"), view.screen());
  assert(!view.screen().includes("closed hidden"), view.screen());
});

test("search separates the Tags field from AND tag filters and resets both", async t => {
  const fx = await fixture(t);
  const { project, client } = fx;
  await add(client, project, "Dock", { tags: ["quartz", "api"] });
  await add(client, project, "Pier", { tags: ["quartz"] });
  await add(client, project, "Quartz", { tags: ["api"] });
  const route = { ...start, project, view: "Search", query: "quartz" };
  await indexed(client, route, 3);
  const sheet = FILTER_SHEETS.Search;
  const draft = sheet.open(route);
  assert(field(draft, "Field").choices.some(choice => choice.value === "Tags"));
  field(draft, "Field").value = "Tags";
  sheet.apply(route, draft);
  assert.deepEqual((await browse(client, route)).rows.map(row => row.title).sort(), ["Dock", "Pier"]);
  field(draft, "Tags · comma-separated (AND)").value = "#Quartz, api";
  sheet.apply(route, draft);
  assert.deepEqual((await browse(client, route)).rows.map(row => row.title), ["Dock"]);
  assert(sheet.labels(route).includes("tags:api,quartz"));
  const view = ui(t, fx);
  await view.ready("Nothing needs you right now");
  await search(view, "quartz");
  await view.ready("3 matches");
  view.send("f");
  assert(view.screen().includes("Tags · comma-separated (AND)"));
  view.send(shiftTab, ..."#API", save);
  await view.ready("2 matches");
  assert(view.screen().includes("tag:api"), view.screen());
  view.send("f", ctrlR, save);
  await view.ready("3 matches");
  assert(!view.screen().includes("tag:api"));
});

test("search filters take several values", async t => {
  const fx = await fixture(t);
  const { project, client } = fx;
  await add(client, project, "Prism plain", {});
  await add(client, project, "Prism defect", { type: "defect" });
  await add(client, project, "Prism milestone", { type: "milestone" });
  const kinds = Object.keys(KIND_LABELS);
  const route = { ...start, project, view: "Search", query: "Prism" };
  await indexed(client, route, 3);
  const titles = async search => (await browse(client, { ...route, search })).rows.map(row => row.title).sort();
  assert.deepEqual(await titles({ ...DEFAULT_SEARCH, type: ["defect", "task"] }), ["Prism defect", "Prism plain"]);
  assert.deepEqual(await titles({ ...DEFAULT_SEARCH, status: ["planned", "closed"] }), ["Prism defect", "Prism milestone", "Prism plain"]);
  const view = ui(t, fx);
  await view.ready("Nothing needs you right now");
  await search(view, "Prism");
  await view.ready("Prism plain");
  view.choose("Filters");
  view.send("\t", "\t", " ", right, " ");
  assert(view.screen().includes("Type: " + KIND_LABELS[kinds[1]] + " ✓ (2)"), view.screen());
  view.send("\x1b[3~");
  assert(view.screen().includes("Chosen: Any"), view.screen());
  view.send(" ");
  assert(view.screen().includes("(1)"), view.screen());
  view.send("x");
  assert(view.screen().includes("Chosen: Any"), view.screen());
  view.send(" ", right, " ", save);
  await view.ready(KIND_LABELS[kinds[1]] + ", " + KIND_LABELS[kinds[2]]);
});

test("archived visibility with the closed status chosen does not ask for unarchived tasks only", async t => {
  const fx = await fixture(t);
  const sent = counted(fx, "/searchQuery");
  const search = { ...DEFAULT_SEARCH, visibility: "archived", status: ["closed"] };
  await browse(sent.client(new AbortController().signal), { ...start, project: fx.project, view: "Search", query: "Quartz", search });
  assert.equal(sent.bodies.length, 1);
  assert(sent.bodies[0].archived == null, JSON.stringify(sent.bodies[0]));
});

test("decisions keep the server order", async t => {
  const fx = await fixture(t);
  const { project, client } = fx;
  const first = await add(client, project, "First?", { type: "decision", options: ["a", "b"] });
  const second = await add(client, project, "Second?", { type: "decision", options: ["a", "b"] });
  const third = await add(client, project, "Third?", { type: "decision", options: ["a", "b"] });
  for (const task of [first, second]) {
    await client.decisions.taskAnswerJson(input(DecisionService.methods.taskanswer.In, {
      project, task: task.id, author: owner, answer: new Answer_Choice(1n), ifRevision: undefined, requestKey: undefined,
    }));
  }
  const served = (await client.decisions.taskDecisionsJson(input(DecisionService.methods.taskdecisions.In, { project }))).items.map(item => item.id);
  assert.deepEqual(served.slice(0, 1), [third.id]);
  const listed = (await browse(client, { ...start, project, view: "Decisions", decisions: "all" })).rows.map(row => row.id);
  assert.deepEqual(listed, served);
});
