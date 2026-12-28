import assert from "node:assert/strict";
import test from "node:test";
import { mkdir, mkdtemp, realpath, rm } from "node:fs/promises";
import { join } from "node:path";
import { CURSOR_MARKER, visibleWidth } from "@earendil-works/pi-tui";
import { Answer_Choice, Changes, Daemon, input, ActivityService, ArtifactService, DecisionService, FlowService, ProjectService, SearchService, StatusService, TaskService, TextChange } from "ori-api";
import { DEFAULT_SEARCH, NO_TASK_FILTERS, NO_TIMELINE_FILTER } from "../dist/ui/browse.js";
import { inspect } from "../dist/ui/inspect.js";
import { FILTER_SHEETS } from "../dist/ui/filters.js";
import { filterLabels } from "../dist/ui/route.js";
import { createWorkbenchSession } from "../dist/ui/index.js";
import { readTask } from "../dist/ui/ledger.js";
import { openAlpha, activeTask, add, browse, back, counted, ctrlR, down, enter, esc, f1, f2, indexed, isSelected, left, listPane, listing as start, owner, registerProject, right, save, scrollPreview, search, shiftTab, tab, ui, unwrapped, up } from "./ui-support.mjs";
import { fixture, until } from "../../tests/fixture.mjs";

test("attention preview and detail show the complete question", async t => {
  const fx = await fixture(t);
  await add(fx.client, fx.project, "A".repeat(1200) + " urgent?", { type: "decision", options: ["yes", "no"] });
  const { ready, send, screen, pane } = ui(t, fx);
  await ready("ORI-Q-1");
  scrollPreview(pane, 30);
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
  send("3");
  await ready("[3 Timeline]");
  send(enter, enter);
  await ready("Initial");
  assert(screen().includes("In progress"));
  await client.tasks.taskUpdateJson(input(TaskService.methods.taskupdate.In, {
    project, task: task.id, title: "Updated", ifRevision: task.revision, author: owner,
  }));
  pane.refresh();
  await ready("Updated");
  assert(screen().includes("Updated"));
  assert.match(screen(), /Updated\s+In progress\s*│/);
  assert(!screen().includes("Initial"));
  send("N");
  assert(screen().includes("Select a project"));
});

test("written reply and edited choice have separate drafts", async t => {
  const fx = await fixture(t);
  await add(fx.client, fx.project, "Proceed?", { type: "decision", options: ["yes", "no"] });
  const { ready, send, screen } = ui(t, fx);
  await ready("Proceed?");
  send(enter);
  await ready("w write answer");
  send("w", ..."Custom", f2);
  await ready("w write answer");
  send("2", "e", f2);
  await ready("w write answer");
  send("w");
  assert(screen().includes("Custom"));
  send(f2);
  await ready("w write answer");
  send("2", "e", ..." thanks", f2);
  await ready("w write answer");
  send("2", "e");
  assert(screen().includes("no thanks"));
});

test("supporting views never create tasks or implicitly select a project", async t => {
  const fx = await fixture(t);
  await add(fx.client, fx.project, "Boat", { status: "in-progress" });
  const { ready, send, screen, choose } = ui(t, fx, { currentProject: () => undefined });
  await ready("Boat");
  choose("Project files");
  await ready("Files");
  send("N", ..."Dock", save, save);
  await until(() => !screen().includes("Saving…"), "submission finished");
  await ready("Files");
  assert.equal((await browse(fx.client, start)).rows.length, 1);
  assert(!screen().includes("n new"));
  assert.doesNotMatch(screen(), /N new|New task|Select a project/);
  send("1");
  await ready("[1 Needs you]");
  send("N");
  assert(screen().includes("Select a project"));
  for (const [key, view] of [["3", "[3 Timeline]"], ["5", "[5 Flows]"], ["/", "Search · Boat"]]) {
    send(key, ...(key === "/" ? ["Boat", enter] : []));
    await ready(view);
    send("N");
    assert(!screen().includes("n new") && !screen().includes("New task"));
    assert.doesNotMatch(screen(), /N new|Select a project/);
  }
});

test("identical project basenames and decision IDs remain distinguishable when choosing", async t => {
  const fx = await fixture(t);
  const other = join(fx.dir, "second-" + "x".repeat(90), "project");
  await mkdir(other, { recursive: true });
  await fx.client.projects.projectAddJson(new ProjectService.methods.projectadd.In("ORI", other));
  for (const project of [fx.project, other]) {
    await add(fx.client, project, "Proceed?", { type: "decision", options: ["yes", "no"] });
  }
  const view = ui(t, fx, { currentProject: () => undefined });
  const { ready, send, screen } = view;
  await ready("Proceed?");
  const entries = listPane(view, 106).filter(line => line.includes("ORI-Q-1"));
  assert.equal(entries.length, 2);
  assert.notEqual(entries[0].replace("▌", " "), entries[1]);
  const rows = screen().split("\n").filter(line => line.includes("ORI-Q-1")).slice(0, 2);
  const shown = new Set();
  for (let i = 0; i < 2; i++) {
    send(enter);
    await ready("1–9 choose");
    send("2");
    assert(screen().includes("▸ 2  no"));
    shown.add([fx.project, other].find(path => unwrapped(screen()).includes(path)));
    send(back, back);
    await ready("Proceed?");
    send(down);
    await ready("Proceed?");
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
  const { ready, send, screen, choose } = ui(t, fx);
  await ready("Nothing needs you right now");
  send("p");
  await ready("Enter open");
  send(enter);
  await ready("[4 Tasks]");
  choose("Project files");
  await ready("Report");
  send(enter);
  assert(screen().includes("r" + current.artifact.revision));
  assert(screen().includes("r" + artifact.revision));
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
  await ready("Which ferry?");
  send(enter);
  await ready("1–9 choose");
  send("2");
  assert.match(screen(), /▸ 2  Same/);
  send(enter);
  assert.equal((await readTask(client, project, q.id)).task.resolution, "open");
  send(save);
  assert.match(screen(), /Ctrl\+S confirm/);
  assert.equal((await readTask(client, project, q.id)).task.resolution, "open");
  send(save);
  await ready("Saved " + q.id);
  assert.match(screen(), /Saved \S+ · r\d+/);
  assert(!screen().includes("revision"), screen());
  const saved = (await readTask(client, project, q.id)).task;
  assert.equal(saved.chosenOption, 2n);
  assert.equal(saved.answerer.kind, "owner");
  send("4");
  await ready("[4 Tasks]");
  send("2");
  await ready("[2 Decisions]");
  send("v", "v");
  await ready("R reopen");
  send("R", ..."Verify tides", save);
  assert.match(screen(), /Ctrl\+S confirm/);
  send(save);
  await ready("Saved " + q.id);
  assert.equal((await lastEvent(client, project, q.id)).reason, "Verify tides");
  send("w", "2", save, save);
  await ready("R reopen");
  const answer = (await readTask(client, project, q.id)).task;
  assert.equal(answer.answer, "2");
  assert.equal(answer.chosenOption, undefined);
  for (const [width, height] of [[100, 40], [45, 18], [75, 21]]) {
    tui.terminal.rows = height;
    const lines = pane.render(width);
    assert.equal(lines.length, height - 4);
    for (const line of lines) assert.equal(visibleWidth(line), width);
  }
  send("R", save);
  assert.match(screen(), /Ctrl\+S confirm/);
  send(save);
  await ready("Saved " + q.id);
  assert.equal((await lastEvent(client, project, q.id)).reason, undefined);
});

test("multiline notes resume across dismissal and stale choices never write", async t => {
  const fx = await fixture(t);
  const { project, client } = fx;
  const root = await add(client, project, "Beacon", { status: "in-progress" });
  const first = ui(t, fx);
  await first.ready("Beacon");
  first.send("c", ..."Alpha", enter, ..."Bravo", esc);
  const { ready, send, pane, screen } = ui(t, fx, { session: first.session });
  await ready("Beacon");
  send("c");
  assert.match(screen(), /Draft restored/);
  send(save, save);
  await ready("Saved " + root.id);
  await ready("Alpha");
  assert.equal((await readTask(client, project, root.id)).notes[0], "Alpha\nBravo");
  const question = await add(client, project, "Which lighthouse?", { parent: root.id, type: "decision", options: ["First", "Second"] });
  pane.refresh();
  await ready("Which lighthouse?");
  send(up, enter);
  await ready("1–9 choose");
  send("1");
  assert.match(screen(), /▸ 1  First/);
  await client.tasks.taskUpdateJson(input(TaskService.methods.taskupdate.In, {
    project, task: question.id, author: owner, ifRevision: question.revision, options: ["Second", "First"],
  }));
  pane.refresh();
  await ready("choice discarded");
  send(save, save);
  assert.doesNotMatch(screen(), /Ctrl\+S confirm|Saving…/);
  assert.equal((await readTask(client, project, question.id)).task.resolution, "open");
});

test("a terminal too small to show the choice cannot submit it", async t => {
  const fx = await fixture(t);
  const question = await add(fx.client, fx.project, "Which way?", { type: "decision", options: ["east", "west"] });
  const { send, ready, tui, pane } = ui(t, fx);
  await ready("Which way?");
  send(enter);
  await ready("w write answer");
  tui.terminal.rows = 10;
  assert(pane.render(32).join("").includes("enlarge terminal"));
  send("2", save, save);
  tui.terminal.rows = 32;
  assert.doesNotMatch(pane.render(106).join(""), /Ctrl\+S confirm|Saving…|▸ 2/);
  await until(() => !pane.render(106).join("").includes("Saving…"), "submission settled");
  assert.equal((await readTask(fx.client, fx.project, question.id)).task.resolution, "open");
  await ready("Which way?");
  send("2");
  assert(pane.render(106).join("").includes("▸ 2"));
  pane.render(20);
  send(save, save);
  assert.doesNotMatch(pane.render(106).join(""), /Ctrl\+S confirm|Saving…/);
  await until(() => !pane.render(106).join("").includes("Saving…"), "submission settled");
  assert.equal((await readTask(fx.client, fx.project, question.id)).task.resolution, "open");
});

test("small forms keep the cursor and last line visible through resizing", async t => {
  const fx = await fixture(t);
  await add(fx.client, fx.project, "Which way?", { type: "decision" });
  const { send, ready, tui, pane } = ui(t, fx);
  await ready("Which way?");
  send(enter);
  await ready("w write answer");
  send("w", ..."X\r".repeat(8), ..."LAST");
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
  await ready("w write answer");
  send("w", ..."West", "\t", "\x1b[45;5u", save, save);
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
  await ready("w write answer");
  send("w", ..."West", save, save);
  await ready("Delivery uncertain");
  send("!", back, "w");
  assert(!screen().includes("Written answer"));
  assert.equal((await readTask(fx.client, fx.project, question.id)).task.resolution, "open");
  send("!", "d");
  assert(screen().includes("Abandon"));
  send(back);
  assert.equal(attempts.length, 1);
  send("!", "d", save);
  assert.equal(attempts.length, 1);
  await ready("w write answer");
  send("w");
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
  let status;
  const daemon = new Daemon(fx.port, async (url, init) => {
    const response = await fetch(url, init);
    if (url.endsWith("/taskNote")) {
      calls.push(init.body);
      if (calls.length === 1) {
        status = response.status;
        await response.text();
        throw new Error("Reply dropped");
      }
    }
    return response;
  });
  const { send, ready } = ui(t, fx, { client: signal => daemon.client(signal) });
  await ready("Jetty");
  send("c", ..."Mooring checked", save, save);
  await ready("Delivery uncertain");
  assert.equal(status, 200);
  assert.equal((await lastEvent(client, project, task.id)).type_, "note");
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
  const acceptance = "⚓".repeat(3100);
  const next = "⛵".repeat(3100);
  const parent = await add(client, project, "Lifeboat", { desc, acceptance, next: new TextChange(next) });
  const finding = await add(client, project, "Leak", { type: "defect", evidence: "🌊".repeat(3100) });
  const complete = (await readTask(client, project, parent.id)).task;
  assert.equal(complete.acceptance, acceptance);
  assert.equal(complete.next, next);
  assert.equal((await readTask(client, project, finding.id)).task.evidence, "🌊".repeat(3100));
  const task = parent.id;
  const options = Array.from({ length: 100 }, (_, i) => "Long label ".repeat(7) + i);
  const question = await add(client, project, "Pick equipment", { type: "decision", parent: task, options });
  assert.deepEqual((await readTask(client, project, question.id)).options, options);
  const route = { ...start, project };
  const list = await browse(client, route);
  assert.equal(list.rows.length, 2);
  const detail = await inspect(client, list.rows.find(item => item.id === task), false);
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
  send("4");
  await ready("[4 Tasks]");
  const footer = pane.render(57).slice(-3, -1);
  assert(footer.some(line => line.includes("Esc close")), footer.join("\n"));
  assert(footer.some(line => line.includes("a actions")));
  send(f1);
  assert.match(pane.render(57).join("\n"), /Edit fields/);
  send(back);
  assert.match(pane.render(57).join("\n"), /Review the release/);
});

test("a late option stays visible on resizing a long record", async t => {
  const fx = await fixture(t);
  const options = Array.from({ length: 14 }, (_, i) => "岸壁 " + (i + 1) + "  " + "wide ".repeat(8));
  await add(fx.client, fx.project, "Which quay?", { type: "decision", options, desc: "Outline ".repeat(650) });
  const { ready, pane, tui, send } = ui(t, fx);
  await ready("Which quay?");
  send(enter);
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
  assert.equal(needs.find(item => item.id === root.id).section, "In progress");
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
  send("4");
  await ready("Home task");
  assert(!screen().includes("Away task"));
  send("W");
  assert(screen().includes("[project]"));
  send("p");
  await ready("Enter open");
  send(down, enter);
  await ready("Away task");
  assert(screen().includes("All Projects  project  [second]"));
  assert(screen().includes("W close tab"));
  assert(!screen().includes("Home task"));
  send("p");
  await ready("Enter open");
  send(enter);
  await ready("Away task");
  assert.equal(screen().split("\n")[1].match(/second/g).length, 1);
  send("\t");
  await ready("[All Projects]");
  assert(screen().includes("Home task") && screen().includes("Away task"));
  send("W", shiftTab);
  await ready("[second]");
  send(esc);
  const again = ui(t, fx, { session });
  await again.ready("All Projects  [project]  second");
  again.send("\t");
  await again.ready("[second]");
  again.send("W");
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
  await ready("Enter open");
  send(down, right);
  await ready("project  [nested]");
  send(esc);
  const reopened = ui(t, fx, { currentProject, session });
  await reopened.ready("Nothing needs you right now");
  assert.match(reopened.screen().split("\n")[1], /All Projects  \[nested\]/);
  reopened.send("W", "\t");
  await reopened.ready("[All Projects]");
  assert.deepEqual(session.projects, []);
});

test("the offline picker returns to the working project after first connection", async t => {
  const fx = await fixture(t);
  let working;
  const session = createWorkbenchSession();
  session.projects.push(fx.project);
  const { pane, ready, send, screen } = ui(t, fx, { session, online: false, currentProject: () => working,
    projectResolved: false });
  await ready("OFFLINE");
  send("p");
  await ready("[6 All projects]");
  working = fx.project;
  pane.setOnline(true);
  pane.setProjectResolved(true);
  assert.deepEqual(session.projects, []);
  await ready("All Projects  [project]");
  send(left);
  await ready("Nothing needs you right now");
  assert.match(screen().split("\n")[1], /All Projects  \[project\]/);
});

test("a reconnect reads the open view once, after the working directory is resolved again", async t => {
  const request = fetch;
  let lists = 0;
  const scopes = [];
  t.mock.method(globalThis, "fetch", (url, options) => {
    if (String(url).endsWith("/projectList")) lists++;
    if (String(url).endsWith("/projectStatus")) scopes.push(JSON.parse(options.body).project);
    return request(url, options);
  });
  const fx = await fixture(t);
  const { pane, ready, screen } = ui(t, fx);
  await ready("Nothing needs you right now");
  lists = 0;
  scopes.length = 0;
  pane.setOnline(false);
  pane.setProjectResolved(false);
  pane.setOnline(true);
  const held = lists;
  assert.match(screen().split("\n")[1], /Loading…/);
  pane.setProjectResolved(true);
  await ready("Nothing needs you right now");
  await until(() => !screen().includes("Loading…"), "read after the resolution");
  assert.deepEqual([held, lists], [0, 1], "reads while held and in all");
  assert(scopes.includes(fx.project), String(scopes));
});

test("task tags are reviewed in canonical order, prefilled and explicitly cleared", async t => {
  const fx = await fixture(t);
  const { ready, screen, send } = ui(t, fx);
  await ready("Nothing needs you right now");
  send("4");
  await ready("[4 Tasks]");
  send("N", ..."Harbour", shiftTab);
  assert.match(screen(), /Tags · comma-separated, optional/);
  send(..."#UX, API, ux", save);
  assert.match(screen(), /Tags: #api #ux/);
  send(save);
  await ready("Saved ORI-T-1");
  const tags = async () => (await readTask(fx.client, fx.project, "ORI-T-1")).task.tags;
  assert.deepEqual(await tags(), ["api", "ux"]);
  await ready("e edit");
  send("e", ...Array(4).fill("\t"));
  assert.match(screen(), /api, ux/);
  send(...Array(7).fill(back), save);
  assert.match(screen(), /Tags: \(cleared\)/);
  send(save);
  await until(async () => !(await tags()).length, "tags cleared");
});

test("project-specific creation, task editing and status review are distinct writes", async t => {
  const fx = await fixture(t);
  const { send, ready, screen, choose } = ui(t, fx);
  await ready("Nothing needs you right now");
  send("p");
  await ready("Enter open");
  send(enter);
  await ready("[4 Tasks]");
  send("N", ..."New port", "\t", ..."Logbook", save);
  assert.match(screen(), /New port/);
  send(save);
  await ready("Saved ORI-T-1");
  send("e", ..." authority", save, save);
  await ready("Saved ORI-T-1");
  await ready("New port authority");
  send("s", right, "\t", ..."Beginning review", save, save);
  await ready("Saved ORI-T-1");
  await ready("In progress");
  assert.equal((await lastEvent(fx.client, fx.project, "ORI-T-1")).payload.patch.reason, "Beginning review");
  send("s", right, "\t", " ", save);
  assert.match(screen(), /Ctrl\+S confirm/);
  send(save);
  await ready("Saved ORI-T-1");
  await ready("Blocked");
  assert.equal((await lastEvent(fx.client, fx.project, "ORI-T-1")).payload.patch.reason, undefined);
  send("n", ..."Survey", shiftTab, ..."#UX", save, save);
  await ready("Saved ORI-S-2");
  choose("New decision");
  send(..."Proceed?", "\t", ..."Yes", enter, ..."No", "\t", "\t", ..."Api", save, save);
  await ready("Saved ORI-Q-3");
  const { client, project } = fx;
  const decision = await readTask(client, project, "ORI-Q-3");
  assert.deepEqual((await readTask(client, project, "ORI-S-2")).task.tags, ["ux"]);
  assert.deepEqual(decision.task.tags, ["api"]);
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
  const { send, ready, choose } = ui(t, fx);
  await ready("Boat");
  send("p");
  await ready("Enter open");
  send(enter);
  await ready("Boat");
  choose("Project files");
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
  send(save, save);
  assert.doesNotMatch(pane.render(106).join(""), /Ctrl\+S confirm|Saving…/);
  assert.equal((await readTask(client, project, item.id)).task.desc, "Paint");
  send(ctrlR, save, save);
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
    await ready("Direction?");
    send(enter);
    await ready("w write answer");
    send("2", "e", ..." custom");
    await client.tasks.taskUpdateJson(input(TaskService.methods.taskupdate.In, {
      project, task: question.id, author: owner, ifRevision: question.revision,
      title: "New direction?", options: reordered ? ["west", "east"] : undefined,
    }));
    pane.refresh();
    await ready("Changed elsewhere");
    send(f2);
    await ready("w write answer");
    send("1", "e");
    assert(!screen().includes("west custom"));
    send(f2);
    await ready("w write answer");
    send("2", "e");
    assert(screen().includes("west custom"));
    assert(screen().includes("Changed elsewhere"));
    send(save, save);
    assert.equal((await readTask(client, project, question.id)).task.resolution, "open");
    send(ctrlR, save);
    assert(screen().includes("Ctrl+S confirm"));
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
  await ready("w write answer");
  send("w", ..."Berth one");
  await client.tasks.taskUpdateJson(input(TaskService.methods.taskupdate.In, {
    project, task: question.id, author: owner, ifRevision: question.revision, title: "New berth?",
  }));
  pane.refresh();
  await ready("Changed elsewhere");
  pane.dispose();
  const second = ui(t, fx, { session });
  await second.ready("w write answer");
  second.send("w");
  assert.match(second.screen(), /Berth one/);
  second.send(save);
  assert.doesNotMatch(second.screen(), /Ctrl\+S confirm/);
});

test("closing a parent makes a pending answer read-only even without child revision change", async t => {
  const fx = await fixture(t);
  const { project, client } = fx;
  const root = await add(client, project, "Proposed trip", { status: "in-progress" });
  const question = await add(client, project, "Select ship", { type: "decision", parent: root.id });
  const { ready, pane, send } = ui(t, fx);
  await ready("w write answer");
  send("w", ..."Sloop");
  const parent = (await readTask(client, project, root.id)).task;
  await client.tasks.taskUpdateJson(input(TaskService.methods.taskupdate.In, {
    project, task: root.id, author: owner, ifRevision: parent.revision, status: "closed", reason: "Declined", disposition: "rejected",
  }));
  pane.refresh();
  await ready("Changed elsewhere");
  send(ctrlR, save, save);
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
  assert(!screen().includes("Edit fields"));
  await ready("New detail");
  assert.equal(reads, 2);
  assert(!screen().includes("503"));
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
  await ready("Nothing needs you right now");
  send("4");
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
  const { send, ready, screen, pane } = ui(t, fx);
  await ready("Line 0");
  scrollPreview(pane, 10);
  const before = screen();
  assert(!before.includes("Line 0"));
  send(enter);
  assert.match(screen(), /Line 0/);
  send(back);
  assert.equal(screen(), before);
});

test("a top-level branch archives through the actions menu and restores from Archived", async t => {
  const fx = await fixture(t);
  const { project, client } = fx;
  const root = await add(client, project, "Harbour", { status: "in-progress" });
  await add(client, project, "Pier", { parent: root.id });
  const { ready, send, screen, choose, pane } = ui(t, fx);
  await ready("Harbour");
  send("4");
  await ready("[4 Tasks]");
  await ready("e edit");
  choose("Archive branch");
  assert.match(screen(), /Archive branch {2}· {2}1\/2 {2}Archived as/);
  send(right);
  assert(screen().includes("←  Cancelled  →"), screen());
  send(save);
  assert.match(screen(), /Ctrl\+S confirm/);
  send(save);
  await ready("Saved ");
  const archived = (await readTask(client, project, root.id)).task;
  assert.equal(archived.archived, true);
  assert.equal(archived.disposition, "cancelled");
  await ready("No items");
  send("v", "v");
  await ready("Archived");
  await ready("Harbour");
  await ready("Archived as Cancelled");
  const row = (await browse(client, { ...start, project, tasks: "archived" })).rows[0];
  const section = (await inspect(client, row, false)).sections.find(item => item.label === "Archived");
  assert.equal(section.body, "Archived as Cancelled by You. It returns as In progress.");
  send(down);
  assert(isSelected(screen(), "Pier"), screen());
  await ready("read only");
  send("a");
  assert(!screen().includes("Archive branch") && !screen().includes("Restore branch"), screen());
  send(back, up);
  await ready("Archived as Cancelled");
  assert(screen().includes("R restore"), screen());
  choose("Restore branch");
  send(save);
  assert.match(screen(), /Ctrl\+S confirm/);
  send(save);
  await ready("Saved ");
  const restored = (await readTask(client, project, root.id)).task;
  assert.equal(restored.archived, false);
  assert.equal(restored.status, "in-progress");
  pane.dispose();
});

test("archive is offered only on top-level tasks and refusals keep the draft", async t => {
  const fx = await fixture(t);
  const { project, client } = fx;
  const root = await add(client, project, "Quay", { status: "in-progress" });
  await add(client, project, "Mooring", { parent: root.id });
  const { ready, send, screen, choose, pane } = ui(t, fx);
  await ready("Quay");
  send("4");
  await ready("[4 Tasks]");
  send(down);
  await ready("Mooring");
  await ready("e edit");
  send("a");
  assert(screen().includes("Edit fields") && !screen().includes("Archive branch"), screen());
  send(back, up);
  await ready("e edit");
  await client.flows.flowStartJson(input(FlowService.methods.flowstart.In, { project, task: root.id, author: owner }));
  pane.refresh();
  await ready("e edit");
  choose("Archive branch");
  send(save, save);
  await ready("Close the open flow first");
  assert.equal((await readTask(client, project, root.id)).task.archived, false);
  assert(screen().includes("Archive branch"));
  pane.setOnline(false);
  send(f2);
  send("a");
  assert(screen().includes("Open detail") && !screen().includes("Archive branch"), screen());
});

test("a Restore draft is not marked changed by a refresh", async t => {
  const fx = await fixture(t);
  const { project, client } = fx;
  const root = await add(client, project, "Lagoon", { status: "in-progress" });
  await client.tasks.taskArchiveJson(input(TaskService.methods.taskarchive.In, {
    project, task: root.id, author: owner, archiveDisposition: "completed",
  }));
  const { ready, send, screen, choose, pane } = ui(t, fx);
  await ready("Nothing needs you right now");
  send("4");
  await ready("[4 Tasks]");
  send("v", "v");
  await ready("Lagoon");
  await ready("Archived as Completed");
  choose("Restore branch");
  assert.match(screen(), /Restore branch/);
  pane.refresh();
  await ready("Restore branch");
  await ready("1/1");
  assert(!screen().includes("Changed elsewhere"), screen());
});

test("choice labels come from the shared vocabulary", async t => {
  const fx = await fixture(t);
  await add(fx.client, fx.project, "Jetty", { status: "in-progress" });
  const { ready, send, screen } = ui(t, fx);
  await ready("Jetty");
  send("4");
  await ready("[4 Tasks]");
  await ready("e edit");
  send("s");
  assert(screen().includes("←  In progress  →"), screen());
  send(right, right, right, "\t", "\t");
  assert(screen().includes("←  Completed  →"), screen());
});

test("edit writes next step, assignee and acceptance and clears next step", async t => {
  const fx = await fixture(t);
  const { project, client } = fx;
  const root = await add(client, project, "Dock", { status: "in-progress" });
  const { ready, send } = ui(t, fx);
  await ready("Dock");
  send("4");
  await ready("[4 Tasks]");
  await ready("e edit");
  send("e", "\t", "\t", ..."Dredge", "\t", ..."Ada", "\t", "\t", ..."Depth 5 m", save, save);
  await ready("Saved " + root.id);
  const saved = (await readTask(client, project, root.id)).task;
  assert.equal(saved.next, "Dredge");
  assert.equal(saved.assignee, "Ada");
  assert.equal(saved.acceptance, "Depth 5 m");
  await ready("e edit");
  send("e", "\t", "\t", ...Array(6).fill(back), save, save);
  await until(async () => (await readTask(client, project, root.id)).task.next === undefined, "next step cleared");
  assert.equal((await readTask(client, project, root.id)).task.assignee, "Ada");
});

test("finding fields appear only for findings", async t => {
  const fx = await fixture(t);
  const { project, client } = fx;
  const defect = await add(client, project, "Crack", { type: "defect", status: "in-progress" });
  await add(client, project, "Mast", { status: "in-progress" });
  const { ready, send, screen } = ui(t, fx);
  await ready("Crack");
  send("4");
  await ready("[4 Tasks]");
  const pick = async title => {
    for (let i = 0; i < 8 && !isSelected(screen(), title); i++) {
      send(i < 4 ? down : up);
    }
    await ready(title);
    await ready("e edit");
  };
  await pick("Crack");
  send("e", ...Array(6).fill("\t"));
  assert.match(screen(), /7\/\d+ {2}Severity/);
  send(right);
  assert(screen().includes("←  Low  →"), screen());
  send(save, save);
  await ready("Saved " + defect.id);
  assert.equal((await readTask(client, project, defect.id)).task.severity, "low");
  await ready("e edit");
  await pick("Mast");
  send("e");
  for (let i = 0; i < 10; i++) {
    assert(!screen().includes("Severity"), screen());
    send("\t");
  }
});

test("the Blocking field offers Yes and No", async t => {
  const fx = await fixture(t);
  const { project, client } = fx;
  const defect = await add(client, project, "Crack", { type: "defect", status: "in-progress" });
  const { ready, send, screen } = ui(t, fx);
  await ready("Crack");
  send("4");
  await ready("[4 Tasks]");
  await ready("e edit");
  send("e", ...Array(8).fill("\t"));
  assert.match(screen(), /9\/\d+ {2}Blocking/);
  send(right);
  assert(screen().includes("←  Yes  →"), screen());
  send(save, save);
  await ready("Saved " + defect.id);
  assert.equal((await readTask(client, project, defect.id)).task.blocking, true);
});

test("adoption keeps external values of untouched new fields", async t => {
  const fx = await fixture(t);
  const { project, client } = fx;
  const item = await add(client, project, "Slip", { status: "in-progress" });
  const external = (revision, fields) => client.tasks.taskUpdateJson(input(TaskService.methods.taskupdate.In,
    { project, task: item.id, author: owner, ifRevision: revision, ...fields }));
  const { ready, send, pane } = ui(t, fx);
  await ready("Slip");
  send("4");
  await ready("[4 Tasks]");
  await ready("e edit");
  send("e", "\t", "\t", ..."Haul out");
  await external(item.revision, { acceptance: "Depth 5 m", tags: ["api"] });
  pane.refresh();
  await ready("Changed elsewhere");
  send(ctrlR, save, save);
  await ready("Saved " + item.id);
  const adopted = (await readTask(client, project, item.id)).task;
  assert.equal(adopted.acceptance, "Depth 5 m");
  assert.deepEqual(adopted.tags, ["api"]);
  assert.equal(adopted.next, "Haul out");
  await ready("e edit");
  send("e", "\t", "\t", "\t", "\t", "\t", ..." mine");
  await external(adopted.revision, { acceptance: "Theirs" });
  pane.refresh();
  await ready("Changed elsewhere");
  send(ctrlR, save, save);
  await ready("Saved " + item.id);
  assert.equal((await readTask(client, project, item.id)).task.acceptance, "Depth 5 m mine");
});

for (const [draft, expected] of [["#API", ["api", "ux"]], ["#UI", ["ui"]], ["##API", undefined]]) {
  test("adoption replaces only canonically unchanged tags: " + draft, async t => {
    const fx = await fixture(t);
    const { project, client } = fx;
    const item = await add(client, project, "Slip", { status: "in-progress", tags: ["api"] });
    const { ready, send, screen, pane } = ui(t, fx);
    await ready("Slip");
    await ready("e edit");
    send("e", "\t", ..."Haul out", "\t", "\t", "\t", back, back, back, ...draft);
    await client.tasks.taskUpdateJson(input(TaskService.methods.taskupdate.In,
      { project, task: item.id, author: owner, ifRevision: item.revision, addTags: ["ux"] }));
    pane.refresh();
    await ready("Changed elsewhere");
    send(ctrlR, save);
    if (!expected) {
      assert(screen().includes("Use lowercase letters"), screen());
      send(...Array(4).fill("\t"));
      assert(screen().includes(draft), screen());
      return;
    }
    send(save);
    await ready("Saved " + item.id);
    const saved = (await readTask(client, project, item.id)).task;
    assert.equal(saved.desc, "Haul out");
    assert.deepEqual(saved.tags, expected);
  });
}

test("create sets type and status", async t => {
  const fx = await fixture(t);
  const { project, client } = fx;
  const { ready, send, screen } = ui(t, fx);
  await ready("Nothing needs you right now");
  send("4");
  await ready("[4 Tasks]");
  send("N", ..."Ferry", "\t", "\t");
  assert(screen().includes("←  Task  →"), screen());
  send(right);
  assert(screen().includes("←  Milestone  →"), screen());
  send("\t", right);
  assert(screen().includes("←  In progress  →"), screen());
  send(save, save);
  await ready("Saved ORI-M-1");
  const saved = (await readTask(client, project, "ORI-M-1")).task;
  assert.equal(saved.type_, "milestone");
  assert.equal(saved.status, "in-progress");
});

test("detail lays out next step, assignee, acceptance, links and logs", async t => {
  const fx = await fixture(t);
  const { project, client } = fx;
  const text = "🛟".repeat(3100);
  const timelines = [];
  const daemon = new Daemon(fx.port, async (url, init) => {
    if (url.endsWith("/timeline")) timelines.push(JSON.parse(init.body));
    return fetch(url, init);
  });
  const watched = daemon.client(new AbortController().signal);
  const root = await add(client, project, "Berth", {
    desc: "Quay wall", next: new TextChange("Dredge"), assignee: new TextChange("Ada"), acceptance: "Depth 5 m",
  });
  const other = await add(client, project, "Slipway");
  const quiet = await add(client, project, "Mooring");
  const child = await add(client, project, "Bollard", { parent: root.id });
  await client.tasks.taskLinkJson(input(TaskService.methods.tasklink.In,
    { project, task: root.id, relation: "block", targets: [other.id], author: owner }));
  await client.tasks.taskLogJson(input(TaskService.methods.tasklog.In, { project, task: root.id, text, author: owner }));
  const rows = (await browse(client, { ...start, project })).rows;
  const row = id => rows.find(item => item.id === id);
  const sections = async id => (await inspect(watched, row(id), false)).sections;
  const detail = await sections(root.id);
  assert.deepEqual(detail.filter(section => !section.heading).map(section => section.label),
    ["Assignee", "Next step", "Description", "Acceptance", "Subtask", "Blocks", "Log", "Timeline", "Timeline", "Timeline"]);
  assert.equal(timelines.find(body => body.task === root.id && !body.event)?.descendants, true);
  assert.equal(detail.find(section => section.label === "Blocks").body, other.id);
  assert.equal(detail.find(section => section.label === "Log" && !section.heading).body, text);
  const blocked = (await sections(other.id)).find(section => section.label === "Blocked by");
  assert.equal(blocked.body, root.id);
  timelines.length = 0;
  for (const id of [child.id, quiet.id]) assert(!(await sections(id)).some(section => section.label === "Log"));
  assert.equal(timelines.filter(body => body.event?.includes("log")).length, 0);
});

test("two menu-only actions run the selected entry", async t => {
  const { fx } = await activeTask(t, "Harbour");
  const { ready, send, screen, choose } = ui(t, fx);
  await ready("Harbour");
  send("4");
  await ready("[4 Tasks]");
  await ready("e edit");
  choose("Filters");
  assert.match(screen(), /Filters {2}· {2}1\/5 {2}Type/);
  assert(!screen().includes("Archive branch"), screen());
});

test("decision segments cycle Open, Answered, All", async t => {
  const fx = await fixture(t);
  const { project, client } = fx;
  await add(client, project, "Open crossing?", { type: "decision", options: ["a", "b"] });
  const closed = await add(client, project, "Settled crossing?", { type: "decision", options: ["a", "b"] });
  await client.decisions.taskAnswerJson(input(DecisionService.methods.taskanswer.In, {
    project, task: closed.id, author: owner, answer: new Answer_Choice(1n), ifRevision: undefined, requestKey: undefined,
  }));
  const { ready, send, screen } = ui(t, fx);
  await ready("Open crossing?");
  send("2");
  await ready("[Open 1]");
  await ready("Open crossing?");
  assert(!screen().includes("Settled crossing?"), screen());
  send("v");
  await ready("[Answered 1]");
  await ready("Settled crossing?");
  assert(!screen().includes("Open crossing?"), screen());
  send("v");
  await ready("[All 2]");
  await ready("Open crossing?");
  assert(screen().includes("Settled crossing?"), screen());
  send("v");
  await ready("[Open 1]");
});

test("flow segments", async t => {
  const fx = await fixture(t);
  const { project, client } = fx;
  const flow = async (title, finish) => {
    const task = await add(client, project, title, { status: "in-progress" });
    const started = await client.flows.flowStartJson(input(FlowService.methods.flowstart.In, { project, task: task.id, author: owner }));
    if (finish === "waiting") {
      await client.flows.flowAwaitJson(input(FlowService.methods.flowawait.In, {
        project, task: task.id, author: owner, ifRevision: started.flow.revision, waitKey: "crew", reason: "Need crew", checkpoint: "x",
      }));
    } else if (finish === "paused") {
      await client.flows.flowPauseJson(input(FlowService.methods.flowpause.In, {
        project, task: task.id, author: owner, ifRevision: started.flow.revision, checkpoint: "x",
      }));
    } else if (finish === "closed") {
      await client.flows.flowCloseJson(input(FlowService.methods.flowclose.In, {
        project, task: task.id, author: owner, ifRevision: started.flow.revision, outcome: "done",
      }));
    }
  };
  await flow("Dredging run", "running");
  await flow("Crew wait", "waiting");
  await flow("Dock pause", "paused");
  await flow("Retired run", "closed");
  const { ready, send, screen } = ui(t, fx);
  await ready("Dredging run");
  send("5");
  await ready("[Active 3]");
  await ready("Crew wait");
  assert(screen().includes("Dredging run") && !screen().includes("Retired run"), screen());
  send("v");
  await ready("[Waiting 1]");
  await ready("Crew wait");
  assert(!screen().includes("Dredging run") && !screen().includes("Retired run"), screen());
  send("v");
  await ready("[Running 1]");
  await ready("Dredging run");
  for (const other of ["Crew wait", "Dock pause", "Retired run"]) assert(!screen().includes(other), screen());
  send("v");
  await ready("[Paused 1]");
  await ready("Dock pause");
  for (const other of ["Dredging run", "Crew wait", "Retired run"]) assert(!screen().includes(other), screen());
  send("v");
  await ready("[Closed 1]");
  await ready("Retired run");
  assert(!screen().includes("Dredging run") && !screen().includes("Crew wait") && !screen().includes("Dock pause"), screen());
  send("v");
  await ready("[All 4]");
  await ready("Retired run");
  assert(screen().includes("Dredging run") && screen().includes("Crew wait"), screen());
});

test("task tag filters keep ancestors, require every tag and reset the text editor", async t => {
  const fx = await fixture(t);
  const { project, client } = fx;
  const root = await add(client, project, "Pier");
  await add(client, project, "Ramp", { parent: root.id, tags: ["api", "ux"] });
  await add(client, project, "Dock", { tags: ["api"] });
  const { ready, send, screen } = ui(t, fx);
  await ready("Nothing needs you right now");
  send("4");
  await ready("Dock");
  send("f", "\t", "\t", "\t");
  assert.match(screen(), /Tags · comma-separated \(AND\)/);
  send(..."#UX, api, ux", save);
  await ready("tags:api,ux");
  assert(screen().includes("Ramp") && screen().includes("Pier") && !screen().includes("Dock"), screen());
  send("f", "\t", "\t", "\t", ctrlR, ..."#API", save);
  await ready("tag:api");
  assert(screen().includes("Dock"), screen());
  send("f", ctrlR, save);
  await ready("Ramp");
  assert(!screen().includes("tag:"), screen());
});

test("task filters narrow rows with tree context and clear", async t => {
  const fx = await fixture(t);
  const { project, client } = fx;
  const parent = await add(client, project, "Pier works", { status: "planned" });
  await add(client, project, "Cracked bollard", { parent: parent.id, type: "defect", status: "blocked" });
  await add(client, project, "Skiff", {});
  const narrowed = await browse(client, { ...start, project, filters: { ...NO_TASK_FILTERS, type: "defect" } });
  assert.deepEqual(narrowed.rows.map(row => [row.title, row.context]), [["Pier works", true], ["Cracked bollard", false]]);
  const { ready, send, screen, choose, session } = ui(t, fx);
  await ready("Cracked bollard");
  send("4");
  await ready("[Open]");
  await ready("Skiff");
  await ready("e edit");
  choose("Filters");
  send(right, right, right, right, right);
  assert(screen().includes("←  Defect  →"), screen());
  send(save);
  await ready("· Defect");
  await ready("Cracked bollard");
  assert(screen().includes("Pier works") && !screen().includes("Skiff"), screen());
  await ready("e edit");
  choose("Clear filters");
  await ready("Skiff");
  assert(screen().includes("[Open]") && !screen().includes("Defect"), screen());
  assert(screen().includes("Cracked bollard") && screen().includes("Pier works"));
  assert.equal(session.drafts.size, 0);
});

async function pickRow({ ready, send, screen }, title) {
  for (let i = 0; i < 8 && !isSelected(screen(), title); i++) {
    send(i < 4 ? down : up);
  }
  await ready(title);
  await ready("e edit");
}

const linksOf = async (client, project, task) => (await client.tasks.taskLinksJson(input(TaskService.methods.tasklinks.In,
  { project, task, cursor: undefined }))).items.map(({ edge }) => [edge.source, edge.target, edge.relation]);

async function linkTasks(t) {
  const fx = await fixture(t);
  const { project, client } = fx;
  const a = await add(client, project, "Alpha", { status: "in-progress" });
  const b = await add(client, project, "Bravo", { status: "in-progress" });
  return { fx, project, client, a, b };
}

test("link outgoing and incoming relations", async t => {
  const { fx, project, client, a, b } = await linkTasks(t);
  const c = await add(client, project, "Charlie", { status: "in-progress" });
  const sent = counted(fx, "/taskLink");
  const view = ui(t, fx, { client: sent.client });
  const { ready, send, screen, choose } = view;
  await openAlpha(view);
  await pickRow(view, "Alpha");
  choose("Link to another task");
  send("\t", ...b.id, save, save);
  await ready("Saved " + a.id);
  assert(!screen().includes("· revision"), screen());
  assert.deepEqual(await linksOf(client, project, a.id), [[a.id, b.id, "block"]]);
  await ready("e edit");
  await pickRow(view, "Charlie");
  choose("Link to another task");
  send(right, "\t", ...(a.id + ", " + b.id), save);
  await ready("Enter one source task ID for this relation");
  assert.equal(sent.bodies.length, 1);
  send(...Array((a.id + ", " + b.id).length).fill(back), ...a.id, save, save);
  await ready("Saved " + c.id);
  assert.deepEqual(await linksOf(client, project, c.id), [[a.id, c.id, "block"], ]);
  assert(sent.bodies[1].ifRevision == null);
  assert.equal(String(sent.bodies[0].ifRevision), String(a.revision));
  await ready("e edit");
  choose("Link to another task");
  send("\t", save);
  await ready("Enter at least one task ID");
  assert.equal(sent.bodies.length, 2);
});

test("remove a link requires review and unlinks from the source", async t => {
  const { fx, project, client, a, b } = await linkTasks(t);
  await add(client, project, "Charlie", { status: "in-progress" });
  await client.tasks.taskLinkJson(input(TaskService.methods.tasklink.In,
    { project, task: a.id, relation: "block", targets: [b.id], author: owner }));
  const sent = counted(fx, "/taskUnlink");
  const view = ui(t, fx, { client: sent.client });
  const { ready, send, screen, choose } = view;
  await openAlpha(view);
  await pickRow(view, "Charlie");
  send("a");
  assert(!screen().includes("Remove a link…"), screen());
  send(back);
  await pickRow(view, "Bravo");
  choose("Remove a link…");
  await ready("Blocked by " + a.id);
  send(save);
  assert.match(screen(), /Ctrl\+S confirm/);
  assert.deepEqual(await linksOf(client, project, b.id), [[a.id, b.id, "block"]]);
  send(save);
  await ready("Saved " + b.id);
  assert(!screen().includes("· revision"), screen());
  assert.deepEqual(await linksOf(client, project, b.id), []);
  assert.equal(sent.bodies[0].task, a.id);
  assert(sent.bodies[0].ifRevision == null);
});

test("lost log reply retries the identical request and appends once", async t => {
  const fx = await fixture(t);
  const { project, client } = fx;
  const task = await add(client, project, "Jetty", { status: "in-progress" });
  const calls = [];
  let status;
  const daemon = new Daemon(fx.port, async (url, init) => {
    const response = await fetch(url, init);
    if (url.endsWith("/taskLog")) {
      calls.push(init.body);
      if (calls.length === 1) {
        status = response.status;
        await response.text();
        throw new Error("Reply dropped");
      }
    }
    return response;
  });
  const { send, ready, choose } = ui(t, fx, { client: signal => daemon.client(signal) });
  await ready("Jetty");
  await ready("e edit");
  choose("Append root log");
  send(..."Mooring checked", save, save);
  await ready("Delivery uncertain");
  assert.equal(status, 200);
  assert.equal((await lastEvent(client, project, task.id)).type_, "log");
  send("!", save);
  await ready("Saved " + task.id);
  assert.equal(calls[1], calls[0]);
  const { events } = await client.tasks.taskHistoryJson(input(TaskService.methods.taskhistory.In, { project, task: task.id }));
  assert.equal(events.filter(event => event.type_ === "log").length, 1);
});

test("log is offered only on top-level tasks", async t => {
  const fx = await fixture(t);
  const { project, client } = fx;
  const root = await add(client, project, "Quay", { status: "in-progress" });
  await add(client, project, "Mooring", { parent: root.id });
  const view = ui(t, fx);
  const { ready, send, screen } = view;
  await ready("Quay");
  send("4");
  await ready("[4 Tasks]");
  await pickRow(view, "Quay");
  send("a");
  assert(screen().includes("Append root log"), screen());
  send(back);
  await pickRow(view, "Mooring");
  send("a");
  assert(screen().includes("Edit fields") && !screen().includes("Append root log"), screen());
});

const readerLines = screen => screen().split("\n").filter(line => line.startsWith("│ ") && line.trimEnd().endsWith(" │"))
  .map(line => {
    const inner = line.trimEnd().slice(2, -2);
    const cut = inner.indexOf(" │ ");
    return (cut < 0 ? inner : inner.slice(cut + 3)).trimEnd();
  });

function assertIndentedPath(screen, path) {
  const inner = readerLines(screen);
  const first = inner.findIndex(line => line.trimStart().startsWith("/"));
  const lines = [];
  for (let i = first, joined = ""; first >= 0 && joined !== path && i < inner.length; i++) {
    lines.push(inner[i]);
    joined += inner[i].trim();
  }
  assert(lines.length > 1, inner.join("\n"));
  assert(!lines[0].startsWith(" "));
  for (const line of lines.slice(1)) assert.match(line, /^ {2}\S/);
  assert.equal(lines.map(line => line.trim()).join(""), path);
  return inner.length - first - lines.length;
}

async function longProject(fx) {
  const other = join(fx.dir, "second-" + "x".repeat(90), "project");
  await mkdir(other, { recursive: true });
  await fx.client.projects.projectAddJson(new ProjectService.methods.projectadd.In("ORI", other));
  return other;
}

test("a wrapped project path continues on indented lines", async t => {
  const fx = await fixture(t);
  const other = await longProject(fx);
  await add(fx.client, other, "Proceed?", { type: "decision", options: ["yes", "no"] });
  const { ready, send, screen } = ui(t, fx, { currentProject: () => undefined });
  await ready("Proceed?");
  send(enter);
  await ready("1–9 choose");
  send("2");
  assert(screen().includes("▸ 2  no"));
  assertIndentedPath(screen, other);
});

test("the project preview and the review heading indent a wrapped path", async t => {
  const fx = await fixture(t);
  const other = await longProject(fx);
  const a = await add(fx.client, other, "Alpha", { status: "in-progress" });
  const b = await add(fx.client, other, "Bravo", { status: "in-progress" });
  const view = ui(t, fx, { currentProject: () => undefined });
  const { ready, send, screen, choose } = view;
  await ready("Alpha");
  send("p");
  await ready("[6 All projects]");
  send(down);
  await ready("path   ");
  const lines = readerLines(screen);
  const path = lines.slice(lines.findIndex(line => line.startsWith("path ")));
  const parts = path.slice(0, path.findIndex(line => line.startsWith("─")));
  assert(parts.length > 1 && parts.slice(1).every(line => /^ {12}\S/.test(line)), screen());
  assert.equal(parts.map(line => line.slice(12).trimEnd()).join(""), other);
  send(enter);
  await ready("[4 Tasks]");
  await pickRow(view, "Alpha");
  choose("Link to another task");
  send("\t", ...b.id, save);
  await ready("Review");
  assertIndentedPath(screen, other);
  const inner = readerLines(screen);
  assert(inner.some(line => line === a.id || line.trim() === a.id), inner.join("\n"));
  assert.equal(inner.find(line => line.trim() === a.id), a.id);
});

const header = screen => screen().split("\n")[2];
const day = (date) => date.getFullYear() + "-" + String(date.getMonth() + 1).padStart(2, "0") + "-" + String(date.getDate()).padStart(2, "0");

test("timeline filter reads only the logs of one task", async t => {
  const fx = await fixture(t);
  const { project, client } = fx;
  const a = await add(client, project, "Anchor", { status: "in-progress" });
  await client.tasks.taskLogJson(input(TaskService.methods.tasklog.In, { project, task: a.id, text: "Anchor log", author: owner }));
  const b = await add(client, project, "Buoy", { status: "in-progress" });
  await client.tasks.taskNoteJson(input(TaskService.methods.tasknote.In, { project, task: b.id, text: "Buoy note", author: owner }));
  const timeline = { ...NO_TIMELINE_FILTER, groups: ["logs"], task: a.id };
  const rows = (await browse(client, { ...start, project, view: "Timeline", timeline })).rows;
  assert.equal(rows.length, 1);
  assert.equal(rows[0].state, "log");
  assert.equal(rows[0].id, a.id);
  const { ready, send, screen, choose } = ui(t, fx);
  await ready("Anchor");
  send("3");
  await ready("[3 Timeline]");
  await ready("Buoy");
  choose("Filters");
  send(right, "\t", right, "\t", right, "\t", right, "\t", right, "\t", right, "\t", right, "\t", ...a.id, save);
  await ready("Anchor log");
  assert(header(screen).includes("Logs · " + a.id), screen());
  assert(!screen().includes("Buoy"), screen());
  choose("Clear filters");
  await ready("Buoy");
  assert(!header(screen).includes("Logs"), screen());
});

test("timeline period validates local dates and excludes the end", async t => {
  const fx = await fixture(t);
  const { project, client } = fx;
  await add(client, project, "Anchor", { status: "in-progress" });
  const { items: [created] } = await client.activity.timelineJson(input(ActivityService.methods.timeline.In, { project, limit: 1n }));
  const recorded = new Date(created.recordedAt);
  const today = day(recorded);
  const tomorrow = day(new Date(recorded.getFullYear(), recorded.getMonth(), recorded.getDate() + 1));
  const midnight = new Date(recorded.getFullYear(), recorded.getMonth(), recorded.getDate()).toISOString();
  assert.equal((await browse(client, { ...start, project, view: "Timeline", timeline: { ...NO_TIMELINE_FILTER, until: created.recordedAt } })).rows.length, 0);
  assert.equal((await browse(client, { ...start, project, view: "Timeline", timeline: { ...NO_TIMELINE_FILTER, until: midnight } })).rows.length, 0);
  const { ready, send, screen, choose } = ui(t, fx);
  await ready("Anchor");
  send("3");
  await ready("[3 Timeline]");
  await ready("Anchor");
  choose("Filters");
  const fields = Array(8).fill("\t");
  send(...fields, ..."2026-02-30", save);
  assert(screen().includes("Period from"), screen());
  assert.match(screen(), /Period from · Enter a date/);
  assert(screen().includes("YYYY-MM-DD"), screen());
  assert(screen().includes("Filters"), screen());
  send(...Array(10).fill(back), ...today, "\t", ...today, save);
  assert(screen().includes("Start time must precede end time"), screen());
  send(...Array(10).fill(back), ...tomorrow, save);
  await ready("from " + today + " 00:00");
  assert(header(screen).includes("before " + tomorrow + " 00:00"), screen());
  assert(screen().includes("Anchor"));
});

test("opening a project from the project list opens its Tasks view", async t => {
  const fx = await fixture(t);
  await add(fx.client, fx.project, "Anchor", { status: "in-progress" });
  const other = await registerProject(fx, join(fx.dir, "other"), "OTH");
  await add(fx.client, other, "Elsewhere", { status: "in-progress" });
  const view = ui(t, fx);
  const { ready, send, screen } = view;
  await ready("Anchor");
  await search(view, "Anchor");
  send("p");
  await ready("Register project…");
  send(up, enter);
  await ready("[other]");
  await ready("[4 Tasks]");
  assert(screen().includes("Elsewhere"), screen());
});

test("the footer offers N new only where a project is in scope", async t => {
  const fx = await fixture(t);
  await add(fx.client, fx.project, "Anchor", { status: "in-progress" });
  const all = ui(t, fx, { currentProject: () => undefined });
  await all.ready("Anchor");
  assert(!all.screen().includes("N new"), all.screen());
  const scoped = ui(t, fx);
  await scoped.ready("Anchor");
  scoped.send("4");
  await scoped.ready("N new task");
});

test("All Projects Timeline chooses a project before a task, preserving scope through paging and replay", async t => {
  const fx = await fixture(t);
  const other = await registerProject(fx, join(fx.dir, "zebra"), "ORI");
  const item = await add(fx.client, fx.project, "Wrong dock");
  const chosen = await add(fx.client, other, "Chosen dock");
  assert.equal(item.id, chosen.id);
  for (let i = 0; i < 26; i++) {
    await fx.client.tasks.taskNoteJson(input(TaskService.methods.tasknote.In, { project: other, task: chosen.id, author: owner, text: "Mooring " + i }));
  }
  const sent = counted(fx, "/timeline");
  const v = ui(t, fx, { currentProject: () => undefined, client: sent.client });
  v.screen();
  v.send("3");
  await v.ready("Mooring 25");
  v.send("f");
  assert.doesNotMatch(v.screen(), /Task ID/);
  v.send(right, ...Array(7).fill(tab), ..."2020-01-01", tab, ..."2099-01-01", tab, left);
  assert.match(v.screen(), /Task ID/);
  v.send(tab, ...chosen.id, save);
  await v.ready("Mooring 25");
  assert.match(v.screen(), /\[zebra/);
  assert.doesNotMatch(v.screen(), /Wrong dock/);
  v.send("]");
  await v.ready("/27");
  v.send("r");
  await v.ready("Mooring 25");
  const calls = sent.bodies.filter(r => r.task);
  assert.deepEqual(calls.map(r => Boolean(r.cursor)), [false, true, false]);
  for (const r of calls) {
    assert.equal(r.project, other);
    assert.equal(r.task, item.id);
    assert.equal(r.all, null);
    assert.deepEqual(r.groups, ["notes", "decisions", "files", "flows", "lifecycle"]);
    assert.equal(Date.parse(r.since), new Date(2020, 0, 1).valueOf());
    assert.equal(Date.parse(r.until), new Date(2099, 0, 1).valueOf());
  }
});

test("a timeline Task ID filter stays with its project tab", async t => {
  const fx = await fixture(t);
  const task = await add(fx.client, fx.project, "Anchor", { status: "in-progress" });
  const other = await registerProject(fx, join(fx.dir, "other"), "OTH");
  const session = createWorkbenchSession();
  session.projects.push(other);
  const sent = counted(fx, "/timeline");
  const { ready, send, screen, choose } = ui(t, fx, { session, client: sent.client });
  await ready("Anchor");
  send("3");
  await ready("[3 Timeline]");
  choose("Filters");
  send(...Array(7).fill("\t"), ...task.id, save);
  await ready(task.id);
  assert.equal(sent.bodies.at(-1).project, fx.project);
  assert.equal(sent.bodies.at(-1).task, task.id);
  send("\t");
  await ready("[other]");
  await ready("0/0");
  assert(!screen().includes("could not be loaded"), screen());
  assert(!screen().includes(task.id), screen());
});

test("Tab cycles the project tabs in the Files view and the hint stays", async t => {
  const fx = await fixture(t);
  await add(fx.client, fx.project, "Anchor", { status: "in-progress" });
  const other = await registerProject(fx, join(fx.dir, "other"), "OTH");
  const session = createWorkbenchSession();
  session.projects.push(other);
  const { ready, send, screen } = ui(t, fx, { session });
  await ready("Anchor");
  send("6");
  await ready("[6 Files]");
  assert(screen().includes("Tab project"), screen());
  send("\t");
  await ready("[other]");
  await ready("[6 Files]");
});

test("Decisions only hides task creation and keeps Lifecycle off", async t => {
  const fx = await fixture(t);
  const { project, client } = fx;
  await add(client, project, "Anchor", { status: "in-progress" });
  await add(client, project, "Proceed?", { type: "decision", options: ["yes", "no"] });
  const route = { ...start, project, view: "Timeline" };
  const sheet = FILTER_SHEETS.Timeline.open(route);
  const groups = ["Status", "Notes", "Logs", "Decisions", "Files", "Flows", "Lifecycle"];
  for (const field of sheet.fields.filter(item => groups.includes(item.label))) field.value = field.label === "Decisions" ? "on" : "off";
  FILTER_SHEETS.Timeline.apply(route, sheet);
  const sentences = (await browse(client, route)).rows.map(row => row.title);
  assert(sentences.some(text => text.includes("asked ")), sentences.join("\n"));
  assert(!sentences.some(text => text.includes("created ")), sentences.join("\n"));
  const reopened = Object.fromEntries(FILTER_SHEETS.Timeline.open(route).fields.filter(item => groups.includes(item.label)).map(item => [item.label, item.value]));
  assert.deepEqual(reopened, { Status: "off", Notes: "off", Logs: "off", Decisions: "on", Files: "off", Flows: "off", Lifecycle: "off" });
});

test("Task ID is offered only in a project tab", () => {
  const labels = project => FILTER_SHEETS.Timeline.open({ view: "Timeline", project, timeline: NO_TIMELINE_FILTER }).fields.map(field => field.label);
  assert(!labels(undefined).includes("Task ID"));
  assert(labels("/work/harbour").includes("Task ID"));
});

test("search facets narrow type, field and closed tasks", async t => {
  const fx = await fixture(t);
  const { project, client } = fx;
  await add(client, project, "Lifeboat drill", {});
  await add(client, project, "Lifeboat leak", { type: "defect", desc: "Lifeboat hull" });
  await add(client, project, "Lifeboat retired", { status: "closed", disposition: "completed" });
  const scrapped = await add(client, project, "Lifeboat scrapped", {});
  await client.tasks.taskArchiveJson(input(TaskService.methods.taskarchive.In, {
    project, task: scrapped.id, author: owner, archiveDisposition: "cancelled",
  }));
  const route = { ...start, project, view: "Search", query: "Lifeboat" };
  const titles = async search => (await browse(client, { ...route, search })).rows.map(row => row.title);
  await indexed(client, { ...route, search: { ...DEFAULT_SEARCH, visibility: "archived" } },
    ["Lifeboat drill", "Lifeboat leak", "Lifeboat retired", "Lifeboat scrapped"]);
  assert(!(await titles(DEFAULT_SEARCH)).includes("Lifeboat scrapped"));
  const view = ui(t, fx);
  const { ready, send, screen, choose } = view;
  await ready("Nothing needs you right now");
  await search(view, "Lifeboat");
  await ready("Lifeboat drill");
  assert(screen().includes("Lifeboat retired") && !screen().includes("Lifeboat scrapped"), screen());
  choose("Filters");
  send("\t", "\t", right, right, right, right, " ", save);
  await ready("Lifeboat leak");
  assert(header(screen).includes("Lifeboat · closed shown · Defect"), screen());
  assert(!screen().includes("Lifeboat drill"), screen());
  choose("Filters");
  send("\t", "\t", "\t", "\t", right, " ", save);
  await ready("Lifeboat · closed shown · Defect · Descriptions");
  const hits = (await browse(client, { ...route, search: { ...DEFAULT_SEARCH, type: ["defect"], field: ["Descriptions"] } })).rows;
  assert(hits.length > 0 && hits.every(row => row.state === "description"));
  choose("Clear filters");
  await ready("Lifeboat drill");
  choose("Filters");
  send("\t", right, save);
  await ready("closed hidden");
  assert(!screen().includes("Lifeboat retired") && !screen().includes("Lifeboat scrapped"), screen());
  choose("Filters");
  send("\t", right, save);
  await ready("archived shown");
  assert(screen().includes("Lifeboat scrapped"), screen());
  choose("Clear filters");
  await ready("Lifeboat retired");
  assert(!header(screen).includes("archived"), screen());
});

test("similar meaning without vectors shows the daemon's fix and does not query", async t => {
  const fx = await fixture(t);
  const { project, client } = fx;
  await add(client, project, "Lifeboat drill", {});
  const settings = await client.status.settingsJson(input(StatusService.methods.settings.In, {}));
  assert.equal(settings.semanticSearch, false);
  const sent = counted(fx, "/searchQuery");
  const view = ui(t, fx, { client: sent.client });
  const { ready, send, choose } = view;
  await ready("Nothing needs you right now");
  await search(view, "Lifeboat");
  await until(() => sent.bodies.length > 0, "first query");
  const before = sent.bodies.length;
  choose("Filters");
  send(right, right, right, save);
  await ready(settings.semanticFix);
  assert.equal(sent.bodies.length, before);
});

test("an invalid pattern shows the refusal", async t => {
  const fx = await fixture(t);
  const { project, client } = fx;
  await add(client, project, "Lifeboat drill", {});
  const expected = await client.search.searchQueryJson(input(SearchService.methods.searchquery.In, { project, text: "(", mode: "regex" }))
    .then(() => assert.fail("pattern accepted"), error => error.failure);
  const view = ui(t, fx);
  const { ready, send, choose } = view;
  await ready("Nothing needs you right now");
  await search(view, "Lifeboat");
  choose("Filters");
  send(right, right, save);
  send("/", ..."(", enter);
  assert(expected.message && expected.fix);
  await ready(expected.message);
  await ready(expected.fix);
});

const revisionOf = async (client, project, id) =>
  String((await client.tasks.taskShowJson(input(TaskService.methods.taskshow.In, { project, task: id }))).task.revision);

test("unlinking an outgoing edge is guarded by the source revision", async t => {
  const { fx, project, client, a, b } = await linkTasks(t);
  await client.tasks.taskLinkJson(input(TaskService.methods.tasklink.In,
    { project, task: a.id, relation: "block", targets: [b.id], author: owner }));
  const expected = await revisionOf(client, project, a.id);
  const sent = counted(fx, "/taskUnlink");
  const view = ui(t, fx, { client: sent.client });
  const { ready, send, screen, choose } = view;
  await openAlpha(view);
  await pickRow(view, "Alpha");
  choose("Remove a link…");
  await ready(b.id);
  send(save, save);
  await ready("Saved " + a.id);
  assert.equal(sent.bodies[0].task, a.id);
  assert.equal(String(sent.bodies[0].ifRevision), expected);
});

test("the three closed stops and a closed status send the intended query", async t => {
  const fx = await fixture(t);
  const { project, client } = fx;
  await add(client, project, "Lifeboat drill", {});
  await add(client, project, "Lifeboat retired", { status: "closed", disposition: "completed" });
  const scrapped = await add(client, project, "Lifeboat scrapped", {});
  await client.tasks.taskArchiveJson(input(TaskService.methods.taskarchive.In, {
    project, task: scrapped.id, author: owner, archiveDisposition: "cancelled",
  }));
  await indexed(client, { ...start, project, view: "Search", query: "Lifeboat", search: { ...DEFAULT_SEARCH, visibility: "archived" } },
    ["Lifeboat drill", "Lifeboat retired", "Lifeboat scrapped"]);
  const sent = counted(fx, "/searchQuery");
  const view = ui(t, fx, { client: sent.client });
  const { ready, send, screen, choose } = view;
  await ready("Nothing needs you right now");
  await search(view, "Lifeboat");
  await ready("Lifeboat retired");
  const last = () => sent.bodies.at(-1);
  assert.equal(last().activeOnly, false);
  assert.equal(last().archived, false);
  const apply = async (keys, label) => {
    const before = sent.bodies.length;
    choose("Filters");
    send(...keys, save);
    await until(() => sent.bodies.length > before, "query after " + label);
    await ready(label);
  };
  await apply(["\t", right], "closed hidden");
  assert.equal(last().activeOnly, true);
  assert(last().archived == null);
  assert(!screen().includes("Lifeboat retired"), screen());
  await apply(["\t", right], "archived shown");
  assert.equal(last().activeOnly, false);
  assert(last().archived == null);
  assert(screen().includes("Lifeboat scrapped"), screen());
  choose("Clear filters");
  await ready("Lifeboat retired");
  await apply(["\t", right, "\t", "\t", right, right, right, right, " "], "Closed");
  assert.equal(last().activeOnly, false);
  assert.equal(last().archived, false);
  assert(screen().includes("Lifeboat retired"), screen());
  assert(!header(screen).includes("closed hidden"), screen());
});

test("a task ID does not carry into All Projects", async t => {
  const fx = await fixture(t);
  const { project, client } = fx;
  const a = await add(client, project, "Anchor", { status: "in-progress" });
  const sent = counted(fx, "/timeline");
  const timeline = { ...NO_TIMELINE_FILTER, task: a.id };
  await browse(sent.client(new AbortController().signal), { ...start, project: undefined, view: "Timeline", timeline });
  assert.equal(sent.bodies.length, 1);
  assert(sent.bodies[0].task == null, JSON.stringify(sent.bodies[0]));
  assert.deepEqual(filterLabels({ view: "Timeline", project: undefined, timeline }), []);
  await browse(sent.client(new AbortController().signal), { ...start, project, view: "Timeline", timeline });
  assert.equal(sent.bodies[1].task, a.id);
});

test("applying the unchanged timeline sheet sends no event filter", async t => {
  const fx = await fixture(t);
  const { project, client } = fx;
  await add(client, project, "Anchor", { status: "in-progress" });
  const sent = counted(fx, "/timeline");
  const view = ui(t, fx, { client: sent.client });
  const { ready, send, choose } = view;
  await ready("Anchor");
  send("3");
  await ready("[3 Timeline]");
  await ready("Anchor");
  const before = sent.bodies.length;
  choose("Filters");
  send(save);
  await until(() => sent.bodies.length > before, "timeline reload");
  assert(sent.bodies.at(-1).event == null, JSON.stringify(sent.bodies.at(-1)));
  assert(sent.bodies.at(-1).groups == null, JSON.stringify(sent.bodies.at(-1)));
});

test("the project preview shows a path that fits its list row", async t => {
  const fx = await fixture(t);
  const short = await mkdtemp(join(await realpath("/tmp"), "o-"));
  t.after(() => rm(short, { recursive: true, force: true }));
  await fx.client.projects.projectAddJson(new ProjectService.methods.projectadd.In("SHORT", short));
  const { ready, send, screen } = ui(t, fx, { currentProject: () => undefined });
  await ready("Nothing needs you right now");
  send("p");
  await ready("[6 All projects]");
  const label = short.split("/").at(-1);
  for (let i = 0; i < 3 && !isSelected(screen(), label); i++) send(down);
  await ready(short);
  const preview = readerLines(screen).join("\n");
  assert.equal(preview.split(short).length - 1, 1, screen());
});

for (const [kind, location] of [["path", "/" + "x".repeat(60) + "/" + "y".repeat(60) + "/report.md"], ["URL", "https://example.org/" + "z".repeat(120)]]) {
  test("a long file " + kind + " location continues on indented lines", async t => {
    const fx = await fixture(t);
    await fx.client.artifacts.artifactLinkJson(input(ArtifactService.methods.artifactlink.In,
      { project: fx.project, author: owner, name: "Report", location }));
    const { ready, send, screen, choose } = ui(t, fx);
    await ready("Nothing needs you right now");
    choose("Project files");
    await ready("Report");
    send(enter);
    await ready("Location");
    const inner = readerLines(screen);
    const first = inner.findIndex(line => line.startsWith("Location"));
    const lines = [inner[first]];
    for (let i = first + 1, joined = inner[first].replace(/^Location\s*/, ""); joined !== location && i < inner.length; i++) {
      lines.push(inner[i]);
      joined += inner[i].trim();
    }
    assert(lines.length > 1, inner.join("\n"));
    for (const line of lines.slice(1)) assert.match(line, /^ {2}\S/, inner.join("\n"));
    assert.equal(lines.map(line => line.trim()).join("").replace(/^Location/, ""), location);
  });
}

for (const open of ["its own tab", "another tab"]) test("removing a project while " + open + " is open drops its tab and stops reading it", async t => {
  const fx = await fixture(t);
  const other = await registerProject(fx, join(fx.dir, "second"), "SECOND");
  await add(fx.client, fx.project, "Removed work", { status: "in-progress" });
  await add(fx.client, other, "Kept work", { status: "in-progress" });
  const requests = [];
  const daemon = new Daemon(fx.port, async (url, init) => {
    requests.push(String(init.body));
    return fetch(url, init);
  });
  let working = fx.project;
  const session = createWorkbenchSession();
  session.projects.push(other);
  const { pane, ready, send, screen } = ui(t, fx, { session, currentProject: () => working, client: signal => daemon.client(signal) });
  await ready("Removed work");
  const header = () => screen().split("\n")[1];
  send("4");
  await ready("[4 Tasks]");
  if (open === "another tab") {
    send(tab);
    await ready("[second]");
  }
  assert(requests.some(body => body.includes(JSON.stringify(fx.project))), "the removed project was read before");
  await fx.client.projects.projectRemoveJson(new ProjectService.methods.projectremove.In(fx.project));
  working = undefined;
  pane.refresh();
  const scope = open === "its own tab" ? "[All Projects]" : "[second]";
  await until(() => !screen().includes("Loading…") && header().includes(scope) && !/\bproject\b.*second/.test(header()), "removed tab gone")
    .catch(error => assert.fail(error.message + "\n" + screen()));
  await ready("Kept work");
  assert.equal(screen().includes("Project removed from Ori"), open === "its own tab", screen());
  assert(screen().includes("[4 Tasks]") && !screen().includes("Removed work") && !/unregistered|could not/i.test(screen()), screen());
  requests.length = 0;
  await add(fx.client, other, "Later work", { status: "in-progress" });
  pane.refresh();
  await ready("Later work");
  send(back, back, back);
  await ready("Later work");
  assert(!screen().includes("Removed work") && !/unregistered|could not/i.test(screen()), screen());
  assert.deepEqual(requests.filter(body => body.includes(JSON.stringify(fx.project))), []);
});

for (const state of ["an editor", "a staged choice", "a submission"]) test("removing a project closes " + state + " opened on it", async t => {
  const fx = await fixture(t);
  await add(fx.client, fx.project, "Which pier?", { type: "decision", options: ["North", "South"] });
  let working = fx.project;
  const { pane, session, ready, send, screen } = ui(t, fx, { currentProject: () => working });
  await ready("Which pier?");
  if (state !== "a staged choice") {
    send("4");
    await ready("N new");
    send("N", ..."Dredge");
    await ready("Dredge");
    if (state === "a submission") {
      send(save);
      await ready("Ctrl+S confirm");
    }
  } else {
    send(enter);
    await ready("1–9 choose");
    send("2");
    await ready("Ctrl+S review");
    send(save);
    await ready("Ctrl+S confirm");
  }
  await fx.client.projects.projectRemoveJson(new ProjectService.methods.projectremove.In(fx.project));
  working = undefined;
  if (state === "a submission") send(save);
  else pane.refresh();
  await until(() => !screen().includes("Loading…") && !/Ctrl\+S (review|confirm)/.test(screen()), "closed").catch(error => assert.fail(error.message + "\n" + screen()));
  await ready("[All Projects]");
  assert(!screen().includes("Which pier?") && !/unregistered|could not/i.test(screen()), screen());
  const kept = state !== "a staged choice";
  assert(screen().includes("Project removed from Ori"), screen());
  assert.equal(screen().includes("draft kept"), kept, screen());
  assert.equal([...session.drafts.values()].some(draft => draft.fields.some(field => field.value === "Dredge")), kept);
});

for (const reading of ["a row below the first", "an expanded row"]) test("a removed project is left while the Timeline has " + reading, async t => {
  const fx = await fixture(t);
  await add(fx.client, fx.project, "Removed work");
  await add(fx.client, fx.project, "Removed too");
  let working = fx.project;
  let changes;
  const { pane, ready, send, screen } = ui(t, fx, { currentProject: () => working, registeredProjects: () => changes.projects });
  changes = new Changes(fx.daemon, { online() {}, invalidate() {}, changed: () => pane.refresh() });
  t.after(() => changes.setActive(false));
  changes.setActive(true);
  await until(() => changes.online, "online");
  await ready("Nothing needs you right now");
  send("3");
  await ready("[3 Timeline]");
  await ready("Removed too");
  send(reading === "an expanded row" ? enter : down);
  await ready(reading === "an expanded row" ? "Bksp back" : "Removed work");
  await fx.client.projects.projectRemoveJson(new ProjectService.methods.projectremove.In(fx.project));
  working = undefined;
  await ready("[All Projects]");
  assert(screen().includes("Project removed from Ori") && !screen().includes("Removed work") && !/unregistered|could not/i.test(screen()), screen());
});

for (const answer of ["retrying", "abandoning"]) test(answer + " a lost request after its project was removed", async t => {
  const fx = await fixture(t);
  await add(fx.client, fx.project, "Which way?", { type: "decision" });
  const attempts = [];
  const daemon = new Daemon(fx.port, async (url, init) => {
    if (url.endsWith("/taskAnswer")) {
      attempts.push(init.body);
      if (attempts.length === 1) throw new Error("Network unavailable");
    }
    return fetch(url, init);
  });
  let working = fx.project;
  const { pane, session, ready, send, screen } = ui(t, fx, { currentProject: () => working, client: signal => daemon.client(signal) });
  await ready("w write answer");
  send("w", ..."West", save, save);
  await ready("Delivery uncertain");
  await ready("! review");
  send("!");
  await ready("Ctrl+S retry");
  await fx.client.projects.projectRemoveJson(new ProjectService.methods.projectremove.In(fx.project));
  working = undefined;
  pane.refresh();
  await ready("[All Projects]");
  assert(screen().includes("Ctrl+S retry"), screen());
  assert(screen().includes("Uncertain result · retry identical request?"), screen());
  if (answer === "retrying") send(save);
  else send("d", save);
  await ready(answer === "retrying" ? "Register it with" : "Retry abandoned");
  assert(!/Ctrl\+S (retry|abandon)|Delivery uncertain/.test(screen()), screen());
  assert.equal(session.uncertain, undefined);
  assert.equal(attempts.length, answer === "retrying" ? 2 : 1);
  assert([...session.drafts.values()].some(draft => draft.fields.some(field => field.value === "West")));
});

test("a lost reply stays reported when its project was removed meanwhile", async t => {
  const fx = await fixture(t);
  await add(fx.client, fx.project, "Which way?", { type: "decision" });
  let working = fx.project;
  const daemon = new Daemon(fx.port, async (url, init) => {
    if (url.endsWith("/taskAnswer")) {
      await fx.client.projects.projectRemoveJson(new ProjectService.methods.projectremove.In(fx.project));
      working = undefined;
      throw new Error("Network unavailable");
    }
    return fetch(url, init);
  });
  const { session, ready, send, screen } = ui(t, fx, { currentProject: () => working, client: signal => daemon.client(signal) });
  await ready("w write answer");
  send("w", ..."West", save, save);
  await ready("[All Projects]");
  await until(() => !screen().includes("Loading…"), "read finished");
  assert(screen().includes("Delivery uncertain · check before retrying"), screen());
  assert(!screen().includes("Project removed from Ori"), screen());
  assert.notEqual(session.uncertain, undefined);
});

test("an editor closed from All Projects says its project was removed", async t => {
  const fx = await fixture(t);
  await add(fx.client, fx.project, "Dredge the basin");
  let working = fx.project;
  const { pane, ready, send, screen } = ui(t, fx, { currentProject: () => working });
  await ready("Nothing needs you right now");
  send(tab);
  await ready("[All Projects]");
  send("4");
  await ready("e edit");
  send("e", ..."Now ");
  await ready("Ctrl+S review");
  await fx.client.projects.projectRemoveJson(new ProjectService.methods.projectremove.In(fx.project));
  working = undefined;
  pane.refresh();
  await ready("Project removed from Ori · draft kept");
  assert(!screen().includes("Dredge the basin") && !screen().includes("Ctrl+S review"), screen());
});
