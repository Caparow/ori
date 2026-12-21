import assert from "node:assert/strict";
import test from "node:test";
import { mkdir } from "node:fs/promises";
import { join } from "node:path";
import { CURSOR_MARKER, visibleWidth } from "@earendil-works/pi-tui";
import { Daemon, input, ArtifactService, FlowService, ProjectService, TaskService } from "ori-api";
import { browse, inspect } from "../dist/ui/browse.js";
import { createWorkbenchSession } from "../dist/ui/index.js";
import { readTask } from "../dist/ui/ledger.js";
import { add, owner, ui } from "./ui-support.mjs";
import { fixture, until } from "../../tests/fixture.mjs";

const back = "\x7f", f2 = "\x1bOQ";
const right = "\x1b[C", down = "\x1b[B", esc = "\x1b", save = "\x13", enter = "\r";
const start = { view: "Tasks", finished: false, allDecisions: false, query: "" };

test("attention preview and detail show the complete question", async t => {
  const fx = await fixture(t);
  await add(fx.client, fx.project, "A".repeat(1200) + " urgent?", { type: "decision", options: ["yes", "no"] });
  const { ready, send, screen } = ui(t, fx);
  await ready("1–9 choose");
  send("\x1b[6~");
  assert(screen().includes("urgent?"), screen());
  send(enter);
  assert(screen().includes("urgent?"));
});

test("task opened from Timeline refreshes status and title from the current record", async t => {
  const fx = await fixture(t);
  const { project, client } = fx;
  const task = await add(client, project, "Initial", { status: "in-progress" });
  const { ready, send, screen, pane } = ui(t, fx, { currentProject: () => undefined });
  await ready("Initial");
  send(right, right, right);
  await ready("[Timeline]");
  send(enter, enter);
  await ready("Initial");
  assert(screen().includes("in-progress"));
  await client.tasks.taskUpdateJson(input(TaskService.methods.taskupdate.In, {
    project, task: task.id, title: "Updated", ifRevision: task.revision, author: owner,
  }));
  pane.refresh();
  await ready("Updated");
  assert(screen().includes("Updated"));
  assert(!screen().includes("Initial"));
  send("n");
  assert(screen().includes("Select a project"));
});

test("written reply and edited choice have separate drafts", async t => {
  const fx = await fixture(t);
  await add(fx.client, fx.project, "Proceed?", { type: "decision", options: ["yes", "no"] });
  const { ready, send, screen } = ui(t, fx);
  await ready("a answer");
  send("a", ..."Custom", f2);
  await ready("a answer");
  send("2", "e", f2);
  await ready("a answer");
  send("a");
  assert(screen().includes("Custom"));
  send(f2);
  await ready("a answer");
  send("2", "e", ..." thanks", f2);
  await ready("a answer");
  send("2", "e");
  assert(screen().includes("no thanks"));
});

test("supporting views never create tasks or implicitly select a project", async t => {
  const fx = await fixture(t);
  await add(fx.client, fx.project, "Boat", { status: "in-progress" });
  const { ready, send, screen } = ui(t, fx, { currentProject: () => undefined });
  await ready("Boat");
  send("v");
  await ready("Files");
  send("n", ..."Boat", save, save);
  await until(() => !screen().includes("Saving…"), "submission finished");
  await ready("Files");
  assert.equal((await browse(fx.client, start)).rows.length, 1);
  assert(!screen().includes("n new"));
  send(right);
  await ready("[Needs you]");
  send("n");
  assert(screen().includes("Select a project"));
  send(right, right);
  for (const view of ["Timeline", "Flows", "Search"]) {
    send(right);
    await ready("[" + view + "]");
    send("n");
    assert(!screen().includes("n new") && !screen().includes("New task"));
  }
});

test("identical project basenames and decision IDs remain distinguishable when choosing", async t => {
  const fx = await fixture(t);
  const other = join(fx.dir, "second", "project");
  await mkdir(other, { recursive: true });
  await fx.client.projects.projectAddJson(new ProjectService.methods.projectadd.In("ORI", other));
  for (const project of [fx.project, other]) {
    await add(fx.client, project, "Proceed?", { type: "decision", options: ["yes", "no"] });
  }
  const { ready, send, screen } = ui(t, fx, { currentProject: () => undefined });
  await ready("1–9 choose");
  const rows = screen().split("\n").filter(line => line.includes("ORI-Q-1")).slice(0, 2);
  const shown = new Set();
  for (let i = 0; i < 2; i++) {
    send("2");
    assert(screen().includes("▸ 2  no"));
    shown.add([fx.project, other].find(path => screen().includes(path)));
    send(back);
    await ready("1–9 choose");
    send(down);
    await ready("1–9 choose");
  }
  assert.deepEqual(shown, new Set([fx.project, other]));
  assert.notEqual(rows[0].replace("▌", " "), rows[1]);
});

test("file detail includes earlier revision metadata", async t => {
  const fx = await fixture(t);
  const link = { project: fx.project, author: owner, name: "Report", location: "https://example.org/first" };
  const { artifact } = await fx.client.artifacts.artifactLinkJson(input(ArtifactService.methods.artifactlink.In, link));
  const current = await fx.client.artifacts.artifactLinkJson(input(ArtifactService.methods.artifactlink.In,
    { ...link, ifRevision: artifact.revision, location: "https://example.org/second" }));
  const { ready, send, screen } = ui(t, fx);
  await ready("No items");
  send("p");
  await ready("↵ open");
  send(enter);
  await ready("No items");
  send("v");
  await ready("Report");
  send(enter);
  assert(screen().includes("Revision " + current.artifact.revision));
  assert(screen().includes("Revision " + artifact.revision));
});

async function lastEvent(client, project, task) {
  const { events } = await client.tasks.taskHistoryJson(input(TaskService.methods.taskhistory.In, { project, task, limit: 1n }));
  return events[0];
}

test("workspace decisions preserve option positions and distinguish literal digits on reopen", async t => {
  const fx = await fixture(t);
  const { project, client } = fx;
  const q = await add(client, project, "Which ferry?", { type: "decision", options: ["Same", "Same"] });
  const { ready, send, screen, pane, tui } = ui(t, fx, { currentProject: () => undefined });
  await ready("1–9 choose");
  send("2");
  assert.match(screen(), /▸ 2  Same/);
  send(enter);
  assert.equal((await readTask(client, project, q.id)).task.resolution, "open");
  send(save);
  await ready("Saved " + q.id);
  const saved = (await readTask(client, project, q.id)).task;
  assert.equal(saved.chosenOption, 2n);
  assert.equal(saved.answerer.kind, "owner");
  send(right);
  await ready("[Tasks]");
  send(right);
  await ready("[Decisions]");
  send("f");
  await ready("u reopen");
  send("u", ..."Verify tides", save);
  assert.match(screen(), /⌃S confirm/);
  send(save);
  await ready("1–9 choose");
  assert.equal((await lastEvent(client, project, q.id)).reason, "Verify tides");
  send("a", "2", save, save);
  await ready("u reopen");
  const answer = (await readTask(client, project, q.id)).task;
  assert.equal(answer.answer, "2");
  assert.equal(answer.chosenOption, undefined);
  for (const [width, height] of [[100, 40], [45, 18], [75, 21]]) {
    tui.terminal.rows = height;
    const lines = pane.render(width);
    assert.equal(lines.length, height - 4);
    for (const line of lines) assert.equal(visibleWidth(line), width);
  }
  send("u", save);
  assert.match(screen(), /⌃S confirm/);
  send(save);
  await ready("1–9 choose");
  assert.equal((await lastEvent(client, project, q.id)).reason, undefined);
});

test("multiline notes resume across dismissal and stale choices never write", async t => {
  const fx = await fixture(t);
  const { project, client } = fx;
  const root = await add(client, project, "Beacon", { status: "in-progress" });
  const first = ui(t, fx);
  await first.ready("Beacon");
  first.send("m", ..."Alpha", enter, ..."Bravo", esc);
  const { ready, send, pane, screen } = ui(t, fx, { session: first.session });
  await ready("Beacon");
  send("m");
  assert.match(screen(), /Draft restored/);
  send(save, save);
  await ready("Saved " + root.id);
  await ready("Alpha");
  assert.equal((await readTask(client, project, root.id)).notes[0], "Alpha\nBravo");
  const question = await add(client, project, "Which lighthouse?", { parent: root.id, type: "decision", options: ["First", "Second"] });
  pane.refresh();
  await ready("Which lighthouse?");
  send("\x1b[A");
  await ready("1–9 choose");
  send("1");
  assert.match(screen(), /▸ 1  First/);
  await client.tasks.taskUpdateJson(input(TaskService.methods.taskupdate.In, {
    project, task: question.id, author: owner, ifRevision: question.revision, options: ["Second", "First"],
  }));
  pane.refresh();
  await ready("choice discarded");
  send(save);
  assert.equal((await readTask(client, project, question.id)).task.resolution, "open");
});

test("a terminal too small to show the choice cannot submit it", async t => {
  const fx = await fixture(t);
  const question = await add(fx.client, fx.project, "Which way?", { type: "decision", options: ["east", "west"] });
  const { send, ready, tui, pane } = ui(t, fx);
  await ready("a answer");
  tui.terminal.rows = 10;
  assert(pane.render(32).join("").includes("enlarge terminal"));
  send("2", save);
  tui.terminal.rows = 32;
  await until(() => !pane.render(106).join("").includes("Saving…"), "submission settled");
  assert.equal((await readTask(fx.client, fx.project, question.id)).task.resolution, "open");
  await ready("Which way?");
  send("2");
  assert(pane.render(106).join("").includes("▸ 2"));
  pane.render(20);
  send(save);
  await until(() => !pane.render(106).join("").includes("Saving…"), "submission settled");
  assert.equal((await readTask(fx.client, fx.project, question.id)).task.resolution, "open");
});

test("small forms keep the cursor and last line visible through resizing", async t => {
  const fx = await fixture(t);
  await add(fx.client, fx.project, "Which way?", { type: "decision" });
  const { send, ready, tui, pane } = ui(t, fx);
  await ready("a answer");
  send("a", ..."X\r".repeat(8), ..."LAST");
  for (const [columns, rows] of [[32, 14], [106, 32], [24, 14], [40, 18]]) {
    tui.terminal.rows = rows;
    const lines = pane.render(columns);
    assert.equal(lines.length, rows - 4);
    assert(lines.some(line => line.includes("LAST" + CURSOR_MARKER)), lines.join("\n"));
    assert(lines.every(line => visibleWidth(line) === columns));
  }
});

test("undo never transfers answer text into the reason field", async t => {
  const fx = await fixture(t);
  const question = await add(fx.client, fx.project, "Which way?", { type: "decision" });
  const { send, ready } = ui(t, fx);
  await ready("a answer");
  send("a", ..."West", "\t", "\x1b[45;5u", save, save);
  await ready("Saved " + question.id);
  const { task } = await readTask(fx.client, fx.project, question.id);
  assert.equal(task.answer, "West");
  assert.equal(task.reason, undefined);
});

test("abandoning a lost request requires confirmation and preserves the draft for a new key", async t => {
  const fx = await fixture(t);
  const question = await add(fx.client, fx.project, "Which way?", { type: "decision" });
  const attempts = [];
  const daemon = new Daemon(fx.port, async (url, init) => {
    if (url.endsWith("/taskAnswer")) {
      attempts.push(JSON.parse(init.body));
      if (attempts.length === 1) throw new Error("Network unavailable");
    }
    return fetch(url, init);
  });
  const { send, ready, screen } = ui(t, fx, { client: signal => daemon.client(signal) });
  await ready("a answer");
  send("a", ..."West", save, save);
  await ready("Delivery uncertain");
  send("!", back, "a");
  assert(!screen().includes("Written answer"));
  assert.equal((await readTask(fx.client, fx.project, question.id)).task.resolution, "open");
  send("!", "d");
  assert(screen().includes("Abandon"));
  send(back);
  assert.equal(attempts.length, 1);
  send("!", "d", save);
  assert.equal(attempts.length, 1);
  await ready("a answer");
  send("a");
  assert(screen().includes("West"));
  send(..." now", save, save);
  await ready("Saved " + question.id);
  assert.equal(attempts.length, 2);
  assert.notEqual(attempts[0].requestKey, attempts[1].requestKey);
  assert.equal((await readTask(fx.client, fx.project, question.id)).task.answer, "West now");
});

test("lost response retries the exact key and only appends one note", async t => {
  const fx = await fixture(t);
  const { project, client } = fx;
  const task = await add(client, project, "Jetty", { status: "in-progress" });
  const calls = [];
  const daemon = new Daemon(fx.port, async (url, init) => {
    const response = await fetch(url, init);
    if (url.endsWith("/taskNote")) {
      calls.push(init.body);
      if (calls.length === 1) {
        assert.equal(response.status, 200);
        await response.text();
        throw new Error("Reply dropped");
      }
    }
    return response;
  });
  const { send, ready } = ui(t, fx, { client: signal => daemon.client(signal) });
  await ready("Jetty");
  send("m", ..."Mooring checked", save, save);
  await ready("Delivery uncertain");
  send("!", save);
  await ready("Saved " + task.id);
  assert.equal(calls[1], calls[0]);
  assert(JSON.parse(calls[0]).requestKey);
  const { events } = await client.tasks.taskHistoryJson(input(TaskService.methods.taskhistory.In, { project, task: task.id }));
  assert.equal(events.filter(event => event.type_ === "note").length, 1);
});

test("complete long fields, child decisions, search, waiting flows and file revisions", async t => {
  const { project, client } = await fixture(t);
  const desc = "🛟".repeat(3100);
  const parent = await add(client, project, "Lifeboat", { desc });
  const task = parent.id;
  const options = Array.from({ length: 100 }, (_, i) => "Long label ".repeat(7) + i);
  const question = await add(client, project, "Pick equipment", { type: "decision", parent: task, options });
  assert.deepEqual((await readTask(client, project, question.id)).options, options);
  const route = { ...start, project };
  const list = await browse(client, route);
  assert.equal(list.rows.length, 1);
  const detail = await inspect(client, list.rows[0], false);
  assert.equal(detail.record.task.desc, desc);
  assert(detail.sections.some(section => section.body.includes(question.id)));
  const flow = await client.flows.flowStartJson(input(FlowService.methods.flowstart.In, { project, task, author: owner }));
  await client.flows.flowAwaitJson(input(FlowService.methods.flowawait.In, {
    project, task, author: owner, ifRevision: flow.flow.revision, waitKey: "crew", reason: "Need crew", checkpoint: desc,
  }));
  const waiting = (await browse(client, { ...route, view: "Flows" })).rows[0];
  assert.equal(waiting.state, "waiting");
  assert((await inspect(client, waiting, false)).sections.some(section => section.body.includes(desc)));
  const link = { project, author: owner, name: "Manifest", location: "https://example.org/tides" };
  await client.artifacts.artifactLinkJson(input(ArtifactService.methods.artifactlink.In, link));
  const files = await browse(client, { ...route, view: "Files" });
  assert.equal(files.rows[0].title, link.name);
  assert((await inspect(client, files.rows[0], false)).sections.some(section => section.body === link.location));
  const events = (await browse(client, { ...route, view: "Timeline" })).rows;
  assert(events.some(event => !event.id && event.state === "artifact_link"));
  const query = { ...route, view: "Search", query: "Lifeboat" };
  await until(async () => (await browse(client, query)).rows.length > 0, "indexed");
  const result = (await browse(client, query)).rows[0];
  assert((await inspect(client, result, false)).sections.some(section => section.body.includes("Lifeboat")));
});

test("compact footer keeps actions and dismissal visible", async t => {
  const fx = await fixture(t);
  await add(fx.client, fx.project, "Review the release", { status: "in-progress" });
  const { ready, pane, tui, send } = ui(t, fx);
  tui.terminal.rows = 22;
  await ready("Review the release");
  send(right);
  await ready("[Tasks]");
  const footer = pane.render(57).slice(-3, -1);
  assert(footer.some(line => line.includes("⎋ close")), footer.join("\n"));
  assert(footer.some(line => line.includes("? actions")));
  send("\x1bOP");
  assert.match(pane.render(57).join("\n"), /Edit task/);
  send(back);
  assert.match(pane.render(57).join("\n"), /Review the release/);
});

test("a late option stays visible on resizing a long record", async t => {
  const fx = await fixture(t);
  const options = Array.from({ length: 14 }, (_, i) => "岸壁 " + (i + 1) + "  " + "wide ".repeat(8));
  await add(fx.client, fx.project, "Which quay?", { type: "decision", options, desc: "Outline ".repeat(650) });
  const { ready, pane, tui, send } = ui(t, fx);
  await ready("1–9 choose");
  send("9", down, down, down);
  for (const [width, rows] of [[105, 32], [57, 22], [39, 16], [92, 27]]) {
    tui.terminal.rows = rows;
    const screen = pane.render(width).join("\n");
    assert.match(screen, /▸ 12  岸壁 12/);
  }
});

test("active task tree and derived attention survive overlapping root and decision rows", async t => {
  const { client, project } = await fixture(t);
  const root = await add(client, project, "Parent", { status: "in-progress" });
  await add(client, project, "Child", { parent: root.id });
  await add(client, project, "Choice", { parent: root.id, type: "decision" });
  const items = (await browse(client, start)).rows;
  assert.deepEqual(items.map(row => [row.title, row.depth]), [["Parent", 0], ["Child", 1]]);
  const needs = (await browse(client, { ...start, view: "Needs you" })).rows;
  assert.equal(needs.find(item => item.id === root.id).state, "needs input");
});

test("project tabs focus existing projects and close only additional tabs", async t => {
  const fx = await fixture(t);
  const other = join(fx.dir, "second");
  await mkdir(other);
  await fx.client.projects.projectAddJson(new ProjectService.methods.projectadd.In("SECOND", other));
  await add(fx.client, fx.project, "Home task");
  await add(fx.client, other, "Away task");
  const { ready, screen, send, session } = ui(t, fx);
  await ready("All Projects  [project]");
  send(right);
  await ready("Home task");
  assert(!screen().includes("Away task"));
  send("P");
  assert(screen().includes("[project]"));
  send("p");
  await ready("↵ open");
  send(down, enter);
  await ready("Away task");
  assert(screen().includes("All Projects  project  [second]"));
  assert(screen().includes("⇧P close tab"));
  assert(!screen().includes("Home task"));
  send("p");
  await ready("↵ open");
  send(enter);
  await ready("Away task");
  assert.equal(screen().split("\n")[1].match(/second/g).length, 1);
  send("\t");
  await ready("[All Projects]");
  assert(screen().includes("Home task") && screen().includes("Away task"));
  send("P", "\x1b[Z");
  await ready("[second]");
  send(esc);
  const again = ui(t, fx, { session });
  await again.ready("All Projects  [project]  second");
  again.send("\t");
  await again.ready("[second]");
  again.send("P");
  await again.ready("[project]");
  assert(!again.screen().includes("second"));
});

test("a newly registered working project becomes a single pinned tab on reopening", async t => {
  const fx = await fixture(t);
  let working = fx.project;
  const currentProject = () => working;
  const { ready, send, screen, session, pane } = ui(t, fx, { currentProject });
  await ready("All Projects  [project]");
  const nested = join(fx.project, "nested");
  await mkdir(nested);
  await fx.client.projects.projectAddJson(new ProjectService.methods.projectadd.In("NESTED", nested));
  working = nested;
  pane.refresh();
  await ready("All Projects  [project]");
  send("p");
  await ready("↵ open");
  send(down, right);
  await ready("project  [nested]");
  send(esc);
  const reopened = ui(t, fx, { currentProject, session });
  await reopened.ready("No items");
  assert.match(reopened.screen().split("\n")[1], /All Projects  \[nested\]/);
  reopened.send("P", "\t");
  await reopened.ready("[All Projects]");
  assert.deepEqual(session.projects, []);
});

test("the offline picker returns to the working project after first connection", async t => {
  const fx = await fixture(t);
  let working;
  const session = createWorkbenchSession();
  session.projects.push(fx.project);
  const { pane, ready, send, screen } = ui(t, fx, { session, online: false, currentProject: () => working });
  await ready("OFFLINE");
  send("p");
  await ready("↵ open");
  working = fx.project;
  pane.setOnline(true);
  assert.deepEqual(session.projects, []);
  await ready("All Projects  [project]");
  send("\x1b[D");
  await ready("No items");
  assert.match(screen().split("\n")[1], /All Projects  \[project\]/);
});

test("project-specific creation, task editing and status review are distinct writes", async t => {
  const fx = await fixture(t);
  const { send, ready, screen } = ui(t, fx);
  await ready("No items");
  send("p");
  await ready("↵ open");
  send(enter);
  await ready("No items");
  send(right);
  await ready("[Tasks]");
  send("n", ..."New port", "\t", ..."Logbook", save);
  assert.match(screen(), /New port/);
  send(save);
  await ready("Saved ORI-T-1");
  send("e", ..." authority", save, save);
  await ready("Saved ORI-T-1");
  await ready("New port authority");
  send("s", right, "\t", ..."Beginning review", save, save);
  await ready("Saved ORI-T-1");
  await ready("in-progress");
  assert.equal((await lastEvent(fx.client, fx.project, "ORI-T-1")).payload.patch.reason, "Beginning review");
  send("s", right, "\t", " ", save);
  assert.match(screen(), /⌃S confirm/);
  send(save);
  await ready("Saved ORI-T-1");
  await ready("blocked");
  assert.equal((await lastEvent(fx.client, fx.project, "ORI-T-1")).payload.patch.reason, undefined);
  send("c", ..."Survey", save, save);
  await ready("Saved ORI-T-2");
  send("q", ..."Proceed?", "\t", ..."Yes", enter, ..."No", save, save);
  await ready("Saved ORI-Q-3");
  const { client, project } = fx;
  const decision = await readTask(client, project, "ORI-Q-3");
  assert.equal(decision.task.parent, "ORI-T-1");
  assert.deepEqual(decision.options, ["Yes", "No"]);
  const parent = await readTask(client, project, "ORI-T-1");
  assert.equal(parent.task.desc, "Logbook");
});

test("files can be opened at project and selected task scopes", async t => {
  const fx = await fixture(t);
  const link = { project: fx.project, author: owner, name: "Tides", location: "https://example.org/harbour" };
  await fx.client.artifacts.artifactLinkJson(input(ArtifactService.methods.artifactlink.In, link));
  await add(fx.client, fx.project, "Boat", { status: "in-progress" });
  const { send, ready } = ui(t, fx);
  await ready("Boat");
  send("p");
  await ready("↵ open");
  send(enter);
  await ready("Boat");
  send("v");
  await ready("Tides");
});

test("external title edit cannot be reverted by reviewing an unrelated description draft", async t => {
  const fx = await fixture(t);
  const { client, project } = fx;
  const item = await add(client, project, "Buoy", { desc: "Paint", status: "in-progress" });
  const { send, ready, pane } = ui(t, fx);
  await ready("Buoy");
  send("e", "\t", ..." red");
  await client.tasks.taskUpdateJson(input(TaskService.methods.taskupdate.In, {
    project, task: item.id, author: owner, ifRevision: item.revision, title: "Port buoy",
  }));
  pane.refresh();
  await ready("Changed elsewhere");
  send(save);
  assert.equal((await readTask(client, project, item.id)).task.desc, "Paint");
  send("\x12", save, save);
  await ready("Saved " + item.id);
  const saved = (await readTask(client, project, item.id)).task;
  assert.equal(saved.title, "Port buoy");
  assert.equal(saved.desc, "Paint red");
});

for (const reordered of [false, true]) {
  test("edited option requires fresh review after " + (reordered ? "reordering" : "a title edit"), async t => {
    const fx = await fixture(t);
    const { project, client } = fx;
    const question = await add(client, project, "Direction?", { type: "decision", options: ["east", "west"] });
    const { send, ready, pane, screen } = ui(t, fx);
    await ready("a answer");
    send("2", "e", ..." custom");
    await client.tasks.taskUpdateJson(input(TaskService.methods.taskupdate.In, {
      project, task: question.id, author: owner, ifRevision: question.revision,
      title: "New direction?", options: reordered ? ["west", "east"] : undefined,
    }));
    pane.refresh();
    await ready("Changed elsewhere");
    send(f2);
    await ready("a answer");
    send("1", "e");
    assert(!screen().includes("west custom"));
    send(f2);
    await ready("a answer");
    send("2", "e");
    assert(screen().includes("west custom"));
    assert(screen().includes("Changed elsewhere"));
    send(save, save);
    assert.equal((await readTask(client, project, question.id)).task.resolution, "open");
    send("\x12", save);
    assert(screen().includes("⌃S confirm"));
    send(save);
    await ready("Saved " + question.id);
    const saved = (await readTask(client, project, question.id)).task;
    assert.equal(saved.answer, "west custom");
    assert.equal(saved.chosenOption, undefined);
  });
}

test("a written answer remains available for comparison after conflict and dismissal", async t => {
  const fx = await fixture(t);
  const { project, client } = fx;
  const question = await add(client, project, "Which berth?", { type: "decision" });
  const { send, ready, pane, session } = ui(t, fx);
  await ready("a answer");
  send("a", ..."Berth one");
  await client.tasks.taskUpdateJson(input(TaskService.methods.taskupdate.In, {
    project, task: question.id, author: owner, ifRevision: question.revision, title: "New berth?",
  }));
  pane.refresh();
  await ready("Changed elsewhere");
  pane.dispose();
  const second = ui(t, fx, { session });
  await second.ready("a answer");
  second.send("a");
  assert.match(second.screen(), /Berth one/);
  second.send(save);
  assert.doesNotMatch(second.screen(), /⌃S confirm/);
});

test("closing a parent makes a pending answer read-only even without child revision change", async t => {
  const fx = await fixture(t);
  const { project, client } = fx;
  const root = await add(client, project, "Proposed trip", { status: "in-progress" });
  const question = await add(client, project, "Select ship", { type: "decision", parent: root.id });
  const { ready, pane, send } = ui(t, fx);
  await ready("a answer");
  send("a", ..."Sloop");
  const parent = (await readTask(client, project, root.id)).task;
  await client.tasks.taskUpdateJson(input(TaskService.methods.taskupdate.In, {
    project, task: root.id, author: owner, ifRevision: parent.revision, status: "closed", reason: "Declined", disposition: "rejected",
  }));
  pane.refresh();
  await ready("Changed elsewhere");
  send("\x12", save, save);
  assert.equal((await readTask(client, project, question.id)).task.resolution, "open");
});

test("a transient task read retries without a stream change or stale writes", async t => {
  const fx = await fixture(t);
  await add(fx.client, fx.project, "Inspect", { status: "in-progress", desc: "New detail" });
  let reads = 0;
  const daemon = new Daemon(fx.port, async (url, init) => {
    if (url.endsWith("/taskShow") && ++reads === 1) return new Response("offline", { status: 503 });
    return fetch(url, init);
  });
  const { send, ready, screen } = ui(t, fx, { client: signal => daemon.client(signal) });
  await ready("503");
  send("e");
  assert(!screen().includes("Edit task"));
  await ready("New detail");
  assert.equal(reads, 2);
  assert(!screen().includes("503"));
});

test("a pending retry belongs only to the original selection and online pane", async t => {
  const fx = await fixture(t);
  await add(fx.client, fx.project, "First", { status: "in-progress" });
  await add(fx.client, fx.project, "Second", { status: "in-progress" });
  let reads = 0;
  const daemon = new Daemon(fx.port, async (url, init) => {
    if (url.endsWith("/taskShow") && ++reads !== 2) return new Response("offline", { status: 503 });
    return fetch(url, init);
  });
  const { send, ready, pane } = ui(t, fx, { client: signal => daemon.client(signal) });
  await ready("503");
  send(down);
  await ready("Second");
  await new Promise(resolve => setTimeout(resolve, 700));
  assert.equal(reads, 2);
  pane.refresh();
  await ready("503");
  pane.setOnline(false);
  await new Promise(resolve => setTimeout(resolve, 700));
  assert.equal(reads, 3);
});

test("a delayed selection cannot overwrite the next preview", async t => {
  const fx = await fixture(t);
  await add(fx.client, fx.project, "First", { desc: "First details" });
  await add(fx.client, fx.project, "Second", { desc: "Second details" });
  const [first, second] = (await browse(fx.client, start)).rows;
  let release;
  const daemon = new Daemon(fx.port, async (url, init) => {
    const response = await fetch(url, init);
    if (url.endsWith("/taskShow") && JSON.parse(init.body).task === first.id) {
      await new Promise(resolve => { release = resolve; });
    }
    return response;
  });
  const { send, ready, screen } = ui(t, fx, { client: signal => daemon.client(signal) });
  await ready("No items");
  send(right);
  await until(() => release !== undefined, "First task held");
  send(down);
  await ready(second.title + " details");
  release();
  await new Promise(resolve => setImmediate(resolve));
  assert(!screen().includes(first.title + " details"));
});

test("Backspace restores selection and preview scroll after expanded detail", async t => {
  const fx = await fixture(t);
  await add(fx.client, fx.project, "Survey", { desc: Array.from({ length: 70 }, (_, i) => "Line " + i).join("\n"), status: "in-progress" });
  const { send, ready, screen } = ui(t, fx);
  await ready("Line 0");
  send("\x1b[6~");
  const before = screen();
  assert(!before.includes("Line 0"));
  send(enter);
  assert.match(screen(), /Line 0/);
  send(back);
  assert.equal(screen(), before);
});
