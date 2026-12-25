import assert from "node:assert/strict";
import test from "node:test";
import { join } from "node:path";
import { Answer_Choice, input, ArtifactService, DecisionService, FlowService, TaskService } from "ori-api";
import { browse, inspect, initialRoute, NO_TASK_FILTERS } from "../dist/ui/browse.js";
import { chipText, shortestSuffixes } from "../dist/ui/vocabulary.js";
import { add, listPane, listing as start, owner, registerProject, startFlow, ui } from "./ui-support.mjs";
import { fixture } from "../../tests/fixture.mjs";

const sectionBody = (detail, label) => detail.sections.find(section => section.label === label)?.body;

test("rows show status as glyph and word and parents show child progress", async t => {
  const fx = await fixture(t);
  const { project, client } = fx;
  const parent = await add(client, project, "Parent", { status: "in-progress" });
  await add(client, project, "Done child", { parent: parent.id, status: "closed", disposition: "rejected" });
  await add(client, project, "Open child", { parent: parent.id, status: "planned" });
  await add(client, project, "Question", { parent: parent.id, type: "decision", options: ["a", "b"] });
  await add(client, project, "Stuck", { status: "blocked" });
  const rows = (await browse(client, { ...start, project, tasks: "all" })).rows;
  const byTitle = title => rows.find(row => row.title === title);
  assert.equal(byTitle("Parent").chip.word, "In progress");
  assert.equal(byTitle("Parent").progress, "[1/2]");
  assert.equal(byTitle("Done child").chip.word, "Rejected");
  assert.equal(byTitle("Open child").chip.word, "Planned");
  assert.equal(byTitle("Stuck").chip.word, "Blocked");
  assert.equal(byTitle("Open child").progress, undefined);
  const view = ui(t, fx);
  await view.ready("Parent");
  view.send("4");
  await view.ready("[4 Tasks]");
  await view.ready("Parent");
  assert(view.screen().includes("[1/2]"), view.screen());
  assert(view.screen().includes("In progress"), view.screen());
  assert(!view.screen().includes("◐ In progress"), view.screen());
});

test("flows sort by state, carry counts and name the wait key", async t => {
  const fx = await fixture(t);
  const { project, client } = fx;
  await startFlow(client, project, "Running one");
  await startFlow(client, project, "Waiting one", "crew");
  const list = await browse(client, { ...start, project, view: "Flows" });
  assert.deepEqual(list.rows.map(row => row.title), ["Waiting one", "Running one"]);
  assert.equal(list.rows[0].chip.word, "Waiting");
  assert.equal(list.rows[0].chip.detail, "await: crew");
  assert.equal(list.rows[1].chip.word, "Running");
  assert.equal(list.rows[1].chip.detail, undefined);
  assert.deepEqual(list.counts, { active: 2, waiting: 1, running: 1, paused: 0, closed: 0, all: 2 });
  const view = ui(t, fx);
  await view.ready("Running one");
  view.send("5");
  await view.ready("[5 Flows]");
  await view.ready("[Active 2]");
  const detail = await inspect(client, list.rows[0], false);
  assert.equal(sectionBody(detail, "Flow"), "◐ Waiting");
  assert.match(sectionBody(detail, "Waiting for"), /^await: crew/);
});

test("Needs you has section headings", async t => {
  const fx = await fixture(t);
  const { project, client } = fx;
  await add(client, project, "Which port?", { type: "decision", options: ["a", "b"] });
  await add(client, project, "Stuck", { status: "blocked" });
  await startFlow(client, project, "Waiting one", "crew");
  await add(client, project, "Busy", { status: "in-progress" });
  const list = await browse(client, { ...start, project, view: "Needs you" });
  assert.deepEqual(list.rows.map(row => row.section), ["Decisions", "Blocked", "Waiting on a reply", "In progress"]);
  assert.deepEqual(list.rows.map(row => row.title), ["Which port?", "Stuck", "Waiting one", "Busy"]);
  const view = ui(t, fx);
  await view.ready("Which port?");
  for (const heading of ["Decisions", "Blocked", "Waiting on a reply", "In progress"]) assert(view.screen().includes(heading), view.screen());
});

test("the task reader carries the flow's wait, checkpoint and budget", async t => {
  const fx = await fixture(t);
  const { project, client } = fx;
  const { task } = await startFlow(client, project, "Waiting one", "crew");
  const row = (await browse(client, { ...start, project, view: "Tasks" })).rows.find(item => item.id === task.id);
  const detail = await inspect(client, row, false);
  assert.equal(sectionBody(detail, "Flow"), "◐ Waiting  await: crew");
  assert.match(sectionBody(detail, "Waiting for"), /await: crew  Need crew/);
  assert.equal(sectionBody(detail, "Checkpoint"), "x");
});

test("the details of a link event show relation, source and target", async t => {
  const fx = await fixture(t);
  const { project, client } = fx;
  const source = await add(client, project, "Slipway");
  const target = await add(client, project, "Mooring");
  await client.tasks.taskLinkJson(input(TaskService.methods.tasklink.In,
    { project, task: source.id, relation: "block", targets: [target.id], author: owner }));
  const rows = (await browse(client, { ...start, project, view: "Timeline" })).rows;
  const linked = rows.find(item => item.target.kind === "event" && item.target.event.type_.includes("link"));
  assert(linked, rows.map(item => item.title).join("\n"));
  const detail = await inspect(client, linked, false);
  assert.equal(sectionBody(detail, "Relation"), "block");
  assert.equal(sectionBody(detail, "Source"), source.id);
  assert.equal(sectionBody(detail, "Target"), target.id);
});

test("decision segments carry their counts", async t => {
  const fx = await fixture(t);
  const { project, client } = fx;
  await add(client, project, "Which port?", { type: "decision", options: ["a", "b"] });
  const answered = await add(client, project, "Which tide?", { type: "decision", options: ["a", "b"] });
  await client.decisions.taskAnswerJson(input(DecisionService.methods.taskanswer.In, {
    project, task: answered.id, author: owner, answer: new Answer_Choice(1n), ifRevision: undefined, requestKey: undefined,
  }));
  const list = await browse(client, { ...start, project, view: "Decisions" });
  assert.deepEqual(list.rows.map(row => row.title), ["Which port?"]);
  assert.deepEqual(list.counts, { open: 1, answered: 1, all: 2 });
  const view = ui(t, fx);
  await view.ready("Which port?");
  view.send("2");
  await view.ready("[Open 1]");
});

test("task rows carry one flow mark and no flow words; flow rows keep their words", async t => {
  const fx = await fixture(t);
  const { project, client } = fx;
  await add(client, project, "Plain task", { status: "in-progress" });
  await startFlow(client, project, "Running task");
  await startFlow(client, project, "Waiting task", "crew");
  const tasks = (await browse(client, { ...start, project, view: "Tasks" })).rows;
  const flowOf = title => tasks.find(item => item.title === title).flow;
  assert.deepEqual(["Plain task", "Running task", "Waiting task"].map(flowOf), ["absent", "running", "waiting"]);
  assert(tasks.every(item => !chipText(item.chip).includes("Running") && !chipText(item.chip).includes("Waiting")));
  const needs = (await browse(client, { ...start, project, view: "Needs you" })).rows;
  const waiting = needs.find(item => item.section === "Waiting on a reply");
  assert.equal(waiting.flow, undefined);
  assert.equal(waiting.chip.word, "Waiting");
  assert.equal(waiting.chip.detail, "await: crew");
  assert.equal(needs.find(item => item.title === "Plain task" && item.section === "In progress").flow, "absent");
  const flows = (await browse(client, { ...start, project, view: "Flows" })).rows;
  assert(flows.every(item => item.flow === undefined && item.chip.word));
  const view = ui(t, fx);
  await view.ready("Plain task");
  view.send("4");
  await view.ready("[4 Tasks]");
  const lines = listPane(view, 106);
  assert(lines.some(line => /^\s*[▌ ]*\s*◌ Plain task/.test(line)), lines.join("\n"));
  assert(lines.some(line => line.includes("● Running task")), lines.join("\n"));
  assert(lines.some(line => line.includes("◐ Waiting task")), lines.join("\n"));
  assert(!lines.some(line => line.includes("await: crew")), lines.join("\n"));
});

test("paused and closed flows give task rows their marks", async t => {
  const fx = await fixture(t);
  const { project, client } = fx;
  const finish = async (title, end) => {
    const task = await add(client, project, title, { status: "in-progress" });
    const started = await client.flows.flowStartJson(input(FlowService.methods.flowstart.In, { project, task: task.id, author: owner }));
    if (end === "paused") {
      await client.flows.flowPauseJson(input(FlowService.methods.flowpause.In, {
        project, task: task.id, author: owner, ifRevision: started.flow.revision, checkpoint: "x",
      }));
    } else {
      await client.flows.flowCloseJson(input(FlowService.methods.flowclose.In, {
        project, task: task.id, author: owner, ifRevision: started.flow.revision, outcome: "done",
      }));
    }
  };
  await finish("Dock pause", "paused");
  await finish("Retired run", "closed");
  const rows = (await browse(client, { ...start, project, view: "Tasks" })).rows;
  assert.deepEqual(["Dock pause", "Retired run"].map(title => rows.find(item => item.title === title).flow), ["paused", "closed"]);
  const view = ui(t, fx);
  await view.ready("Dock pause");
  view.send("4");
  await view.ready("[4 Tasks]");
  const lines = listPane(view, 106);
  assert(lines.some(line => line.includes("◇ Dock pause")), lines.join("\n"));
  assert(lines.some(line => line.includes("✓ Retired run")), lines.join("\n"));
});

test("flows of one state are ordered newest first", async t => {
  const fx = await fixture(t);
  const { project, client } = fx;
  const ids = [];
  for (const [title, key] of [["First wait", "a"], ["Second wait", "b"], ["Third wait", "c"]]) {
    ids.push((await startFlow(client, project, title, key)).task.id);
  }
  const list = await browse(client, { ...start, project, view: "Flows" });
  assert.deepEqual(list.rows.map(row => row.id), ids.reverse());
});

test("a blocked task with a waiting flow is listed once, under Blocked", async t => {
  const fx = await fixture(t);
  const { project, client } = fx;
  const { task } = await startFlow(client, project, "Stuck and waiting", "crew");
  const latest = (await client.tasks.taskShowJson(input(TaskService.methods.taskshow.In, { project, task: task.id }))).task;
  await client.tasks.taskUpdateJson(input(TaskService.methods.taskupdate.In, {
    project, task: task.id, author: owner, status: "blocked", ifRevision: latest.revision,
  }));
  await startFlow(client, project, "Only waiting", "dock");
  const list = await browse(client, { ...start, project, view: "Needs you" });
  assert.deepEqual(list.rows.map(row => [row.section, row.title]),
    [["Blocked", "Stuck and waiting"], ["Waiting on a reply", "Only waiting"]]);
});

test("needs you says Nothing needs you right now when the first three sections are empty", async t => {
  const fx = await fixture(t);
  const view = ui(t, fx);
  await view.ready("Nothing needs you right now");
});

test("the reader uses the shared formats", async t => {
  const fx = await fixture(t);
  const { project, client } = fx;
  const defect = await add(client, project, "Leak", { type: "defect", severity: "high", blocking: true, status: "in-progress" });
  const question = await add(client, project, "Which?", { type: "decision", options: ["a", "b"] });
  await client.decisions.taskAnswerJson(input(DecisionService.methods.taskanswer.In, {
    project, task: question.id, author: owner, answer: new Answer_Choice(1n), ifRevision: undefined, requestKey: undefined,
  }));
  await client.artifacts.artifactLinkJson(input(ArtifactService.methods.artifactlink.In,
    { project, author: owner, name: "Report", location: "https://example.org/report" }));
  const tasks = (await browse(client, { ...start, project, filters: NO_TASK_FILTERS })).rows;
  const leak = await inspect(client, tasks.find(row => row.id === defect.id), false);
  assert.equal(sectionBody(leak, "Severity"), "High");
  assert.equal(sectionBody(leak, "Blocking"), "Yes");
  const decisions = (await browse(client, { ...start, project, view: "Decisions", decisions: "all" })).rows;
  const answered = await inspect(client, decisions[0], false);
  assert.equal(sectionBody(answered, "By"), "You");
  assert.equal(decisions[0].chip.word, "Answered");
  const files = (await browse(client, { ...start, project, view: "Files" })).rows;
  assert.equal(files[0].chip.word, "Project");
  const file = await inspect(client, files[0], false);
  assert.equal(sectionBody(file, files[0].state), "linked");
  assert.equal(sectionBody(file, "Size"), "—");
  assert.equal(sectionBody(file, "Hash"), undefined);
});

test("labels are the shortest unique suffix", () => {
  const labels = shortestSuffixes(["/w/x/beacon", "/w/y/beacon", "/w/z/harbour"]);
  assert.equal(labels.get("/w/x/beacon"), "x/beacon");
  assert.equal(labels.get("/w/y/beacon"), "y/beacon");
  assert.equal(labels.get("/w/z/harbour"), "harbour");
  assert.equal(shortestSuffixes(["/a/b/c"]).get("/a/b/c"), "c");
});

test("narrow rows keep the project label", async t => {
  const fx = await fixture(t);
  const other = await registerProject(fx, join(fx.dir, "other", "harbour"), "OTH");
  await add(fx.client, other, "Elsewhere", { status: "in-progress" });
  await add(fx.client, fx.project, "Here", { status: "in-progress" });
  const view = ui(t, fx, { currentProject: () => undefined });
  await view.ready("Elsewhere");
  const rowLine = view.pane.render(60).find(line => line.includes("Elsewhere"));
  assert(rowLine.includes("harbour"), view.pane.render(60).join("\n"));
});

test("timeline rows show clock, actor and sentence", async t => {
  const fx = await fixture(t);
  const { project, client } = fx;
  const question = await add(client, project, "Which?", { type: "decision", options: ["a", "b"] });
  const task = await add(client, project, "Work", { status: "in-progress" });
  await client.artifacts.artifactLinkJson(input(ArtifactService.methods.artifactlink.In,
    { project, task: task.id, author: owner, name: "report.md", location: "https://example.org/r" }));
  const rows = (await browse(client, { ...start, project, view: "Timeline" })).rows;
  const sentences = rows.map(row => row.title);
  assert(sentences.some(text => text.includes("You asked " + question.id + "  ·  Which?")), sentences.join("\n"));
  assert(sentences.some(text => text.includes("You linked report.md on " + task.id)), sentences.join("\n"));
  for (const row of rows) assert.match(row.title, /^\d\d:\d\d  You /);
});
