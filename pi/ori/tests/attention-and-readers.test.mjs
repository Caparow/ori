import assert from "node:assert/strict";
import test from "node:test";
import { mkdir, rename } from "node:fs/promises";
import { join } from "node:path";
import { Answer_Choice, Daemon, Event, input, ArtifactService, DecisionService, ProjectService, TextChange } from "ori-api";
import { browse, inspect, workspaceAttention, tabAttention, eventSentence, initialRoute } from "../dist/ui/browse.js";
import { add, listPane, listing, owner, ui } from "./ui-support.mjs";
import { fixture, until } from "../../tests/fixture.mjs";


test("task and decision tags belong after Assignee in both readers, never in list rows", async t => {
  const fx = await fixture(t);
  const { project, client } = fx;
  const tagged = { tags: ["v2", "api"], assignee: new TextChange("Ada"), desc: "Details" };
  await add(client, project, "Harbour", { ...tagged, status: "in-progress" });
  await add(client, project, "Ready?", { ...tagged, type: "decision" });
  const plain = await add(client, project, "Plain");
  const tasks = (await browse(client, { ...listing, project })).rows;
  const untagged = await inspect(client, tasks.find(row => row.id === plain.id), true);
  assert(!untagged.sections.some(section => section.label === "Tags"));
  const view = ui(t, fx);
  await view.ready("Ready?");
  assert(!listPane(view, 106).join("\n").includes("#api"));
  for (const row of (await browse(client, initialRoute(project))).rows) {
    for (const expanded of [false, true]) {
      const { sections } = await inspect(client, row, expanded);
      const index = sections.findIndex(section => section.label === "Assignee");
      assert.deepEqual(sections.slice(index, index + 3).map(s => [s.label, s.body]),
        [["Assignee", "Ada"], ["Tags", "#api #v2"], ["Description", "Details"]]);
    }
  }
});

test("needs you in progress rows name the assignee", async t => {
  const fx = await fixture(t);
  await add(fx.client, fx.project, "Berth", { status: "in-progress", assignee: new TextChange("Ada") });
  await add(fx.client, fx.project, "Slipway", { status: "in-progress" });
  const view = ui(t, fx);
  await view.ready("Slipway");
  const line = title => view.screen().split("\n").find(row => row.includes(title));
  assert(line("Berth").includes("Ada"), view.screen());
  assert(line("Slipway").includes("unassigned"), view.screen());
  assert(!line("Berth").includes("unassigned"), view.screen());
});

test("all projects attention total is shown and marked when a project is unreadable", async t => {
  const status = {
    counts: { openDecisions: 4n, blocked: 1n, attention: 9n }, countsComplete: false,
    projects: [{ project: "/a", error: { message: "gone", fix: "restore it" } }, { project: "/b", attention: 7n }],
  };
  const error = { message: "gone", fix: "restore it" };
  const page = { items: [{}], unavailable: [{ project: "/a", error }, { project: "/c", error }] };
  const client = { projects: { projectStatusJson: async () => status }, flows: { flowListJson: async () => page } };
  const attention = await workspaceAttention(client);
  assert.equal(attention.count, 9n);
  assert.deepEqual(tabAttention(attention), { "/a": "(!)", "/b": "(7)" });
  assert.equal(attention.unavailable, 2n);

  const fx = await fixture(t);
  const lost = join(fx.dir, "lost");
  await mkdir(lost);
  await fx.client.projects.projectAddJson(new ProjectService.methods.projectadd.In("LOST", lost));
  await add(fx.client, lost, "Hidden question", { type: "decision", options: ["a", "b"] });
  await rename(lost, lost + "-moved");
  const view = ui(t, fx, { currentProject: () => undefined });
  await view.ready("lost could not be read");
  assert(view.screen().includes("Unavailable projects: 1"), view.screen());
});

test("an unreadable project's message is listed once and not repeated in the warnings", async t => {
  const fx = await fixture(t);
  const lost = join(fx.dir, "lost");
  await mkdir(lost);
  await fx.client.projects.projectAddJson(new ProjectService.methods.projectadd.In("LOST", lost));
  await rename(lost, lost + "-moved");
  const list = await browse(fx.client, initialRoute(undefined));
  assert.equal(list.unreadable.length, 1);
  const { message } = list.unreadable[0];
  assert(message);
  assert.deepEqual(list.warnings.filter(warning => warning.includes(message)), []);
});

test("a narrow In progress row keeps the assignee and shortens the title", async t => {
  const fx = await fixture(t);
  const parent = await add(fx.client, fx.project, "Rebuild the kiln controller with a long title", { status: "in-progress" });
  await add(fx.client, fx.project, "Open child", { parent: parent.id, status: "planned" });
  const view = ui(t, fx);
  await view.ready("Rebuild");
  for (const width of [100, 120]) {
    const lines = listPane(view, width);
    const row = lines.find(line => line.includes("Rebuild"));
    assert(row.includes("· unassigned"), width + "\n" + lines.join("\n"));
  }
});

test("All Projects with unreadable projects renders at 80 columns and 24 rows", async t => {
  const fx = await fixture(t);
  for (const name of ["lost-a", "lost-b", "lost-c"]) {
    const path = join(fx.dir, name);
    await mkdir(path);
    await fx.client.projects.projectAddJson(new ProjectService.methods.projectadd.In(name.toUpperCase().replace("-", ""), path));
    await rename(path, path + "-moved");
  }
  for (const rows of [24, 30]) {
    const view = ui(t, fx, { currentProject: () => undefined, rows, size: "inline" });
    await until(() => view.pane.render(80).join("\n").includes("Unavailable projects: 3"), "unreadable listed at " + rows);
    assert.doesNotThrow(() => view.pane.render(80), "rows " + rows);
    const lines = view.pane.render(80);
    assert(lines.length <= rows, "rows " + rows + ": " + lines.length);
    const screen = lines.join("\n");
    for (const name of ["lost-a", "lost-b", "lost-c"]) assert(screen.includes(name), "rows " + rows + ": " + name + "\n" + screen);
    assert(!screen.includes("could not be read"), screen);
  }
});

test("an unreadable project's entry states the cause once, without the lead-in", async t => {
  const fx = await fixture(t);
  const path = join(fx.dir, "lost-a");
  await mkdir(path);
  await fx.client.projects.projectAddJson(new ProjectService.methods.projectadd.In("LOSTA", path));
  await rename(path, path + "-moved");
  const view = ui(t, fx, { currentProject: () => undefined, rows: 40, size: "inline" });
  await until(() => view.pane.render(120).join("\n").includes("could not be read"), "unreadable listed");
  const screen = view.pane.render(120).join("\n");
  assert(!screen.includes("Cannot read the project"), screen);
  assert.equal(screen.split("the project folder is missing").length - 1, 1, screen);
});

test("unreadable projects too many for the width end their line with an ellipsis", async t => {
  const fx = await fixture(t);
  const names = Array.from({ length: 20 }, (_, i) => "lost-" + String.fromCharCode(97 + i));
  for (const name of names) {
    const path = join(fx.dir, name);
    await mkdir(path);
    await fx.client.projects.projectAddJson(new ProjectService.methods.projectadd.In(name.toUpperCase().replace("-", ""), path));
    await rename(path, path + "-moved");
  }
  const view = ui(t, fx, { currentProject: () => undefined, rows: 24, size: "inline" });
  await until(() => view.pane.render(80).join("\n").includes("Unavailable projects: 20"), "unreadable listed");
  const lines = view.pane.render(80);
  assert(lines.length <= 24, String(lines.length));
  const line = lines.find(item => item.includes("Unavailable projects: 20"));
  assert(line.includes("lost-a") && line.includes("…"), line);
});

test("task reader lists decisions and files of the whole branch", async t => {
  const fx = await fixture(t);
  const bodies = [];
  const daemon = new Daemon(fx.port, async (url, init) => {
    if (init?.body) bodies.push({ url: String(url), body: JSON.parse(init.body) });
    return fetch(url, init);
  });
  const watched = daemon.client(new AbortController().signal);
  const root = await add(fx.client, fx.project, "Harbour");
  const child = await add(fx.client, fx.project, "Pier", { parent: root.id });
  const grand = await add(fx.client, fx.project, "Bollard", { parent: child.id });
  const question = await add(fx.client, fx.project, "Which rope", { type: "decision", parent: grand.id, options: ["a", "b"] });
  const settled = await add(fx.client, fx.project, "Which anchor", { type: "decision", parent: child.id, options: ["a", "b"] });
  await fx.client.decisions.taskAnswerJson(input(DecisionService.methods.taskanswer.In, {
    project: fx.project, task: settled.id, author: owner, answer: new Answer_Choice(1n), ifRevision: undefined, requestKey: undefined,
  }));
  await fx.client.artifacts.artifactLinkJson(input(ArtifactService.methods.artifactlink.In,
    { project: fx.project, task: grand.id, author: owner, name: "Manifest", location: "https://example.org/tides" }));
  const row = (await browse(fx.client, { ...listing, project: fx.project })).rows.find(item => item.id === root.id);
  const sections = (await inspect(watched, row, false)).sections;
  const decision = sections.find(section => section.label === "Decision");
  assert(decision?.body.includes(question.id), JSON.stringify(sections));
  assert(sections.find(section => section.label === "File")?.body.includes("Manifest"), JSON.stringify(sections));
  assert.equal(sections.find(section => section.label === "Open decisions")?.body, "1 in this branch", JSON.stringify(sections));
  const reads = bodies.filter(item => item.body.task === root.id && /decision|artifact/i.test(item.url));
  assert.equal(reads.length, 2, JSON.stringify(bodies));
  for (const { body } of reads) assert.notEqual(body.direct, true, JSON.stringify(body));
});

test("event detail shows the revision as r<N>", async t => {
  const fx = await fixture(t);
  await add(fx.client, fx.project, "Berth");
  const rows = (await browse(fx.client, { ...listing, view: "Timeline", project: fx.project })).rows;
  const event = rows.find(item => item.target.kind === "event");
  const detail = await inspect(fx.client, event, false);
  assert.equal(detail.sections.find(section => section.label === "Revision").body, "r" + event.target.event.revision);
});

function statusEvent(extra) {
  const plain = Object.fromEntries(["id", "eventId", "project", "taskId", "taskTitle", "taskType", "author", "revision", "recordedAt", "recordedDate",
    "description", "reason", "status", "previousStatus", "previousDisposition", "newStatus", "artifact", "originalOwner", "evidence", "workingRevision", "truncated",
    "cursor", "continuations", "title", "next", "payload"].map(key => [key, undefined]));
  return { ...plain, type: "status", taskId: "BCN-T-9", author: owner, previousStatus: "closed", newStatus: "planned", ...extra };
}

test("the status sentence names a rejected previous side", () => {
  const event = extra => eventSentence(Event.fromPlain(statusEvent(extra)));
  assert.equal(event({ previousDisposition: "rejected" }), "You changed status from Rejected to Planned on BCN-T-9");
  assert.equal(event({}), "You changed status from Closed to Planned on BCN-T-9");
});
