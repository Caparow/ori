import assert from "node:assert/strict";
import test from "node:test";
import { rename } from "node:fs/promises";
import { join } from "node:path";
import { Answer_Choice, Answer_Literal, Daemon, input, ArtifactService, DecisionService, TaskService, TextChange } from "ori-api";
import { createWorkbenchSession } from "../dist/ui/index.js";
import { workspaceAttention, tabCounts, eventSentence, initialRoute } from "../dist/ui/browse.js";
import { inspect } from "../dist/ui/inspect.js";
import { openFlow, projectStatus, add, browse, back, enter, listPane, listing, lostProject, owner, timelineEvent, registerProject, shiftTab, startFlow, ui } from "./ui-support.mjs";
import { fixture, until } from "../../tests/fixture.mjs";


test("task and decision tags belong after Assignee in both readers, never in list rows", async t => {
  const fx = await fixture(t);
  const { project, client } = fx;
  const tagged = { tags: ["v2", "api"], assignee: new TextChange("Ada"), desc: "Details" };
  const task = await add(client, project, "Harbour", { ...tagged, status: "in-progress" });
  const decision = await add(client, project, "Ready?", { ...tagged, type: "decision" });
  const plain = await add(client, project, "Plain");
  const tasks = (await browse(client, { ...listing, project })).rows;
  const untagged = await inspect(client, tasks.find(row => row.id === plain.id), true);
  assert(!untagged.sections.some(section => section.label === "Tags"));
  const view = ui(t, fx);
  await view.ready("Ready?");
  assert.doesNotMatch(listPane(view, 106).join("\n"), /#api|#v2/);
  const { rows } = await browse(client, initialRoute(project));
  assert.deepEqual(rows.map(row => row.id).sort(), [task.id, decision.id].sort());
  for (const row of rows) {
    for (const expanded of [false, true]) {
      const { sections } = await inspect(client, row, expanded);
      const index = sections.findIndex(section => section.label === "Assignee");
      assert.deepEqual(sections.slice(index, index + 3).map(s => [s.label, s.body]),
        [["Assignee", "Ada"], ["Tags", "#api #v2"], ["Description", "Details"]]);
    }
  }
});

test("the Open decisions segment leaves out questions under a closed branch", async t => {
  const fx = await fixture(t);
  const { client, project } = fx;
  await add(client, project, "Live question", { type: "decision", options: ["a", "b"] });
  const parent = await add(client, project, "Finished", { status: "in-progress" });
  await add(client, project, "Left behind", { type: "decision", options: ["a", "b"], parent: parent.id });
  const settled = await add(client, project, "Settled", { type: "decision", options: ["a", "b"], parent: parent.id });
  await client.decisions.taskAnswerJson(
    new DecisionService.methods.taskanswer.In(new Answer_Literal("ship"), owner, undefined, project, undefined, undefined, settled.id));
  await client.tasks.taskUpdateJson(input(TaskService.methods.taskupdate.In,
    { project, task: parent.id, author: owner, status: "closed", disposition: "rejected", reason: "dropped" }));
  const shelved = await add(client, project, "Shelved");
  await add(client, project, "Put away", { type: "decision", options: ["a", "b"], parent: shelved.id });
  await client.tasks.taskArchiveJson(input(TaskService.methods.taskarchive.In,
    { project, task: shelved.id, author: owner, archiveDisposition: "cancelled" }));
  const route = { ...initialRoute(project), view: "Decisions" };
  const open = await browse(client, route);
  const { counts } = await workspaceAttention(client, project).then(read => read.status);
  assert.equal(counts.openDecisions, 1n);
  assert.deepEqual(open.rows.map(row => row.title), ["Live question"]);
  assert.equal(open.counts.open, 1);
  const all = await browse(client, { ...route, decisions: "all" });
  assert.deepEqual(all.rows.map(row => row.title).sort(), ["Left behind", "Live question", "Put away", "Settled"]);
  assert.equal(all.counts.open, 1);
  const answered = await browse(client, { ...route, decisions: "answered" });
  assert.deepEqual(answered.rows.map(row => row.title), ["Settled"]);
  assert.equal(answered.counts.answered, 1);
});

test("needs you in progress rows name the assignee", async t => {
  const fx = await fixture(t);
  await add(fx.client, fx.project, "Berth", { status: "in-progress", assignee: new TextChange("Ada") });
  await add(fx.client, fx.project, "Slipway", { status: "in-progress" });
  const view = ui(t, fx);
  await view.ready("Slipway");
  const line = title => listPane(view, 106).find(row => row.includes(title));
  assert(line("Berth").includes("Ada"), view.screen());
  assert(line("Slipway").includes("unassigned"), view.screen());
  assert(!line("Berth").includes("unassigned"), view.screen());
});

test("all projects attention total is shown and marked when a project is unreadable", async t => {
  const status = projectStatus({
    counts: { openDecisions: 4n, blocked: 1n, attention: 9n }, countsComplete: false,
    projects: [{ project: "/a", error: { message: "gone", fix: "restore it" } }, { project: "/b", attention: 7n, openDecisions: 3n }],
  });
  const client = { projects: { projectStatusJson: async () => status } };
  const attention = await workspaceAttention(client);
  assert.equal(attention.status.counts.attention, 9n);
  assert.deepEqual(tabCounts(attention), {
    attention: { "": "(9)", "/a": "(!)", "/b": "(7)" }, decisions: { "": "(4)", "/b": "(3)" },
  });
  assert.equal(attention.unavailable, 1n);

  const fx = await fixture(t);
  await add(fx.client, fx.project, "Readable", { status: "blocked" });
  const lost = await registerProject(fx, join(fx.dir, "lost"), "LOST");
  await add(fx.client, lost, "Hidden question", { type: "decision", options: ["a", "b"] });
  await rename(lost, lost + "-moved");
  const view = ui(t, fx, { currentProject: () => undefined });
  await view.ready("lost could not be read");
  await view.ready("[1 Needs you (1)]");
  assert(view.screen().includes("Readable"), view.screen());
  assert(view.screen().includes("Unavailable projects: 1"), view.screen());
});

test("an unreadable project's message is listed once and not repeated in the warnings", async t => {
  const fx = await fixture(t);
  await lostProject(fx, "lost", "LOST");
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
    assert(/…  unassigned$/.test(row) || width === 120 && /  unassigned$/.test(row), width + "\n" + lines.join("\n"));
  }
});

test("All Projects with unreadable projects renders at 80 columns and 24 rows", async t => {
  const fx = await fixture(t);
  for (const name of ["lost-a", "lost-b", "lost-c"]) {
    await lostProject(fx, name, name.toUpperCase().replace("-", ""));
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
  await lostProject(fx, "lost-a", "LOSTA");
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
    await lostProject(fx, name, name.toUpperCase().replace("-", ""));
  }
  const view = ui(t, fx, { currentProject: () => undefined, rows: 24, size: "inline" });
  await until(() => view.pane.render(80).join("\n").includes("Unavailable projects: 20"), "unreadable listed");
  const lines = view.pane.render(80);
  assert(lines.length <= 24, String(lines.length));
  const line = lines.find(item => item.includes("Unavailable projects: 20"));
  assert.match(line, /lost-a, lost-b, lost-c, lost-d, lost-e, lost…\s*│$/);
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

test("the status sentence names a rejected previous side", () => {
  const event = extra => eventSentence(timelineEvent("status", {
    taskId: "BCN-T-9", previousStatus: "closed", newStatus: "planned", ...extra,
  }));
  assert.equal(event({ previousDisposition: "rejected" }), "You changed status from Rejected to Planned on BCN-T-9");
  assert.equal(event({}), "You changed status from Closed to Planned on BCN-T-9");
});

test("a failed or pending count read does not hold back the task of a page opened from a row", async t => {
  const fx = await fixture(t);
  await startFlow(fx.client, fx.project, "Dredge the basin");
  let status = "served";
  let served;
  const daemon = new Daemon(fx.port, async (url, init) => {
    if (url.endsWith("/projectStatus")) {
      if (status === "failing") throw new TypeError("fetch failed");
      if (status === "pending") await new Promise(resolve => { served = resolve; });
    }
    return fetch(url, init);
  });
  for (const state of ["failing", "pending"]) {
    status = "served";
    const view = ui(t, fx, { client: signal => daemon.client(signal) });
    await view.ready("Dredge the basin");
    await openFlow(view);
    status = state;
    view.send(enter);
    await view.ready("[4 Tasks]");
    await view.ready("s status");
    assert(view.screen().includes("Timeline"), view.screen());
    if (state === "failing") await view.ready("fetch failed");
    else served();
  }
});

test("Files opened from All Projects marks its project once it is unreadable", async t => {
  const fx = await fixture(t);
  const second = await registerProject(fx, join(fx.dir, "second"), "SECOND");
  for (const title of ["Which berth?", "Which tide?"]) await add(fx.client, second, title, { type: "decision", options: ["a", "b"] });
  const view = ui(t, fx);
  view.session.projects.push(second);
  await view.ready("Nothing needs you right now");
  view.send(shiftTab);
  await view.ready("[All Projects]");
  view.send("2");
  await view.ready("Which berth?");
  view.choose("Project files");
  await view.ready("No items in this view");
  assert(view.screen().includes("second (2)"), view.screen());
  await rename(second, second + "-moved");
  view.send("r");
  await view.ready("could not be read");
  const screen = view.screen();
  assert(screen.includes("second could not be read") && screen.includes("r retry"), screen);
  assert(screen.split("\n")[1].includes("second (!)"), screen);
  assert(!screen.split("\n")[2].includes("(2)"), screen);
});

// A read that fails in this way is tried again by itself.
const interrupted = message => new TypeError(message, { cause: "interrupted" });

// A page of one task opened from its flow, over a daemon whose methods fail with the errors in `failing`.
async function pinnedTask(t, failing) {
  const fx = await fixture(t);
  await startFlow(fx.client, fx.project, "Dredge the basin");
  const signals = [];
  const failed = [];
  const completed = [];
  const daemon = new Daemon(fx.port, async (url, init) => {
    const method = url.split("/").at(-1);
    if (failing.has(method)) {
      failed.push(method);
      throw failing.get(method);
    }
    if (method === "projectStatus" && failing.has("held")) {
      signals.push(init.signal);
      await new Promise((_, reject) => init.signal.addEventListener("abort", () => reject(init.signal.reason)));
    }
    const response = await fetch(url, init);
    if (response.ok) completed.push(method);
    return response;
  });
  // With the tab of another project open, the page reads the counts of all projects itself.
  const session = createWorkbenchSession();
  session.projects.push(await registerProject(fx, join(fx.dir, "second"), "SECOND"));
  const view = ui(t, fx, { session, client: signal => daemon.client(signal) });
  await view.ready("Dredge the basin");
  await openFlow(view);
  completed.length = 0;
  return { view, signals, failed, completed };
}

test("a failed count read of one page does not hide the same failure of the next page's task", async t => {
  const failing = new Map();
  const { view, failed, completed } = await pinnedTask(t, failing);
  failing.set("projectStatus", new TypeError("fetch failed"));
  view.send(enter);
  await view.ready("fetch failed");
  failing.clear();
  view.send(back);
  await view.ready("→/Enter open");
  assert(!view.screen().includes("fetch failed"), view.screen());
  completed.length = 0;
  failing.set("taskShow", new TypeError("fetch failed"));
  view.send(enter);
  await until(() => completed.includes("projectStatus") && failed.includes("taskShow"), "count success and task failure");
  await view.ready("fetch failed");
  assert(view.screen().includes("fetch failed"), view.screen());
});

test("when the counts and the task of a page both fail, each failure shows until its own read succeeds", async t => {
  const failing = new Map();
  const { view, failed, completed } = await pinnedTask(t, failing);
  failing.set("projectStatus", interrupted("read failed")).set("taskShow", new TypeError("read failed"));
  view.send(enter);
  await until(() => failed.includes("projectStatus") && failed.includes("taskShow") && view.screen().includes("read failed"), "both failures");
  failing.delete("projectStatus");
  await until(() => completed.includes("projectStatus"), "counts recovered");
  assert(!completed.includes("taskShow"));
  assert(view.screen().includes("read failed"), view.screen());
  failing.set("projectStatus", interrupted("counts failed")).set("taskShow", interrupted("task failed"));
  view.send("r");
  await until(() => view.screen().includes("task failed"), "the task's failure first");
  failing.delete("taskShow");
  await until(() => view.screen().includes("counts failed") && view.screen().includes("s status"), "the counts' failure after the task was read");
  failing.clear();
  await until(() => !view.screen().includes("failed"), "no failure left");
});

test("a failed count read is tried again by itself and its message goes when it succeeds", async t => {
  const failing = new Map();
  const { view, failed, completed } = await pinnedTask(t, failing);
  failing.set("projectStatus", interrupted("counts failed"));
  view.send(enter);
  await view.ready("counts failed");
  assert(failed.includes("projectStatus"));
  failing.clear();
  await until(() => completed.includes("projectStatus") && !view.screen().includes("counts failed"), "counts read again");
});

test("leaving a page stops its count read", async t => {
  const failing = new Map();
  const { view, signals } = await pinnedTask(t, failing);
  failing.set("held", "");
  view.send(enter);
  await until(() => signals.length === 1, "count read");
  failing.clear();
  assert.equal(signals[0].aborted, false);
  view.send(back);
  assert.equal(signals[0].aborted, true);
});
