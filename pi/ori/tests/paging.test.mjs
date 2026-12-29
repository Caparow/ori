import assert from "node:assert/strict";
import { mkdtemp, open, readdir, readFile, rm } from "node:fs/promises";
import { tmpdir } from "node:os";
import { join } from "node:path";
import test from "node:test";
import { setImmediate as settle } from "node:timers/promises";
import { stripTerminalSequences, visibleWidth } from "@earendil-works/pi-tui";
import { Changes, EventData_Log, EventData_Note, READ_RETRY_MS, Refusal } from "ori-api";
import { workspaceAttention } from "../dist/ui/attention.js";
import { browse, initialRoute } from "../dist/ui/browse.js";
import { accepts, review, saveCopyDraft } from "../dist/ui/edit.js";
import { createWorkbenchSession, draftKey, previousDraft } from "../dist/ui/session.js";
import { inspect } from "../dist/ui/inspect.js";
import { createNavigation, emptyPage } from "../dist/ui/navigation.js";
import { fileRows, taskRow } from "../dist/ui/page.js";
import { render } from "../dist/ui/render.js";
import { helpRows, keyLabel } from "../dist/ui/keys.js";
import { frame, projectStatus, searchHit, branchCounts, servedPage, recordSummary, back, clickCell, down, end, enter, f1, f2, f4, fakeClock, fakeTheme, home, isSelected, left, listPane, pageDown, pageUp, right, save, scrollPreview, shiftTab, tab, timelineEvent, ui, up } from "./ui-support.mjs";

const project = "/one";
const task = (id, extra) => recordSummary({ project, id, title: "Task " + id, type_: "task", status: "planned", ...extra });
const counts = { attention: 32n, openDecisions: 12n, answeredDecisions: 9n, allDecisions: 24n, blocked: 10n, waitingFlows: 10n };
const empty = async () => servedPage([]);
const first = item => servedPage([item], "next");
const event = id => timelineEvent("create", { project, taskId: id, taskTitle: "Title " + id, eventId: id });
const file = { name: "plan", project, revision: 21n, source: "stored", location: "local" };
const flow = id => ({ project, taskId: id, title: id, state: "waiting" });
const link = (target, relation = "relate") => ({
  edge: { source: "A", target, relation }, peer: task(target),
});
const hit = taskId => searchHit({ project, taskId, text: taskId, taskStatus: "planned", taskTitle: taskId, hit: taskId, field: "title" });
const detail = { ...task("A"), ancestors: [], tags: [], counts: { links: 17n, children: 17n, childTotal: 17n, childDone: 0n, notes: 17n, logs: 0n },
  branchCounts: branchCounts(35n, 17n, 17n, 17n), revision: 1n, with(fields) { return { ...this, ...fields }; } };

function services() {
  return {
    projects: { projectListJson: async () => ({ projects: [project] }),
      projectStatusJson: async () => projectStatus({ counts, projects: [{ project, ...counts }], flowStates: { waiting: 14n, closed: 7n } }) },
    activity: { timelineJson: empty }, search: { searchQueryJson: empty },
    tasks: { taskListJson: empty, taskLinksJson: empty, taskShowJson: async () => ({ task: detail }), taskHistoryJson: async () => ({ events: [] }) },
    decisions: { taskDecisionsJson: empty }, flows: { flowListJson: empty, flowStatusJson: async () => ({ flow: { state: "absent" } }) },
    artifacts: { artifactListJson: empty },
  };
}

async function pane(t, client) {
  const view = ui(t, { project }, { client: () => client });
  view.screen();
  await settle();
  return view;
}

test("task references release the pinned record when a segment changes", async t => {
  const client = services();
  client.tasks.taskListJson = async r => r.parent ? empty() : servedPage([task(r.all ? "A" : "B")]);
  client.tasks.taskShowJson = async r => ({ task: detail.with(task(r.task)) });
  const v = await pane(t, client);
  v.send(":", ..."Task A");
  await settle();
  v.send(end, enter);
  await settle();
  assert.match(v.screen(), /Task A/);
  v.send("v");
  await settle();
  assert.match(v.screen(), /Task B/);
});

test("a continuation discards removed children and links when the new counts are zero", async () => {
  const client = services();
  const row = { project, id: "A", target: { kind: "task" } };
  client.tasks.taskLinksJson = async () => first(link("C"));
  client.tasks.taskListJson = async () => first(task("B"));
  const before = await inspect(client, row, true);
  assert.deepEqual(before.sections.filter(s => s.open?.kind === "more").map(s => s.page), ["children", "links"]);
  client.tasks.taskShowJson = async () => ({ task: detail.with({ counts: { ...detail.counts, children: 0n, links: 0n } }) });
  const after = await inspect(client, row, true, { previous: before.pages, more: "links", reuse: true });
  assert.deepEqual(after.sections.filter(s => s.open?.kind === "more"), []);
  assert.equal(after.pages.children, undefined);
  assert.equal(after.pages.links, undefined);
});

test("decision totals omit unreadable projects", async () => {
  const client = services();
  client.projects.projectStatusJson = async () => projectStatus({ counts, projects: [{ project, ...counts }, missingProject("/lost")] });
  const result = await browse(client, { ...initialRoute(undefined), view: "Decisions" }, undefined, undefined, [project, "/lost"]);
  assert.equal(result.totals.get(project), 12);
  assert.equal(result.totals.has("/lost"), false);
});

test("a scope click requests paint without a network reply", async t => {
  const v = ui(t, { project }, { online: false });
  let paints = 0;
  v.tui.requestRender = () => paints++;
  const lines = v.pane.render(106);
  assert(lines[1].includes("All Projects"));
  clickText(v, "All Projects");
  assert(paints > 0);
  assert.match(v.pane.render(106)[1], /\[All Projects/);
});

test("Keys accepts Home and End at the same limits as g and G", async t => {
  const v = await pane(t, services());
  v.send("?");
  const top = v.screen();
  v.send("G");
  const bottom = v.screen();
  assert.notEqual(top, bottom);
  v.send(home);
  assert.equal(v.screen(), top);
  v.send(end);
  assert.equal(v.screen(), bottom);
});

test("offline views without reads do not claim to have no records", t => {
  const v = ui(t, { project }, { online: false });
  v.screen();
  for (const key of ["1", "2", "3", "4", "5", "6"]) {
    v.send(key);
    assert.match(v.screen(), /No data loaded yet/);
    assert.doesNotMatch(v.screen(), /Nothing needs you|No items in this view/);
  }
});

function assertUnloaded(screen) {
  assert.match(screen, /OFFLINE/);
  assert.match(screen, /No data loaded yet\./);
  assert.doesNotMatch(screen, /Nothing needs you|No items in this view/);
}

for (const [key, name, emptyText] of [
  ["4", "Tasks", "No items in this view"],
  ["1", "Needs you", "Nothing needs you right now"],
  ["6", "Files", "No items in this view"],
]) test(name + " distinguishes unread and empty lists offline", async t => {
  const client = services();
  const v = ui(t, { project }, { online: false, client: () => client });
  v.screen();
  v.send(key);
  assertUnloaded(v.screen());
  v.pane.setOnline(true);
  await v.ready(emptyText);
  v.pane.setOnline(false);
  const loaded = v.screen();
  assert.match(loaded, /OFFLINE/);
  assert(loaded.includes(emptyText), loaded);
  assert.doesNotMatch(loaded, /No data loaded yet\./);
});

test("offline Needs you distinguishes scope switches from Back to cached rows", async t => {
  const client = services();
  const reads = [];
  client.tasks.taskListJson = async r => {
    if (r.attention !== "blocked") return empty();
    const id = r.project ? "Local" : "Workspace";
    reads.push(id);
    return servedPage([task(id, { status: "blocked" })]);
  };
  const v = await pane(t, client);
  assert(isSelected(v.screen(), "Task Local"));
  v.send(shiftTab);
  await settle();
  assert(isSelected(v.screen(), "Task Workspace"));
  v.send(tab);
  await settle();
  v.pane.setOnline(false);
  assert(isSelected(v.screen(), "Task Local"));
  v.send(shiftTab);
  assert.match(v.screen(), /\[All Projects\]/);
  assertUnloaded(v.screen());
  clickText(v, "one (32)");
  assert.match(v.screen(), /\[one \(32\)\]/);
  assertUnloaded(v.screen());
  v.send(back);
  assertUnloaded(v.screen());
  v.send(back);
  assert(isSelected(v.screen(), "Task Local"));
  v.send(back);
  assert(isSelected(v.screen(), "Task Workspace"));
  assert.deepEqual(reads, ["Local", "Workspace", "Local"]);
});

test("offline review is available on Projects and abandonment sends no request", async t => {
  let calls = 0;
  const v = ui(t, { project }, { online: false });
  v.session.uncertain = { project, id: "AA", review: ["Add note", "Only this note"], send() { calls++; } };
  v.screen();
  v.send("p");
  assert.match(v.screen(), /! review/);
  v.send("!");
  assert.match(v.screen(), /Only this note/);
  v.send(save);
  assert.equal(calls, 0);
  assert(v.session.uncertain);
  v.send("d", save);
  assert.equal(v.session.uncertain, undefined);
  assert.equal(calls, 0);
});

function editableClient() {
  const client = services();
  client.tasks.taskListJson = async () => servedPage([task("A"), task("B")]);
  client.tasks.taskLinksJson = async () => servedPage([link("B")]);
  return client;
}

test("a Move filter survives clearing it at a later revision without returning from an earlier draft", async t => {
  const client = editableClient();
  const v = await pane(t, client);
  v.send("4");
  await settle();
  v.send("m", "B", f2);
  await settle();
  assert.equal(v.session.drafts.size, 1);
  client.tasks.taskShowJson = async () => ({ task: detail.with({ revision: 2n }) });
  v.pane.refresh();
  await settle();
  v.send("m");
  await settle();
  assert.match(v.screen(), /Find a parent\s+B/);
  v.send(back, f2);
  assert.equal(v.session.drafts.size, 0);
});

for (const explicit of [false, true]) test("Change status adopts a new status only when untouched, explicit selection " + explicit, async t => {
  const client = editableClient();
  const v = await pane(t, client);
  v.send("4");
  await settle();
  v.send("s");
  if (explicit) v.send(right, left);
  v.send(tab, ..."keep reason");
  client.tasks.taskShowJson = async () => ({ task: detail.with({ revision: 2n, status: "blocked" }) });
  v.pane.refresh();
  await settle();
  v.send("\x12", save);
  if (explicit) assert.match(v.screen(), /Planned/);
  else {
    assert.match(v.screen(), /Choose a different status/);
    v.send(right, save);
  }
  assert.match(v.screen(), /keep reason/);
});

test("adopting an untouched edit keeps no draft", async t => {
  const client = editableClient();
  const v = await pane(t, client);
  v.send("4");
  await settle();
  v.send("e");
  client.tasks.taskShowJson = async () => ({ task: detail.with({ revision: 2n, title: "New name" }) });
  v.pane.refresh();
  await settle();
  v.send("\x12");
  assert.match(v.screen(), /New name/);
  v.send(f2);
  assert.equal(v.session.drafts.size, 0);
});

test("root-only actions reject a new parent on adoption", () => {
  const child = detail.with({ parent: "B" });
  for (const action of ["Append root log", "Archive branch"]) {
    assert(accepts(action, detail));
    assert(!accepts(action, child));
  }
});

test("note text containing the entire project and ID still has distinct review identity", async t => {
  const v = await pane(t, editableClient());
  v.send("4");
  await settle();
  v.send("c", ..."A in /one was updated", save);
  const text = v.screen();
  assert.match(text, /A in \/one was updated/);
  assert.match(text, /│\s*\/one\s*│/);
  assert.match(text, /│\s*A\s*│/);
});

test("Remove a link accepts Left to cancel and Right to stage without sending", async t => {
  const v = await pane(t, editableClient());
  v.send("4");
  await settle();
  v.send("u");
  await settle();
  assert.match(v.screen(), /Remove a link…/);
  v.send(left);
  assert.doesNotMatch(v.screen(), /Remove a link…/);
  v.send("u");
  await settle();
  v.send(right);
  assert.match(v.screen(), /Remove link  /);
});

test("a reviewed relative Save copy stays in the original host working directory", async t => {
  const dir = await mkdtemp(join(tmpdir(), "ori-destination-"));
  t.after(() => rm(dir, { recursive: true }));
  let cwd = dir;
  const client = services();
  client.artifacts.artifactReadJson = async () => ({ bytesBase64: "YWJj", eof: true });
  const v = ui(t, { project }, { client: () => client, workingDirectory: () => cwd });
  v.screen();
  await settle();
  await openSearchFile(v, client, [file]);
  v.send("s", "\x15", ..."local.txt", save);
  const path = join(dir, "local.txt");
  assert(v.screen().includes(path), v.screen());
  cwd = project;
  v.send(save);
  await v.ready("Saved ");
  assert.equal(await readFile(path, "utf8"), "abc");
});

for (const limit of [2, 0]) test("Save copy checks partial writes with a write limit of " + limit, async t => {
  const dir = await mkdtemp(join(tmpdir(), "ori-partial-"));
  t.after(() => rm(dir, { recursive: true }));
  const handle = await open(dir, "r");
  const prototype = Object.getPrototypeOf(handle);
  await handle.close();
  const write = prototype.write;
  t.mock.method(prototype, "write", function (bytes) {
    return write.call(this, bytes.subarray(0, limit));
  });
  const client = services();
  client.artifacts.artifactReadJson = async () => ({ bytesBase64: "YWJjZGVm", eof: true });
  const path = join(dir, "file");
  const submission = review(saveCopyDraft(file, path), dir);
  if (limit) {
    await submission.send(client);
    assert.equal(await readFile(path, "utf8"), "abcdef");
  } else {
    await assert.rejects(submission.send(client), /write/i);
    assert.deepEqual(await readdir(dir), []);
  }
});

for (const height of [8, 11]) test("a single unreadable project exposes cause and fix at height " + height, async t => {
  const client = services();
  client.tasks.taskListJson = async () => { throw new Refusal({ code: "project_unavailable", message: "Ledger missing from the registered project directory. Check the directory and its permissions.", fix: "Restore the ledger"  }, 503); };
  const v = ui(t, { project }, { rows: height + 4, client: () => client });
  const paint = () => v.pane.render(48).join("\n");
  paint();
  await settle();
  v.send("4");
  await settle();
  const frames = [paint()];
  for (let i = 0; i < 5; i++) {
    v.send(down);
    frames.push(paint());
  }
  for (const expected of ["Ledger missing", "Restore the ledger", "r retry"]) assert(frames.some(f => f.includes(expected)), frames.join("\n"));
});

for (const view of ["Timeline", "Files"]) test("o opens a task from a selected " + view + " row without expanding first", async t => {
  const client = services();
  client.activity.timelineJson = async r => r.task ? empty() : servedPage([event("A")]);
  client.artifacts.artifactListJson = async () => servedPage([{ ...file, taskId: "A" }]);
  client.artifacts.artifactShowJson = async () => ({ artifact: { ...file, taskId: "A" } });
  const shown = [];
  client.tasks.taskShowJson = async r => { shown.push([r.project, r.task]); return { task: detail }; };
  const v = await pane(t, client);
  v.send(view === "Timeline" ? "3" : "6");
  await settle();
  assert.match(v.screen(), view === "Timeline" ? /Title A/ : /plan/);
  shown.length = 0;
  v.send("o");
  await settle();
  assert.deepEqual(shown, [[project, "A"]]);
  assert.match(v.screen(), /Task A/);
});

for (const picker of ["m", "u"]) for (const staged of [false, true]) test("removing a project from All Projects closes " + picker + (staged ? " review" : " picker"), async t => {
  const client = editableClient();
  let projects = [project];
  client.projects.projectListJson = async () => ({ projects });
  const v = await pane(t, client);
  v.send(tab);
  await settle();
  v.send("4");
  await settle();
  v.send(picker);
  if (picker === "m") v.send("B");
  await settle();
  assert.match(v.screen(), picker === "m" ? /Find a parent/ : /Remove a link…/);
  if (staged) {
    v.send(enter);
    assert.match(v.screen(), /Ctrl\+S confirm/);
  }
  projects = [];
  v.pane.refresh();
  await settle();
  assert.doesNotMatch(v.screen(), /Find a parent|Remove a link…|Ctrl\+S confirm/);
  if (picker === "m") assert.equal([...v.session.drafts.values()][0].fields[0].value, "B");
});

test("a task review ends when its selected project and record leave the view", async t => {
  const client = editableClient();
  const v = await pane(t, client);
  v.send("4");
  await settle();
  v.send("u");
  await settle();
  v.send(enter);
  assert.match(v.screen(), /Ctrl\+S confirm/);
  client.tasks.taskListJson = async () => servedPage([task("B")]);
  client.tasks.taskShowJson = async () => ({ task: detail.with(task("B")) });
  v.pane.refresh();
  await settle();
  assert.doesNotMatch(v.screen(), /Ctrl\+S confirm/);
  assert.match(v.screen(), /Task B/);
});

test("a stale palette response cannot restore a removed project", async t => {
  const client = services();
  let projects = [project, "/two"];
  client.projects.projectListJson = async () => ({ projects });
  const delayed = Promise.withResolvers();
  const seen = [];
  client.tasks.taskListJson = async r => {
    if (r.words !== "dock") return empty();
    seen.push(projects.slice());
    return seen.length === 1 ? delayed.promise : servedPage([task("A", { title: "Local dock" })]);
  };
  const v = await pane(t, client);
  v.send(":", ..."dock");
  await settle();
  projects = [project];
  v.pane.refresh();
  await settle();
  delayed.resolve(servedPage([task("A", { project: "/two", title: "Other dock" }), task("A", { title: "Local dock" })]));
  await settle();
  assert.deepEqual(seen, [[project, "/two"], [project]]);
  assert.match(v.screen(), /Local dock/);
  assert.doesNotMatch(v.screen(), /Other dock/);
});

test("a picker closes on a selection change even if the replacement has the same local ID", async t => {
  const client = editableClient();
  client.projects.projectListJson = async () => ({ projects: [project, "/two"] });
  const v = await pane(t, client);
  v.send(tab);
  await settle();
  v.send("4");
  await settle();
  v.send("m", "B");
  await settle();
  assert.match(v.screen(), /Find a parent/);
  client.tasks.taskListJson = async () => servedPage([task("A", { project: "/two", title: "Other project" })]);
  client.tasks.taskShowJson = async () => ({ task: detail.with({ project: "/two" }) });
  v.pane.refresh();
  await settle();
  assert.doesNotMatch(v.screen(), /Find a parent/);
  assert.match(v.screen(), /Other project/);
  assert.equal([...v.session.drafts.values()][0].fields[0].value, "B");
});

test("workspace Timeline keeps its filter draft until submit and clears a task on project change, reset or removal", async t => {
  const client = services();
  let projects = [project, "/two"];
  client.projects.projectListJson = async () => ({ projects });
  const session = createWorkbenchSession();
  async function workspace() {
    const v = ui(t, { project }, { session, currentProject: () => undefined, registeredProjects: () => projects, client: () => client });
    v.screen();
    await settle();
    v.send("3");
    await settle();
    v.send("f");
    return v;
  }
  const first = await workspace();
  first.send(...Array(9).fill(tab), right, tab, ..."Held", "\x1b");
  assert.equal(session.filterDrafts.size, 1);
  const v = await workspace();
  assert.match(v.screen(), /Task ID.*Held/);
  v.send("\x1b[Z", right);
  assert.doesNotMatch(v.screen(), /Held/);
  v.send(tab, ..."Other", "\x12");
  assert.doesNotMatch(v.screen(), /Task ID|Other/);
  v.send(right, tab, ..."Removed");
  assert.match(v.screen(), /Task ID.*Removed/);
  projects = ["/two"];
  v.pane.refresh();
  await settle();
  assert.doesNotMatch(v.screen(), /Task ID|Removed/);
  v.send(right, tab, ..."New", save);
  await settle();
  assert.equal(session.filterDrafts.size, 0);
  assert.match(v.screen(), /\[two/);
});

test("workspace Timeline keeps invalid periods in the original scope and cancellation discards the draft", async t => {
  const client = services();
  const v = ui(t, { project }, { currentProject: () => undefined, client: () => client });
  v.screen();
  await settle();
  v.send("3");
  await settle();
  for (const leave of [f2, "\x07"]) {
    v.send("f", ...Array(7).fill(tab), ..."invalid", tab, tab, right, tab, ..."A", save);
    assert.match(v.screen(), /Period from · Enter a date/);
    assert.match(v.screen(), /\[All Projects/);
    v.send(leave);
    assert.equal(v.session.filterDrafts.size, 0);
    assert.doesNotMatch(v.screen(), /Task ID|invalid/);
  }
});

test("stale task replay reads the selected revision again before offering edits", async t => {
  const client = services();
  const after = { title: "AFTER", revision: 2n };
  const pending = Promise.withResolvers();
  let stale = false;
  const shows = [];
  client.tasks.taskListJson = async ({ cursor, limit }) => {
    if (limit !== 50n) return empty();
    if (!cursor) return stale ? servedPage([task("A", after), task("B")]) : first(task("A"));
    stale = true;
    throw new Refusal({ code: "cursor_stale", message: "Changed" }, 409);
  };
  client.tasks.taskShowJson = async ({ task }) => {
    shows.push(task);
    return stale ? pending.promise : { task: detail.with({ desc: "BEFOREDESC" }) };
  };
  const v = await pane(t, client);
  v.send("4");
  await settle();
  assert.match(v.screen(), /BEFOREDESC/);
  assert.match(v.screen(), /e edit/);
  v.send("]");
  await settle();
  assert(isSelected(v.screen(), "AFTER"));
  assert.deepEqual(shows, ["A", "A"]);
  assert.doesNotMatch(v.screen(), /e edit/);
  v.send(f1);
  assert.doesNotMatch(v.screen(), /Edit fields/);
  v.send(f1);
  pending.resolve({ task: detail.with({ ...after, desc: "AFTERDESC" }) });
  await settle();
  assert.match(v.screen(), /AFTERDESC/);
  assert.doesNotMatch(v.screen(), /Task A|BEFOREDESC/);
  v.send(f1);
  assert.match(v.screen(), /Edit fields/);
});

test("stale task replay rebuilds project order after a tab loses its registration", async t => {
  const client = services();
  let projects = [project, "/two"];
  const calls = [];
  client.projects.projectListJson = async () => ({ projects });
  client.projects.projectStatusJson = async () => projectStatus({ counts, projects: projects.map(project => ({ project, ...counts })) });
  client.tasks.taskShowJson = async ({ task: id, project }) => ({ task: detail.with(task(id, { project })) });
  client.tasks.taskListJson = async ({ all, cursor, projectOrder, limit }) => {
    if (!all || limit !== 50n) return empty();
    calls.push([projectOrder, cursor]);
    if (cursor) {
      projects = ["/two"];
      throw new Refusal({ code: "cursor_stale", message: "Changed" }, 409);
    }
    if (projectOrder.some(path => !projects.includes(path))) throw new Refusal({ code: "invalid_argument", message: "Unknown project" }, 400);
    return projects.includes(project) ? first(task("A")) : servedPage([task("B", { project: "/two" })]);
  };
  const v = await pane(t, client);
  v.send(tab);
  await settle();
  v.send("4");
  await settle();
  v.send("]");
  await settle();
  assert.deepEqual(calls, [[[project], undefined], [[project], "next"], [[], undefined]]);
  assert.match(v.screen(), /Task B/);
  assert.doesNotMatch(v.screen(), /Load more failed/);
});

test("a failed stale replay keeps the removed project's row visible without allowing edits", async t => {
  const client = services();
  let projects = [project, "/two"];
  const updates = [];
  client.projects.projectListJson = async () => ({ projects });
  client.projects.projectStatusJson = async () => projectStatus({ counts, projects: projects.map(project => ({ project, ...counts })) });
  client.tasks.taskListJson = async ({ all, cursor, limit }) => {
    if (!all || limit !== 50n) return empty();
    if (cursor) {
      projects = ["/two"];
      throw new Refusal({ code: "cursor_stale", message: "Changed" }, 409);
    }
    if (projects.includes(project)) return first(task("A"));
    throw new Refusal({ code: "internal", message: "Replacement failed" }, 500);
  };
  client.tasks.taskUpdateJson = async ({ project, task, ifRevision }) => {
    updates.push([project, task, ifRevision]);
    throw new Refusal({ code: "unregistered_project", message: "Removed" }, 409);
  };
  const v = await pane(t, client);
  v.send(tab);
  await settle();
  v.send("4");
  await settle();
  assert.match(v.screen(), /e edit/);
  v.send("]");
  await settle();
  const failed = v.screen();
  assert(isSelected(failed, "Task A"));
  assert.match(failed, /Replacement failed/);
  v.send("e", "x", save, save);
  await settle();
  assert.deepEqual(updates, []);
  assert.doesNotMatch(failed, /e edit/);
});

async function selectedTask(t) {
  const client = services();
  client.tasks.taskListJson = async r => servedPage(r.limit === 50n ? [task("A")] : []);
  const v = await pane(t, client);
  v.send("4");
  await settle();
  return { client, v };
}

for (const during of [false, true]) test("Actions keeps Edit fields selected across an unchanged task refresh" +
  (during ? " with Enter pressed during the read" : ""), async t => {
  const { v } = await selectedTask(t);
  v.send(f1, down);
  assert(isSelected(v.screen(), "Edit fields"), v.screen());
  v.pane.refresh();
  if (during) v.send(enter);
  await settle();
  assert(isSelected(v.screen(), "Edit fields"), v.screen());
  v.send(enter);
  assert.match(v.screen(), /Edit task  ·/);
});

for (const [name, key] of [["Enter", enter], ["Right", right]]) test("Actions explains " + name + " while the selected edit is waiting for a read", async t => {
  const { v } = await selectedTask(t);
  v.send(f1, down);
  v.pane.refresh();
  v.send(key);
  assert.match(v.screen(), /Reading · try again when it finishes/);
  assert.match(v.screen(), /Actions\s+·\s+2\/\d+/);
  assert(isSelected(v.screen(), "Segment: All"));
  await settle();
  assert(isSelected(v.screen(), "Edit fields"));
  assert.doesNotMatch(v.screen(), /Reading · try again/);
});

for (const [name, key, label] of [["Up", up, "Open detail"], ["Down", down, "Segment: Archived"]]) {
  test("Actions keeps the command selected with " + name + " during a refresh", async t => {
    const { v } = await selectedTask(t);
    v.send(f1, down);
    v.pane.refresh();
    v.send(key);
    assert(isSelected(v.screen(), label), v.screen());
    await settle();
    assert(isSelected(v.screen(), label), v.screen());
  });
}

test("Actions forgets the withdrawn edit when the target changes", async t => {
  const { v, client } = await selectedTask(t);
  v.send(f1, down);
  client.tasks.taskListJson = async r => servedPage(r.limit === 50n ? [task("B")] : []);
  client.tasks.taskShowJson = async () => ({ task: detail.with(task("B")) });
  v.pane.refresh();
  await settle();
  assert(isSelected(v.screen(), "Segment: All"), v.screen());
  v.send(enter);
  assert.match(v.screen(), /Selection changed · review actions again/);
  assert.doesNotMatch(v.screen(), /Edit task  ·/);
});

test("Actions selects and runs the nearest command when the task closes", async t => {
  const { v, client } = await selectedTask(t);
  v.send("v");
  await settle();
  v.send(f1, down);
  assert(isSelected(v.screen(), "Edit fields"));
  const closed = { status: "closed", historical: true, revision: 2n };
  client.tasks.taskListJson = async r => servedPage(r.limit === 50n ? [task("A", closed)] : []);
  client.tasks.taskShowJson = async () => ({ task: detail.with(closed) });
  v.pane.refresh();
  await settle();
  assert.match(v.screen(), /Actions\s+·\s+2\/\d+/);
  assert(isSelected(v.screen(), "New task"), v.screen());
  v.send(enter);
  assert.match(v.screen(), /New task  ·/);
});

test("Actions refuses Enter on the row replacing Change status offline", async t => {
  const { v } = await selectedTask(t);
  v.send("a", down, down);
  assert(isSelected(v.screen(), "Change status"), v.screen());
  v.pane.setOnline(false);
  v.send(enter);
  assert.match(v.screen(), /Offline · cannot save until the daemon is reachable/);
  assert.doesNotMatch(v.screen(), /Change status/);
  assert(isSelected(v.screen(), "Segment: Archived"), v.screen());
  v.send(home, enter);
  assert.doesNotMatch(v.screen(), /Actions\s+·/);
});

test("Actions never restores a closed task's edit on disconnect", async t => {
  const { v, client } = await selectedTask(t);
  v.send("v");
  await settle();
  v.send(f1, down);
  assert(isSelected(v.screen(), "Edit fields"));
  const closed = { status: "closed", historical: true, revision: 2n };
  client.tasks.taskListJson = async r => servedPage(r.limit === 50n ? [task("A", closed)] : []);
  client.tasks.taskShowJson = async () => ({ task: detail.with(closed) });
  v.pane.refresh();
  await settle();
  assert(isSelected(v.screen(), "New task"));
  v.pane.setOnline(false);
  assert.doesNotMatch(v.screen(), /Edit fields|New task/);
  v.pane.setOnline(true);
  await settle();
  assert(isSelected(v.screen(), "New task"));
});

test("Actions runs an explicitly selected replacement during reconnect", async t => {
  const { v } = await selectedTask(t);
  v.send(f1, down);
  assert(isSelected(v.screen(), "Edit fields"));
  v.pane.setOnline(false);
  v.pane.setOnline(true);
  assert(isSelected(v.screen(), "Segment: All"));
  clickText(v, "Segment: All");
  assert.doesNotMatch(v.screen(), /Reading · try again|Actions\s+·/);
  await settle();
  assert.match(v.screen(), /\[All\]/);
});

test("Actions waits for an explicit selection when Filters replaces registration offline", async t => {
  const client = services();
  client.projects.projectListJson = async () => ({ projects: [] });
  client.projects.projectStatusJson = async () => projectStatus({ counts: {}, projects: [] });
  const v = await pane(t, client);
  v.send("3");
  await settle();
  v.send(f1);
  assert(isSelected(v.screen(), "Register project"));
  v.pane.setOnline(false);
  assert.match(v.screen(), /Actions\s+·\s+1\/\d+/);
  v.send(enter);
  assert.match(v.screen(), /Offline · cannot save/);
  assert.doesNotMatch(v.screen(), /Register project/);
  v.send(home);
  assert(isSelected(v.screen(), "Filters"));
  v.send(enter);
  assert.match(v.screen(), /Ctrl\+S apply/);
});

for (const action of ["Edit task", "New task"]) test(action + " shows the failed read and retry hint on a refused save", async t => {
  const client = services();
  if (action === "Edit task") client.tasks.taskListJson = async r => servedPage(r.limit === 50n ? [task("A")] : []);
  const v = await pane(t, client);
  v.send("4");
  await settle();
  const open = action === "Edit task" ? "e" : "N";
  v.send(open, ..."Draft text");
  assert(v.screen().includes(action + "  ·"));
  v.send(save);
  assert.match(v.screen(), /Review/);
  const listTasks = client.tasks.taskListJson;
  client.tasks.taskListJson = async () => { throw new Error("Tasks unavailable"); };
  v.pane.refresh();
  await settle();
  v.send(save);
  assert.match(v.screen(), /Tasks unavailable · Bksp back to form/);
  v.send(back, save);
  assert.match(v.screen(), /Tasks unavailable · F2 leave to retry/);
  assert.doesNotMatch(v.screen(), /Reading · try again|Review/);
  client.tasks.taskListJson = listTasks;
  v.send(f2);
  await settle();
  v.send(open);
  assert.match(v.screen(), /Draft restored/);
  assert.match(v.screen(), /Draft text/);
});

test("a task edit after a failed refresh stays blocked and reports the failure", async t => {
  const { v, client } = await selectedTask(t);
  v.send("e", "x");
  client.tasks.taskListJson = async () => { throw new Error("Tasks unavailable"); };
  v.pane.refresh();
  await settle();
  v.send(save);
  assert.doesNotMatch(v.screen(), /Reading · try again|Review/);
  assert.match(v.screen(), /Tasks unavailable/);
});

test("registration reaches Review and saves after project status fails", async t => {
  const client = services();
  client.projects.projectListJson = async () => ({ projects: [] });
  client.projects.projectStatusJson = async () => projectStatus({ counts: {}, projects: [] });
  client.projects.projectResolveJson = async () => ({ registered: false, root: undefined });
  const added = [];
  client.projects.projectAddJson = async ({ project, key }) => {
    added.push([project, key]);
    return { project };
  };
  const v = await pane(t, client);
  v.send("p");
  await settle();
  client.projects.projectStatusJson = async () => {
    throw new Refusal({ code: "internal", message: "Status failed" }, 500);
  };
  v.pane.refresh();
  await settle();
  assert.match(v.screen(), /Status failed/);
  v.send(f1);
  assert.match(v.screen(), /Register project…/);
  v.send(f1, "R");
  await settle();
  assert.match(v.screen(), /Register project  ·/);
  v.send(tab, ..."TWO", save);
  assert.doesNotMatch(v.screen(), /Reading · try again/);
  assert.match(v.screen(), /Review/);
  v.send(save);
  await settle();
  assert.deepEqual(added, [[project, "TWO"]]);
});

test("open Actions tracks registration availability and keeps the selected command", async t => {
  const client = services();
  client.projects.projectListJson = async () => ({ projects: [] });
  client.projects.projectStatusJson = async () => projectStatus({ counts: {}, projects: [] });
  const v = await pane(t, client);
  v.send("3");
  await settle();
  v.send(f1, down);
  assert.match(v.screen(), /Register project…/);
  assert(isSelected(v.screen(), "Filters"));
  v.pane.setOnline(false);
  assert.doesNotMatch(v.screen(), /Register project…/);
  assert(isSelected(v.screen(), "Filters"));
  v.pane.setProjectResolved(false);
  v.pane.setOnline(true);
  assert.doesNotMatch(v.screen(), /Register project…/);
  v.pane.setProjectResolved(true);
  await settle();
  assert.match(v.screen(), /Register project…/);
  assert(isSelected(v.screen(), "Filters"));
  v.pane.setProjectResolved(false);
  assert.doesNotMatch(v.screen(), /Register project…/);
});

test("a pinned log and a same-name file have distinct search rows and destinations", async t => {
  const client = services();
  const log = { ...hit("A"), taskTitle: "Root task", artifact: "measurements", field: "log", hit: "event43" };
  const stored = { ...log, field: "name", source: "stored", hit: "file1" };
  client.search.searchQueryJson = async () => ({ items: [stored, log, hit("A")], partial: false, unavailableCount: 0n });
  const matches = [];
  const owners = [];
  client.search.searchReadJson = async ({ hit }) => (matches.push(hit), { text: hit });
  client.tasks.taskShowJson = async ({ task }) => (owners.push(task), { task: detail });
  const result = await browse(client, { ...initialRoute(project), view: "Search", query: "measurements" });
  assert.deepEqual(result.rows.map(row => row.section), ["Tasks & decisions (1)", "Stored & linked files (1)"]);
  assert.notEqual(result.rows[0].key, result.rows[1].key);
  const v = await pane(t, client);
  v.send("/", "m", enter);
  await settle();
  assert(isSelected(v.screen(), "Root task"), v.screen());
  assert(isSelected(v.screen(), "Planned"), v.screen());
  assert.match(v.screen(), /PREVIEW · A/);
  v.send(down);
  await settle();
  assert.match(v.screen(), /FILE · measurements/);
  v.send(up);
  await settle();
  v.send(enter, enter);
  await settle();
  assert.deepEqual(matches, ["event43", "file1", "event43"]);
  assert.deepEqual(owners, ["A"]);
});

for (const [owner, source] of [["A", "stored"], [undefined, "stored"], [undefined, "linked"]]) {
  test("Search opens the " + source + " file of " + (owner ?? "the project") + " and Back restores the hit", async t => {
    const client = services();
    const path = "/two";
    const name = "drawing.txt";
    const projects = [project, path];
    client.projects.projectListJson = async () => ({ projects });
    client.projects.projectStatusJson = async () => projectStatus({ counts, projects: projects.map(project => ({ project, ...counts })) });
    const match = searchHit({ project: path, taskId: owner, taskStatus: owner && "planned", artifact: name, source,
      field: "name", text: name, hit: "drawing" });
    client.search.searchQueryJson = async () => ({ items: [hit("A"), match], partial: false, unavailableCount: 0n });
    client.search.searchReadJson = async ({ hit }) => ({ text: "Match for " + hit });
    const requests = [];
    const artifact = { ...file, project: path, taskId: owner, source, name, path: name };
    client.artifacts.artifactShowJson = async request => {
      requests.push([request.project, request.task, request.name, request.revision, request.versions]);
      if (request.cursor === "older") return { artifact: { ...artifact, versions: [{ ...artifact, revision: 19n }] } };
      return { artifact: { ...artifact, versions: [artifact, { ...artifact, revision: 20n }] },
        nextCursor: source === "linked" ? "older" : undefined };
    };
    client.tasks.taskShowJson = async () => ({ task: detail.with({ project: path, title: "Drawing owner" }) });
    const v = await pane(t, client);
    v.send(tab);
    await settle();
    v.send("/", "d", enter);
    await settle();
    v.send(down);
    await settle();
    assert.match(v.screen(), /Match for drawing/);
    assert.deepEqual(requests, []);
    v.send(enter);
    await settle();
    assert.deepEqual(requests, [[path, owner, name, undefined, true]]);
    assert.match(v.pane.render(160).join("\n"), /6 All projects .*Files/);
    assert.match(v.screen(), /drawing\.txt/);
    assert.match(v.screen(), /r20/);
    if (owner) assert.match(v.screen(), /open A/);
    if (source === "stored") {
      assert.match(v.screen(), /Versions +2 revisions/);
      assert.match(v.screen(), /s save copy/);
      v.send("s");
      assert.match(v.screen(), /Save to local path/);
      v.send(f2);
      await settle();
    } else {
      assert.doesNotMatch(v.screen(), /s save copy/);
      assert.match(v.screen(), /Versions +2\+ revisions/);
      v.send("]");
      await settle();
      assert.match(v.screen(), /Versions +3 revisions/);
    }
    v.send(back);
    await settle();
    assert(isSelected(v.screen(), name), v.screen());
    assert.match(v.screen(), /Match for drawing/);
  });
}

async function openSearchFile(v, client, files) {
  const items = files.map(({ project, name, taskId, source }) => searchHit({
    project, taskId, taskStatus: taskId && "planned", source, artifact: name, field: "name", text: name, hit: taskId ?? name,
  }));
  client.search.searchQueryJson = async () => ({ items });
  client.search.searchReadJson = async ({ hit }) => ({ text: hit });
  client.artifacts.artifactShowJson = async ({ task }) => ({ artifact: files.find(f => f.taskId === task) });
  v.send("/", "p", enter);
  await settle();
  v.send(enter);
  await settle();
  assert.match(v.screen(), /s save copy/);
}

test("o opens the owner of a Search file and Back returns to the reader", async t => {
  const client = services();
  const shown = [];
  client.tasks.taskShowJson = async r => { shown.push([r.project, r.task]); return { task: detail }; };
  const v = await pane(t, client);
  await openSearchFile(v, client, [{ ...file, taskId: "A" }]);
  shown.length = 0;
  v.send("o");
  await settle();
  assert.deepEqual(shown, [[project, "A"]]);
  assert.match(v.screen(), /\[4 Tasks\]/);
  v.send(back);
  await settle();
  assert.match(v.screen(), /s save copy/);
  assert.doesNotMatch(wideFooter(v), /o open/);
});

test("Save copy reads the open task's bytes after F2", async t => {
  const dir = await mkdtemp(join(tmpdir(), "ori-save-"));
  t.after(() => rm(dir, { recursive: true }));
  const client = services();
  client.artifacts.artifactReadJson = async ({ task }) => ({ bytesBase64: Buffer.from(task).toString("base64"), eof: true });
  const v = ui(t, { project }, { client: () => client, workingDirectory: () => dir });
  v.screen();
  await settle();
  await openSearchFile(v, client, ["A", "B"].map(taskId => ({ ...file, taskId, name: "plan.txt" })));
  v.send("s", "a", f2);
  await settle();
  v.send(back);
  await settle();
  v.send(down, enter);
  await settle();
  assert.match(v.screen(), /open B/);
  v.send("s", save, save);
  await v.ready("Saved ");
  const paths = await readdir(dir);
  assert.equal(await readFile(join(dir, paths[0]), "utf8"), "B");
  assert.deepEqual(paths, ["plan.txt"]);
  v.send(back);
  await settle();
  v.send(up, enter);
  await settle();
  v.send("s");
  assert.match(v.screen(), /Draft restored/);
  assert.match(v.screen(), /plan\.txta/);
});

for (const change of [{ name: "other" }, { revision: 22n }]) test("Save copy drafts require the same " + Object.keys(change)[0], () => {
  const session = createWorkbenchSession();
  const saved = saveCopyDraft(file, "edited");
  session.drafts.set(draftKey(saved), saved);
  assert.equal(previousDraft(session, saveCopyDraft({ ...file, ...change }, "new")), undefined);
});

for (const entry of ["6", "palette", "click"]) test(entry + " opens Files from a project file hit", async t => {
  const client = services();
  client.artifacts.artifactListJson = async () => servedPage([file, { ...file, name: "other" }]);
  const v = await pane(t, client);
  await openSearchFile(v, client, [file]);
  if (entry === "6") v.send("6");
  else if (entry === "click") clickText(v, "6 Files");
  else v.send(":", ..."Files", enter);
  await settle();
  assert.match(v.screen(), /other/);
  assert(isSelected(v.screen(), file.name));
});

for (const entry of ["6", "palette", "click"]) test(entry + " opens All projects from an All Projects file hit", async t => {
  const client = services();
  const v = await pane(t, client);
  v.send(tab);
  await settle();
  await openSearchFile(v, client, [file]);
  if (entry === "6") v.send("6");
  else if (entry === "click") clickText(v, "6 All projects", 160);
  else v.send(":", ..."All projects", enter);
  await settle();
  assert.match(v.screen(), /\[6 All projects\]/);
  assert(isSelected(v.screen(), "one"));
});

for (const all of [false, true]) test("file hit commands use the " + (all ? "All Projects" : "project") + " tab", async t => {
  const client = services();
  const v = await pane(t, client);
  if (all) {
    v.send(tab);
    await settle();
  }
  await openSearchFile(v, client, [file]);
  const scopes = [];
  client.tasks.taskListJson = client.flows.flowListJson = async request => {
    scopes.push(request.project);
    return empty();
  };
  v.send("4");
  await settle();
  v.send(back);
  await settle();
  v.send("5");
  await settle();
  assert.deepEqual(scopes, all ? [undefined, undefined] : [project, project]);
  v.send(back);
  await settle();
  v.send(":");
  const palette = v.screen().split("\n").slice(4, -4).join("\n");
  assert.match(palette, all ? /All tasks/ : /Tasks/);
  assert.match(palette, all ? /All flows/ : /Flows/);
  v.send(..."New task", enter);
  assert.match(v.screen(), all ? /Select a project/ : /New task  ·/);
});

test("Files counts follow the refreshed Search file", async t => {
  const client = services();
  const files = [file];
  const v = await pane(t, client);
  await openSearchFile(v, client, files);
  const screen = () => v.pane.render(150).join("\n");
  assert.match(screen(), /Stored 1 .*Linked 0/);
  files[0] = { ...file, source: "linked", location: "https://example.org/plan" };
  v.send("r");
  await settle();
  assert.match(screen(), /https:\/\/example.org\/plan/);
  assert.doesNotMatch(screen(), /s save copy/);
  assert.match(screen(), /Stored 0 .*Linked 1/);
});

test("All Projects keeps the new query when the previous file's project is removed", async t => {
  const client = services();
  const projects = [project, "/two"];
  client.projects.projectListJson = async () => ({ projects });
  client.projects.projectStatusJson = async () => projectStatus({ counts, projects: projects.map(project => ({ project, ...counts })) });
  const v = await pane(t, client);
  v.send(tab);
  await settle();
  await openSearchFile(v, client, [{ ...file, project: "/two" }]);
  client.search.searchQueryJson = async ({ text }) => ({ items: [hit(text)] });
  v.send("/", "x", enter);
  await settle();
  assert(isSelected(v.screen(), "px"), v.screen());
  projects.pop();
  v.pane.refresh();
  await settle();
  assert(isSelected(v.screen(), "px"), v.screen());
  assert.doesNotMatch(v.screen(), /Project removed/);
});

test("reconnecting retires the offline registration refusal without dismissing Review", async t => {
  const client = services();
  client.projects.projectResolveJson = async () => ({ registered: false, root: "/two" });
  const added = [];
  client.projects.projectAddJson = async ({ project }) => {
    added.push(project);
    return { project, key: "TWO" };
  };
  const v = await pane(t, client);
  v.send("p");
  await settle();
  v.send("R");
  await settle();
  v.send(save);
  assert.match(v.screen(), /Review/);
  v.pane.setOnline(false);
  v.pane.setProjectResolved(false);
  v.send(save);
  assert.match(v.screen(), /Offline · cannot save/);
  assert.deepEqual(added, []);
  v.pane.setOnline(true);
  v.pane.setProjectResolved(true);
  await settle();
  assert.match(v.screen(), /Review/);
  assert.doesNotMatch(v.screen(), /Offline · cannot save/);
  v.send(save);
  await settle();
  assert.deepEqual(added, ["/two"]);
});

test("Tasks renders the served child counts on the parent row", async t => {
  const client = services();
  client.tasks.taskListJson = async r => r.limit === 50n && !r.parent
    ? servedPage([task("A", { hasChildren: true, childDone: 3n, childTotal: 7n })]) : empty();
  const v = await pane(t, client);
  v.send("4");
  await settle();
  assert.match(listPane(v, 106).join("\n"), /Task A.*\[3\/7\]/);
});

test("Needs you and Decisions show the same open decision state", async () => {
  const client = services();
  client.decisions.taskDecisionsJson = async () => servedPage([task("Q", { type_: "decision", resolution: "open" })]);
  for (const view of ["Needs you", "Decisions"]) {
    const [decision] = (await list(client, view)).rows;
    assert.equal(decision.state, "open", view);
  }
});

test("open Actions follows the details height threshold on resize", async t => {
  const v = await pane(t, services());
  const screen = rows => {
    v.tui.terminal.rows = rows;
    return v.pane.render(80).join("\n");
  };
  screen(13);
  v.send(f1, end);
  assert.doesNotMatch(screen(13), /Hide details/);
  assert.match(screen(28), /Hide details/);
  assert.doesNotMatch(screen(13), /Hide details/);
});

test("registration ignores a superseded directory and reports resolution failures", async t => {
  const client = services();
  const first = Promise.withResolvers();
  const requests = [];
  client.projects.projectResolveJson = async ({ directory }) => {
    requests.push(directory);
    if (requests.length === 1) return first.promise;
    throw new Error("Directory unavailable");
  };
  const view = await pane(t, client);
  const register = () => view.send(":", ..."Register project", enter);
  register();
  assert.deepEqual(requests, [project]);
  view.send("4");
  first.resolve({ registered: false, root: "/obsolete" });
  await settle();
  assert.doesNotMatch(view.screen(), /obsolete/);
  register();
  await settle();
  assert.match(view.screen(), /Directory unavailable/);
  assert.deepEqual(requests, [project, project]);
});

// A pane whose connection drops and returns while the working directory takes a while to resolve again.
async function reconnecting(t, client) {
  const v = ui(t, { project }, { client: () => client });
  v.screen();
  await settle();
  async function reconnect(...offlineKeys) {
    v.pane.setOnline(false);
    v.pane.setProjectResolved(false);
    v.send(...offlineKeys);
    v.pane.setOnline(true);
    await settle();
  }
  async function resolve() {
    v.pane.setProjectResolved(true);
    await settle();
  }
  return { ...v, reconnect, resolve };
}

function timeline(client) {
  const cursors = [];
  client.activity.timelineJson = async ({ cursor }) => {
    cursors.push(cursor);
    return cursor ? servedPage([event("B")]) : first(event("A"));
  };
  return cursors;
}

test("reconnecting waits for resolution then replays the restored Timeline until explicit refresh", async t => {
  const client = services();
  const cursors = timeline(client);
  const v = await reconnecting(t, client);
  v.send("3");
  await settle();
  v.send(end, enter);
  await settle();
  assert(isSelected(v.screen(), "Title B"));
  v.send("2");
  await settle();
  await v.reconnect("3");
  assert.deepEqual(cursors, [undefined, "next"]);
  await v.resolve();
  assert.deepEqual(cursors, [undefined, "next", undefined, "next"]);
  assert(isSelected(v.screen(), "Title B"));
  assert.match(v.screen(), /2\/2/);
  assert.doesNotMatch(v.screen(), /New activity|Loading…/);
  v.send("r");
  await settle();
  assert.deepEqual(cursors, [undefined, "next", undefined, "next", undefined]);
  assert(isSelected(v.screen(), "Title A"));
  assert.match(v.screen(), /1\/1\+/);
  v.send(back, back);
  await settle();
  assert(isSelected(v.screen(), "Title B"));
  assert.match(v.screen(), /New activity/);
});

test("reconnecting on an older Timeline checks project removal and prunes Back", async t => {
  const client = services();
  let projects = [project];
  client.projects.projectListJson = async () => ({ projects });
  client.projects.projectStatusJson = async () => projectStatus({ projects: projects.map(project => ({ project, ...counts })) });
  client.activity.timelineJson = async r => r.all ? empty() : r.cursor ? servedPage([event("B")]) : first(event("A"));
  const v = ui(t, { project }, { client: () => client, registeredProjects: () => projects });
  v.screen();
  await settle();
  v.send("3");
  await settle();
  v.send(end, enter);
  await settle();
  assert(isSelected(v.screen(), "Title B"), v.screen());
  v.pane.setOnline(false);
  projects = [];
  v.pane.setOnline(true);
  await settle();
  assert.match(v.screen(), /Project removed from Ori/);
  v.send(back);
  assert.match(v.screen(), /\[All Projects\]/);
  assert.match(v.screen(), /\[3 Timeline\]/);
  assert.doesNotMatch(v.screen(), /Title B/);
});

test("Load more asked for during a reconnect keeps the Timeline pages", async t => {
  const client = services();
  const cursors = timeline(client);
  const v = await reconnecting(t, client);
  v.send("3");
  await settle();
  await v.reconnect();
  cursors.length = 0;
  v.send("]");
  await v.resolve();
  // As while a follow read runs: it is given up, and the loaded pages stay with the added one.
  assert.deepEqual(cursors, ["next"]);
  assert.match(v.screen(), /Title A/);
  assert.match(v.screen(), /Title B/);
  assert.doesNotMatch(v.screen(), /Loading…/);
});

test("a refresh asked for during a reconnect reads a Timeline read further once", async t => {
  const client = services();
  let reads = 0;
  client.activity.timelineJson = async () => (reads++, servedPage([event("A"), event("B")]));
  const v = await reconnecting(t, client);
  v.send("3");
  await settle();
  v.send(down);
  await settle();
  await v.reconnect();
  reads = 0;
  v.send("r");
  await v.resolve();
  assert.equal(reads, 1);
  assert.match(v.screen(), /Title A/);
  assert.match(v.screen(), /Title B/);
  assert.doesNotMatch(v.screen(), /Loading…|New activity/);
});

test("a row moved to during a reconnect has its details read once", async t => {
  const client = services();
  client.tasks.taskListJson = async () => servedPage([task("A"), task("B")]);
  const shown = [];
  client.tasks.taskShowJson = async ({ task: id }) => (shown.push(id), { task: detail.with({ id }) });
  const v = await reconnecting(t, client);
  v.send("4");
  await settle();
  await v.reconnect();
  shown.length = 0;
  v.send(down);
  await v.resolve();
  assert.deepEqual(shown, ["B"]);
  assert(isSelected(v.screen(), "Task B"), v.screen());
  assert.match(v.screen(), /PREVIEW · B/);
  assert.match(v.screen(), /Subtasks \[0\/17\]/);
  assert.doesNotMatch(v.screen(), /Loading…/);
});

test("a command list opened during a reconnect says it is loading", async t => {
  const v = await reconnecting(t, services());
  await v.reconnect();
  v.send(":");
  assert.match(v.screen(), /·.*Loading…/);
  await v.resolve();
  assert.doesNotMatch(v.screen(), /Loading…/);
});

test("Load more asked for during a reconnect on a Timeline read further adds the page", async t => {
  const client = services();
  const cursors = [];
  client.activity.timelineJson = async ({ cursor }) => {
    cursors.push(cursor);
    return cursor ? servedPage([event("C")]) : servedPage([event("A"), event("B")], "next");
  };
  const v = await reconnecting(t, client);
  v.send("3");
  await settle();
  v.send(down);
  await settle();
  await v.reconnect();
  cursors.length = 0;
  v.send("]");
  await v.resolve();
  assert.deepEqual(cursors, ["next"]);
  for (const title of ["Title A", "Title B", "Title C"]) assert(v.screen().includes(title), v.screen());
  assert.match(v.screen(), /EVENT · B/);
  assert.match(v.screen(), /By +You/);
  assert.doesNotMatch(v.screen(), /Loading…/);
  // The newest page was not read, so the notice of the reconnect still stands.
  assert.match(v.screen(), /New activity/);
});

test("the Projects view offers no registration while the working directory is unresolved", async t => {
  const client = services();
  const requests = [];
  client.projects.projectResolveJson = async ({ directory }) => (requests.push(directory), { registered: false, root: undefined });
  const v = await reconnecting(t, client);
  v.send("p");
  await settle();
  v.send(end);
  await settle();
  // The footer is what follows the last rule of the pane.
  const offered = () => /register/i.test(v.screen().slice(v.screen().lastIndexOf("│ ───")));
  assert(offered(), v.screen());
  await v.reconnect();
  assert(!offered(), v.screen());
  v.send(f1);
  assert.doesNotMatch(v.screen(), /Register project…? +(Enter|R|Project|Open)\b/);
  v.send(f1, enter, "R");
  await settle();
  assert.deepEqual(requests, []);
  assert.doesNotMatch(v.screen(), /Register project  ·/);
  await v.resolve();
  assert(offered(), v.screen());
});

test("a Timeline without projects offers no registration while the working directory is unresolved", async t => {
  const client = services();
  client.projects.projectListJson = async () => ({ projects: [] });
  const requests = [];
  client.projects.projectResolveJson = async ({ directory }) => (requests.push(directory), { registered: false, root: undefined });
  const v = await reconnecting(t, client);
  v.send("3");
  await settle();
  const footer = () => v.screen().slice(v.screen().lastIndexOf("│ ───"));
  assert.match(footer(), /register this directory/);
  // Actions open over the Timeline, so the reconnect reads neither the list nor details.
  v.send(f1);
  await v.reconnect();
  v.send(f1);
  assert.doesNotMatch(footer(), /register/);
  v.send("R");
  await settle();
  assert.deepEqual(requests, []);
  assert.doesNotMatch(v.screen(), /Register project  ·/);
});

test("a reviewed registration is not submitted while the working directory is unresolved", async t => {
  const client = services();
  client.activity.timelineJson = async () => first(event("A"));
  client.projects.projectResolveJson = async () => ({ registered: false, root: undefined });
  const added = [];
  client.projects.projectAddJson = async request => (added.push(request), {});
  const v = await reconnecting(t, client);
  v.send("3");
  await settle();
  v.send(end, ":", ..."Register project", enter);
  await settle();
  v.send(..."TWO", save);
  assert.match(v.screen(), /Review/);
  await v.reconnect();
  v.send(save);
  await settle();
  assert.deepEqual(added, []);
  assert.match(v.screen(), /Reading · try again when it finishes/);
});

test("the Projects view offers no registration while offline", async t => {
  const client = services();
  const requests = [];
  client.projects.projectResolveJson = async ({ directory }) => (requests.push(directory), { registered: false, root: undefined });
  const v = await pane(t, client);
  v.send("p");
  await settle();
  v.send(end);
  await settle();
  v.pane.setOnline(false);
  assert.doesNotMatch(v.screen().slice(v.screen().lastIndexOf("│ ───")), /register|Enter open/i);
  v.send(enter);
  await settle();
  assert.deepEqual(requests, []);
  assert.doesNotMatch(v.screen(), /Register project  ·/);
});

test("a Timeline read that loses the shared counts to a change of working project is not a failure", async t => {
  const client = services();
  client.activity.timelineJson = async () => first(event("A"));
  let shared;
  const v = ui(t, { project }, { client: () => client,
    workspaceAttention: () => shared?.promise ?? workspaceAttention(client, project) });
  v.screen();
  await settle();
  v.send("3");
  await settle();
  shared = Promise.withResolvers();
  v.send("r");
  await settle();
  // The session cancels its count read when the working project changes, then tells the pane of the change.
  shared.reject(new DOMException("This operation was aborted", "AbortError"));
  shared = undefined;
  v.pane.refresh();
  await settle();
  assert.match(v.screen(), /Title A/);
  assert.doesNotMatch(v.screen(), /aborted|could not|Loading…/);
});

test("a command list keeps its entry when the resolution adds entries", async t => {
  const v = await reconnecting(t, services());
  await v.reconnect();
  v.send(":", end);
  assert(isSelected(v.screen(), "Project  one"), v.screen());
  assert.doesNotMatch(v.screen(), /New task|Register project/);
  await v.resolve();
  assert.match(v.screen(), /New task/);
  assert(isSelected(v.screen(), "Project  one"), v.screen());
});

const route = view => ({ ...initialRoute(project), view, query: "plan" });
const more = row => row.target.kind === "more";
const list = (client, view) => browse(client, route(view), undefined, undefined, [project]);

const views = [
  ["Timeline", "activity", "timelineJson", event, 25n, ["3"]],
  ["Decisions", "decisions", "taskDecisionsJson", task, 50n, ["2"]],
  ["Files", "artifacts", "artifactListJson", name => ({ ...file, name }), 50n, ["6"]],
  ["Flows", "flows", "flowListJson", flow, 50n, ["5"]],
  ["Search", "search", "searchQueryJson", hit, 25n, ["/", "a", enter]],
  ["Tasks", "tasks", "taskListJson", task, 50n, ["4"]],
];

for (const [view, service, method, item, limit] of views) test(view + " ends its first page with a selectable Load more row", async t => {
  const client = services();
  const requests = [];
  client[service][method] = async request => {
    requests.push(request);
    return request.cursor ? servedPage([]) : first(item("A"));
  };
  const result = await list(client, view);
  assert.deepEqual(requests.map(r => [r.limit, r.cursor]), [[limit, undefined]]);
  assert.equal(result.rows.at(-1).target.kind, "more");
  if (view === "Decisions") assert.deepEqual(result.counts, { open: 12, answered: 9, all: 24 });
  if (view === "Flows") assert.equal(result.counts.all, 21);
  if (view === "Search") {
    assert.match(result.rows[0].section, /1\+/);
    client.search.searchReadJson = async () => ({ text: "ok" });
    const v = await pane(t, client);
    v.send("/", "p", enter);
    await settle();
    assert.match(v.screen(), /1\+ match/);
  }
  if (view === "Tasks") assert.equal(requests[0].root, true);
});

const pagedViews = [
  ...views,
  ["Needs you", "tasks", "taskListJson", id => task(id, { status: "blocked" }), 10n, []],
];

for (const [view, service, method, item, limit, keys] of pagedViews) test(view + " hides and disables list paging while a record is expanded", async t => {
  const client = services();
  const reads = [];
  client[service][method] = async r => {
    if (r.limit !== limit || (view === "Needs you" && r.attention !== "blocked")) return empty();
    reads.push(r.cursor);
    return r.cursor ? empty() : first(item("A"));
  };
  client.artifacts.artifactShowJson = async () => ({ artifact: file });
  client.search.searchReadJson = async () => ({ text: "ok" });
  client.flows.flowStatusJson = async () => ({ flow: { state: "waiting", openPasses: [], with() { return this; } } });
  const v = await pane(t, client);
  v.send(...keys);
  await settle();
  assert.match(v.screen(), /\] load more/);
  v.send(enter);
  await settle();
  const expanded = v.screen();
  assert.match(expanded, /PgUp\/PgDn scroll/);
  assert.doesNotMatch(expanded, /\] load more/);
  v.send("]");
  await settle();
  assert.deepEqual(reads, [undefined]);
  assert.equal(v.screen(), expanded);
  v.send(back);
  await settle();
  assert.match(v.screen(), /\] load more/);
});

test("a pane too short for details pages the list and offers neither the page keys nor the details toggle", async t => {
  const client = services();
  const items = Array.from({ length: 12 }, (_, i) => task("T-" + String(i + 1).padStart(2, "0")));
  client.tasks.taskListJson = async r => r.root && !r.attention ? servedPage(items) : empty();
  client.tasks.taskShowJson = async r => ({ task: { ...detail, ...items.find(item => item.id === r.task) } });
  for (const width of [60, 80]) {
    const view = await pane(t, client);
    view.tui.terminal.rows = 12;
    view.send("4");
    await settle();
    const lines = () => view.pane.render(width);
    const shown = lines();
    assert.equal(shown.length, 8);
    assert.match(shown.join("\n"), /1\/12/);
    assert(!shown.some(line => /PgUp|PgDn|details/.test(line)), shown.join("\n"));
    view.send(pageDown);
    assert(isSelected(lines().join("\n"), items[10].title), width + "\n" + lines().join("\n"));
    view.send(pageUp);
    assert(isSelected(lines().join("\n"), items[0].title), lines().join("\n"));
    view.send("d");
    assert.equal(view.session.detailsVisible, true);
    view.send(":", ..."hide details");
    assert(!lines().some(line => line.includes("Hide details")), lines().join("\n"));
    view.send(f2);
    view.tui.terminal.rows = 32;
    assert(lines().some(line => line.includes("details")), lines().join("\n"));
    view.send(pageDown);
    assert(isSelected(lines().join("\n"), items[10].title), lines().join("\n"));
  }
});

test("a pending retry belongs only to the original selection and online pane", async t => {
  t.mock.timers.enable({ apis: ["setTimeout"] });
  const client = services();
  const reads = [];
  client.tasks.taskListJson = async r => r.attention === "in_progress_roots" ? servedPage([task("A"), task("B")]) : empty();
  client.tasks.taskShowJson = async r => {
    reads.push(r.task);
    if (reads.length !== 2) throw new DOMException("Timeout", "TimeoutError");
    return { task: { ...detail, id: r.task, desc: "Second detail" } };
  };
  const v = await pane(t, client);
  assert.match(v.screen(), /Timeout/);
  v.send(down);
  await settle();
  assert.match(v.screen(), /Second detail/);
  t.mock.timers.tick(READ_RETRY_MS[0]);
  await settle();
  assert.deepEqual(reads, ["A", "B"]);
  v.pane.refresh();
  await settle();
  assert.match(v.screen(), /Timeout/);
  v.pane.setOnline(false);
  t.mock.timers.tick(READ_RETRY_MS[0]);
  await settle();
  assert.deepEqual(reads, ["A", "B", "B"]);
});

test("PgDn and PgUp move ten list rows with the preview visible", async t => {
  const client = services();
  client.activity.timelineJson = async () => servedPage(Array.from({ length: 25 }, (_, i) => event("T" + i)));
  const v = await pane(t, client);
  v.send("3");
  await settle();
  assert.match(v.screen(), /hide details/);
  v.send(pageDown);
  await settle();
  assert(isSelected(v.screen(), "T10"));
  v.send(pageUp);
  await settle();
  assert(isSelected(v.screen(), "T0"));
});

test("PgDn and PgUp scroll an expanded record and preserve the list selection", async t => {
  const client = services();
  const description = Array.from({ length: 60 }, (_, i) => "Paragraph " + i).join("\n\n");
  const long = timelineEvent("create", { project, taskId: "B", taskTitle: "Title B", description });
  client.activity.timelineJson = async () => servedPage([event("A"), long, event("C")]);
  const v = await pane(t, client);
  v.send("3");
  await settle();
  v.send(down, enter);
  await settle();
  const top = v.screen();
  assert.match(top, /Paragraph 0/);
  v.send(pageDown);
  assert.doesNotMatch(v.screen(), /Paragraph 0/);
  assert.match(v.screen(), /Paragraph /);
  v.send(pageUp);
  assert.equal(v.screen(), top);
  v.send(back);
  await settle();
  assert.match(v.screen(), /2\/3/);
});

test("PgDn and PgUp move ten rows in Actions", async t => {
  const client = services();
  client.tasks.taskListJson = async r => r.limit === 50n ? servedPage([task("A")]) : empty();
  const v = await pane(t, client);
  v.send("4");
  await settle();
  v.send("a");
  assert.match(v.screen(), /Actions\s+·\s+1\/\d{2}/);
  v.send(pageDown);
  assert.match(v.screen(), /Actions\s+·\s+11\//);
  v.send(pageUp);
  assert.match(v.screen(), /Actions\s+·\s+1\//);
});

test("Timeline navigation, footer, key, click and retry keep the loaded context", async t => {
  const client = services();
  const calls = [];
  const rows = Array.from({ length: 25 }, (_, i) => event("T" + i));
  client.activity.timelineJson = async ({ cursor }) => {
    calls.push(cursor);
    if (!cursor) return servedPage(rows, "second");
    if (calls.length === 2) throw new Error("Read failed");
    return cursor === "second" ? servedPage([event("B")], "third") : servedPage([event("C")]);
  };
  const v = await pane(t, client);
  v.send("3");
  await settle();
  v.send(pageDown);
  await settle();
  assert.match(v.screen(), /11\/25\+/);
  v.send(end, down);
  await settle();
  assert.equal(calls.length, 1);
  assert(isSelected(v.screen(), "Load more"));
  assert.match(v.screen(), /25\/25\+/);
  assert.match(v.screen(), /\] load more/);
  v.send(enter);
  assert(isSelected(v.screen(), "Loading…"));
  await settle();
  assert.match(v.screen(), /Read failed/);
  assert(isSelected(v.screen(), "Load more"));
  v.send(home, "]");
  await settle();
  assert.match(v.screen(), /1\/26\+/);
  v.send(end, "\x1b[A");
  await settle();
  const lines = v.screen().split("\n");
  const y = lines.findIndex(line => line.includes("Load more"));
  assert(y >= 0);
  clickCell(v.pane, { x: lines[y].indexOf("Load more"), y, button: "left", width: 106, height: lines.length });
  await settle();
  assert.match(v.screen(), /27\/27(?!\+)/);
  assert.doesNotMatch(v.screen(), /load more/i);
  assert.deepEqual(calls, [undefined, "second", "second", "third"]);
});

test("expanding an event during a list page read loads the full event", async t => {
  const client = services();
  const gate = Promise.withResolvers();
  client.activity.timelineJson = async r => r.cursor ? gate.promise : first(event("A").with({ cursor: "full" }));
  client.tasks.taskReadJson = async () => ({ text: JSON.stringify({ description: "Full event text" }), eof: true });
  const v = await pane(t, client);
  v.send("3");
  await settle();
  v.send("]");
  await settle();
  v.send(enter);
  gate.resolve(servedPage([event("B")]));
  await settle();
  assert.match(v.screen(), /Full event text/);
  v.send(back);
  assert.match(v.screen(), /Title B/);
});

test("a stale third page replays both loaded pages and restores selection", async t => {
  const client = services();
  const cursors = [];
  client.activity.timelineJson = async ({ cursor }) => {
    cursors.push(cursor);
    if (cursors.length === 3) throw new Refusal({ code: "cursor_stale", message: "changed" }, 409);
    return servedPage(Array.from({ length: 25 }, (_, i) => event((cursor ?? "a") + i)), !cursor ? "b" : cursor === "b" ? "c" : undefined);
  };
  const v = await pane(t, client);
  v.send("3");
  await settle();
  v.send("]");
  await settle();
  assert.match(v.screen(), /1\/50\+/);
  v.send("]");
  await settle();
  assert.deepEqual(cursors, [undefined, "b", "c", undefined, "b", "c"]);
  assert.match(v.screen(), /1\/75/);
});

function clickText(v, text, width = 106) {
  const lines = v.pane.render(width);
  const y = lines.findIndex(line => line.includes(text));
  assert(y >= 0, lines.join("\n"));
  clickCell(v.pane, { x: lines[y].indexOf(text), y, width, height: lines.length, button: "left" });
}

for (const [view, key, record, initial, next, previous] of [
  ["Tasks", "4", "A", "current", ["All", "all", "Task Closed"], ["Archived", "archived", "Task Archived"]],
  ["Linked task", "4", "B", "current", ["All", "all", "Task Closed"], ["Archived", "archived", "Task Archived"]],
  ["Decisions", "2", "Q", "open", ["Answered", "answered", "Task R"], ["All", undefined, "Task Q"]],
  ["Flows", "5", "Sail", "active", ["Waiting", "waiting", "Tide"], ["All", undefined, "Tide"]],
]) for (const [input, [label, filter, selected]] of [
  ["click", key === "4" ? previous : next], ["v", next], ["V", previous], ["Actions", next],
]) test(view + " expanded reader switches to " + label + " via " + input, async t => {
  const client = services();
  const reads = [];
  const question = task("Q", { type_: "decision", resolution: "open", options: ["East", "West"] });
  const answer = task("R", { type_: "decision", status: "closed", resolution: "answered" });
  client.tasks.taskShowJson = async r => {
    const item = [question, answer].find(item => item.id === r.task) ?? task(r.task);
    return { task: detail.with({ ...item, desc: "Reading " + r.task }) };
  };
  client.tasks.taskLinksJson = async r => servedPage(r.task === "A" ? [link("B")] : []);
  client.tasks.taskListJson = async r => {
    if (!r.root || r.attention) return empty();
    reads.push([r.project, r.view]);
    if (r.view === "archived") return servedPage([task("Archived", { archived: true })]);
    return servedPage(r.view === "all" ? [task("Closed", { status: "closed" }), task("A")] : [task("A")]);
  };
  client.decisions.taskDecisionsJson = async r => {
    if (r.limit !== 50n) return empty();
    reads.push([r.project, r.state]);
    return servedPage(r.state === "open" ? [question] : r.state === "answered" ? [answer] : [question, answer]);
  };
  if (key === "5") {
    const waiting = flow("Tide");
    const running = { ...flow("Sail"), state: "running" };
    const closed = { ...flow("Dock"), state: "closed" };
    client.flows.flowListJson = async r => {
      if (r.attention) return empty();
      reads.push([r.project, r.state]);
      return servedPage(r.state === "active" ? [waiting, running] : r.state === "waiting" ? [waiting] : [waiting, running, closed]);
    };
    client.flows.flowStatusJson = async r => ({ flow: {
      state: r.task === "Sail" ? "running" : r.task === "Tide" ? "waiting" : "closed",
      checkpoint: "Reading " + r.task, openPasses: [], with() { return this; },
    } });
  }
  const v = await pane(t, client);
  v.send(key);
  await settle();
  if (key === "5") {
    v.send(down);
    await settle();
  }
  v.send(enter);
  if (record === "B") {
    v.send("}", enter);
    await settle();
  }
  assert(v.screen().includes("Reading " + record), v.screen());
  assert.deepEqual(reads, [[project, initial]]);
  if (input === "click") clickText(v, label);
  else if (input === "Actions") v.choose("Segment: " + label);
  else v.send(input);
  await settle();
  assert.deepEqual(reads, [[project, initial], [project, filter]]);
  assert(v.screen().includes("[" + label), v.screen());
  assert(isSelected(v.screen(), selected), v.screen());
  v.send(back);
  await settle();
  if (record === "B") {
    assert.match(v.screen(), /Reading A/);
    assert(isSelected(v.screen(), "Relates to"), v.screen());
  } else assert.match(v.screen(), /\[1 Needs you/);
});

for (const [view, key, first, next] of [
  ["Tasks", "4", "Open", "All"], ["Decisions", "2", "Open", "Answered"], ["Flows", "5", "Active", "Waiting"],
]) test(view + " segment keys, actions and clicks agree with the view bar", async t => {
  const v = await pane(t, services());
  v.send(key);
  await settle();
  const active = label => assert(v.screen().includes("[" + label), v.screen());
  active(first);
  v.send("v");
  await settle();
  active(next);
  v.send("V");
  await settle();
  active(first);
  v.choose("Segment: " + next);
  await settle();
  active(next);
  clickText(v, first);
  await settle();
  active(first);
});

for (const [overlay, keys, expected, leave] of [
  ["form", ["N"], /New task/, f2],
  ["filter sheet", ["f"], /Ctrl\+S apply/, f2],
  ["search", ["/"], /Enter search/, f2],
  ["Actions", ["a"], /Enter choose/, back],
  ["review", ["N", "B", save], /Ctrl\+S confirm/, back],
  ["Keys", ["?"], /Keys/, back],
]) test("the page retry key yields to " + overlay, async t => {
  const client = services();
  const calls = [];
  client.tasks.taskListJson = async r => {
    if (!r.root || r.limit !== 50n) return empty();
    calls.push(r.cursor);
    if (r.cursor) throw new Error("Timeout");
    return first(task("A"));
  };
  const v = await pane(t, client);
  v.send("4");
  await settle();
  v.send("]");
  await settle();
  assert.match(v.screen(), /\] retry/);
  v.send(...keys);
  assert.match(v.screen(), expected);
  assert.doesNotMatch(v.screen(), /\] retry/);
  v.send("]");
  await settle();
  assert.deepEqual(calls, [undefined, "next"]);
  v.send(leave);
  if (overlay === "review" || overlay === "form") return;
  assert.match(v.screen(), /\] retry/);
});

test("the wheel scrolls the review above a decision choice", async t => {
  const client = services();
  const question = task("A", { type_: "decision", resolution: "open", options: ["East ".repeat(150) + "Landing", "West"] });
  client.decisions.taskDecisionsJson = async r => r.limit === 50n ? servedPage([question]) : empty();
  client.tasks.taskShowJson = async () => ({ task: { ...detail, ...question } });
  const v = await pane(t, client);
  v.send("2");
  await settle();
  v.tui.terminal.rows = 18;
  v.send(enter, "1", save);
  const lines = v.pane.render(106);
  const y = lines.findIndex(line => line.includes("Review"));
  assert(y > 0, lines.join("\n"));
  assert.match(v.screen(), /Ctrl\+S confirm/);
  assert.doesNotMatch(v.screen(), /Landing/);
  v.pane.handleMouse({ type: "wheel", wheelDelta: 8, x: 5, y, width: 106, height: lines.length });
  assert.match(v.screen(), /Landing/);
});

test("the page retry key yields to a decision choice", async t => {
  const client = services();
  const question = task("A", { type_: "decision", resolution: "open", options: ["East", "West"] });
  client.decisions.taskDecisionsJson = async r => r.limit === 50n ? servedPage([question]) : empty();
  client.tasks.taskShowJson = async () => ({ task: { ...detail, ...question } });
  client.tasks.taskLinksJson = async r => {
    if (r.cursor) throw new Error("Timeout");
    return first(link("B"));
  };
  const v = await pane(t, client);
  v.send("2");
  await settle();
  v.send(enter, "]");
  await settle();
  assert.match(v.screen(), /\] retry/);
  v.send("1");
  assert.match(v.screen(), /Bksp cancel/);
  assert.doesNotMatch(v.screen(), /\] retry/);
  v.send(back);
  assert.match(v.screen(), /\] retry/);
});

for (const place of ["reader", "Remove a link"]) test("clicking ] retry repeats the failed " + place + " page once", async t => {
  const calls = [];
  const v = await linkedTask(t, async r => {
    if (r.limit === (place === "reader" ? 16n : 50n)) {
      calls.push(r.cursor);
      if (calls.length === 2) throw new Error("Timeout");
    }
    return r.cursor ? { items: [link("C")] } : first(link("B"));
  });
  v.send(place === "reader" ? enter : "u");
  await settle();
  v.send("]");
  await settle();
  assert.deepEqual(calls, [undefined, "next"]);
  clickText(v, "] retry");
  await settle();
  assert.deepEqual(calls, [undefined, "next", "next"]);
  assert.doesNotMatch(v.screen(), /Timeout|\] retry/);
});

for (const place of ["list", "reader", "palette"]) {
  async function openMore(t, read) {
    const client = services();
    client.tasks.taskListJson = async r => {
      const root = r.root && r.limit === 50n;
      const target = place === "reader" ? r.parent : place === "palette" ? r.all : root;
      return target ? read(r) : servedPage(root ? [task("A")] : []);
    };
    client.tasks.taskShowJson = async r => ({ task: { ...detail, id: r.task } });
    const v = await pane(t, client);
    v.send(place === "palette" ? ":" : "4");
    await settle();
    if (place === "reader") v.send(enter, "}", "}");
    else v.send(end);
    assert(isSelected(v.screen(), "Load more"), v.screen());
    v.send(enter);
    await settle();
    return v;
  }

  test(place + " selects the first new key when a stale restart replaces earlier rows", async t => {
    const calls = [];
    const v = await openMore(t, r => {
      calls.push(r.cursor);
      if (calls.length === 2) throw new Refusal({ code: "cursor_stale", message: "changed" }, 409);
      if (r.cursor) return servedPage([task("Last")]);
      return first(task(calls.length === 1 ? "Old" : "First"));
    });
    assert.deepEqual(calls, [undefined, "next", undefined, "next"]);
    assert(isSelected(v.screen(), "Task First"), v.screen());
  });

  test(place + " reads a page that failed again only when asked", async t => {
    t.mock.timers.enable({ apis: ["setTimeout"] });
    const calls = [];
    const v = await openMore(t, r => {
      calls.push(r.cursor);
      if (calls.length === 2) throw new DOMException("Timeout", "TimeoutError");
      return r.cursor ? servedPage([task("New")]) : first(task("Old"));
    });
    assert.match(v.screen(), place === "palette" ? /Could not load more · Timeout/ : /Load more failed · \] retry · Timeout/);
    t.mock.timers.tick(READ_RETRY_MS[0]);
    await settle();
    assert.deepEqual(calls, [undefined, "next"]);
    v.send(enter);
    await settle();
    assert.deepEqual(calls, [undefined, "next", "next"]);
    assert(isSelected(v.screen(), "Task New"), v.screen());
    assert.doesNotMatch(v.screen(), /Timeout/);
  });
}

async function twoSections(t, reader) {
  const client = services();
  const cursors = [];
  const second = async (cursor, item) => {
    if (!cursor) return servedPage([item("B")], "B2");
    cursors.push(cursor);
    if (cursors.length === 1) throw new Error("Second section failed");
    return servedPage([item("C")]);
  };
  const firstSection = cursor => {
    if (!cursor) return servedPage([task("A")], "D2");
    cursors.push(cursor);
    return servedPage([task("D")]);
  };
  if (reader) {
    client.tasks.taskListJson = async r => r.parent ? firstSection(r.cursor) : servedPage(r.limit === 50n ? [task("A")] : []);
    client.tasks.taskLinksJson = async r => second(r.cursor, link);
  } else {
    client.decisions.taskDecisionsJson = async r => r.task ? empty() : firstSection(r.cursor);
    client.tasks.taskListJson = async r => r.attention === "blocked" ? second(r.cursor, task) : empty();
  }
  const v = await pane(t, client);
  v.tui.terminal.rows = 44;
  if (reader) {
    v.send("4");
    await settle();
    v.send(enter);
  }
  const lines = v.pane.render(106);
  const more = lines.flatMap((line, i) => line.includes("Load more") ? [i] : []);
  assert.equal(more.length, 2, lines.join("\n"));
  const [first, secondRow] = more;
  assert.match(lines.slice(4, first).join("\n"), reader ? /Subtasks .*Task A/s : /DECISIONS .*Task A/s);
  assert.match(lines.slice(first + 1, secondRow).join("\n"), reader ? /Links .*B · Relates to.*Task B/s : /BLOCKED .*Task B/s);
  const clickSecond = () => clickCell(v.pane, { x: lines[secondRow].indexOf("Load more"), y: secondRow,
    width: 106, height: lines.length, button: "left" });
  return { v, cursors, clickSecond, client };
}

for (const reader of [false, true]) {
  const where = reader ? "expanded reader" : "Needs you";
  test(where + " continuation_priority_after_section_disappears", async t => {
    const { v, cursors, clickSecond, client } = await twoSections(t, reader);
    clickSecond();
    await settle();
    assert.match(v.screen(), /\] retry · Second section failed/);
    if (reader) client.tasks.taskLinksJson = empty;
    else client.tasks.taskListJson = empty;
    v.pane.refresh();
    await settle();
    assert.doesNotMatch(v.screen(), /\] retry|Second section failed/);
    v.send("]");
    await settle();
    assert.deepEqual(cursors, ["B2", "D2"]);
  });

  for (const repeat of [false, true]) test(where + (repeat ? " releases a refused retry and retries B2 again" : " keeps the B2 error beside retry after refresh fails"), async t => {
    const { v, cursors, clickSecond, client } = await twoSections(t, reader);
    clickSecond();
    await settle();
    const method = reader ? "taskLinksJson" : "taskListJson";
    const read = client.tasks[method];
    client.tasks[method] = async r => {
      if (!reader && r.attention !== "blocked") return read(r);
      throw new Error("Refresh failed");
    };
    v.pane.refresh();
    await settle();
    assert.match(v.screen(), /Refresh failed/);
    if (!repeat) {
      assert.match(v.screen(), /\] retry · Second section failed/);
      return;
    }
    client.tasks[method] = async r => {
      if (r.cursor !== "B2") return read(r);
      cursors.push(r.cursor);
      throw new Refusal({ code: "conflict", message: "Continuation refused" }, 409);
    };
    v.send("]");
    await settle();
    assert.deepEqual(cursors, ["B2", "B2"]);
    assert.match(v.screen(), /\] retry · Continuation refused/);
    client.tasks[method] = read;
    clickText(v, "] retry");
    await settle();
    assert.deepEqual(cursors, ["B2", "B2", "B2"]);
    assert.doesNotMatch(v.screen(), /\] retry/);
  });

  for (const interruption of ["a failed refresh", "recovery from a failed refresh", "going offline during refresh"]) {
    for (const click of [false, true]) test(where + " retries B2 by " + (click ? "click" : "key") + " after " + interruption, async t => {
      const offline = interruption === "going offline during refresh";
      const { v, cursors, clickSecond, client } = await twoSections(t, reader);
      clickSecond();
      await settle();
      assert.match(v.screen(), /\] retry · Second section failed/);
      const method = reader ? "taskLinksJson" : "taskListJson";
      const read = client.tasks[method];
      const gate = Promise.withResolvers();
      let refreshing = false;
      client.tasks[method] = async r => {
        if (!reader && r.attention !== "blocked") return read(r);
        refreshing = true;
        if (offline) return gate.promise;
        throw new Error("Refresh failed");
      };
      v.pane.refresh();
      await settle();
      assert(refreshing);
      if (offline) {
        v.pane.setOnline(false);
        gate.resolve(servedPage([]));
      } else assert.match(v.screen(), /Refresh failed/);
      client.tasks[method] = read;
      if (offline) v.pane.setOnline(true);
      else if (interruption === "recovery from a failed refresh") v.pane.refresh();
      await settle();
      assert.deepEqual(cursors, ["B2"]);
      if (click) clickText(v, "] retry");
      else v.send("]");
      await settle();
      assert.deepEqual(cursors, ["B2", "B2"]);
      assert.doesNotMatch(v.screen(), /\] retry/);
    });
  }

  for (const click of [false, true]) test(where + " retries the clicked section by " + (click ? "click" : "key"), async t => {
    const { v, cursors, clickSecond } = await twoSections(t, reader);
    clickSecond();
    await settle();
    assert.deepEqual(cursors, ["B2"]);
    assert.match(v.screen(), /\] retry · Second section failed/);
    if (click) clickText(v, "] retry");
    else v.send("]");
    await settle();
    assert.deepEqual(cursors, ["B2", "B2"]);
    assert.doesNotMatch(v.screen(), /\] retry/);
    assert.match(v.screen(), reader ? /C · Relates to.*Task C/s : /Task C/);
  });

  for (const pending of [false, true]) test(where + " selection supersedes a " + (pending ? "pending" : "failed") + " page in another section", async t => {
    const { v, cursors, clickSecond } = await twoSections(t, reader);
    clickSecond();
    if (!pending) {
      await settle();
      assert.match(v.screen(), /\] retry/);
    }
    v.send(reader ? "}" : down);
    await settle();
    assert.doesNotMatch(v.screen(), /\] retry/);
    v.send("]");
    await settle();
    assert.deepEqual(cursors, ["B2", "D2"]);
  });
}

for (const interrupted of [false, true]) test("Needs you retains the failed section " +
  (interrupted ? "when a page read is interrupted" : "when asked offline"), async t => {
  const { v, cursors, clickSecond } = await twoSections(t, false);
  if (!interrupted) {
    v.pane.setOnline(false);
    v.screen();
  }
  clickSecond();
  if (interrupted) v.pane.setOnline(false);
  await settle();
  assert.match(v.screen(), /\] retry · Offline/);
  v.pane.setOnline(true);
  await settle();
  assert.match(v.screen(), /\] retry/);
  assert.doesNotMatch(v.screen(), /Offline/);
  v.send("]");
  await settle();
  assert.equal(cursors.at(-1), "B2");
});

test("a failed unfold does not label the root continuation as a retry", async t => {
  const client = services();
  client.tasks.taskListJson = async r => {
    if (r.limit !== 50n) return empty();
    if (r.parent) throw new Error("No branch");
    return r.cursor ? servedPage([task("Last")]) : first(task("A", { hasChildren: true, status: "closed" }));
  };
  const v = await pane(t, client);
  v.send("4");
  await settle();
  v.send(right);
  await settle();
  assert.match(v.screen(), /No branch/);
  assert.doesNotMatch(v.screen(), /\] retry/);
  v.send("]");
  await settle();
  assert.match(v.screen(), /Task Last/);
});

for (const pending of [false, true]) test("folding a branch " + (pending ? "before" : "after") + " a page failure drops its retry even after unfolding", async t => {
  const client = services();
  const calls = [];
  client.tasks.taskListJson = async r => {
    if (r.limit !== 50n) return empty();
    if (r.cursor) {
      calls.push(r.cursor);
      if (r.parent) throw new Error("Branch failed");
      return servedPage([task("Last")]);
    }
    return r.parent ? servedPage([task("Child", { parent: "A" })], "child")
      : servedPage([task("A", { hasChildren: true })], "root");
  };
  const v = await pane(t, client);
  v.send("4");
  await settle();
  clickText(v, "Load more");
  if (!pending) {
    await settle();
    assert.match(v.screen(), /\] retry · Branch failed/);
  }
  v.send(left);
  await settle();
  assert.doesNotMatch(v.screen(), /\] retry/);
  v.send(right);
  assert.doesNotMatch(v.screen(), /\] retry/);
  v.send("]");
  await settle();
  assert.deepEqual(calls, ["child", "root"]);
});

test("Needs you pages all four sections separately with the daemon's own membership", async () => {
  const client = services();
  const calls = [];
  const serve = (kind, item) => async r => {
    calls.push([kind, r.attention ?? r.state, r.root, r.limit, r.interleave]);
    return servedPage([item], r.cursor ? undefined : "next");
  };
  client.decisions.taskDecisionsJson = serve("decisions", task("Q"));
  client.flows.flowListJson = serve("flows", flow("W"));
  client.tasks.taskListJson = r => serve("tasks", r.attention === "blocked" ? task("B", { status: "blocked" }) : task("I"))(r);
  const result = await browse(client, initialRoute(undefined), undefined, undefined, [project]);
  assert.deepEqual(result.rows.map(row => more(row) ? "+" : row.id), ["Q", "+", "B", "+", "W", "+", "I", "+"]);
  assert.deepEqual(calls, [["decisions", "open", undefined, 10n, true], ["tasks", "blocked", undefined, 10n, undefined],
    ["flows", "waiting", undefined, 10n, undefined], ["tasks", "in_progress_roots", true, 10n, undefined]]);
});

for (const scope of [undefined, project]) test("a stale Blocked extension replays In progress and the Needs you counts together in " + (scope ?? "All Projects"), async t => {
  const client = services();
  const other = scope ?? "/two";
  const blocked = id => task(id, { status: "blocked" });
  const moved = task("X", { project: other, status: "in-progress" });
  let stale = false;
  client.projects.projectListJson = async () => ({ projects: scope ? [project] : [project, other] });
  client.projects.projectStatusJson = async () => {
    const summary = blocked => ({ blocked, attention: blocked, waitingFlows: 0n, openDecisions: 0n });
    const counts = summary(stale ? 3n : 2n);
    return projectStatus({ counts, projects: scope ? [{ project, ...counts }] : [
      { project, ...summary(1n) }, { project: other, ...summary(stale ? 2n : 1n) },
    ] });
  };
  client.tasks.taskListJson = async ({ attention, cursor }) => {
    if (attention === "in_progress_roots") return servedPage(stale ? [] : [moved]);
    if (attention !== "blocked") return empty();
    if (!cursor) return first(blocked("A"));
    if (!stale) {
      stale = true;
      throw new Refusal({ code: "cursor_stale", message: "changed" }, 409);
    }
    return servedPage([{ ...blocked("B"), project: other }, { ...moved, status: "blocked" }]);
  };
  const v = ui(t, { project: scope }, { client: () => client });
  v.screen();
  await settle();
  assert.match(v.screen(), /IN PROGRESS[\s\S]*Task X/);
  v.send("]");
  await settle();
  const screen = v.screen();
  assert.match(screen, /Task B/);
  assert.equal(screen.match(/Task X/g)?.length, 1);
  assert.doesNotMatch(screen, /IN PROGRESS/);
  assert.match(screen, /BLOCKED \(3\)/);
  assert.match(screen, /Needs you \(3\)/);
});

test("a stale Tasks page replays the tab count while the old badge read is pending", async t => {
  const client = services();
  const started = Promise.withResolvers();
  const release = Promise.withResolvers();
  let hold = false;
  let stale = false;
  client.projects.projectStatusJson = async () => {
    const counts = { attention: stale ? 2n : 1n, openDecisions: 0n, blocked: 0n, waitingFlows: 0n };
    if (hold && !stale) {
      started.resolve();
      await release.promise;
    }
    return projectStatus({ counts, projects: [{ project, ...counts }] });
  };
  client.tasks.taskListJson = async r => {
    if (r.limit !== 50n) return empty();
    if (!r.cursor) return first(task("A"));
    if (stale) return servedPage([task("B")]);
    await started.promise;
    stale = true;
    throw new Refusal({ code: "cursor_stale", message: "changed" }, 409);
  };
  let pending;
  const v = ui(t, { project }, {
    client: () => client,
    workspaceAttention: () => pending ??= workspaceAttention(client, project).finally(() => { pending = undefined; }),
  });
  v.screen();
  await settle();
  v.send("4");
  await settle();
  assert.match(v.screen(), /Needs you \(1\)/);
  hold = true;
  v.send("]");
  await settle();
  assert(stale);
  release.resolve();
  await settle();
  const screen = v.screen();
  assert.match(screen, /Task B/);
  assert.match(screen, /Needs you \(2\)/);
});

test("Blocked replay skips a new decision", async t => {
  const client = services();
  client.tasks.taskShowJson = async r => ({ task: { ...detail, id: r.task } });
  const blocked = id => task(id, { status: "blocked" });
  let stale = false;
  client.tasks.taskListJson = async ({ attention, cursor }) => {
    if (attention !== "blocked") return empty();
    if (!cursor) return first(blocked("A"));
    if (stale) return servedPage([blocked("B")]);
    stale = true;
    throw new Refusal({ code: "cursor_stale", message: "changed" }, 409);
  };
  client.decisions.taskDecisionsJson = async r => stale && r.limit === 10n ? servedPage([task("Q")]) : empty();
  const v = await pane(t, client);
  v.send(end, enter);
  await settle();
  assert.match(v.screen(), /Task Q/);
  assert(isSelected(v.screen(), "Task B"), v.screen());
});

for (const records of [false, true]) for (const remaining of [1, 0]) {
  for (const returning of [false, true]) test("the unavailable reader closes on " + (returning ? "return" : "retry") +
    " with " + (remaining ? "one failure" : "no failures") + " and " + (records ? "one task" : "no tasks"), async t => {
    const client = services();
    const status = await client.projects.projectStatusJson();
    const missing = ["/two", "/three"].map(project => ({ project, error: { cause: "Missing folder", fix: "Restore the folder" } }));
    client.projects.projectStatusJson = async () => ({ ...status, countsComplete: false, projects: [...status.projects, ...missing] });
    client.tasks.taskListJson = async r => records && r.attention === "blocked" ? servedPage([task("A")]) : empty();
    const v = await pane(t, client);
    v.tui.terminal.rows = 28;
    v.send(tab);
    await settle();
    const screen = () => v.pane.render(80).join("\n");
    assert(isSelected(screen(), "Unavailable projects: 2"), screen());
    v.send(enter);
    assert.match(screen(), /three Missing folder/);
    if (returning) {
      v.send("3");
      await settle();
    }
    missing.length = remaining;
    v.send(returning ? "1" : "r");
    await settle();
    const after = screen();
    if (remaining) assert.match(after, /two could not be read[\s\S]*Missing folder[\s\S]*Restore the folder[\s\S]*r retry/);
    else assert.doesNotMatch(after, /could not be read|Unavailable projects/);
    if (records) assert(isSelected(after, "Task A"), after);
    else if (!remaining) assert.match(after, /Nothing needs you right now/);
    assert.doesNotMatch(after, /PgUp\/PgDn scroll/);
  });
}

test("Decisions paging skips a new unavailable-projects row", async t => {
  const client = services();
  client.tasks.taskShowJson = async r => ({ task: { ...detail, id: r.task } });
  const status = await client.projects.projectStatusJson();
  client.decisions.taskDecisionsJson = async r => r.limit !== 50n ? empty() : r.cursor ? servedPage([task("B")]) : first(task("A"));
  const v = await pane(t, client);
  v.send("\t");
  await settle();
  v.send("2");
  await settle();
  assert.match(v.screen(), /Load more/);
  const missing = ["/two", "/three"].map(project => ({ project, error: { cause: "Missing", fix: "Restore" } }));
  client.projects.projectStatusJson = async () => projectStatus({ counts, projects: [...status.projects, ...missing] });
  v.send(end, enter);
  await settle();
  assert(isSelected(v.screen(), "Task B"), v.screen());
  v.send(home);
  assert(isSelected(v.screen(), "Unavailable projects: 2"), v.screen());
});

test("project branches load independently on expansion and filters reset pages", async t => {
  const client = services();
  const calls = [];
  client.tasks.taskListJson = async r => {
    if (r.limit === 16n || r.attention) return servedPage([]);
    calls.push([r.parent, r.cursor]);
    if (r.parent) return r.cursor ? servedPage([task("D", { parent: r.parent })]) : first(task("C" + r.parent, { parent: r.parent }));
    return servedPage([task("A", { hasChildren: true }), task("B", { hasChildren: true, status: "closed" })]);
  };
  const v = await pane(t, client);
  v.send("4");
  await settle();
  assert.match(v.screen(), /CA/);
  assert.doesNotMatch(v.screen(), /CB/);
  v.send(end, right);
  await settle();
  assert.match(v.screen(), /CB/);
  v.send(end, enter);
  await settle();
  assert(isSelected(v.screen(), "Task D"));
  v.send(home, left);
  assert.doesNotMatch(v.screen(), /CA/);
  v.send("f", save);
  await settle();
  assert.deepEqual(calls, [[undefined, undefined], ["A", undefined], ["B", undefined], ["B", "next"], [undefined, undefined], ["B", undefined]]);
});

const missingProject = project => ({ project, error: { code: "project_unavailable", message: "Missing folder", fix: "Restore the folder" } });

for (const collapsed of [false, true]) test("a page failure marks the project tab beside " + (collapsed ? "a summary" : "a banner"), async t => {
  const client = services();
  const paths = [project, "/two", "/three"];
  client.projects.projectListJson = async () => ({ projects: paths });
  client.projects.projectStatusJson = async () => projectStatus({ counts, projects: paths.map(project => ({ project, ...counts })) });
  let unavailable = paths.slice(0, collapsed ? 2 : 1).map(missingProject);
  client.activity.timelineJson = async () => ({ items: [event("Harbour").with({ project: "/three" })], unavailable });
  const v = await pane(t, client);
  v.send(tab);
  await settle();
  v.send("3");
  await settle();
  assert.match(v.screen(), collapsed ? /Unavailable projects: 2/ : /one could not be read/);
  assert.match(v.pane.render(106)[1], /one \(!\)/);
  unavailable = [];
  v.send("r");
  await settle();
  assert.match(v.pane.render(106)[1], /one \(32\)/);
});

test("the palette names unavailable projects across pages alongside readable matches", async t => {
  const client = services();
  const lost = missingProject("/old/port");
  let recovered = false;
  client.tasks.taskListJson = async r => {
    if (!r.all || r.words !== "dock") return empty();
    if (recovered) return servedPage([task("C", { title: "Recovered dock" })]);
    if (r.cursor) return { items: [task("B", { title: "Dry dock" })], unavailable: [missingProject("/new/port")] };
    return { ...first(task("A", { title: "Dock gate" })), unavailable: [lost, lost] };
  };
  const v = await pane(t, client);
  v.send(":", ..."dock");
  await settle();
  assert(isSelected(v.screen(), "Dock gate"));
  assert.match(v.screen(), /Unavailable projects: 1 · port/);
  v.send(end, enter);
  await settle();
  assert(isSelected(v.screen(), "Dry dock"));
  assert.match(v.screen(), /Unavailable projects: 2 · old\/port, new\/port/);
  assert.match(v.screen(), /3\/3/);
  v.send(home);
  assert(isSelected(v.screen(), "Unavailable projects: 2"));
  v.send(enter);
  await settle();
  for (const name of ["old/port", "new/port", "Missing folder", "Restore the folder", "Press r to retry."]) {
    assert(v.screen().includes(name), v.screen());
  }
  v.send(back);
  assert(isSelected(v.screen(), "Unavailable projects: 2"));
  recovered = true;
  v.send(enter, "r");
  await settle();
  assert(isSelected(v.screen(), "Recovered dock"), v.screen());
  assert.doesNotMatch(v.screen(), /Unavailable projects/);
  v.send("s");
  await settle();
  assert.doesNotMatch(v.screen(), /Unavailable projects/);
});

for (const outcome of ["same", "different", "single", "none"]) {
  test("a palette summary reopened during retry follows the new failures: " + outcome, async t => {
    const client = services();
    const original = [missingProject("/old/port"), missingProject("/new/port")];
    const retry = Promise.withResolvers();
    let calls = 0;
    client.tasks.taskListJson = async r => {
      if (!r.all || r.words !== "dock") return empty();
      return ++calls === 1 ? { ...servedPage([task("A")]), unavailable: original } : retry.promise;
    };
    const v = await pane(t, client);
    v.send(":", ..."dock");
    await settle();
    v.send(home, enter);
    assert.match(v.screen(), /Missing folder/);
    v.send("r");
    await settle();
    assert.equal(calls, 2);
    v.send(enter);
    assert.match(v.screen(), /Missing folder/);
    const changed = { project: "/pier", error: { message: "Read failed", fix: "Retry later" } };
    const unavailable = { same: original, different: [changed, missingProject("/bay")], single: [changed], none: [] }[outcome];
    retry.resolve({ ...servedPage([task("B", { title: "Recovered dock" })]), unavailable });
    await settle();
    const screen = v.screen();
    if (outcome !== "same") assert.doesNotMatch(screen, /old\/port|new\/port/);
    if (unavailable.length > 1) {
      assert.match(screen, outcome === "same" ? /old\/port/ : /Read failed/);
      assert.match(screen, /Press r to retry/);
      v.send(back);
      assert(isSelected(v.screen(), "Unavailable projects: 2"));
    } else {
      assert(isSelected(screen, "Recovered dock"), screen);
      assert.doesNotMatch(screen, /Press r to retry/);
      if (outcome === "single") assert.match(screen, /Read failed/);
      else assert.doesNotMatch(screen, /Unavailable projects/);
    }
    assert.equal(calls, 2);
  });
}

test("palette positions count both readable records without a summary", async t => {
  const client = services();
  client.tasks.taskListJson = async r => r.words ? servedPage([task("A"), task("B")]) : empty();
  const v = await pane(t, client);
  v.send(":", ..."dock");
  await settle();
  v.send(end);
  assert(isSelected(v.screen(), "Task B"));
  assert.match(v.screen(), /2\/2/);
});

test("a page report overrides the overview cause for the same unavailable project", async () => {
  const client = services();
  const lost = missingProject("/lost");
  client.projects.projectStatusJson = async () => projectStatus({ counts, projects: [{ project, ...counts }, lost] });
  client.activity.timelineJson = async () => ({ items: [event("A")], unavailable: [
    { project: lost.project, error: { ...lost.error, message: "Permission denied", fix: "Restore access" } },
  ] });
  const list = await browse(client, { ...initialRoute(undefined), view: "Timeline" }, undefined, undefined, [project, lost.project]);
  assert.equal(list.unavailableProjects, 1);
  assert.deepEqual(list.unreadable, [{ headline: "! lost could not be read", message: "Permission denied", fix: "Restore access" }]);
});

for (const [view, service, method, item, segment] of [
  ["Needs you", "tasks", "taskListJson", task],
  ["Tasks", "tasks", "taskListJson", task],
  ["Decisions", "decisions", "taskDecisionsJson", task],
  ["Timeline", "activity", "timelineJson", event],
  ...["active", "waiting", "running", "paused", "closed", "all"].map(segment => ["Flows", "flows", "flowListJson", flow, segment]),
]) {
  const label = segment ? view + " " + segment : view;
  for (const records of [false, true]) test(label + " reconciles unavailable projects with " + (records ? "a readable row" : "no rows"), async () => {
    const client = services();
    const scope = { ...initialRoute(undefined), view };
    if (segment) scope.flows = segment;
    const order = [project, "/late", "/early"];
    const early = missingProject("/early");
    const late = missingProject("/late");
    let reads = 0;
    let previous;
    async function load(overview, unavailable) {
      client.projects.projectStatusJson = async () => {
        reads++;
        return projectStatus({ counts, projects: [{ project, ...counts }, ...[early, late].map(p =>
          overview.includes(p) ? p : { project: p.project, ...counts })] });
      };
      client[service][method] = async r => {
        if (view === "Needs you" && r.attention !== "blocked") return empty();
        if (r.project && r.project !== project) return empty();
        if (segment) assert.equal(r.state, segment === "all" ? undefined : segment);
        return { items: records ? [item("A")] : [], unavailable };
      };
      const list = await browse(client, scope, { previous }, undefined, order);
      previous = list.pages;
      assert.equal(list.rows.filter(row => row.target.kind !== "unavailable").length, Number(records));
      return list;
    }
    for (const [overview, page] of [[[], [late]], [[late], []], [[late], [late]]]) {
      const list = await load(overview, page);
      assert.equal(list.unavailableProjects, 1);
      assert.deepEqual(list.unreadable, [{ headline: "! late could not be read", message: "Missing folder", fix: "Restore the folder" }]);
      if (view === "Needs you") {
        const { rows } = frame({
          page: { list, route: scope, index: 0, reader: { scroll: 0 }, expanded: false },
          projects: [undefined], attention: {}, decisions: {}, unreadable: new Set(), registered: order,
          online: true, busy: false, message: "", footer: [],
        }, 106, 24);
        assert.doesNotMatch(rows.join("\n"), /Nothing needs you/);
      }
    }
    const both = await load([late], [late, early, early]);
    assert.equal(both.unavailableProjects, 2);
    assert.equal(both.rows[0].title, "Unavailable projects: 2 · early, late");
    const recovered = await load([], []);
    assert.equal(recovered.unavailableProjects, undefined);
    assert.equal(recovered.unreadable, undefined);
    if (view === "Needs you" && !records) assert(recovered.calm);
    assert.equal(reads, 5);
  });
}

for (const view of ["Tasks", "Decisions"]) {
  const key = view.toLowerCase();
  const scope = { ...initialRoute(undefined), view };
  for (const at of ["first", "middle", "continuation", "lookahead"]) test(view + " keeps readable projects on a " + at + " refusal", async () => {
    const client = services();
    const order = at === "first" ? ["/lost", "/last"] : [project, "/lost", "/last"];
    client.projects.projectStatusJson = async () => projectStatus({ counts, projects: order.map(project => ({ project, ...counts })) });
    const calls = [];
    let failing = true;
    client.tasks.taskListJson = client.decisions.taskDecisionsJson = async r => {
      calls.push([r.all, r.project, r.projectOrder, r.cursor, r.limit]);
      if (!failing) return servedPage(order.map(project => task(project, { project })));
      const lost = missingProject("/lost");
      const last = task("Last", { project: "/last" });
      if (at === "lookahead") return r.cursor ? servedPage([last]) : {
        items: Array.from({ length: 50 }, (_, i) => task("A" + i)), unavailable: [lost], nextProject: "/last", nextCursor: "boundary",
      };
      if (at === "continuation") return r.cursor ? { items: [last], unavailable: [lost] } : servedPage([task("A"), task("Kept", { project: "/lost" })], "lost-2", "/lost");
      return { items: at === "first" ? [last] : [task("A"), last], unavailable: [lost] };
    };
    const load = paging => browse(client, scope, paging, undefined, order);
    let list = await load();
    assert.deepEqual(calls, [[true, undefined, [], undefined, 50n]]);
    if (at === "lookahead") assert.equal(list.unavailableProjects, 1);
    if (at === "continuation" || at === "lookahead") {
      assert(more(list.rows.at(-1)));
      list = await load({ previous: list.pages, more: key, reuse: true });
      assert.deepEqual(calls.slice(1), [[true, undefined, [], at === "continuation" ? "lost-2" : "boundary", 50n]]);
    }
    assert.equal(list.rows.at(-1).project, "/last");
    assert.equal(list.rows.length, { first: 1, middle: 2, continuation: 3, lookahead: 51 }[at]);
    assert.equal(list.unavailableProjects, 1);
    assert.equal(list.unreadable[0].headline, "! lost could not be read");
    assert.deepEqual(list.pages[key].unavailable.map(p => p.project), ["/lost"]);
    failing = false;
    const recovered = await load({ previous: list.pages });
    assert.equal(recovered.unavailableProjects, undefined);
    assert(recovered.rows.some(row => row.project === "/lost"));
    for (const error of [new Refusal({ code: "invalid_cursor", message: "Invalid" }, 400), new Error("Disconnected")]) {
      client.tasks.taskListJson = client.decisions.taskDecisionsJson = async () => { throw error; };
      await assert.rejects(load(), e => e === error);
    }
  });
}

for (const [view, key] of [["Tasks", "4"], ["Decisions", "2"], ["Timeline", "3"], ["Flows", "5"]]) {
  test(view + " keeps the readable row beside the project failure and retries at 80x24", async t => {
    const client = services();
    const lost = missingProject("/lost");
    const orderedView = view === "Tasks" || view === "Decisions";
    let failing = true;
    client.projects.projectListJson = async () => ({ projects: [project, lost.project] });
    client.projects.projectStatusJson = async () => projectStatus({ counts, projects: [{ project, ...counts },
      failing && !orderedView ? lost : { project: lost.project, ...counts }] });
    client.tasks.taskListJson = client.decisions.taskDecisionsJson = async r => {
      if (!r.all || r.limit !== 50n) return empty();
      return failing ? { items: [task("A")], unavailable: [lost] }
        : servedPage([task("A"), task("B", { project: lost.project })]);
    };
    client.activity.timelineJson = async r => r.limit === 25n ? servedPage([event("A")]) : empty();
    client.flows.flowListJson = async r => r.limit === 50n ? servedPage([flow("A")]) : empty();
    client.flows.flowStatusJson = async () => ({ flow: { ...flow("A"), rounds: 1n, openPasses: [], with() { return this; } } });
    const v = await pane(t, client);
    v.tui.terminal.rows = 28;
    v.send(tab);
    await settle();
    v.send(key);
    await settle();
    const screen = () => v.pane.render(80).join("\n");
    const before = screen();
    assert.match(before, /lost could not be read[\s\S]*Missing folder[\s\S]*Restore the folder[\s\S]*r retry/);
    assert.match(before, /Unavailable projects: 1/);
    assert(isSelected(before, /\bA\b/), before);
    failing = false;
    v.send("r");
    await settle();
    assert.doesNotMatch(screen(), /could not be read|Unavailable projects|r retry/);
    assert(isSelected(screen(), /\bA\b/), screen());
    if (orderedView) assert.match(screen(), /Task B/);
  });
}

test("stale replay replaces unavailable projects from earlier pages and the abandoned read", async () => {
  const client = services();
  const scope = { ...initialRoute(undefined), view: "Tasks" };
  const order = [project, "/old", "/lost"];
  let reads = 0;
  client.projects.projectStatusJson = async () => {
    reads++;
    return projectStatus({ counts, projects: order.map(path => reads === 2 && path === "/lost" ? missingProject(path) : { project: path, ...counts }) });
  };
  client.tasks.taskListJson = async r => {
    if (r.cursor) throw new Refusal({ code: "cursor_stale", message: "Changed" }, 409);
    return reads === 1 ? { ...first(task("A")), unavailable: [missingProject("/old")], nextProject: "/lost" }
      : servedPage(order.map(project => task(project, { project })));
  };
  const previous = await browse(client, scope, undefined, undefined, order);
  const result = await browse(client, scope, { previous: previous.pages, more: "tasks", reuse: true }, undefined, order);
  assert.equal(result.unavailableProjects, undefined);
  assert.deepEqual(result.rows.map(row => row.project), order);
  assert.equal(previous.unavailableProjects, 1);
});

test("All Projects top-level tasks request sequential registry order with no tabs", async () => {
  const client = services();
  const route = initialRoute(undefined);
  const requests = [];
  client.tasks.taskListJson = async r => {
    requests.push([r.all, r.root, r.projectOrder]);
    return servedPage([]);
  };
  await browse(client, { ...route, view: "Tasks", filters: { ...route.filters, root: true } }, undefined, undefined, [project]);
  assert.deepEqual(requests, [[true, true, []]]);
});

for (const view of ["Tasks", "Decisions"]) test(view + " sends only open tabs in one workspace request per page", async t => {
  const client = services();
  const registered = ["/other", "/empty", project, "/two"];
  client.projects.projectListJson = async () => ({ projects: registered });
  client.projects.projectStatusJson = async () => projectStatus({ counts, projects: registered.map(project => ({ project, ...counts })) });
  const calls = [];
  client.tasks.taskListJson = client.decisions.taskDecisionsJson = async r => {
    if (r.limit !== 50n) return empty();
    calls.push([r.all, r.project, r.projectOrder, r.cursor]);
    return r.cursor ? servedPage([task("B", { project: "/other" })])
      : servedPage([task("A"), task("C", { project: "/two" })], "opaque", "/other");
  };
  const v = await pane(t, client);
  v.send(tab);
  await settle();
  v.send(view === "Tasks" ? "4" : "2");
  await settle();
  assert.deepEqual(calls, [[true, undefined, [project], undefined]]);
  v.send(end, enter);
  await settle();
  assert.deepEqual(calls, [[true, undefined, [project], undefined], [true, undefined, [project], "opaque"]]);
});

test("All Projects Tasks refresh stops at a folded parent when the rest of the page is hidden", async () => {
  const client = services();
  const parent = task("A-T-2", { hasChildren: true, childTotal: 49n });
  const children = Array.from({ length: 49 }, (_, i) => task("A-S-" + (i + 1), { parent: parent.id }));
  const calls = [];
  client.tasks.taskListJson = async r => {
    calls.push([r.all, r.cursor, r.limit, r.view, r.excludeDecisions]);
    return r.cursor ? servedPage([task("A-T-1")]) : servedPage([parent, ...children], "next", project);
  };
  const page = emptyPage({ ...initialRoute(undefined), view: "Tasks" });
  const nav = createNavigation(createWorkbenchSession(), { page, listRead: {} });
  for (const refresh of [false, true]) {
    calls.length = 0;
    page.list = await browse(client, page.route, { previous: page.list.pages, folds: nav.readFolds() }, undefined, [project]);
    nav.foldList(page.list);
    if (!refresh) nav.toggleFold();
    assert.deepEqual(calls, [[true, undefined, 50n, "current", true]]);
    assert.equal(page.list.pages.tasks.loaded, 1);
    assert.equal(page.list.pages.tasks.nextCursor, "next");
    assert.equal(page.list.pages.tasks.nextProject, project);
    assert.deepEqual(page.list.rows.map(row => more(row) ? row.title : row.id), [parent.id, "Load more"]);
    assert.equal(page.list.rows[0].folded, true);
    assert.deepEqual(page.list.rows[1].target, { kind: "more", page: "tasks" });
  }
});

for (const view of ["Tasks", "Decisions"]) test(view + " follows tab order through empty projects with one continuation", async () => {
  const client = services();
  const ordered = ["/two", "/empty", project];
  const calls = [];
  const read = async r => {
    calls.push([r.projectOrder, r.cursor]);
    return servedPage([task("A", { project: "/two" }), task("B")], "next", project);
  };
  client.tasks.taskListJson = client.decisions.taskDecisionsJson = read;
  const prefix = ordered.slice(0, 2);
  const result = await browse(client, { ...initialRoute(undefined), view }, { projectOrder: prefix }, undefined, [...ordered].reverse());
  assert.deepEqual(calls, [[prefix, undefined]]);
  assert.equal(result.pages[view.toLowerCase()].nextProject, project);
  assert.deepEqual(result.rows.map(r => more(r) ? "+" : r.project), ["/two", project, "+"]);
});

test("Timeline sends groups once per page and preserves served rows", async () => {
  const client = services();
  const requests = [];
  client.activity.timelineJson = async r => {
    requests.push([r.groups, r.event, r.cursor]);
    if (r.groups?.length === 0) return empty();
    if (r.cursor) return servedPage([event("Last")]);
    const items = Array.from({ length: 25 }, (_, i) => timelineEvent("created", { project, taskId: "Q" + i, taskType: "decision" }));
    return servedPage(items, "older");
  };
  const load = (groups, paging) => browse(client, { ...route("Timeline"), timeline: { groups } }, paging, undefined, [project]);
  const page = await load(["decisions"]);
  assert.deepEqual(requests, [[["decisions"], undefined, undefined]]);
  assert.equal(page.rows.length, 26);
  const next = await load(["decisions"], { previous: page.pages, more: "timeline", reuse: true });
  assert.equal(next.rows.at(-1).id, "Last");
  assert.equal((await load([])).rows.length, 0);
  await load(undefined);
  assert.deepEqual(requests.slice(1), [[["decisions"], undefined, "older"], [[], undefined, undefined], [undefined, undefined, undefined]]);
});

test("only the task Timeline requests descendant events on every page", async () => {
  const client = services();
  const row = { project, id: "A", target: { kind: "task" } };
  client.flows.flowStatusJson = async () => ({ flow: { state: "running", openPasses: [], with() { return this; } } });
  const requests = [];
  client.activity.timelineJson = async r => {
    requests.push(r);
    if (r.event) return empty();
    if (!r.descendants) return servedPage([event("A")]);
    return r.cursor ? servedPage([event("Grandchild")]) : first(event("Child"));
  };
  const initial = await inspect(client, row, true);
  assert.deepEqual(initial.pages.timeline.items.map(item => item.taskId), ["Child"]);
  const next = await inspect(client, row, true, { previous: initial.pages, more: "timeline" });
  assert.deepEqual(next.pages.timeline.items.map(item => item.taskId), ["Child", "Grandchild"]);
  assert(requests.some(r => r.event));
  assert.deepEqual(requests.filter(r => r.groups).map(r => [r.groups, r.event]), [[["flows"], undefined], [["flows"], undefined]]);
  assert(requests.every(r => r.task === "A" && (r.event || r.groups ? !r.descendants : r.descendants)));
});

test("restore eligibility comes from the archived root metadata", async t => {
  const client = editableClient();
  const archive = { previousStatus: "closed", disposition: "completed" };
  client.tasks.taskShowJson = async r => ({ task: detail.with({ ...task(r.task), archived: true, archive: r.task === "A" ? archive : undefined }) });
  const v = await pane(t, client);
  v.send("4");
  await settle();
  v.send("a");
  assert.match(v.screen(), /R +Restore branch/);
  v.send(back, down);
  await settle();
  v.send("a");
  assert.doesNotMatch(v.screen(), /Restore branch/);
});

test("the reader gets archive provenance and link destinations without secondary reads", async () => {
  const client = services();
  const archive = { previousStatus: "in-progress", disposition: "cancelled", author: { kind: "owner" } };
  const requests = [];
  client.tasks.taskShowJson = async r => {
    requests.push(r.task);
    return { task: { ...detail, archived: true, archive, counts: { links: 2n } } };
  };
  client.tasks.taskLinksJson = async () => {
    requests.push("links");
    return { items: [link("B", "block"), { edge: { source: "C", target: "A", relation: "block" }, peer: task("C") }] };
  };
  client.activity.timelineJson = async r => {
    requests.push(r.event ?? "timeline");
    return empty();
  };
  const read = async () => (await inspect(client, { project, id: "A", target: { kind: "task" } }, true)).sections;
  const sections = await read();
  assert.deepEqual(requests, ["A", "links", "timeline"]);
  assert.equal(sections.find(s => s.fact === "archived").body, "Archived as Cancelled by You. It returns as In progress.");
  assert.deepEqual(sections.filter(s => s.open).map(s => [s.label, s.open.id, s.open.title]),
    [["Blocks", "B", "Task B"], ["Blocked by", "C", "Task C"]]);
  delete archive.author;
  archive.previousStatus = "closed";
  assert.equal((await read()).find(s => s.fact === "archived").body, "Archived as Cancelled. It returns as Closed.");
});

test("a filtered task tree uses the served context flags without reading ancestors", async () => {
  const client = services();
  const calls = [];
  client.tasks.taskShowJson = () => assert.fail("Unexpected detail read");
  client.tasks.taskListJson = async r => {
    calls.push(r.treeContext);
    return servedPage([task("A", { context: true }), task("B", { parent: "A" })]);
  };
  const scope = route("Tasks");
  const result = await browse(client, { ...scope, filters: { ...scope.filters, status: "planned" } }, undefined, undefined, [project]);
  assert.deepEqual(calls, [true]);
  assert.deepEqual(result.rows.map(r => [r.id, r.context]), [["A", true], ["B", false]]);
});

test("an empty task reads only the task and timeline", async () => {
  const client = services();
  const calls = [];
  client.tasks.taskShowJson = async () => {
    calls.push("task");
    return { task: { ...detail, counts: { ...detail.counts, links: 0n, children: 0n, childTotal: 0n, notes: 0n },
      branchCounts: branchCounts(1n, 0n, 0n, 0n) } };
  };
  const read = page => async () => {
    calls.push(page);
    return empty();
  };
  client.decisions.taskDecisionsJson = read("decisions");
  client.artifacts.artifactListJson = read("files");
  client.tasks.taskListJson = read("children");
  client.tasks.taskLinksJson = read("links");
  client.flows.flowStatusJson = read("flow");
  client.activity.timelineJson = read("timeline");
  await inspect(client, { project, id: "A", flow: "absent", target: { kind: "task" } }, false);
  assert.deepEqual(calls, ["task", "timeline"]);
});

for (const more of ["decisions", "files"]) test(more + " continue after counts reach zero and disappear on stale restart", async () => {
  const client = services();
  const row = { project, id: "A", flow: "absent", target: { kind: "task" } };
  const calls = [];
  let restarted = false;
  const serve = (page, item, second) => async ({ cursor }) => {
    calls.push([page, cursor]);
    if (restarted) return empty();
    if (cursor === "stale") throw new Refusal({ code: "cursor_stale", message: "Changed" }, 409);
    if (cursor === "next") return servedPage([second], "stale");
    return first(item);
  };
  client.decisions.taskDecisionsJson = serve("decisions", task("Q"), task("R"));
  client.artifacts.artifactListJson = serve("files", file, { ...file, name: "notes" });
  const { pages } = await inspect(client, row, false);
  client.tasks.taskShowJson = async () => ({ task: { ...detail, branchCounts: branchCounts(1n, 0n, 0n, 0n) } });
  const appended = await inspect(client, row, false, { previous: pages, reuse: true, more });
  assert.equal(appended.pages[more].items.length, 2);
  const result = await inspect(client, row, false, { previous: appended.pages, reuse: true, more, onRestart() { restarted = true; } });
  assert(restarted);
  assert.deepEqual(calls, [["decisions", undefined], ["files", undefined], [more, "next"], [more, "stale"]]);
  assert.equal(result.pages.decisions, undefined);
  assert.equal(result.pages.files, undefined);
});

test("reader sections page subtasks, links, notes, decisions, files, logs, flow events and timeline", async () => {
  const client = services();
  const calls = [];
  const serve = item => async r => {
    calls.push(r.limit);
    return r.cursor ? servedPage([]) : first(item);
  };
  client.tasks.taskShowJson = async () => ({ task: { ...detail, counts: { ...detail.counts, logs: 17n } } });
  client.tasks.taskListJson = serve(task("B"));
  client.tasks.taskLinksJson = serve(link("C"));
  client.tasks.taskHistoryJson = async () => ({ events: [event("A")] });
  client.decisions.taskDecisionsJson = serve(task("Q"));
  client.artifacts.artifactListJson = serve(file);
  client.flows.flowStatusJson = async () => ({ flow: { state: "running", openPasses: [], with() { return this; } } });
  client.activity.timelineJson = r => serve(r.event?.[0] === "note" ? timelineEvent("note", { payload: new EventData_Note("note") })
    : r.event?.[0] === "log" ? timelineEvent("log", { payload: new EventData_Log("entry") }) : event("A"))(r);
  const result = await inspect(client, { project, id: "A", target: { kind: "task" } }, true);
  assert.equal(result.sections.filter(s => s.open?.kind === "more").length, 8);
  assert.deepEqual(calls, Array(8).fill(16n));
  assert(!result.sections.some(s => s.label === "History"));
});

test("file revisions request twenty and expose a reader reference", async () => {
  const client = services();
  let limit;
  client.artifacts.artifactShowJson = async request => {
    limit = request.limit;
    return { artifact: { ...file, versions: [file] }, nextCursor: "older" };
  };
  const result = await inspect(client, { project, target: { kind: "file", file } }, true);
  assert.equal(limit, 20n);
  assert(result.sections.some(section => section.open?.kind === "more"));
});

test("braces cycle reader references and Enter pages the focused section", async t => {
  const client = services();
  client.tasks.taskListJson = async r => r.attention ? servedPage([]) : r.parent ?
    r.cursor ? servedPage([task("C")]) : first(task("B")) : servedPage([task("A")]);
  const v = await pane(t, client);
  v.send("4");
  await settle();
  v.send(enter, "}", "}");
  assert(isSelected(v.screen(), "Load more"));
  v.send(enter);
  await settle();
  assert(isSelected(v.screen(), "Task C"));
  v.send("{");
  assert(isSelected(v.screen(), "Task B"));
});

test("the palette requests current tasks including decisions and opens a decision", async t => {
  const client = services();
  const question = task("Q-1", { title: "Which port?", type_: "decision", resolution: "open" });
  const requests = [];
  client.tasks.taskListJson = async r => {
    if (!r.all) return empty();
    requests.push([r.view, r.excludeDecisions]);
    return servedPage(r.excludeDecisions ? [] : [question]);
  };
  client.tasks.taskShowJson = async () => ({ task: { ...detail, ...question, options: ["West", "East"] } });
  const v = await pane(t, client);
  v.send(":");
  await settle();
  assert.deepEqual(requests, [["current", undefined]]);
  v.send(end);
  assert(isSelected(v.screen(), question.title), v.screen());
  v.send(enter);
  await settle();
  assert.match(v.screen(), /West/);
});

for (const [name, key] of [["palette", ":"], ["move parent", "m"], ["remove link", "u"]]) {
  test(name + " pages choices" + (key === "u" ? "" : " without consuming typed brackets"), async t => {
    const client = services();
    const calls = [];
    const choices = (r, item) => {
      calls.push(r);
      return r.cursor ? servedPage([item("C")]) : first(item("B"));
    };
    let opened = false;
    client.tasks.taskListJson = async r => !opened ? servedPage(r.attention || r.parent ? [] : [task("A")]) : choices(r, task);
    client.tasks.taskLinksJson = async r => opened ? choices(r, link) : { items: [link("B")] };
    const v = await pane(t, client);
    v.send("4");
    await settle();
    opened = true;
    v.send(key);
    await settle();
    assert.deepEqual(calls.map(r => r.limit), [50n]);
    if (key === "m") assert.deepEqual([calls[0].project, calls[0].excludeDecisions], [project, true]);
    if (key !== "u") {
      assert.doesNotMatch(v.screen(), /\] load more/);
      v.send(end);
      assert(isSelected(v.screen(), "Load more"));
      v.send("]");
      await settle();
      assert.deepEqual(calls.slice(1).map(r => [r.words, r.cursor]), [["]", undefined]]);
    }
    v.send(end);
    assert(isSelected(v.screen(), "Load more"));
    v.send(enter);
    await settle();
    assert(isSelected(v.screen(), /\bC\b/));
    assert.doesNotMatch(v.screen(), /Load more/);
    if (key !== "u") {
      v.send("]");
      await settle();
      assert.match(v.screen(), /\]\]/);
      assert.equal(calls.at(-1).words, "]]");
    }
  });
}

for (const [view, service, method, key] of [
  ["Tasks", "tasks", "taskListJson", "tasks"],
  ["Decisions", "decisions", "taskDecisionsJson", "decisions"],
]) {
  test(view + " restarts when the continuation project becomes unreadable", async () => {
    const client = services();
    const route = { ...initialRoute(undefined), view };
    const order = [project, "/two"];
    const calls = [];
    let path = project;
    client[service][method] = async ({ all, cursor }) => {
      calls.push([all, cursor]);
      if (cursor === project + "-next") throw new Refusal({ code: "cursor_stale", message: "Unavailable" }, 409);
      const item = task(cursor ?? "start", { project: path });
      return servedPage([item], cursor ? undefined : path + "-next", cursor ? undefined : path);
    };
    const previous = await browse(client, route, undefined, undefined, order);
    path = "/two";
    calls.length = 0;
    client.projects.projectStatusJson = async () => projectStatus({ counts, projects: [
      { project, error: { cause: "Missing", fix: "Restore" } }, { project: "/two", ...counts },
    ] });
    const next = await browse(client, route, { previous: previous.pages, more: key, reuse: true }, undefined, order);
    assert.deepEqual(calls, [[true, project + "-next"], [true, undefined], [true, "/two-next"]]);
    assert.deepEqual(next.rows.map(row => [row.project, row.id]), [["/two", "start"], ["/two", "/two-next"]]);
  });

  for (const [change, order] of [
    ["removed", ["/two"]], ["added", ["/new", project, "/two"]], ["reordered", ["/two", project]],
  ]) test(view + " replays the loaded and requested pages when a project is " + change, async () => {
    const client = services();
    const route = { ...initialRoute(undefined), view };
    const calls = [];
    let changed = false;
    client[service][method] = async ({ projectOrder, cursor }) => {
      calls.push([projectOrder, cursor]);
      if (cursor === "old") throw new Refusal({ code: "cursor_stale", message: "Order changed" }, 409);
      const path = projectOrder[0];
      const item = task(path + (cursor ?? "start"), { project: path });
      return servedPage([item], !changed ? "old" : cursor ? "third" : "next", path);
    };
    const original = [project, "/two"];
    const previous = await browse(client, route, { projectOrder: original }, undefined, original);
    calls.length = 0;
    changed = true;
    const next = await browse(client, route, { previous: previous.pages, more: key, reuse: true, projectOrder: order }, undefined, order);
    assert.deepEqual(calls, [[order, "old"], [order, undefined], [order, "next"]]);
    assert.deepEqual(next.rows.filter(row => !more(row)).map(row => row.project), [order[0], order[0]]);
    if (view === "Tasks") assert.equal(next.moreProject, order[0]);
  });
}

test("a refused project tab names the registered suffix", async t => {
  const client = services();
  const path = "/x/beacon";
  client.projects.projectListJson = async () => ({ projects: [path, "/y/beacon"] });
  client.projects.projectStatusJson = async () => {
    throw new Refusal({ code: "project_unavailable", message: "Missing", fix: "Restore" }, 409);
  };
  const v = ui(t, { project: path }, { client: () => client });
  v.screen();
  await settle();
  assert.match(v.screen(), /x\/beacon could not be read/);
});

test("Projects reads the registry once per refresh and keeps a pinned project last in registry order", async t => {
  const client = services();
  let reads = 0;
  client.projects.projectListJson = async () => {
    reads++;
    return { projects: ["/alpha", project] };
  };
  const v = await pane(t, client);
  reads = 0;
  v.send("p");
  await settle();
  assert.equal(reads, 1);
  assert.match(v.screen(), /alpha.*\n.*one/);
  v.pane.refresh();
  await settle();
  assert.equal(reads, 2);
});

test("All Projects names the project it goes on in when its held pages are not read again", async () => {
  const client = services();
  const route = { ...initialRoute(undefined), view: "Tasks" };
  let reads = 0;
  client.tasks.taskListJson = async r => {
    reads++;
    return { ...first(task("A")), nextProject: project };
  };
  const previous = await browse(client, route, undefined, undefined, [project, "/two"]);
  const next = await browse(client, route, { previous: previous.pages, reuse: true }, undefined, [project, "/two"]);
  assert.equal(reads, 1);
  assert.equal(next.moreProject, project);
});

test("a boundary cursor continues in the served next project", async () => {
  const client = services();
  const route = { ...initialRoute(undefined), view: "Tasks" };
  const order = [project, "/two"];
  const calls = [];
  client.tasks.taskListJson = async r => {
    calls.push(r.cursor);
    return r.cursor ? servedPage([task("B", { project: "/two" })]) : servedPage(Array.from({ length: 50 }, (_, i) => task(String(i))), "next", "/two");
  };
  const previous = await browse(client, route, undefined, undefined, order);
  assert.equal(previous.moreProject, "/two");
  const next = await browse(client, route, { previous: previous.pages, more: "tasks", reuse: true }, undefined, order);
  assert.deepEqual(calls, [undefined, "next"]);
  assert.equal(next.rows.at(-1).id, "B");
  assert.equal(next.moreProject, undefined);
});

test("a full project followed only by empty projects has no continuation", async () => {
  const client = services();
  const items = Array.from({ length: 50 }, (_, i) => task("T" + i));
  client.tasks.taskListJson = async () => servedPage(items);
  const result = await browse(client, { ...initialRoute(undefined), view: "Tasks" }, undefined, undefined, [project, "/empty"]);
  assert.equal(result.rows.length, 50);
});

test("Files keeps the list's version count beside and below the list and in the reader", async t => {
  const client = services();
  const linked = { ...file, source: "linked", location: "https://example.org/plan", path: "plan" };
  client.artifacts.artifactListJson = async () => ({ items: [{ ...linked, versionCount: 1n }] });
  client.artifacts.artifactShowJson = async () => ({ artifact: { ...linked, versions: [linked] } });
  const v = await pane(t, client);
  v.send("6");
  await settle();
  assert.match(v.screen(), /versions +1 revision\b/);
  v.tui.terminal.rows = 24;
  const rows = v.pane.render(80);
  const heading = rows.findIndex(row => row.includes("── FILE · plan"));
  assert.match(rows[heading + 2], /versions +1 revision\b/);
  v.send(enter);
  assert.match(v.screen(), /Versions +1 revision\b/);
});

test("Files counts loaded stored and linked rows with a plus while more exist", async t => {
  const client = services();
  client.artifacts.artifactListJson = async r => r.cursor ? { items: [{ ...file, name: "chart", source: "linked" }] } : first(file);
  client.artifacts.artifactShowJson = async () => ({ artifact: file });
  const v = await pane(t, client);
  v.send("6");
  await settle();
  const screen = () => v.pane.render(150).join("\n");
  assert.match(screen(), /Stored 1\+.*Linked 0\+/);
  v.send("]");
  await settle();
  assert.match(screen(), /Stored 1 .*Linked 1(?!\+)/);
});

test("Search replay skips changed tokens and matching fields", async t => {
  const client = services();
  let stale = false;
  client.search.searchQueryJson = async ({ cursor }) => {
    if (!cursor) return stale ? first({ ...hit("A"), hit: "new", field: "desc" }) : first(hit("A"));
    if (stale) return { items: [{ ...hit("A"), hit: "title" }, hit("B")] };
    stale = true;
    throw new Refusal({ code: "cursor_stale", message: "changed" }, 409);
  };
  client.search.searchReadJson = async ({ hit }) => ({ text: "Read token " + hit });
  const v = await pane(t, client);
  v.send("/", "a", enter);
  await settle();
  v.send(end, enter);
  await settle();
  assert.match(v.screen(), /2\/2/);
  v.send(home, enter);
  await settle();
  assert.match(v.screen(), /Read token new/);
});

test("Search keeps same-named files distinct by project and owner across refresh", async () => {
  const client = services();
  const chart = { ...hit("A"), source: "stored", artifact: "chart" };
  const items = [hit("A"), chart, { ...chart, taskId: "B" }, { ...chart, project: "/two" }, { ...chart, artifact: "map" }];
  const keys = async revision => {
    client.search.searchQueryJson = async () => ({ items: items.map((item, i) => ({ ...item, hit: revision + i })) });
    const result = await browse(client, { ...route("Search"), project: undefined }, undefined, undefined, [project, "/two"]);
    return result.rows.map(row => row.key);
  };
  const before = await keys("old");
  assert.equal(new Set(before).size, items.length);
  assert.deepEqual(await keys("new"), before);
});

for (const [name, key] of [["Enter", enter], ["]", "]"]]) test("Search skips fifteen duplicate pages and selects the first new hit in display order on " + name, async t => {
  const client = services();
  let reads = 0;
  client.search.searchReadJson = async () => ({ text: "ok" });
  client.search.searchQueryJson = async () => {
    reads++;
    return reads <= 16 ? { items: [hit("A")], nextCursor: String(reads) } :
      { items: [{ ...hit("B"), source: "linked", artifact: "chart" }, hit("C")], nextCursor: "more" };
  };
  const v = await pane(t, client);
  v.send("/", "a", enter);
  await settle();
  v.send("]");
  await settle();
  assert.equal(reads, 16);
  assert.match(v.screen(), /1\/1\+/);
  v.send(end, key);
  await settle();
  assert(isSelected(v.screen(), /\bC\b/));
  assert.match(v.screen(), /2\/3\+/);
});

test("a refresh retains every loaded branch page and the selected task", async t => {
  const client = services();
  const requests = [];
  client.tasks.taskListJson = async r => {
    if (r.limit !== 50n) return servedPage([]);
    if (!r.parent) return servedPage([task("A", { hasChildren: true })]);
    requests.push(r.cursor);
    return r.cursor ? servedPage([task("C")]) : first(task("B"));
  };
  client.tasks.taskShowJson = async r => ({ task: { ...detail, id: r.task, title: r.task } });
  const v = await pane(t, client);
  v.send("4");
  await settle();
  v.send(end, enter);
  await settle();
  v.pane.refresh();
  await settle();
  assert.deepEqual(requests, [undefined, "next", undefined, "next"]);
  assert(isSelected(v.screen(), "Task C"));
});

test("a failed first picker request can be retried without leaving the picker", async t => {
  const client = services();
  let attempts = 0;
  client.tasks.taskListJson = async r => {
    if (r.limit !== 50n) return servedPage([]);
    if (++attempts === 1) throw new Error("Cannot read choices");
    return servedPage([task("B")]);
  };
  const v = await pane(t, client);
  v.send(":");
  await settle();
  assert.match(v.screen(), /Cannot read choices/);
  v.send(end);
  assert(isSelected(v.screen(), "Load more"));
  v.send(enter);
  await settle();
  assert(isSelected(v.screen(), "Task B"));
});

test("unfolding after paging a sibling reuses the folded branch", async t => {
  const client = services();
  const requests = [];
  client.tasks.taskListJson = async r => {
    if (r.limit !== 50n) return servedPage([]);
    if (!r.parent) return servedPage([task("A", { hasChildren: true }), task("B", { hasChildren: true })]);
    requests.push(r.parent);
    if (r.parent === "A") return servedPage([task("child-A", { parent: "A" })]);
    return r.cursor ? servedPage([task("D", { parent: "B" })]) : first(task("C", { parent: "B" }));
  };
  const v = await pane(t, client);
  v.send("4");
  await settle();
  v.send(left, end, enter);
  await settle();
  v.send(home, right);
  await settle();
  assert(isSelected(v.screen(), "Task A"));
  assert.match(v.screen(), /child-A/);
  assert.deepEqual(requests, ["A", "B", "B"]);
});

test("returning to a folded subtree selects its nearest visible ancestor", async t => {
  const client = services();
  client.tasks.taskListJson = async r => {
    if (r.limit !== 50n) return servedPage([]);
    return servedPage(r.parent ? [task("C", { parent: "B" })] : [task("A"), task("B", { hasChildren: true }), task("D")]);
  };
  const v = await pane(t, client);
  v.send("4");
  await settle();
  v.send(down, down, "2");
  await settle();
  v.session.folds.project.set(taskRow(task("B")).key, true);
  v.send("4");
  await settle();
  assert(isSelected(v.screen(), "Task B"));
});

test("reader link paging keeps the position of a focused link and excludes the continuation", async t => {
  const client = services();
  const reads = [];
  client.tasks.taskListJson = async r => {
    if (r.limit !== 50n) return empty();
    reads.push(r.cursor);
    return r.cursor ? empty() : first(task("A"));
  };
  client.tasks.taskLinksJson = async r => r.cursor ? { items: [link("C")] } : first(link("B"));
  const v = await pane(t, client);
  v.send("4");
  await settle();
  v.send(enter, "}");
  assert.match(v.screen(), /1\/1\+/);
  assert.match(v.screen(), /\] load more/);
  v.send("a", end);
  assert.match(v.screen(), /\]\s+Load more\s+Reader/);
  v.send(back);
  v.send("]");
  await settle();
  assert.match(v.screen(), /1\/2/);
  assert(isSelected(v.screen(), "Relates to"));
  assert.doesNotMatch(v.screen(), /load more/i);
  assert.deepEqual(reads, [undefined]);
  v.send(back);
  assert.match(v.screen(), /\] load more/);
});

test("Needs you continues the selected section, then the next section, and retains the rows offline", async t => {
  const client = services();
  const calls = [];
  client.decisions.taskDecisionsJson = async r => {
    if (r.task) return servedPage([]);
    calls.push("decisions");
    return r.cursor ? servedPage([task("Q2")]) : first(task("Q1"));
  };
  client.tasks.taskListJson = async r => {
    if (r.attention !== "blocked") return servedPage([]);
    calls.push("blocked");
    return r.cursor ? servedPage([task("B2", { status: "blocked" })]) : first(task("B1", { status: "blocked" }));
  };
  client.tasks.taskShowJson = async r => ({ task: { ...detail, id: r.task } });
  const v = await pane(t, client);
  assert.match(v.screen(), /DECISIONS \(12\)/);
  assert.match(v.screen(), /BLOCKED \(10\)/);
  v.send("]");
  await settle();
  assert.match(v.screen(), /1\/3\+/);
  assert(isSelected(v.screen(), "Q1"));
  v.pane.setOnline(false);
  v.send("]");
  assert.match(v.screen(), /Offline .*retry/);
  assert.match(v.screen(), /Load more/);
  assert.deepEqual(calls, ["decisions", "blocked", "decisions"]);
  v.pane.setOnline(true);
  await settle();
  v.send("]");
  await settle();
  assert.deepEqual(calls.slice(3), ["decisions", "blocked", "decisions", "blocked"]);
  assert.match(v.screen(), /1\/4/);
  assert(isSelected(v.screen(), "Q1"));
  assert.doesNotMatch(v.screen(), /Load more|Offline/);
});

for (const [name, key] of [["Enter", enter], ["]", "]"]]) test(name + " selects the first added revision and reports its position", async t => {
  const client = services();
  client.artifacts.artifactListJson = async () => ({ items: [{ ...file, versionCount: 21n }] });
  client.artifacts.artifactShowJson = async r => ({
    artifact: { ...file, versions: r.cursor ? [{ ...file, revision: 1n }] :
      Array.from({ length: 20 }, (_, i) => ({ ...file, revision: 21n - BigInt(i) })) },
    nextCursor: r.cursor ? undefined : "older",
  });
  const v = await pane(t, client);
  v.send("6");
  await settle();
  assert.match(v.screen(), /versions +21 revisions/);
  v.send(enter, "}");
  assert.match(v.screen(), /20\/20\+/);
  v.send(key);
  await settle();
  assert.match(v.screen(), /21\/21/);
  assert(isSelected(v.screen(), /\br1\b/));
  v.tui.terminal.rows = 18;
  assert(isSelected(v.screen(), /\br1\b/), v.screen());
});

function numberedPage({ cursor, limit }, item) {
  const start = Number(cursor ?? 0);
  return servedPage(Array.from({ length: Number(limit) }, (_, i) => item("Row-" + (start + i))), String(start + Number(limit)));
}

function firstVisible(v) {
  const screen = listPane(v, 106).join("\n");
  assert.match(screen, /Row-\d+/);
  return screen.match(/Row-\d+/)[0];
}

async function checkWindow(v, size) {
  v.send(end, up);
  await settle();
  const first = firstVisible(v);
  assert(isSelected(v.screen(), "Row-" + (size - 1)));
  v.send("]");
  await settle();
  assert.equal(firstVisible(v), first);
  assert(isSelected(v.screen(), "Row-" + (size - 1)));

  v.send(end);
  await settle();
  assert(isSelected(v.screen(), "Load more"));
  v.send("]");
  await settle();
  assert(isSelected(v.screen(), "Row-" + (2 * size)), v.screen());
  assert(v.screen().includes("Row-" + (2 * size - 1)));
  const last = firstVisible(v);
  v.send("]");
  assert.equal(firstVisible(v), last);
  await settle();
  assert.equal(firstVisible(v), last);
  assert(isSelected(v.screen(), "Row-" + (2 * size)));
  v.send(end);
  assert(isSelected(v.screen(), "Load more"));
  v.send(enter);
  await settle();
  assert(isSelected(v.screen(), "Row-" + (4 * size)));
  assert(v.screen().includes("Row-" + (4 * size - 1)));
}

for (const [view, service, method, item, limit, keys] of pagedViews) test(view + " keeps a record on ] and activates Load more on ] or Enter", async t => {
  const client = services();
  client[service][method] = async r => r.limit === limit && (view !== "Needs you" || r.attention === "blocked")
    ? numberedPage(r, item) : empty();
  client.artifacts.artifactShowJson = async () => ({ artifact: file });
  client.search.searchReadJson = async () => ({ text: "ok" });
  client.flows.flowStatusJson = async () => ({ flow: { state: "waiting", openPasses: [], with() { return this; } } });
  const v = await pane(t, client);
  v.tui.terminal.rows = 18;
  v.send(...keys);
  await settle();
  await checkWindow(v, Number(limit));
});

for (const [view, service, method, item, limit, keys] of views.filter(([name]) => name === "Files" || name === "Timeline")) {
  test(view + " reveals the first added row on ] when the last page needs an extra line", async t => {
    const client = services();
    const last = view === "Files" ? item("Last") : event("Last").with({ recordedAt: new Date().toISOString() });
    client[service][method] = async r => r.cursor ? servedPage([last]) : numberedPage({ limit }, item);
    client.artifacts.artifactShowJson = async () => ({ artifact: file });
    const v = await pane(t, client);
    v.tui.terminal.rows = 23;
    v.send(...keys);
    await settle();
    const screen = () => v.pane.render(view === "Files" ? 80 : 106).join("\n");
    screen();
    v.send(end);
    assert(isSelected(screen(), "Load more"), screen());
    v.send("]");
    await settle();
    const loaded = screen();
    assert(isSelected(loaded, "Last"), loaded);
    assert(loaded.includes("Row-" + (Number(limit) - 1)));
    if (view === "Timeline") assert.match(loaded, /Today/i);
  });
}

for (const more of [true, false]) test("] inserts Search tasks above files and " + (more ? "keeps the first file" : "fills the line vacated by Load more"), async t => {
  const client = services();
  client.search.searchReadJson = async () => ({ text: "ok" });
  client.search.searchQueryJson = async r => r.cursor ? { items: [hit("New")], nextCursor: more ? "next" : undefined }
    : numberedPage(r, id => ({ ...hit(id), source: "stored", artifact: id }));
  const v = await pane(t, client);
  v.tui.terminal.rows = 18;
  v.send("/", "a", enter);
  await settle();
  v.send(end, up);
  const first = firstVisible(v);
  assert(isSelected(v.screen(), /\bRow-24\b/));
  v.send("]");
  await settle();
  assert.match(v.screen(), /26\/26/);
  assert.equal(firstVisible(v), more ? first : "Row-20");
  assert(isSelected(v.screen(), /\bRow-24\b/));
});

for (const [view, count] of [["Tasks", 1], ["Needs you", 1], ["Tasks", 30]]) test(view + " shows the new first row after a live update (initial count " + count + ")", async t => {
  const client = services();
  const items = numberedPage({ limit: count }, task).items;
  client.tasks.taskListJson = async r => (view === "Tasks" ? r.limit === 50n : r.attention === "in_progress_roots")
    ? servedPage([...items]) : empty();
  const v = await pane(t, client);
  if (view === "Tasks") v.send("4");
  await settle();
  assert(isSelected(v.screen(), "Task Row-0"));
  if (view === "Tasks") items.unshift(task("Added"));
  else client.decisions.taskDecisionsJson = async r => r.limit === 10n ? servedPage([task("Added")]) : empty();
  v.pane.refresh();
  await settle();
  assert(v.screen().includes("2/" + (count + 1)));
  const rows = listPane(v, 106).join("\n");
  assert(isSelected(rows, "Task Row-0"), rows);
  assert.match(rows, /Task Added[\s\S]*Task Row-0/);
});

test("Files fills a taller window with whole two-line rows", async t => {
  const client = services();
  const items = numberedPage({ limit: 10n }, name => ({ ...file, name })).items;
  client.artifacts.artifactListJson = async () => ({ items });
  client.artifacts.artifactShowJson = async () => ({ artifact: file });
  const v = await pane(t, client);
  v.tui.terminal.rows = 18;
  v.send("6");
  await settle();
  v.send(end);
  await settle();
  assert.equal(firstVisible(v), "Row-7");
  v.tui.terminal.rows = 23;
  assert(isSelected(v.screen(), /\bRow-9\b/));
  assert.equal(firstVisible(v), "Row-5", v.screen());
});

async function tasksAtEnd(t, client) {
  const v = await pane(t, client);
  v.send("4");
  await settle();
  v.send(end);
  assert(isSelected(v.screen(), "Load more"));
  assert.doesNotMatch(v.screen(), /Row-0\b/);
  return v;
}

for (const [name, key] of [["Enter", enter], ["]", "]"]]) {
  test(name + " followed by Home before the page reply keeps the first task visible", async t => {
    const client = services();
    const { release } = held(client, [numberedPage({ limit: 50n }, task).items, [task("Last")]]);
    const v = await tasksAtEnd(t, client);
    v.send(key);
    await settle();
    assert(isSelected(v.screen(), "Loading…"));
    v.send(home);
    release();
    await settle();
    assert.match(v.screen(), /1\/51/);
    assert(isSelected(v.screen(), "Task Row-0"), v.screen());
  });
}

for (const place of ["Tasks", "Remove a link"]) {
  async function beforeReplay(t, replay) {
    let stale = false;
    function read(r, item) {
      if (!stale && r.cursor) {
        stale = true;
        throw new Refusal({ code: "cursor_stale", message: "changed" }, 409);
      }
      return stale ? replay(r, item) : numberedPage(r, item);
    }
    if (place === "Tasks") {
      const client = services();
      client.tasks.taskListJson = async r => r.limit === 50n ? read(r, task) : empty();
      return tasksAtEnd(t, client);
    }
    const v = await linkedTask(t, async r => read(r, link));
    v.send("u");
    await settle();
    v.send(end);
    assert(isSelected(v.screen(), "Load more"));
    return v;
  }

  test(place + " restores the first visible row and selection when stale replay deletes an earlier row", async t => {
    const v = await beforeReplay(t, (r, item) => numberedPage({ limit: r.limit, cursor: r.cursor ?? "1" }, item));
    v.send(up);
    const first = firstVisible(v);
    assert(isSelected(v.screen(), /\bRow-49\b/));
    v.send("]");
    await settle();
    assert.match(v.screen(), /49\/100\+/);
    assert.equal(firstVisible(v), first);
    assert(isSelected(v.screen(), /\bRow-49\b/));
  });

  test(place + " fills the window when a stale replay shrinks past it", async t => {
    const v = await beforeReplay(t, (_, item) => servedPage(numberedPage({ limit: 15n }, item).items));
    assert.doesNotMatch(v.screen(), /Row-14\b/);
    v.send("]");
    await settle();
    assert.match(v.screen(), /15\/15/);
    assert(isSelected(v.screen(), /\bRow-14\b/), v.screen());
    assert.equal(firstVisible(v), place === "Tasks" ? "Row-0" : "Row-9", v.screen());
  });
}

async function pagedTasks(t, ...keys) {
  const client = services();
  client.tasks.taskListJson = async r => r.limit === 50n ? numberedPage(r, task) : empty();
  const v = await tasksAtEnd(t, client);
  v.send(...keys);
  await settle();
  const first = firstVisible(v);
  v.send("]");
  await settle();
  assert.match(v.screen(), /\/100\+/);
  if (keys.length) assert.equal(firstVisible(v), first);
  else assert(isSelected(v.screen(), "Task Row-50"));
  return { v, client };
}

for (const [name, key] of [["Back", back], ["Tasks", "4"]]) {
  for (const second of [false, true]) test(name + " restores link focus and window on page " + (second ? 2 : 1), async t => {
    let start = "2";
    const v = await linkedTask(t, async r => numberedPage({ limit: r.limit, cursor: r.cursor ?? start }, link));
    v.send(enter);
    if (second) {
      v.send("{", enter);
      await settle();
      assert(isSelected(v.screen(), /\bRow-18\b/));
      v.send("}", "}");
    } else v.send(...Array(8).fill(down), ...Array(8).fill("}"));
    const selected = second ? "Row-20" : "Row-9";
    assert(isSelected(v.screen(), selected));
    const first = firstVisible(v);
    if (!second) assert.equal(first, "Row-8");
    v.send("2");
    await settle();
    start = "0";
    v.send(key);
    await settle();
    assert(isSelected(v.screen(), selected), v.screen());
    assert.equal(firstVisible(v), first);
    assert.match(v.screen(), second ? /21\/32\+/ : /10\/16\+/);
  });

  for (const offline of [false, true]) test(name + " restores the reader after " + (offline ? "reconnecting" : "a failed detail read"), async t => {
    const pending = Promise.withResolvers();
    let attempt = 0;
    const v = await linkedTask(t, async r => {
      attempt++;
      if (attempt === 2) {
        if (offline) await pending.promise;
        else throw new Error("Could not read links");
      }
      return numberedPage({ limit: r.limit, cursor: attempt === 1 ? "2" : "0" }, link);
    });
    v.send(enter, ...Array(8).fill(down), ...Array(8).fill("}"));
    assert(isSelected(v.screen(), /\bRow-9\b/));
    assert.equal(firstVisible(v), "Row-8");
    v.send("2");
    await settle();
    v.send(key);
    await settle();
    assert.equal(attempt, 2);
    if (offline) v.pane.setOnline(false);
    assert.match(v.screen(), offline ? /OFFLINE/ : /Could not read links/);
    if (offline) {
      pending.resolve();
      v.pane.setOnline(true);
    } else v.send("r");
    await settle();
    assert.equal(attempt, 3);
    assert.equal(firstVisible(v), "Row-8");
    assert(isSelected(v.screen(), /\bRow-9\b/), v.screen());
  });
}

test("offline Tasks restores the reader position and focus after returning twice", async t => {
  const v = await linkedTask(t, async r => numberedPage(r, link));
  v.send(enter, "{", enter);
  await settle();
  v.send("}", "}");
  assert(isSelected(v.screen(), /\bRow-18\b/));
  const first = firstVisible(v);
  v.send("2");
  await settle();
  v.pane.setOnline(false);
  v.send("4", "2", "4");
  assertUnloaded(v.screen());
  v.pane.setOnline(true);
  await settle();
  assert(isSelected(v.screen(), /\bRow-18\b/));
  assert.equal(firstVisible(v), first);
  assert.match(v.screen(), /19\/32\+/);
});

test("leaving a returning reader before its detail reply preserves the pending focus", async t => {
  const gate = Promise.withResolvers();
  let returning = false;
  const v = await linkedTask(t, async r => {
    if (returning) await gate.promise;
    return numberedPage(r, link);
  });
  v.send(enter, "}", "}");
  assert(isSelected(v.screen(), /\bRow-1\b/));
  v.send("2");
  await settle();
  returning = true;
  v.send("4");
  await settle();
  v.send("2");
  gate.resolve();
  await settle();
  v.send("4");
  await settle();
  assert(isSelected(v.screen(), /\bRow-1\b/), v.screen());
});

test("stepping after Load more reveals the next link with or without an intervening paint", async t => {
  for (const paint of [true, false]) {
    const v = await linkedTask(t, async r => numberedPage(r, link));
    v.send(enter, "{");
    assert(isSelected(v.screen(), "Load more"));
    v.send(enter);
    await settle();
    if (paint) assert(isSelected(v.screen(), /\bRow-16\b/));
    v.send("}");
    assert.match(v.screen(), /18\/32\+/);
    assert(isSelected(v.screen(), /\bRow-17\b/), v.screen());
  }
});

for (const [name, key, first] of [
  ["Down", down, "Task Row-2"], ["Up", up, "Task Row-1"], ["PgDn", pageDown, "Row-4 · Relates to"], ["PgUp", pageUp, "Row-0 · Relates to"],
  ["Home", home, "/one"], ["End", end, "Task Row-30"],
]) {
  test(name + " after a reader reply overrides pending restoration before paint", async t => {
    const v = await linkedTask(t, async r => numberedPage(r, link));
    v.send(enter, ...Array(7).fill(down));
    const top = () => v.screen().split("\n")[6].slice(1, -1).trim();
    assert.equal(top(), "Row-2 · Relates to");
    v.send("]");
    await settle();
    v.send(key);
    assert.equal(top(), first);
  });
}

test("a refresh shifts only enough to keep a visible link in the reader", async t => {
  let start = "8";
  const v = await linkedTask(t, async r => numberedPage({ limit: r.limit, cursor: start }, link));
  v.send(enter, "}");
  assert(isSelected(v.screen(), /\bRow-8\b/));
  start = "0";
  v.pane.refresh();
  await settle();
  assert(isSelected(v.screen(), /\bRow-8\b/), v.screen());
  const first = firstVisible(v);
  v.send(up);
  assert.notEqual(firstVisible(v), first);
  assert.deepEqual(selectedText(v.screen().split("\n")), [" Row-8 · Relates to"]);
  v.send(up);
  assert.doesNotMatch(v.screen(), /Row-8\b/);
});

test("animation preserves manual scroll until a width change reveals the focused subtask", async t => {
  const client = services();
  client.tasks.taskListJson = async r => r.parent ? servedPage([task("Landing")])
    : r.limit === 50n ? servedPage([task("A", { flowState: "running" })]) : empty();
  client.tasks.taskLinksJson = async r => numberedPage(r, link);
  const clock = fakeClock();
  const v = ui(t, { project }, { client: () => client, animate: true, clock, rows: 24 });
  v.screen();
  await settle();
  v.send("4");
  await settle();
  v.send(enter, "}");
  assert(isSelected(v.screen(), "Landing"));
  v.send("G");
  assert.match(v.screen(), /Row-15/);
  assert.equal(clock.callbacks.length, 1);
  clock.tick();
  const after = v.screen();
  assert.match(after, /Row-15/);
  assert.doesNotMatch(after, /Landing/);
  const resized = v.pane.render(80).join("\n");
  assert(isSelected(resized, "Landing"), resized);
});

test("a height change reveals a link the user scrolled past", async t => {
  const v = await linkedTask(t, async r => numberedPage(r, link));
  v.send(enter, "}");
  assert(isSelected(v.screen(), /\bRow-0\b/));
  v.send(...Array(9).fill(down));
  const first = firstVisible(v);
  assert.doesNotMatch(v.screen(), /Row-0\b/);
  v.pane.refresh();
  await settle();
  assert.equal(firstVisible(v), first);
  assert.doesNotMatch(v.screen(), /Row-0\b/);
  v.tui.terminal.rows += 2;
  assert(isSelected(v.screen(), /\bRow-0\b/), v.screen());
});

test("a taller reader preserves the first link when the focus still fits", async t => {
  const v = await linkedTask(t, async r => numberedPage(r, link));
  v.send(enter, ...Array(10).fill(down), ...Array(10).fill("}"));
  assert(isSelected(v.screen(), /\bRow-9\b/));
  const first = firstVisible(v);
  assert.equal(first, "Row-8");
  v.tui.terminal.rows += 4;
  assert.equal(firstVisible(v), first);
  assert(isSelected(v.screen(), /\bRow-9\b/));
});

for (const [name, key] of [["Enter", enter], ["]", "]"]]) {
  for (const view of ["Tasks", "Remove a link", "reader"]) test(view + " cancels " + name + " activation after moving away and back", async t => {
    const gate = Promise.withResolvers();
    const read = async (r, item) => {
      if (r.cursor) await gate.promise;
      return numberedPage(r, item);
    };
    const client = services();
    client.tasks.taskListJson = async r => r.limit !== 50n ? empty() : view === "Tasks" ? read(r, task) : servedPage([task("A")]);
    client.tasks.taskLinksJson = r => read(r, link);
    const v = await pane(t, client);
    v.send("4");
    await settle();
    if (view === "Remove a link") {
      v.send("u");
      await settle();
    }
    const reader = view === "reader";
    if (reader) v.send(enter, "{");
    else v.send(end);
    assert(isSelected(v.screen(), "Load more"));
    v.send(key, reader ? "{" : up, reader ? "}" : down);
    gate.resolve();
    await settle();
    assert.match(v.screen(), reader ? /\/32\+/ : /\/100\+/);
    assert(isSelected(v.screen(), "Load more"), v.screen());
  });
}

for (const [name, key] of [["Enter", enter], ["]", "]"]]) {
  for (const replay of [false, true]) test(name + " selects a same-named descendant file on " + (replay ? "stale replay" : "append") + " and refresh", async t => {
    const client = services();
    client.tasks.taskListJson = async r => r.limit === 50n ? servedPage([task("A")]) : empty();
    const parent = { ...file, taskId: "A", revision: 1n };
    const child = { ...file, taskId: "B", revision: 2n };
    const items = [parent, ...Array.from({ length: 15 }, (_, i) => ({ ...parent, name: "Other-" + i }))];
    let stale = replay;
    client.artifacts.artifactListJson = async r => {
      if (!r.cursor) return { items, nextCursor: "next" };
      if (stale) {
        stale = false;
        throw new Refusal({ code: "cursor_stale", message: "changed" }, 409);
      }
      return { items: [child] };
    };
    const v = await pane(t, client);
    v.send("4");
    await settle();
    v.send(enter, tab, tab, "{");
    assert(isSelected(v.screen(), "Load more"));
    v.send(key);
    await settle();
    assert.match(v.screen(), /17\/17/);
    assert(isSelected(v.screen(), /plan\s+B\s+stored\s+r2\b/), v.screen());
    items.reverse();
    v.pane.refresh();
    await settle();
    assert.match(v.screen(), /17\/17/);
    assert(isSelected(v.screen(), /plan\s+B\s+stored\s+r2\b/), v.screen());
  });
}

for (const tabName of ["Files", "Log"]) test(tabName + " second-line clicks use the full pane and exclude its margins", async t => {
  const client = services();
  client.tasks.taskListJson = async r => r.limit === 50n ? servedPage([task("A")]) : empty();
  client.tasks.taskShowJson = async () => ({ task: detail.with({ counts: { ...detail.counts, logs: 2n } }) });
  const chart = { ...file, name: "chart", location: "chart-source" };
  client.artifacts.artifactListJson = async () => servedPage([file, chart]);
  client.artifacts.artifactShowJson = async r => {
    assert.equal(r.name, chart.name);
    return { artifact: chart };
  };
  const logs = ["First entry", "Second entry"].map(text => timelineEvent("log", { payload: new EventData_Log(text) }));
  client.activity.timelineJson = async r => r.event?.[0] === "log" ? servedPage(logs) : empty();
  const v = await pane(t, client);
  v.tui.terminal.rows = 38;
  v.send("4");
  await settle();
  v.send(enter, tab, tab);
  if (tabName === "Log") v.send(tab);
  const width = 112;
  const draw = () => v.pane.render(width);
  const before = draw();
  const second = tabName === "Log" ? "Second entry" : "chart-source";
  const y = before.findIndex(line => line.includes(second));
  assert(y > 0);
  const click = x => clickCell(v.pane, { x, y, width, height: before.length, button: "left" });
  for (const x of [1, width - 2]) {
    click(x);
    assert.deepEqual(draw(), before);
  }
  click(100);
  const selected = draw();
  assert(selected[y].includes("▌") && selected[y - 1].includes("▌"), selected.slice(y - 1, y + 1).join("\n"));
  click(width - 3);
  await settle();
  if (tabName === "Log") assert.deepEqual(draw(), selected);
  else assert.match(draw().join("\n"), /Location +chart-source/);
});

test("Log retains the selected event on reorder, picks its neighbour on deletion and loses its tab after a move", async t => {
  const client = services();
  let parent;
  const log = (text, extra) => timelineEvent("log", { payload: new EventData_Log(text), ...extra });
  const entries = [log("First"), log("Second", { artifact: { ...file, name: "chart" } }), log("Third")];
  client.tasks.taskListJson = async r => r.limit === 50n ? servedPage([task("A")]) : empty();
  client.tasks.taskShowJson = async () => ({ task: detail.with({ parent, counts: { ...detail.counts, logs: BigInt(entries.length) } }) });
  client.activity.timelineJson = async r => r.event?.[0] === "log" ? servedPage(entries) : empty();
  const v = await pane(t, client);
  v.send("4");
  await settle();
  v.send(enter, tab, tab, tab, down);
  assert(isSelected(v.screen(), "Second"));
  assert(isSelected(v.screen(), "Pinned file  chart"));
  const selected = v.screen();
  v.send(enter, right);
  clickText(v, "Pinned file");
  assert.equal(v.screen(), selected);
  entries.unshift(log("New"));
  v.pane.refresh();
  await settle();
  assert(isSelected(v.screen(), "Second"));
  assert.match(v.screen(), /3\/4/);
  entries.splice(2, 1);
  v.pane.refresh();
  await settle();
  assert(isSelected(v.screen(), "Third"));
  parent = "B";
  v.pane.refresh();
  await settle();
  assert.match(v.screen(), /\[Work\].*Files \(17\) Timeline/);
  assert.match(v.screen(), /Parent +B/);
});

test("task tabs isolate continuations, failures and replies arriving after a switch", async t => {
  const client = services();
  client.tasks.taskListJson = async r => r.limit === 50n ? servedPage([task("A")]) : empty();
  const calls = [];
  const second = Promise.withResolvers();
  client.artifacts.artifactListJson = async r => {
    assert.equal(r.direct, undefined);
    if (!r.cursor) return first(file);
    calls.push(r.cursor);
    if (calls.length === 1) throw new Error("File page refused");
    return second.promise;
  };
  const v = await pane(t, client);
  v.send("4");
  await settle();
  v.send(enter, "]");
  await settle();
  assert.deepEqual(calls, []);
  assert.doesNotMatch(v.screen(), /Load more|\] load more/);
  v.send(tab, tab, end);
  assert(isSelected(v.screen(), "Load more"));
  v.send(enter);
  await settle();
  assert.match(v.screen(), /File page refused/);
  v.tui.terminal.rows = 12;
  const compact = v.pane.render(24);
  assert.equal(compact.length, 8);
  assert(compact.some(line => line.includes("[Fil]")));
  assert(isSelected(compact.join("\n"), "Load more"));
  v.tui.terminal.rows = 32;
  v.send(tab);
  assert.doesNotMatch(v.screen(), /File page refused|Load more|\] load more/);
  v.send(shiftTab);
  clickText(v, "Load more");
  await settle();
  assert.deepEqual(calls, ["next", "next"]);
  v.send(tab);
  second.resolve(servedPage([{ ...file, name: "second" }]));
  await settle();
  assert.match(v.screen(), /No log entries yet/);
  assert.doesNotMatch(v.screen(), /second|\b2\/2/);
  v.send(shiftTab);
  assert.match(v.screen(), /second/);
});

test("a tall log keeps its visible text on resize, F4, tab return and a click on its pin", async t => {
  const client = services();
  const text = Array.from({ length: 64 }, (_, i) => "Pier " + String(i).padStart(2, "0")).join("\n\n");
  const logs = [timelineEvent("log", { payload: new EventData_Log(text), artifact: file }),
    timelineEvent("log", { payload: new EventData_Log("Last") })];
  client.tasks.taskListJson = async r => r.limit === 50n ? servedPage([task("A")]) : empty();
  client.tasks.taskShowJson = async () => ({ task: detail.with({ counts: { ...detail.counts, logs: 2n } }) });
  client.activity.timelineJson = async r => r.event?.[0] === "log" ? servedPage(logs) : empty();
  const v = await pane(t, client);
  v.tui.terminal.rows = 20;
  const draw = width => v.pane.render(width).join("\n");
  v.send("4");
  await settle();
  v.send(enter, tab, tab, tab, home);
  assert(isSelected(draw(60), "Pier 00"));
  v.send(pageDown);
  const first = width => draw(width).match(/Pier \d+/)[0];
  const marker = first(60);
  assert.notEqual(marker, "Pier 00");
  assert.equal(first(80), marker);
  v.send(f4);
  assert.equal(first(80), marker);
  v.send(f4);
  assert.equal(first(80), marker);
  v.send(tab, shiftTab);
  assert.equal(first(80), marker);
  v.send(end);
  assert(isSelected(draw(80), "Last"));
  clickText(v, "Pinned file", 80);
  assert(isSelected(draw(80), "Pinned file"));
  v.send(down);
  assert(isSelected(draw(80), "Last"));
  v.send(up);
  assert(isSelected(draw(80), "Pier 63"));
  v.send(up);
  assert.doesNotMatch(draw(80), /Pinned file/);
  v.send(home);
  assert(isSelected(draw(80), "Pier 00"));
});

for (const [action, key, wheelDelta, expected] of [
  ["Enter", enter, 1, "alpha"], ["Right", right, 1, "alpha"], ["click", undefined, 1, "alpha"], ["Enter", enter, 3, "beta"],
]) {
  test(action + " opens " + expected + " from its only visible metadata line", async t => {
    const client = services();
    const files = ["alpha", "beta"].map(name => ({ ...file, name, taskId: "A", location: name + ".txt" }));
    const opened = [];
    client.tasks.taskListJson = async r => r.limit === 50n ? servedPage([task("A")]) : empty();
    client.artifacts.artifactListJson = async r => {
      if (r.cursor) throw new Error("Page refused");
      return servedPage(files, "next");
    };
    client.artifacts.artifactShowJson = async r => {
      opened.push(r.name);
      return { artifact: files.find(item => item.name === r.name) };
    };
    const v = await pane(t, client);
    v.tui.terminal.rows = 12;
    v.send("4");
    await settle();
    v.send(enter, tab, tab, "]");
    await settle();
    const lines = v.pane.render(80);
    const y = lines.findIndex(line => line.includes("alpha"));
    assert(y >= 0);
    assert.match(lines.join("\n"), /Page refused/);
    v.pane.handleMouse({ type: "wheel", x: 5, y, width: 80, height: lines.length, wheelDelta });
    const clipped = v.pane.render(80).join("\n");
    assert(isSelected(clipped, expected + ".txt"), clipped);
    assert.match(clipped, /Enter open/);
    if (key) v.send(key);
    else clickText(v, "alpha.txt", 80);
    await settle();
    assert.deepEqual(opened, [expected]);
  });
}

test("Files restores a visible selection after a hidden resize or refresh and follows manual scrolling", async t => {
  const client = services();
  const files = Array.from({ length: 16 }, (_, i) => ({ ...file, name: "F" + i + ".md", taskId: "A" }));
  let reads = 0;
  client.tasks.taskListJson = async r => r.limit === 50n ? servedPage([task("A")]) : empty();
  client.artifacts.artifactListJson = async () => {
    reads++;
    return servedPage(files.slice(), "next");
  };
  const v = await pane(t, client);
  const draw = width => v.pane.render(width).join("\n");
  v.tui.terminal.rows = 40;
  v.send("4");
  await settle();
  v.send(enter, tab, tab, down, down, down, down);
  assert(isSelected(draw(140), "F4.md"));
  v.send(tab);
  v.tui.terminal.rows = 12;
  assert.match(draw(24), /\[Log\]/);
  v.send(shiftTab);
  assert(isSelected(draw(24), "F4.md"));
  v.send(tab);
  files.push(...files.splice(4, 1));
  v.pane.refresh();
  await settle();
  v.send(shiftTab);
  assert(isSelected(draw(24), "F4.md"));
  assert.match(draw(24), /16\/16\+/);
  v.tui.terminal.rows = 20;
  v.send(home);
  const lines = v.pane.render(80);
  const y = lines.findIndex(line => line.includes("F0.md"));
  assert(y >= 0);
  v.pane.handleMouse({ type: "wheel", x: 5, y, width: 80, height: lines.length, wheelDelta: 2 });
  assert(isSelected(draw(80), "F1.md"));
  v.send(pageDown);
  const after = draw(80);
  assert(isSelected(after, after.match(/F\d+\.md/)[0]));
  v.send(end);
  assert(isSelected(draw(80), "Load more"));
  v.send(pageUp);
  const before = draw(80);
  assert(isSelected(before, before.match(/F\d+\.md/g).at(-1)));
  assert.equal(reads, 2);
});

for (const key of [tab, shiftTab]) test("a pending task detail keeps its project on " + keyLabel(key === tab ? "tab" : "prevTab"), async t => {
  const client = services();
  const pending = Promise.withResolvers();
  client.tasks.taskListJson = async r => r.limit === 50n ? servedPage([task("A")]) : empty();
  client.tasks.taskShowJson = () => pending.promise;
  const v = await pane(t, client);
  v.send("4");
  await settle();
  v.send(enter);
  assert.match(v.screen(), /Loading…/);
  assert.doesNotMatch(v.screen(), /Tab project/);
  v.send("a");
  assert.doesNotMatch(v.pane.render(180).join("\n"), /Next project|Previous project/);
  v.send(back, key);
  await settle();
  assert.match(v.screen(), /\[one/);
  pending.resolve({ task: detail });
  await settle();
  assert.match(v.screen(), /\[Work\]/);
  v.send(key);
  assert.match(v.screen(), key === tab ? /\[Decisions/ : /\[Timeline/);
});

for (const stale of [false, true]) test("losing Log ignores the selection of a pending page" + (stale ? " during replay" : ""), async t => {
  const client = services();
  const pending = Promise.withResolvers();
  let parent;
  client.tasks.taskListJson = async r => r.limit === 50n ? servedPage([task("A")]) : empty();
  client.tasks.taskLinksJson = async () => servedPage([link("Blue"), link("Red")]);
  client.tasks.taskShowJson = async () => {
    if (!stale && parent) await pending.promise;
    return { task: detail.with({ parent, counts: { ...detail.counts, logs: parent ? 0n : 2n } }) };
  };
  client.activity.timelineJson = async r => {
    if (r.event?.[0] !== "log") return empty();
    if (!r.cursor) return first(timelineEvent("log", { payload: new EventData_Log("Log entry") }));
    await pending.promise;
    throw new Refusal({ code: "cursor_stale", message: "changed" }, 409);
  };
  const v = await pane(t, client);
  v.send("4");
  await settle();
  v.send(enter);
  assert.doesNotMatch(v.screen(), /▌/);
  v.send(tab, tab, tab, end);
  assert(isSelected(v.screen(), "Load more"));
  if (!stale) parent = "Pier";
  v.send(enter);
  await settle();
  assert.match(v.screen(), /Loading…/);
  parent = "Pier";
  pending.resolve();
  await settle();
  assert.match(v.screen(), /\[Work\].*Parent +Pier/s);
  assert.doesNotMatch(v.screen(), /▌/);
});

async function projectFiles(t) {
  const client = services();
  client.tasks.taskListJson = async r => r.limit === 50n ? servedPage([task("A")]) : empty();
  client.artifacts.artifactListJson = async r => r.task ? { items: [{ ...file, name: "Task file" }] }
    : numberedPage(r, name => ({ ...file, name }));
  client.artifacts.artifactShowJson = async r => ({ artifact: { ...file, name: r.name, location: "Location of " + r.name } });
  const v = await pane(t, client);
  v.send("6");
  await settle();
  v.send(end, enter);
  await settle();
  assert(isSelected(v.screen(), /\bRow-50\b/));
  return v;
}

test("offline Files replays both pages after repeated switches and Back", async t => {
  const v = await projectFiles(t);
  const first = firstVisible(v);
  v.send("4");
  await settle();
  v.pane.setOnline(false);
  v.send("6");
  assertUnloaded(v.screen());
  v.send("4");
  assertUnloaded(v.screen());
  v.send("6", "2", back);
  assertUnloaded(v.screen());
  v.pane.setOnline(true);
  await settle();
  assert(isSelected(v.screen(), /\bRow-50\b/));
  assert.equal(firstVisible(v), first);
  assert.match(v.screen(), /51\/100\+/);
});

for (const entry of ["6", "Project files"]) for (const expanded of [false, true]) {
  test(entry + " restores the loaded project Files " + (expanded ? "reader" : "list"), async t => {
    const v = await projectFiles(t);
    if (expanded) v.send(enter);
    const before = v.screen();
    v.send("4");
    await settle();
    if (entry === "6") v.send("6");
    else v.choose(entry);
    await settle();
    assert.match(v.screen(), /51\/100\+/);
    assert.equal(v.screen(), before);
  });
}

for (const direct of [false, true]) test("Task files leave the project Files place intact " + (direct ? "on 6" : "across views"), async t => {
  const v = await projectFiles(t);
  v.send("4");
  await settle();
  v.send(enter);
  v.choose("Task files");
  await settle();
  assert(isSelected(v.screen(), "Task file"), v.screen());
  if (!direct) {
    v.send("2");
    await settle();
  }
  v.send("6");
  await settle();
  assert(isSelected(v.screen(), /\bRow-50\b/), v.screen());
});

test("Task files from All Projects keep its numbered views and Back restores the list", async t => {
  const v = await projectFiles(t);
  v.send("3");
  await settle();
  v.send(tab);
  await settle();
  v.send("4");
  await settle();
  v.send(enter);
  v.choose("Task files");
  await settle();
  const before = v.screen();
  assert(isSelected(before, "Task file"), before);
  v.send("6");
  await settle();
  assert.match(v.screen(), /\[6 All projects\]/);
  v.send(back);
  await settle();
  assert.equal(v.screen(), before);
});

test("All Projects offers no Project files action on an ownerless Load more row", async t => {
  const client = services();
  client.activity.timelineJson = async () => first(event("A"));
  const v = await pane(t, client);
  v.send(tab);
  await settle();
  v.send("3");
  await settle();
  v.send(end);
  assert(isSelected(v.screen(), "Load more"));
  v.send("a");
  assert.doesNotMatch(v.screen(), /Project files/);
});

test("Project files from All Projects leave the numbered project Files place intact", async t => {
  const v = await projectFiles(t);
  v.send("3");
  await settle();
  v.send(tab);
  await settle();
  v.send("4");
  await settle();
  v.choose("Project files");
  await settle();
  assert(isSelected(v.screen(), /\bRow-0\b/), v.screen());
  v.send(":", ..."All projects", enter);
  await settle();
  assert.match(v.screen(), /\[6 All projects\]/);
  v.send(back);
  await settle();
  assert(isSelected(v.screen(), /\bRow-0\b/), v.screen());
  v.send("3");
  await settle();
  v.send(tab);
  await settle();
  v.send("6");
  await settle();
  assert(isSelected(v.screen(), /\bRow-50\b/), v.screen());
});

const shortPanes = [[24, 8], [40, 8], [80, 8], [80, 10], [80, 11]];

async function shortTimeline(t, height) {
  const client = services();
  const error = { cause: "Missing folder", fix: "Restore the folder" };
  const calls = [];
  client.activity.timelineJson = async r => {
    calls.push(r.cursor);
    if (r.cursor && calls.length === 2) throw new Error("Timeout");
    return r.cursor ? servedPage([event("Third")]) : { items: [event("First"), event("Second")],
      unavailable: [{ project: "/lost", error }], nextCursor: "next" };
  };
  const v = await pane(t, client);
  v.send(tab);
  await settle();
  v.send("3");
  await settle();
  v.tui.terminal.rows = height + 4;
  return { v, calls };
}

test("content_hint_padding_and_overlay_dispatch", async t => {
  const height = 8, width = 80;
  const { v, calls } = await shortTimeline(t, height);
  const hint = "r retry";
  const lines = v.pane.render(width);
  const y = lines.findIndex(line => line.includes(hint));
  assert(y > 0, lines.join("\n"));
  const x = lines[y].indexOf(hint);
  const click = async column => {
    v.pane.render(width);
    clickCell(v.pane, { x: column, y, width, height, button: "left" });
    await settle();
  };
  await click(x - 1);
  await click(x + hint.length);
  assert.deepEqual(calls, [undefined, undefined, undefined]);
  v.send("a");
  await click(x);
  const overlay = v.pane.render(width).join("\n");
  assert.match(overlay, /Actions/);
  assert.equal(calls.length, 3);
  v.send(back);
  await click(x);
  assert.equal(calls.length, 4);
});

for (const [height, hint] of [[8, "r retry"], [9, "r retry"], [24, "r retry"], [24, "r refresh"]]) {
  test("clicking the " + hint + " notice at 80x" + height + " reads exactly once", async t => {
    const { v, calls } = await shortTimeline(t, height);
    if (hint === "r refresh") {
      v.send(down);
      await settle();
      v.pane.refresh();
      await settle();
    }
    const lines = v.pane.render(80);
    const y = lines.findIndex(line => line.includes(hint));
    assert(y > 0 && y < height - 2, lines.join("\n"));
    const x = lines[y].indexOf(hint);
    const click = column => {
      v.pane.render(80);
      clickCell(v.pane, { x: column, y, width: 80, height, button: "left" });
    };
    click(x - 2);
    click(x + hint.length + 1);
    await settle();
    assert.equal(calls.length, 1);
    click(x);
    await settle();
    assert.deepEqual(calls, [undefined, undefined]);
  });
}

for (const [width, height] of shortPanes) {
  const size = width + "x" + height;
  test("Timeline keeps the day and event with new activity and an unreadable project at " + size, async t => {
    const { v, calls } = await shortTimeline(t, height);
    v.send(down);
    await settle();
    v.pane.refresh();
    await settle();
    const lines = v.pane.render(width);
    const screen = lines.join("\n");
    assert.match(screen, /2\/2\+/);
    assert.match(screen, /Undated/);
    assert(isSelected(screen, width === 24 ? "You" : "Second"), screen);
    assert.match(screen, /New activity/);
    assert.match(screen, /Unavailable|Unreadable|!/);
    const y = lines.findIndex(line => line.includes("New activity"));
    const x = lines[y].indexOf("r", lines[y].indexOf("New activity"));
    assert(x > 0, lines[y]);
    clickCell(v.pane, { x, y, width, height, button: "left" });
    await settle();
    assert.deepEqual(calls, [undefined, undefined]);
  });

  test("Timeline shows a failed page and retries its cursor beside an unreadable project at " + size, async t => {
    const { v, calls } = await shortTimeline(t, height);
    const screen = () => v.pane.render(width).join("\n");
    const before = screen();
    v.send("]");
    await settle();
    const failed = screen();
    assert.match(failed, /(?:Load more|Page) failed · \]/);
    assert.match(failed, /1\/2\+/);
    assert.match(failed, /Undated/);
    const marker = before.split("\n").find(line => line.includes("▌"));
    assert(marker, before);
    assert.equal(failed.split("\n").find(line => line.includes("▌")), marker);
    assert.match(failed, /Unavailable|Unreadable|!/);
    assert.match(failed, /\br\b/);
    v.send("]");
    await settle();
    assert.deepEqual(calls, [undefined, "next", "next"]);
    assert.match(screen(), /1\/3/);
    assert.doesNotMatch(screen(), /failed/);
  });
}

for (const offline of [false, true]) test("a failed page keeps both retry keys with new activity at 24x8 " + (offline ? "offline" : "online"), async t => {
  const { v } = await shortTimeline(t, 8);
  v.send(down);
  await settle();
  v.pane.refresh();
  await settle();
  if (offline) v.pane.setOnline(false);
  v.send("]");
  await settle();
  const lines = v.pane.render(24);
  assert.match(lines.join("\n"), /Page failed · \].*!.*\br\b/);
});

test("the calm line leaves the In progress heading and selection above stacked details", async t => {
  const client = services();
  let items = [task("A", { status: "in-progress" })];
  client.tasks.taskListJson = async r => r.attention === "in_progress_roots" ? servedPage(items) : empty();
  const v = await pane(t, client);
  function checkQueue() {
    for (const details of [true, false]) {
      v.session.detailsVisible = details;
      for (const [width, height] of [...shortPanes, [80, 9]]) {
        v.tui.terminal.rows = height + 4;
        const screen = v.pane.render(width).join("\n");
        assert.match(screen, /Nothing needs/);
        assert.equal(screen.includes("IN PROGRESS"), items.length > 0, screen);
        if (items.length) assert(isSelected(screen, /\bA\b/), screen);
      }
    }
  }
  checkQueue();
  items = [];
  v.pane.refresh();
  await settle();
  checkQueue();
});

test("a project banner drops a long fix before dropping the cause or the selected event", async t => {
  const client = services();
  const error = { cause: "Missing folder", fix: "Restore the folder ".repeat(30) };
  client.activity.timelineJson = async () => ({ items: [event("A")], unavailable: [{ project: "/lost", error }] });
  const v = await pane(t, client);
  v.send(tab);
  await settle();
  v.send("3");
  await settle();
  v.tui.terminal.rows = 22;
  const screen = v.pane.render(80).join("\n");
  assert.match(screen, /! lost could not be read[\s\S]*Missing folder[\s\S]*r retry/);
  assert(isSelected(screen, "Title A"), screen);
});

const bannerSizes = [[24, 8], [24, 9], [40, 9], [80, 9], [80, 10], [40, 11], [80, 11], [40, 13], [80, 13]];
for (const [width, height] of bannerSizes) test("Timeline keeps the event, day and retry hint at " + width + "x" + height, async t => {
  const client = services();
  const error = { cause: "Missing " + "folder ".repeat(25), fix: "Restore " + "folder ".repeat(25) };
  client.activity.timelineJson = async r => ({ ...numberedPage(r, event), unavailable: [{ project: "/lost", error }] });
  const v = await pane(t, client);
  v.tui.terminal.rows = height + 4;
  v.send(tab);
  await settle();
  v.send("3");
  await settle();
  for (const count of [25, 50]) {
    if (count === 50) {
      v.send("]");
      await settle();
    }
    const screen = v.pane.render(width).join("\n");
    assert(screen.includes("1/" + count + "+"), screen);
    assert(isSelected(screen, width === 24 ? "You" : "Row-0"), screen);
    assert.match(screen, /Undated/);
    assert.equal(screen.match(/r retry/g)?.length ?? 0, 1, screen);
    assert.match(screen, width === 24 ? /Unreadable/ : /Unavailable projects: 1/);
    if (height === 11 || height === 8) {
      assert.doesNotMatch(screen, /could not be read/);
    } else if (width !== 24) {
      assert.match(screen, /! lost could not be read: Missing/);
    }
  }
});

for (const [name, refresh] of [["r", v => v.send("r")], ["live refresh", v => v.pane.refresh()]]) {
  test(name + " reveals the selection after ] when tasks shrink and reorder", async t => {
    const { v, client } = await pagedTasks(t, up);
    assert(isSelected(v.screen(), "Task Row-49"));
    client.tasks.taskListJson = async r => r.limit === 50n ? servedPage([task("Row-49"), ...numberedPage({ limit: 14n }, task).items]) : empty();
    refresh(v);
    await settle();
    assert.match(v.screen(), /1\/15/);
    assert(isSelected(v.screen(), "Task Row-49"), v.screen());
  });
}

test("a filter change after ] shows the first matching task", async t => {
  const { v, client } = await pagedTasks(t);
  client.tasks.taskListJson = async r => r.treeContext && !r.cursor ? numberedPage(r, id => task("Match-" + id)) : empty();
  v.send("f", right, save);
  await settle();
  assert.match(v.screen(), /1\/50\+/);
  assert(isSelected(v.screen(), "Task Match-Row-0"), v.screen());
});

test("returning from Keys after ] keeps the first added task visible", async t => {
  const { v } = await pagedTasks(t);
  v.send("?");
  assert.match(v.screen(), /Keys/);
  v.send(back);
  assert(isSelected(v.screen(), "Task Row-50"), v.screen());
});

test("a shorter terminal after ] keeps the selected task visible", async t => {
  const { v } = await pagedTasks(t, up);
  assert(isSelected(v.screen(), "Task Row-49"));
  v.tui.terminal.rows = 18;
  assert(isSelected(v.screen(), "Task Row-49"), v.screen());
});

test("a page reply after a terminal resize keeps the selected task visible", async t => {
  const client = services();
  const { release } = held(client, [numberedPage({ limit: 50n }, task).items, [task("Last")]]);
  const v = await tasksAtEnd(t, client);
  v.send(up);
  await settle();
  assert(isSelected(v.screen(), "Task Row-49"));
  v.send("]");
  await settle();
  v.tui.terminal.rows = 18;
  release();
  await settle();
  assert.match(v.screen(), /50\/51/);
  assert(isSelected(v.screen(), "Task Row-49"), v.screen());
});

for (const [name, key] of [["view", "3"], ["project tab", tab]]) {
  test("returning from another " + name + " after ] keeps the first added task visible", async t => {
    const { v } = await pagedTasks(t);
    v.send(key);
    await settle();
    assert.doesNotMatch(v.screen(), /\/100\+/);
    v.send(back);
    await settle();
    assert.match(v.screen(), /51\/100\+/);
    assert(isSelected(v.screen(), "Task Row-50"), v.screen());
  });
}

for (const added of [1, 50]) test("] scrolls only as needed when a branch grows by " + added + " above the selection", async t => {
  const client = services();
  const cursors = [];
  client.tasks.taskListJson = async r => {
    if (r.limit !== 50n) return empty();
    if (!r.parent) return servedPage([task("Row-0", { hasChildren: true }), task("Row-1")]);
    if (r.cursor) cursors.push(r.cursor);
    return r.cursor ? numberedPage({ cursor: r.cursor, limit: added }, task) : servedPage([task("Row-2")], "3");
  };
  const v = await pane(t, client);
  v.send("4");
  await settle();
  v.send(end);
  await settle();
  assert.equal(firstVisible(v), "Row-0");
  assert(isSelected(v.screen(), /\bRow-1\b/));
  v.send("a", "]");
  await settle();
  assert.deepEqual(cursors, ["3"]);
  assert(v.screen().includes("/" + (3 + added) + "+"), v.screen());
  // Twenty lines fit the last seventeen children, Load more, the selection and its heading.
  assert.equal(firstVisible(v), added === 1 ? "Row-0" : "Row-36");
  assert(isSelected(v.screen(), "Task Row-1"), v.screen());
  v.pane.refresh();
  await settle();
  assert(isSelected(v.screen(), "Task Row-1"), v.screen());
  v.send(up);
  assert(isSelected(v.screen(), "Load more"));
});

for (const place of ["Tasks", "reader", "palette", "Remove a link"]) {
  test(place + " hides continuation hints until the requested page arrives", async t => {
    const gate = Promise.withResolvers();
    const links = place === "reader" || place === "Remove a link";
    const read = async r => r.cursor ? gate.promise : first(links ? link("B") : task("B"));
    let v;
    if (links) {
      v = await linkedTask(t, read);
      v.send(place === "reader" ? enter : "u");
    } else {
      const client = services();
      client.tasks.taskListJson = r => r.limit === 50n && !r.parent ? read(r) : empty();
      v = await pane(t, client);
      v.send(place === "palette" ? ":" : "4");
    }
    await settle();
    v.send(place === "reader" ? "{" : end);
    await settle();
    assert(isSelected(v.screen(), "Load more"), v.screen());
    assert.match(v.screen(), /Enter load more/);
    v.send(enter);
    await settle();
    assert(isSelected(v.screen(), "Loading…"), v.screen());
    assert.doesNotMatch(v.screen(), /(?:Enter|\]) load more/);
    gate.resolve({ ...first(links ? link("C") : task("C")), nextCursor: "last" });
    await settle();
    v.send(place === "reader" ? "}" : end);
    assert.match(v.screen(), /Enter load more/);
    if (place !== "palette") assert.match(v.screen(), /\] load more/);
  });
}

async function linkedTask(t, links) {
  const client = services();
  client.tasks.taskListJson = async r => servedPage(r.limit === 50n ? [task("A")] : []);
  client.tasks.taskLinksJson = links;
  const v = await pane(t, client);
  v.tui.terminal.rows = 18;
  v.send("4");
  await settle();
  return v;
}

for (const [name, refresh] of [["r", v => v.send("r")], ["live refresh", v => v.pane.refresh()]]) {
  for (const scrolled of [false, true]) test(name + " keeps the reader " +
    (scrolled ? "on its first visible link" : "at the start") + " after two links are prepended", async t => {
    const { items } = numberedPage({ limit: 16n }, link);
    let start = 2;
    const v = await linkedTask(t, async () => ({ items: items.slice(start) }));
    if (!scrolled) v.tui.terminal.rows = 26;
    v.send(enter);
    if (scrolled) v.send(...Array(9).fill(down));
    const first = firstVisible(v);
    assert.equal(first, scrolled ? "Row-5" : "Row-2");
    start = 0;
    refresh(v);
    await settle();
    assert.equal(firstVisible(v), scrolled ? first : "Row-0");
    if (!scrolled) {
      const refreshed = v.screen();
      v.send(home);
      assert.equal(v.screen(), refreshed);
    }
  });

  test(name + " preserves reader scroll after moving past the focused link", async t => {
    const items = numberedPage({ limit: 16n }, link).items;
    const links = t.mock.fn(async () => ({ items }));
    const v = await linkedTask(t, links);
    v.send(enter, "}");
    assert(isSelected(v.screen(), /\bRow-0\b/));
    v.send(...Array(8).fill(down));
    const scrolled = v.screen();
    assert.doesNotMatch(scrolled, /Row-0\b/);
    const reads = links.mock.callCount();
    refresh(v);
    await settle();
    assert.equal(links.mock.callCount(), reads + 1);
    assert.equal(v.screen(), scrolled);
  });
}

test("Tasks restores the first visible task when the returning read prepends tasks", async t => {
  const client = services();
  const items = numberedPage({ limit: 40n }, task).items;
  let start = 2;
  client.tasks.taskListJson = async r => r.limit === 50n ? servedPage(items.slice(start)) : empty();
  const v = await pane(t, client);
  v.send("4");
  await settle();
  v.tui.terminal.rows = 18;
  v.screen();
  v.send(pageDown, pageDown);
  const first = firstVisible(v);
  v.send(up, "2");
  await settle();
  start = 0;
  v.send("4");
  await settle();
  assert(isSelected(v.screen(), "Task Row-21"));
  assert.equal(firstVisible(v), first);
});

for (const [name, key] of [["Back", back], ["Tasks", "4"]]) {
  test(name + " restores the scrolled reader by identity when the returning read prepends links", async t => {
    const { items } = numberedPage({ limit: 16n }, link);
    let start = 2;
    const v = await linkedTask(t, async () => ({ items: items.slice(start) }));
    v.send(enter, ...Array(9).fill(down));
    const first = firstVisible(v);
    assert.equal(first, "Row-5");
    v.send("2");
    await settle();
    assert.match(v.screen(), /\[2 Decisions/);
    start = 0;
    v.send(key);
    await settle();
    assert.equal(firstVisible(v), first);
  });
}

test("collapsing a reader restores the first visible preview link after a live update", async t => {
  const { items } = numberedPage({ limit: 16n }, link);
  let start = 2;
  const v = await linkedTask(t, async () => ({ items: items.slice(start) }));
  v.tui.terminal.rows = 22;
  scrollPreview(v.pane, 16);
  const first = v.screen().match(/Row-\d+/)[0];
  assert.notEqual(first, "Row-2");
  v.send(enter);
  v.screen();
  start = 0;
  v.pane.refresh();
  await settle();
  v.screen();
  v.send(back);
  assert.equal(v.screen().match(/Row-\d+/)[0], first);
});

test("a refresh keeps the visible revision when its Size line is at the top", async t => {
  const client = services();
  client.artifacts.artifactListJson = async () => ({ items: [file] });
  const versions = Array.from({ length: 16 }, (_, i) => ({ ...file, revision: BigInt(18 - i) }));
  client.artifacts.artifactShowJson = async () => ({ artifact: { ...file, versions: [...versions] } });
  const v = await pane(t, client);
  v.tui.terminal.rows = 18;
  v.send("6");
  await settle();
  v.send(enter, ...Array(12).fill(down));
  const body = () => v.screen().split("\n").slice(5, 10);
  const before = body();
  assert.match(before[0], /Size/);
  versions.unshift({ ...file, revision: 19n });
  v.pane.refresh();
  await settle();
  assert.deepEqual(body(), before);
});

for (const expanded of [false, true]) test((expanded ? "Reader" : "Preview") + " keeps the first visible subtask when a live update renames it and prepends tasks", async t => {
  const client = services();
  let children = numberedPage({ cursor: "2", limit: 14n }, task).items;
  client.tasks.taskListJson = async r => r.parent ? servedPage(children) : servedPage(r.limit === 50n ? [task("A")] : []);
  const v = await pane(t, client);
  v.tui.terminal.rows = expanded ? 18 : 22;
  v.send("4");
  await settle();
  if (expanded) v.send(enter, ...Array(6).fill(down));
  else scrollPreview(v.pane, 16);
  const first = v.screen().match(/Row-\d+/)[0];
  assert.notEqual(first, "Row-2");
  children = [task("Row-0"), task("Row-1"), ...children.map(item => ({ ...item, title: "Renamed" }))];
  v.pane.refresh();
  await settle();
  assert.match(v.screen(), /Renamed/);
  assert.equal(v.screen().match(/Row-\d+/)[0], first);
});

test("the reader fills the window when a refresh removes links above the selection", async t => {
  let items = numberedPage({ limit: 16n }, link).items;
  const v = await linkedTask(t, async () => ({ items }));
  v.tui.terminal.rows = 20;
  v.send(enter, "{");
  assert(isSelected(v.screen(), /\bRow-15\b/));
  items = items.slice(-3);
  v.pane.refresh();
  await settle();
  assert(isSelected(v.screen(), /\bRow-15\b/), v.screen());
  assert.match(v.screen(), /Row-13[\s\S]*Row-14[\s\S]*Row-15/);
});

for (const [name, key] of [["Enter", enter], ["]", "]"]]) {
  test(name + " on reader Load more keeps the first visible link across stale replay", async t => {
    let stale = false;
    const v = await linkedTask(t, async r => {
      if (r.cursor && !stale) {
        stale = true;
        throw new Refusal({ code: "cursor_stale", message: "changed" }, 409);
      }
      if (!stale) return numberedPage(r, link);
      return r.cursor ? servedPage(numberedPage({ cursor: "16", limit: 16n }, link).items)
        : numberedPage({ cursor: "2", limit: 14n }, link);
    });
    v.tui.terminal.rows = 29;
    v.send(enter, "{");
    assert(isSelected(v.screen(), "Load more"));
    const first = firstVisible(v);
    assert.equal(first, "Row-9");
    v.send(key);
    await settle();
    assert(isSelected(v.screen(), /\bRow-16\b/), v.screen());
    assert.equal(firstVisible(v), first);
  });
}

test("a stale replay of Links selects the new link even when a subtask was also added", async t => {
  const client = services();
  let stale = false;
  client.tasks.taskListJson = async r => r.parent ? servedPage(stale ? [task("Added")] : [])
    : r.limit === 50n ? servedPage([task("A")]) : empty();
  client.tasks.taskLinksJson = async r => {
    if (r.cursor && !stale) {
      stale = true;
      throw new Refusal({ code: "cursor_stale", message: "changed" }, 409);
    }
    return r.cursor ? { items: [link("Peer")] } : first(link("B"));
  };
  const v = await pane(t, client);
  v.send("4");
  await settle();
  v.send(enter, "{");
  assert(isSelected(v.screen(), "Load more"));
  v.send("]");
  await settle();
  assert.match(v.screen(), /Task Added/);
  assert(isSelected(v.screen(), "Peer"), v.screen());
});

test("] restores the first visible reader link when stale replay deletes a link above it", async t => {
  let deleted = false;
  const v = await linkedTask(t, async r => {
    if (r.cursor && !deleted) {
      deleted = true;
      throw new Refusal({ code: "cursor_stale", message: "changed" }, 409);
    }
    return numberedPage({ limit: r.limit, cursor: r.cursor ?? (deleted ? "1" : "0") }, link);
  });
  v.tui.terminal.rows = 19;
  v.send(enter, "{", "{");
  const first = firstVisible(v);
  assert(isSelected(v.screen(), /\bRow-15\b/));
  v.send("]");
  await settle();
  assert.match(v.screen(), /15\/32\+/);
  assert.equal(firstVisible(v), first);
  assert(isSelected(v.screen(), /\bRow-15\b/));
  v.send(...Array(18).fill("}"));
  const before = firstVisible(v);
  assert(isSelected(v.screen(), "Load more"));
  v.send("]");
  await settle();
  assert.equal(firstVisible(v), before);
  assert(isSelected(v.screen(), "Task Row-33"));
  assert(isSelected(v.screen(), /\bRow-33\b/), v.screen());
  v.send("?");
  assert.match(v.screen(), /Keys/);
  v.send(back);
  assert(isSelected(v.screen(), /\bRow-33\b/));
  v.pane.refresh();
  await settle();
  assert(isSelected(v.screen(), /\bRow-33\b/));
});

for (const [name, key] of [["Enter", enter], ["]", "]"]]) {
  test(name + " on an empty last reader page focuses the last remaining link", async t => {
    const v = await linkedTask(t, async r => r.cursor ? empty() : numberedPage(r, link));
    v.send(enter, "{");
    assert(isSelected(v.screen(), "Load more"));
    v.send(key);
    await settle();
    assert(isSelected(v.screen(), /\bRow-15\b/), v.screen());
    assert.match(v.screen(), /16\/16(?!\+)/);
  });
}

test("] on an empty last page of revisions focuses the last revision", async t => {
  const client = services();
  client.artifacts.artifactListJson = async () => ({ items: [file] });
  client.artifacts.artifactShowJson = async r => ({
    artifact: { ...file, versions: r.cursor ? [] : [{ ...file, revision: 20n }] },
    nextCursor: r.cursor ? undefined : "older",
  });
  const v = await pane(t, client);
  v.send("6");
  await settle();
  v.send(enter, "}");
  assert(isSelected(v.screen(), "Load more"));
  v.send("]");
  await settle();
  assert(isSelected(v.screen(), /\br20\b/), v.screen());
});

test("] keeps the focused reader link visible when subtasks above it grow", async t => {
  const client = services();
  const cursors = [];
  client.tasks.taskListJson = async r => {
    if (!r.parent) return r.limit === 50n ? servedPage([task("A")]) : empty();
    cursors.push(r.cursor);
    return r.cursor ? numberedPage(r, task) : servedPage([task("B")], "0");
  };
  client.tasks.taskLinksJson = async () => ({ items: [link("Peer")] });
  const v = await pane(t, client);
  v.tui.terminal.rows = 18;
  v.send("4");
  await settle();
  v.send(enter, "{");
  assert(isSelected(v.screen(), "Peer"));
  v.send("]");
  await settle();
  assert(isSelected(v.screen(), "Peer"), v.screen());
  assert.deepEqual(cursors, [undefined, "0"]);
  v.send("{", "{");
  assert(isSelected(v.screen(), /\bRow-15\b/), v.screen());
});

test("moving to the first reader link before the page reply keeps it visible", async t => {
  const v = await linkedTask(t, async r => numberedPage(r, link));
  v.send(enter, "{");
  assert(isSelected(v.screen(), "Load more"));
  v.send("]", "}");
  await settle();
  assert.match(v.screen(), /1\/32\+/);
  assert(isSelected(v.screen(), /\bRow-0\b/), v.screen());
});

test("Home in Remove a link before the page reply keeps the first link visible", async t => {
  const v = await linkedTask(t, async r => numberedPage(r, link));
  v.send("u");
  await settle();
  v.send(end);
  assert(isSelected(v.screen(), "Load more"));
  v.send("]", home);
  await settle();
  assert.match(v.screen(), /1\/100\+/);
  assert(isSelected(v.screen(), /\bRow-0\b/), v.screen());
});

test("Remove a link keeps a record on ] and activates Load more on ] or Enter", async t => {
  const v = await linkedTask(t, async r => numberedPage(r, link));
  v.send("u");
  await settle();
  await checkWindow(v, 50);
});

test("a flow list keeps its last loaded row and scroll when the key appends fifty more", async t => {
  const client = services();
  client.flows.flowListJson = async r => r.state !== "active" ? servedPage([]) :
    servedPage(Array.from({ length: 50 }, (_, i) => flow("A" + (r.cursor ? i + 50 : i))), r.cursor ? undefined : "more");
  client.flows.flowStatusJson = async () => ({ flow: { state: "waiting", openPasses: [], with() { return this; } } });
  const v = await pane(t, client);
  v.send("5");
  await settle();
  v.send(end, "\x1b[A");
  await settle();
  const before = v.screen().split("\n").findIndex(line => line.includes("▌") && line.includes("A49"));
  assert(before > 0);
  v.send("]");
  await settle();
  assert.match(v.screen(), /50\/100/);
  assert.match(v.screen().split("\n")[before], /▌.*A49/);
});

test("a move picker excludes descendants on the next page and reviews only the chosen parent", async t => {
  const client = services();
  client.tasks.taskListJson = async r => {
    if (r.limit !== 50n) return servedPage([]);
    if (r.words !== "crew") return servedPage([task("A")]);
    return r.cursor ? servedPage([task("C", { title: "crew child", parent: "B" }), task("D", { title: "crew dock" })])
      : servedPage([task("A", { context: true }), task("B", { title: "crew boat", parent: "A" })], "more");
  };
  const v = await pane(t, client);
  v.send("4");
  await settle();
  v.send("m", ..."crew");
  await settle();
  assert.doesNotMatch(v.screen(), /crew boat|crew child/);
  assert(isSelected(v.screen(), "crew dock"));
  v.send(enter);
  assert.match(v.screen(), /New parent +D +crew dock/);
  assert.match(v.screen(), /Ctrl\+S confirm/);
});

test("Decisions draws a ledger total beside its project while Load more remains", async t => {
  const client = services();
  client.decisions.taskDecisionsJson = async r => r.task || r.limit !== 50n ? servedPage([]) : first(task("A"));
  const v = await pane(t, client);
  v.send("2");
  await settle();
  assert.match(v.screen(), /one · 12 open/);
  assert.match(v.screen(), /1\/1\+/);
  assert.match(v.screen(), /Load more/);
});

for (const [name, key] of [["Commands", ":"], ["Move parent", "m"]]) {
  test(name + " starts a new query at the first result even with Down before paint", async t => {
    const client = services();
    client.tasks.taskListJson = async r => r.limit !== 50n ? empty() : r.root ? servedPage([task("A")]) : numberedPage(r, task);
    const v = await pane(t, client);
    v.tui.terminal.rows = 18;
    v.send("4");
    await settle();
    v.send(key);
    await settle();
    v.send(end);
    assert(isSelected(v.screen(), "Load more"));
    v.send("a");
    if (key === "m") await settle();
    v.send(down);
    await settle();
    const screen = v.screen();
    assert(isSelected(screen, key === ":" ? "Search" : "Task Row-1"), screen);
    assert.match(screen, key === ":" ? /Tasks +View/ : /Task Row-0\b/);
  });
}

test("the command palette reconciles each registry reply even before the next paint", async t => {
  const client = services();
  let projects = [project, "/removed", "/remaining"];
  client.projects.projectListJson = async () => ({ projects });
  const v = await pane(t, client);
  v.send(":");
  await settle();
  v.send(end, up);
  assert(isSelected(v.screen(), "/removed"));
  projects = [project, "/remaining"];
  v.pane.refresh();
  await settle();
  projects = [project, "/removed", "/remaining"];
  v.pane.refresh();
  await settle();
  assert(isSelected(v.screen(), "/remaining"), v.screen());
});

for (const reason of ["offline", "unreadable"]) test("the command palette moves off New task when briefly " + reason + " between paints", async t => {
  const client = services();
  const v = await pane(t, client);
  v.send(":");
  await settle();
  v.send(end, up, up);
  assert(isSelected(v.screen(), "New task"), v.screen());
  if (reason === "offline") {
    v.pane.setOnline(false);
    v.pane.setOnline(true);
  } else {
    const status = await client.projects.projectStatusJson();
    client.projects.projectStatusJson = async () => ({ ...status, countsComplete: false, projects: [{ project, error: { cause: "Missing", fix: "Restore" } }] });
    v.pane.refresh();
    await settle();
    client.projects.projectStatusJson = async () => status;
    v.pane.refresh();
  }
  await settle();
  assert(isSelected(v.screen(), reason === "offline" ? project : "Register project"), v.screen());
});

test("the command palette keeps its selection when a Timeline notice leaves no room for details", async t => {
  const client = services();
  client.activity.timelineJson = async () => servedPage([event("A"), event("B")]);
  const v = await pane(t, client);
  v.tui.terminal.rows = 14;
  const screen = () => v.pane.render(80).join("\n");
  v.send("3");
  await settle();
  v.send(down, ":");
  await settle();
  v.send(end, up, up);
  assert.match(screen(), /Hide details pane/);
  assert(isSelected(screen(), "New task"), screen());
  v.pane.refresh();
  await settle();
  assert.match(screen(), /New activity/);
  assert.doesNotMatch(screen(), /Hide details pane/);
  assert(isSelected(screen(), "New task"), screen());
  const wider = v.screen();
  assert.match(wider, /Hide details pane/);
  assert(isSelected(wider, "New task"), wider);
});

test("the command palette keeps the first visible project when its displayed path changes", async t => {
  const client = services();
  const projects = [project, ...Array.from({ length: 30 }, (_, i) => "/a/Row-" + i)];
  client.projects.projectListJson = async () => ({ projects: [...projects] });
  const v = await pane(t, client);
  v.send(":");
  await settle();
  v.send(end);
  const first = firstVisible(v);
  v.send(...Array(4).fill(up));
  projects.unshift("/b/" + first);
  v.pane.refresh();
  await settle();
  assert.equal(firstVisible(v), first);
  assert(isSelected(v.screen(), /\bRow-25\b/));
});

test("a live registry update keeps the first visible task and selection in the command palette", async t => {
  const client = services();
  client.tasks.taskListJson = async r => r.all ? numberedPage(r, task) : empty();
  const v = await pane(t, client);
  v.send(":");
  await settle();
  v.send(end, up);
  const first = firstVisible(v);
  assert(isSelected(v.screen(), /\bRow-49\b/));
  client.projects.projectListJson = async () => ({ projects: [project, "/two"] });
  v.pane.refresh();
  await settle();
  assert.equal(firstVisible(v), first);
  assert(isSelected(v.screen(), /\bRow-49\b/));
});

test("a picker keeps the last loaded choices in view after activating Load more", async t => {
  const client = services();
  client.tasks.taskListJson = async r => r.all
    ? servedPage(Array.from({ length: 50 }, (_, i) => task("Choice-" + (r.cursor ? i + 50 : i))), r.cursor ? undefined : "next")
    : empty();
  const v = await pane(t, client);
  v.send(":");
  await settle();
  v.send(end);
  const before = v.screen().split("\n").findIndex(line => line.includes("Choice-49"));
  assert(before > 0);
  v.send(enter);
  await settle();
  assert(isSelected(v.screen(), "Choice-50"));
  assert.match(v.screen().split("\n")[before], /Choice-49/);
});

test("a branch with only filtered-out children does not move Right to the next root", async t => {
  const client = services();
  client.tasks.taskListJson = async r => servedPage(r.limit === 50n && r.root ?
    [task("A", { hasChildren: true }), task("B")] : []);
  const v = await pane(t, client);
  v.send("4");
  await settle();
  assert.doesNotMatch(v.screen(), /▾ A/);
  v.send(right);
  await settle();
  assert.match(v.screen(), /1\/2/);
  assert.doesNotMatch(v.screen(), /PREVIEW/);
});

test("changing a picker query cancels late pages and Enter reviews the selected link", async t => {
  const client = services();
  const pending = Promise.withResolvers();
  client.tasks.taskListJson = async r => {
    if (r.all) return r.words ? servedPage([task("Pier")]) : pending.promise;
    return servedPage(r.limit === 50n ? [task("A")] : []);
  };
  client.tasks.taskLinksJson = async r => r.cursor ? { items: [link("C")] } : first(link("B"));
  const v = await pane(t, client);
  v.send(":", ..."Pier");
  await settle();
  pending.resolve(first(task("Old")));
  await settle();
  assert(isSelected(v.screen(), "Task Pier"));
  assert.doesNotMatch(v.screen(), /Old/);
  v.send("\x1bOQ", "4");
  await settle();
  v.send("u");
  await settle();
  assert.match(v.screen(), /\] load more/);
  v.send("]");
  await settle();
  assert(isSelected(v.screen(), "Relates to B"));
  v.send(down, enter);
  assert.match(v.screen(), /Remove link +Relates to C/);
  assert.match(v.screen(), /Ctrl\+S confirm/);
});

test("returning to Timeline restores older pages until r returns to the newest", async t => {
  const client = services();
  client.activity.timelineJson = async r => !r.cursor ? first(event("A")) : servedPage([event("B")]);
  const v = await pane(t, client);
  v.send("3");
  await settle();
  v.send(end, enter);
  await settle();
  assert.match(v.screen(), /2\/2/);
  v.send("2");
  await settle();
  v.send("3");
  await settle();
  assert.match(v.screen(), /2\/2/);
  v.send("r");
  await settle();
  assert.match(v.screen(), /1\/1\+/);
});

test("offline Timeline ignores a late replacement and replays both pages on reconnect", async t => {
  const client = services();
  const cursors = timeline(client);
  const v = await pane(t, client);
  v.send("3");
  await settle();
  v.send(end, enter);
  await settle();
  v.pane.setOnline(false);
  assert(isSelected(v.screen(), "Title B"));
  v.pane.setOnline(true);
  await settle();
  assert.deepEqual(cursors, [undefined, "next"]);
  assert(isSelected(v.screen(), "Title B"));
  assert.match(v.screen(), /New activity/);
  v.send("2");
  await settle();
  const pending = Promise.withResolvers();
  const read = client.activity.timelineJson;
  client.activity.timelineJson = async r => {
    const page = await read(r);
    return cursors.length === 4 ? pending.promise : page;
  };
  v.send("3");
  await settle();
  assert.deepEqual(cursors, [undefined, "next", undefined, "next"]);
  v.pane.setOnline(false);
  pending.resolve(servedPage([event("stale")]));
  await settle();
  assertUnloaded(v.screen());
  assert.doesNotMatch(v.screen(), /Title stale/);
  v.pane.setOnline(true);
  await settle();
  assert.deepEqual(cursors, [undefined, "next", undefined, "next", undefined, "next"]);
  assert(isSelected(v.screen(), "Title B"));
});

test("offline Timeline distinguishes a served zero on Back from a fresh return", async t => {
  const client = services();
  let reads = 0;
  client.activity.timelineJson = async () => (++reads, empty());
  const v = await pane(t, client);
  v.pane.setOnline(false);
  v.send("3");
  assertUnloaded(v.screen());
  assert.equal(reads, 0);
  v.pane.setOnline(true);
  await settle();
  assert.equal(reads, 1);
  v.pane.setOnline(false);
  assert.match(v.screen(), /No items in this view/);
  v.send("2", back);
  assert.match(v.screen(), /No items in this view/);
  v.pane.setOnline(true);
  await settle();
  assert.equal(reads, 2);
  v.pane.setOnline(false);
  v.send("2", "3");
  assertUnloaded(v.screen());
  v.pane.setOnline(true);
  await settle();
  assert.equal(reads, 3);
  assert.match(v.screen(), /No items in this view/);
});

test("an offline interruption of a page read reports the failure and retries the same cursor", async t => {
  const client = services();
  const pending = Promise.withResolvers();
  const calls = [];
  client.activity.timelineJson = async r => {
    calls.push(r.cursor);
    if (!r.cursor) return first(event("A"));
    return calls.length === 2 ? pending.promise : servedPage([event("B")]);
  };
  const v = await pane(t, client);
  v.send("3");
  await settle();
  v.send(end, enter);
  await settle();
  v.pane.setOnline(false);
  pending.resolve(servedPage([event("stale")]));
  await settle();
  assert(isSelected(v.screen(), "Load more"));
  assert.match(v.screen(), /Offline .*retry/);
  v.pane.setOnline(true);
  v.send(enter);
  await settle();
  assert.deepEqual(calls, [undefined, "next", "next"]);
  assert(isSelected(v.screen(), "Title B"));
});

test("the reader retries a failed page of notes from the same row", async t => {
  const client = services();
  const cursors = [];
  client.tasks.taskListJson = async r => servedPage(r.limit === 50n ? [task("A")] : []);
  client.activity.timelineJson = async r => {
    if (r.event?.[0] !== "note") return servedPage([]);
    cursors.push(r.cursor);
    if (cursors.length === 2) throw new Error("Read notes failed");
    const note = timelineEvent("note", { payload: new EventData_Note(r.cursor ? "newly loaded" : "first note") });
    return r.cursor ? servedPage([note]) : first(note);
  };
  const v = await pane(t, client);
  v.send("4");
  await settle();
  v.send(enter, "{", enter);
  await settle();
  assert.match(v.screen(), /Read notes failed/);
  assert(isSelected(v.screen(), "Load more"));
  v.send(enter);
  await settle();
  assert.deepEqual(cursors, [undefined, "next", "next"]);
  assert.match(v.screen(), /newly loaded/);
  assert.doesNotMatch(v.screen(), /Load more|failed/);
});

test("Projects counts the open flows from the project status without reading flows", async t => {
  const client = services();
  const summary = { project, ...counts, flowStates: { running: 2n, waiting: 1n, paused: 4n, closed: 5n } };
  client.projects.projectStatusJson = async () => projectStatus({ counts, projects: [summary] });
  let flowReads = 0;
  client.flows.flowListJson = async () => {
    flowReads++;
    return servedPage([]);
  };
  const v = await pane(t, client);
  v.send("p");
  await settle();
  flowReads = 0;
  v.send("r");
  await settle();
  assert.match(v.screen(), /7 flows/);
  assert.equal(flowReads, 0);
});

// A task list whose second page is held until the test releases it; a repeated request is answered at once.
function held(client, pages) {
  const gate = Promise.withResolvers();
  const cursors = [];
  client.tasks.taskListJson = async r => {
    if (r.limit !== 50n) return servedPage([]);
    cursors.push(r.cursor);
    if (!r.cursor) return servedPage(pages[0], "next");
    if (cursors.filter(Boolean).length === 1) await gate.promise;
    return servedPage(pages[1]);
  };
  return { cursors, release: gate.resolve };
}

test("a change notice during a page read keeps the requested page", async t => {
  const client = services();
  const { release } = held(client, [[task("A")], [task("B")]]);
  const v = await pane(t, client);
  v.send("4");
  await settle();
  v.send("]");
  await settle();
  v.pane.refresh();
  await settle();
  release();
  await settle();
  assert.match(v.screen(), /Task B/);
  assert.doesNotMatch(v.screen(), /Load more|Loading…/);
});

async function taskPane(t, client) {
  client.tasks.taskShowJson = async r => ({ task: { ...detail, id: r.task } });
  const v = await pane(t, client);
  v.send("4");
  await settle();
  return v;
}

test("moving during a list page read keeps paging hints out of the settled footer", async t => {
  const client = services();
  const { release } = held(client, [[task("A"), task("B")], [task("C")]]);
  const v = await taskPane(t, client);
  assert.match(v.screen(), /\] load more/);
  v.send("]");
  await settle();
  v.send(down);
  const pending = v.screen();
  assert(isSelected(pending, "Task B"), pending);
  assert.match(pending, /Loading…/);
  assert.doesNotMatch(pending, /(?:Enter|\]) load more/);
  release();
  await settle();
  assert.match(v.screen(), /Task C/);
  assert.doesNotMatch(v.screen(), /Loading…|(?:Enter|\]) load more/);
});

test("the final list page retires the settled paging hint before the new detail arrives", async t => {
  const client = services();
  const { release } = held(client, [[task("A"), task("B")], [task("C")]]);
  const pending = Promise.withResolvers();
  client.tasks.taskShowJson = async r => r.task === "B" ? pending.promise : { task: detail };
  const v = await pane(t, client);
  v.send("4");
  await settle();
  assert.match(v.screen(), /\] load more/);
  v.send("]");
  await settle();
  v.send(down);
  await settle();
  release();
  await settle();
  const screen = v.screen();
  assert(isSelected(screen, "Task B"), screen);
  assert.match(screen, /Task C/);
  assert.match(screen, /Loading/);
  assert.doesNotMatch(screen, /\] load more/);
  pending.resolve({ task: { ...detail, id: "B" } });
  await settle();
});

test("moving the selection does not cancel a list page read", async t => {
  const client = services();
  const { cursors, release } = held(client, [[task("A"), task("C")], [task("B")]]);
  const v = await taskPane(t, client);
  v.send("]");
  await settle();
  v.send(down);
  await settle();
  release();
  await settle();
  assert.match(v.screen(), /Task B/);
  assert(isSelected(v.screen(), "Task C"), v.screen());
  assert.deepEqual(cursors, [undefined, "next"]);
});

async function changeNotice(t, pane) {
  const delivered = Promise.withResolvers();
  const daemon = {
    client: () => ({ status: { streamsJson: async () => ({ events: "/events" }) } }),
    events: async (_, signal) => new ReadableStream({
      start(stream) {
        const send = (event, data) => stream.enqueue(Buffer.from("event: " + event + "\ndata: " + JSON.stringify(data) + "\n\n"));
        send("snapshot", { projects: [{ project, generation: 1 }] });
        send("change", { project, generation: 2 });
        signal.addEventListener("abort", () => stream.close(), { once: true });
      },
    }),
  };
  const changes = new Changes(daemon, {
    online(connected, error) { if (!connected) delivered.reject(new Error(error)); },
    invalidate() {},
    changed() {
      pane.refresh();
      delivered.resolve();
    },
  });
  t.after(() => changes.setActive(false));
  changes.setActive(true);
  await delivered.promise;
  await settle();
}

async function startHeldRefresh(t, pane, client, gate) {
  const list = client.projects.projectListJson;
  client.projects.projectListJson = async () => { await gate.promise; return list(); };
  await changeNotice(t, pane);
}

for (const when of ["before", "during", "after"]) {
  test("a change notice " + when + " unfolding A leaves B only under A", async t => {
    const client = services();
    const gate = Promise.withResolvers();
    const parent = task("A", { hasChildren: true });
    let moved = false;
    let children = 0;
    client.tasks.taskListJson = async r => {
      if (r.limit !== 50n) return empty();
      if (!r.parent) return servedPage(moved ? [parent] : [parent, task("B")]);
      if (++children === 1 && when === "during") await gate.promise;
      return servedPage([task("C", { parent: "A" }), task("B", { parent: "A" })]);
    };
    const v = await pane(t, client);
    v.session.folds.project.set(taskRow(parent).key, true);
    v.send("4");
    await settle();
    assert.equal(children, 0);
    assert.match(v.screen(), /Task B/);
    moved = true;
    if (when === "before") await startHeldRefresh(t, v.pane, client, gate);
    v.send(right);
    await settle();
    if (when !== "before") {
      assert.equal(children, 1);
      if (when === "after") assert.match(v.screen(), /▾.*Task A/);
      await changeNotice(t, v.pane);
    }
    gate.resolve();
    await settle();
    const screen = v.screen();
    assert.match(screen, /▾.*Task A/);
    assert.equal(screen.match(/Task B/g)?.length, 1, screen);
    v.send(left);
    assert.doesNotMatch(v.screen(), /Task B/);
  });

  test("a change notice " + when + " extending Notes restores both links and all 17 notes", async t => {
    const client = services();
    const gate = Promise.withResolvers();
    let links = [link("OldPeer")];
    const notes = Array.from({ length: 17 }, (_, i) => timelineEvent("note", { payload: new EventData_Note("Entry " + (i + 1)) }));
    let extensions = 0;
    client.tasks.taskListJson = async r => r.limit === 50n ? servedPage([task("A")]) : empty();
    client.tasks.taskShowJson = async () => ({ task: { ...detail, counts: { ...detail.counts, links: BigInt(links.length), children: 0n } } });
    client.tasks.taskLinksJson = async () => ({ items: links });
    client.activity.timelineJson = async r => {
      if (r.event?.[0] !== "note") return empty();
      if (!r.cursor) return servedPage(notes.slice(0, 16), "older");
      if (++extensions === 1 && when === "during") await gate.promise;
      return servedPage(notes.slice(16));
    };
    const v = ui(t, { project }, { client: () => client, rows: 100 });
    v.screen();
    await settle();
    v.send("4");
    await settle();
    v.send(enter);
    assert.match(v.screen(), /Links 1[\s\S]*OldPeer[\s\S]*Notes 17[\s\S]*Load more/);
    links = [...links, link("NewPeer")];
    if (when === "before") await startHeldRefresh(t, v.pane, client, gate);
    v.send("]");
    await settle();
    if (when !== "before") {
      assert.equal(extensions, 1);
      if (when === "after") assert.match(v.screen(), /Entry 17/);
      await changeNotice(t, v.pane);
    }
    gate.resolve();
    await settle();
    const screen = v.screen();
    assert.match(screen, /Links 2[\s\S]*OldPeer[\s\S]*NewPeer[\s\S]*Notes 17/);
    assert.deepEqual(screen.match(/Entry \d+/g), notes.map((_, i) => "Entry " + (i + 1)));
    assert.doesNotMatch(screen, /Load more/);
  });
}

test("a change notice during a reader page read keeps the requested page", async t => {
  const client = services();
  const gate = Promise.withResolvers();
  let reads = 0;
  client.tasks.taskListJson = async r => {
    if (!r.parent) return servedPage(r.limit === 50n ? [task("A")] : []);
    if (!r.cursor) return first(task("B"));
    if (++reads === 1) await gate.promise;
    return servedPage([task("Z")]);
  };
  const v = await pane(t, client);
  v.send("4");
  await settle();
  v.send(enter);
  await settle();
  v.send("]");
  await settle();
  v.pane.refresh();
  await settle();
  gate.resolve();
  await settle();
  assert.match(v.screen(), /Task Z/);
});

test("] keeps the selected row on its screen line when rows are added above it", async t => {
  const client = services();
  const roots = [task("A", { hasChildren: true }), ...Array.from({ length: 40 }, (_, i) => task("R" + i))];
  client.tasks.taskListJson = async r => {
    if (r.limit !== 50n) return servedPage([]);
    if (!r.parent) return servedPage(roots);
    return r.cursor ? servedPage(Array.from({ length: 5 }, (_, i) => task("N" + i, { parent: "A" })))
      : servedPage(Array.from({ length: 3 }, (_, i) => task("C" + i, { parent: "A" })), "next");
  };
  client.tasks.taskShowJson = async r => ({ task: { ...detail, id: r.task, counts: { ...detail.counts, links: 0n, children: 0n, notes: 0n },
    branchCounts: branchCounts(1n, 0n, 0n, 0n) } });
  const v = await pane(t, client);
  v.send("4");
  await settle();
  v.send(...Array(30).fill(down));
  await settle();
  const selected = () => v.screen().split("\n").findIndex(line => line.includes("▌"));
  const at = selected();
  const title = v.screen().split("\n")[at].match(/Task R\d+/)[0];
  v.send("]");
  await settle();
  assert(isSelected(v.screen(), title), v.screen());
  assert.equal(selected(), at, v.screen());
});

test("] keeps the expanded reader's text in place when a section above it grows", async t => {
  const client = services();
  client.tasks.taskListJson = async r => {
    if (!r.parent) return servedPage(r.limit === 50n ? [task("A")] : []);
    const children = prefix => Array.from({ length: 8 }, (_, i) => task(prefix + i));
    return r.cursor ? servedPage(children("N")) : servedPage(children("C"), "next");
  };
  client.activity.timelineJson = async r => r.event?.[0] !== "note" ? servedPage([])
    : servedPage(Array.from({ length: 16 }, (_, i) => timelineEvent("note", { payload: new EventData_Note("note " + i) })));
  const v = await pane(t, client);
  v.send("4");
  await settle();
  v.send(enter, ...Array(30).fill(down));
  await settle();
  // The lines of the reader, between the view bar and the footer, without the marker of more text below.
  const body = () => v.screen().split("\n").slice(3, -4).map(line => line.replace("↓", " ").trimEnd());
  const shown = body();
  assert(shown.some(line => /\bnote 5\b/.test(line)), v.screen());
  v.send("]");
  await settle();
  assert.deepEqual(body(), shown);
  v.send(...Array(9).fill("}"));
  assert(isSelected(v.screen(), /\bN0\b/), v.screen());
});

test("the palette offers every task the daemon finds for its words", async t => {
  const client = services();
  const requests = [];
  client.tasks.taskListJson = async r => {
    if (!r.all) return servedPage([]);
    requests.push([r.words, r.project, r.treeContext]);
    return servedPage([task("A", { title: "M\u00d6WE" }), task("B", { title: "Other", project: "/two" })]);
  };
  const v = await pane(t, client);
  v.send(":", ..." rich one ");
  await settle();
  assert.deepEqual([requests[0], requests.at(-1)], [[undefined, undefined, undefined], ["rich one", undefined, undefined]]);
  assert.match(v.screen(), /M\u00d6WE/);
  assert.match(v.screen(), /Other/);
});

test("a move parent is found by words, never as a context row or in the moved branch", async t => {
  const client = services();
  const requests = [];
  const tree = [task("A"), task("B", { parent: "A" }), task("C", { parent: "B", title: "Dock" }), task("P"), task("Q", { parent: "P", title: "Dock" })];
  client.tasks.taskListJson = async r => {
    if (r.limit !== 50n) return servedPage([]);
    if (r.root) return servedPage([tree[0]]);
    if (r.parent) return servedPage([]);
    requests.push([r.words, r.treeContext, r.project, r.all]);
    return servedPage(r.words ? tree.map(item => ({ ...item, context: item.title !== "Dock" })) : tree);
  };
  const v = await pane(t, client);
  v.send("4");
  await settle();
  v.send("m");
  await settle();
  assert.deepEqual(requests, [[undefined, undefined, project, undefined]]);
  assert.match(v.screen(), /1\/2/);
  assert.match(v.screen(), /P {2}Task P/);
  assert.match(v.screen(), /Q {2}Dock/);
  v.send(..."dock");
  await settle();
  assert.deepEqual(requests.at(-1), ["dock", true, project, undefined]);
  assert.match(v.screen(), /1\/1/);
  assert(isSelected(v.screen(), "Q  Dock"), v.screen());
});

// A project tree with a folded branch whose children are unread, read when the gate opens.
function foldedBranch(client, child) {
  client.tasks.taskListJson = async r => {
    if (r.limit !== 50n) return servedPage([]);
    if (!r.parent) return servedPage([task("A", { hasChildren: true, status: "closed" }), task("B")]);
    return child();
  };
}

for (const [name, interrupt] of [["a selection move", v => v.send(down)], ["a change notice", v => v.pane.refresh()]]) {
  test("an unfold survives " + name, async t => {
    const client = services();
    const gate = Promise.withResolvers();
    let reads = 0;
    foldedBranch(client, async () => {
      if (++reads === 1) await gate.promise;
      return servedPage([task("kid", { parent: "A" })]);
    });
    const v = await pane(t, client);
    v.send("4");
    await settle();
    v.send(right);
    await settle();
    interrupt(v);
    await settle();
    gate.resolve();
    await settle();
    assert.match(v.screen(), /▾.*Task A/);
    assert.match(v.screen(), /Task kid/);
  });
}

for (const scrolled of [false, true]) test("an unfold during refresh keeps " + (scrolled ? "the first visible sibling" : "a new first sibling visible at the start"), async t => {
  const client = services();
  const items = numberedPage({ limit: 40n }, task).items;
  items.splice(scrolled ? 25 : 0, 0, task("A", { hasChildren: true, status: "closed" }));
  client.tasks.taskListJson = async r => r.limit !== 50n ? empty() : r.parent ? servedPage([task("Child")]) : servedPage([...items]);
  const v = await pane(t, client);
  v.send("4");
  await settle();
  if (scrolled) {
    v.send(end);
    v.screen();
    v.send(...Array(15).fill(up));
    await settle();
  }
  assert(isSelected(v.screen(), "Task A"));
  const first = firstVisible(v);
  items.splice(scrolled ? 25 : 0, 0, task("New"));
  v.pane.refresh();
  v.send(right);
  await settle();
  assert.match(v.screen(), /Task Child/);
  assert(isSelected(v.screen(), "Task A"));
  assert.match(listPane(v, 106).join("\n"), /Task New/);
  if (scrolled) assert.equal(firstVisible(v), first);
});

test("an unfold that fails or is offline leaves the branch folded", async t => {
  const client = services();
  let reads = 0;
  foldedBranch(client, async () => {
    if (++reads === 1) throw new Error("No branch");
    return servedPage([task("kid", { parent: "A" })]);
  });
  const v = await pane(t, client);
  v.send("4");
  await settle();
  v.pane.setOnline(false);
  v.send(right);
  assert.match(v.screen(), /▸.*Task A/);
  assert.match(v.screen(), /Offline .*retry/);
  v.pane.setOnline(true);
  await settle();
  v.send(right);
  await settle();
  assert.match(v.screen(), /▸.*Task A/);
  assert.match(v.screen(), /No branch/);
  v.send(right);
  await settle();
  assert.match(v.screen(), /Task kid/);
});

test("Enter reveals the selected note author and body below its blank line", async t => {
  const client = services();
  pagedNotes(client);
  const v = await pane(t, client);
  v.tui.terminal.rows = 18;
  v.send("4");
  await settle();
  v.send(enter, "}");
  assert(isSelected(v.screen(), "Load more"), v.screen());
  v.send(enter);
  await settle();
  assert.deepEqual(selectedText(v.screen().split("\n")), [" You", "   newly loaded"]);
});

function selectedText(lines) {
  return lines.map(stripTerminalSequences).filter(line => line.includes("▌")).map(line => line.split("▌")[1].slice(0, -1).trimEnd());
}

async function readerScreen(client, item, page) {
  const before = await inspect(client, item, true);
  const detail = await inspect(client, item, true, { previous: before.pages, more: page, reuse: true });
  const selected = detail.sections.find(section => section.page === page && section.position === 2);
  const route = { ...initialRoute(project), view: item.target.kind === "file" ? "Files" : "Tasks" };
  return { presentation: "maximized", projects: [project], registered: [project], attention: {}, decisions: {}, unreadable: new Set(),
    online: true, busy: false, message: "", footer: [{ id: "keys" }], now: new Date("2026-01-01T12:04:00Z"), detail,
    page: { route, list: { rows: [item], warnings: [] }, index: 0, expanded: true, reader: { scroll: 0, focusKey: selected.key, revealFocus: true } } };
}

function selection(screen, width, height) {
  const theme = fakeTheme("truecolor");
  const { lines, placement: { reader }, hits } = render(screen, theme, width, height);
  assert(lines.every(line => visibleWidth(line) === width));
  for (const line of lines) {
    assert.equal(line.includes(theme.getBgAnsi("selectedBg")), line.includes("▌"));
    if (line.includes("▌")) assert.equal(visibleWidth(line.slice(line.indexOf("▌"), line.indexOf("\x1b[49m"))), width - 4);
  }
  return { selected: selectedText(lines), reader, hits, lines: lines.map(stripTerminalSequences) };
}

for (const type_ of ["task", "decision"]) test("paged " + type_ + " notes retain their metadata, paragraphs and identity", async () => {
  const client = services();
  const record = detail.with({ type_ });
  client.tasks.taskShowJson = async () => ({ task: record });
  const note = timelineEvent("note", { recordedAt: "2026-01-01T12:00:00Z", payload: new EventData_Note("First 港\n\n**Second**") });
  client.activity.timelineJson = async r => !r.event ? empty() : r.cursor ? first(note)
    : servedPage([timelineEvent("note", { payload: new EventData_Note("Earlier") })], "older");
  const screen = await readerScreen(client, taskRow(record), "notes");
  assert.equal(screen.page.reader.focusKey, JSON.stringify(["notes", note.eventId]));
  for (const columns of [51, 52, 112]) {
    const { selected, reader, hits, lines } = selection(screen, columns, 40);
    const space = columns < 52 ? "  " : "   ";
    const header = columns < 52 ? " You · 4m" : " You" + "4 min ago".padStart(Math.min(columns - 4, 84) - 5);
    assert.deepEqual(selected, [header, space + "First 港", "", space + "Second"]);
    assert.equal(reader.viewport.end - reader.viewport.start, 4);
    const start = lines.findIndex(line => line.includes("▌"));
    assert.match(lines[start - 1], /^│ +│$/);
    assert.match(lines[start + 4], /Load more/);
    assert(!hits.some(hit => ["entry", "link"].includes(hit.target.kind) && hit.y < start + 4 && hit.y + hit.height > start));
  }
});

for (const type_ of ["task", "decision"]) test(type_ + " notes omit the age of an unrepresentable leap second", async () => {
  const client = services();
  const record = detail.with({ type_ });
  client.tasks.taskShowJson = async () => ({ task: record });
  const recordedAt = "2016-12-31T23:59:60.000000000Z";
  const note = timelineEvent("note", { recordedAt, payload: new EventData_Note("Clock sample") });
  client.activity.timelineJson = async r => !r.event ? empty() : r.cursor ? servedPage([note])
    : first(timelineEvent("note", { payload: new EventData_Note("Earlier") }));
  const screen = await readerScreen(client, taskRow(record), "notes");
  assert.deepEqual([51, 52].map(width => selection(screen, width, 40).selected),
    [[" You", "  Clock sample"], [" You", "   Clock sample"]]);
  assert.equal(screen.detail.sections.find(s => s.key === screen.page.reader.focusKey).note.recordedAt, recordedAt);
});

test("resizing after End keeps a fitting final note fully selected as its paragraphs rewrap", async t => {
  const client = services();
  pagedNotes(client);
  const note = text => timelineEvent("note", { payload: new EventData_Note(text), recordedAt: new Date().toISOString() });
  const firstPage = Array.from({ length: 16 }, (_, i) => note("Shift " + (16 - i) + ": check the west light.\nReport at dusk."));
  const final = note("Inspect the fixture before dusk.\n\nSecond paragraph with enough text to wrap across several lines at small widths.\nFinish the note.");
  client.activity.timelineJson = async r => !r.event ? empty() : r.cursor ? servedPage([final]) : servedPage(firstPage, "next");
  const v = await pane(t, client);
  v.tui.terminal.rows = 38;
  v.send("4");
  await settle();
  v.send(enter, "}");
  assert(isSelected(v.pane.render(112).join("\n"), "Load more"));
  v.send(enter);
  await settle();
  assert.match(v.pane.render(112).join("\n"), /17\/17/);
  v.send(end);
  for (const width of [112, 80, 60, 48, 47]) {
    v.tui.terminal.rows = width === 112 ? 38 : 34;
    const selected = selectedText(v.pane.render(width));
    assert.match(selected[0], /You/);
    assert.equal(selected.slice(1).map(line => line.trim()).join(" ").replaceAll(/ +/g, " "), final.payload.text.replaceAll(/\s+/g, " "), "width " + width);
  }
});

test("a clipped note continuation survives a tab round trip, resize and refresh", async t => {
  const client = services();
  pagedNotes(client);
  const loaded = timelineEvent("note", { payload: new EventData_Note(Array.from({ length: 35 }, (_, i) => "Paragraph " + i).join("\n\n")) });
  const earlier = timelineEvent("note", { payload: new EventData_Note("Older") });
  client.activity.timelineJson = async r => !r.event ? empty() : r.cursor ? servedPage([loaded]) : first(earlier);
  const v = await pane(t, client);
  v.send("4");
  await settle();
  v.send(enter, "}", enter);
  await settle();
  assert(v.pane.render(112).some(line => line.includes("Paragraph 0")));
  v.send(end);
  const before = v.pane.render(112);
  assert(before.some(line => line.includes("Paragraph 34")));
  v.send(tab, shiftTab);
  assert.deepEqual(v.pane.render(112), before);
  const resized = v.pane.render(80);
  assert(resized.some(line => line.includes("Paragraph 34")), resized.join("\n"));
  v.pane.refresh();
  await settle();
  assert.deepEqual(v.pane.render(80), resized);
  assert.equal(selectedText(resized).at(-1), "   Paragraph 34");
});

test("wrapped activity stays focused when only continuations are visible", async () => {
  const client = services();
  client.activity.timelineJson = async r => r.event ? empty() : r.cursor ? servedPage([event("very-long-task-id")]) : first(event("old"));
  const screen = await readerScreen(client, taskRow(detail), "timeline");
  const reader = screen.page.reader;
  reader.tab = "Timeline";
  const { selected, reader: { viewport } } = selection(screen, 28, 32);
  assert(selected.length > 2);
  reader.scroll = viewport.start + 1;
  reader.revealFocus = false;
  const clipped = selection(screen, 28, 8);
  assert.equal(clipped.reader.focusVisible, true);
  assert.equal(viewport.end - viewport.start, selected.length);
  assert.deepEqual(clipped.selected, selected.slice(1, 1 + clipped.reader.viewport.room));
});

test("incoming links keep the full relation, a two-line title and one stable hit target", async () => {
  const client = services();
  const source = "ORI-T-123456789";
  const title = "Harbour 港 ".repeat(30);
  client.tasks.taskLinksJson = async r => r.cursor ? servedPage([{ edge: { source, target: "A", relation: "block" }, peer: task(source, { title }) }]) : first(link("B"));
  const screen = await readerScreen(client, taskRow(detail), "links");
  for (const width of [24, 112]) {
    const { selected, hits, reader, lines } = selection(screen, width, 35);
    assert.deepEqual(selected.slice(0, -2), width === 24 ? [" " + source, " Blocked by"] : [" " + source + " · Blocked by"]);
    assert.match(selected.at(-2), width === 24 ? /^  Harbour 港/ : /^   Harbour 港/);
    assert.match(selected.at(-1), /…$/);
    assert.equal(reader.viewport.end - reader.viewport.start, selected.length);
    assert.equal(screen.detail.sections.find(s => s.key === screen.page.reader.focusKey).open.title, title);
    const hit = hits.find(h => h.target.kind === "link" && h.target.index === 1);
    assert.deepEqual([hit.y, hit.height, hit.width], [lines.findIndex(line => line.includes("▌")), selected.length, width - 4]);
    const inactive = { ...screen, page: { ...screen.page, reader: { scroll: 0 } } };
    assert.deepEqual(lines.map(line => line.replace("▌", " ")).slice(hit.y, hit.y + hit.height), selection(inactive, width, 35).lines.slice(hit.y, hit.y + hit.height));
  }
});

test("revision focus includes the wrapped hash and clipped arrow, ending before Load more", async () => {
  const client = services();
  client.artifacts.artifactShowJson = async r => ({ artifact: { ...file, versions: [{ ...file,
    revision: r.cursor ? 19n : 20n, size: 85n, sha256: "3".repeat(64) }] }, nextCursor: r.cursor ? "third" : "older" });
  const screen = await readerScreen(client, fileRows(project, [file])[0], "revisions");
  const { selected, reader } = selection(screen, 24, 65);
  assert.match(selected[0], /r19 +stored/);
  assert.match(selected[1], /Size +85 B/);
  assert.match(selected[2], /Hash +sha256:/);
  assert.equal(selected.slice(2).join("").replace(/\s/g, ""), "Hashsha256:" + "3".repeat(64));
  assert.equal(reader.viewport.end - reader.viewport.start, selected.length);
  screen.page.reader.scroll = reader.viewport.start + 1;
  screen.page.reader.revealFocus = "keep";
  const clipped = selection(screen, 24, 8);
  assert.equal(clipped.reader.scroll, screen.page.reader.scroll);
  assert.equal(clipped.reader.focusVisible, true);
  assert.match(clipped.selected.at(-1), /↓$/);
});

test("after a page of notes the reader goes on from the added note", async t => {
  const client = services();
  client.tasks.taskListJson = async r => servedPage(r.limit === 50n ? [task("A")] : r.parent ? [task("S")] : []);
  client.activity.timelineJson = async r => {
    if (r.event?.[0] !== "note") return servedPage([]);
    const note = i => timelineEvent("note", { payload: new EventData_Note("note " + i) });
    return r.cursor ? servedPage([note("added")], "third") : first(note("first"));
  };
  const v = await pane(t, client);
  v.send("4");
  await settle();
  v.send(enter, "}", "}");
  assert(isSelected(v.screen(), "Load more"), v.screen());
  v.send(enter);
  await settle();
  const loaded = v.screen();
  assert.match(loaded, /note added/);
  v.send(enter);
  await settle();
  assert.equal(v.screen(), loaded);
  v.send("}");
  assert(isSelected(v.screen(), "Load more"), v.screen());
});

test("Home and End jump in the sequences of a terminal multiplexer", async t => {
  const client = services();
  client.activity.timelineJson = async () => servedPage([event("A"), event("B"), event("C")]);
  const v = await pane(t, client);
  v.send("3");
  await settle();
  v.send("\x1b[4~");
  await settle();
  assert(isSelected(v.screen(), "Title C"), v.screen());
  v.send("\x1b[1~");
  await settle();
  assert(isSelected(v.screen(), "Title A"), v.screen());
});

function pagedNotes(client) {
  client.tasks.taskListJson = async r => servedPage(r.limit === 50n ? [task("A")] : []);
  client.activity.timelineJson = async r => {
    if (r.event?.[0] !== "note") return servedPage([]);
    const note = timelineEvent("note", { payload: new EventData_Note(r.cursor ? "newly loaded" : "first note") });
    return r.cursor ? servedPage([note]) : first(note);
  };
}

test("Enter opens the record after a page of notes is loaded in the preview", async t => {
  const client = services();
  pagedNotes(client);
  const v = await pane(t, client);
  v.send("4");
  await settle();
  const lines = v.pane.render(106);
  const y = lines.findIndex(line => line.includes("Load more"));
  clickCell(v.pane, { x: lines[y].indexOf("Load more"), y, button: "left", width: 106, height: lines.length });
  await settle();
  assert.match(v.screen(), /newly loaded/);
  assert.match(v.screen(), /Enter open/);
  v.send(enter);
  await settle();
  assert.match(v.screen(), /PgUp\/PgDn scroll/);
});

function wideFooter(v) {
  return v.pane.render(400).slice(-3, -1).join("\n");
}

async function fileRevisions(t, client) {
  const stored = { ...file, taskId: "A" };
  client.artifacts.artifactListJson = async () => ({ items: [stored] });
  client.artifacts.artifactShowJson = async r => r.cursor ? { artifact: { ...stored, versions: [{ ...stored, revision: 19n }] } }
    : { artifact: { ...stored, versions: [{ ...stored, revision: 20n }] }, nextCursor: "older" };
  const v = await pane(t, client);
  v.send("6");
  await settle();
  v.send(enter);
  await settle();
  v.send("}");
  assert(isSelected(v.screen(), "Load more"), v.screen());
  return v;
}

test("Enter opens the task of a file after its revisions are loaded from their row", async t => {
  const v = await fileRevisions(t, services());
  v.send(enter);
  await settle();
  assert.match(v.screen(), /r19/);
  assert.match(v.screen(), /Enter open A/);
  v.send(enter);
  await settle();
  assert.match(v.screen(), /\[Work\]/);
  v.send(tab, tab);
  assert.match(v.screen(), /Files 17/);
});

for (const [action, key] of [
  ["Enter loads more revisions", enter], ["Right loads more revisions", right],
  ["o opens the owner", "o"], ["clicking the o open A footer hint opens the owner", undefined],
]) {
  test("With the file revisions Load more row selected, " + action, async t => {
    const client = services();
    const shown = [];
    client.tasks.taskShowJson = async r => { shown.push([r.project, r.task]); return { task: detail }; };
    const v = await fileRevisions(t, client);
    assert.match(wideFooter(v), /→\/Enter load more.*o open A/);
    shown.length = 0;
    if (key === undefined) clickText(v, "o open A", 400);
    else v.send(key);
    await settle();
    if (key === enter || key === right) {
      assert(isSelected(v.screen(), /\br19\b/), v.screen());
      assert.match(wideFooter(v), /→\/Enter open A/);
      assert.doesNotMatch(wideFooter(v), /o open/);
      shown.length = 0;
      v.send("o");
      await settle();
    }
    assert.deepEqual(shown, [[project, "A"]]);
    assert.match(v.screen(), /\[4 Tasks\]/);
  });
}

test("a change notice after a move during a page read keeps the moved selection", async t => {
  const client = services();
  const { release } = held(client, [Array.from({ length: 20 }, (_, i) => task("T" + i)), [task("B")]]);
  const v = await taskPane(t, client);
  v.send(end, enter);
  await settle();
  v.send(pageUp);
  await settle();
  assert(isSelected(v.screen(), "Task T10"), v.screen());
  v.pane.refresh();
  await settle();
  release();
  await settle();
  assert.match(v.screen(), /11\/21(?!\+)/);
  assert(isSelected(v.screen(), "Task T10"), v.screen());
});

test("a page read that fails after a move leaves the details of the selection read", async t => {
  const client = services();
  const gate = Promise.withResolvers();
  client.tasks.taskListJson = async r => {
    if (r.limit !== 50n) return servedPage([]);
    if (!r.cursor) return servedPage([task("A"), task("C")], "next");
    await gate.promise;
    throw new Error("No second page");
  };
  client.tasks.taskShowJson = async r => ({ task: { ...detail, id: r.task, desc: "About " + r.task } });
  const v = await pane(t, client);
  v.send("4");
  await settle();
  v.send("]");
  await settle();
  v.send(down);
  await settle();
  gate.resolve();
  await settle();
  assert.match(v.screen(), /No second page/);
  assert.match(v.screen(), /About C/);
});

// A task list of two pages whose second fails on request, over details whose read number `failing` is refused.
function failingDetails(client, failing, secondPage) {
  let shows = 0;
  client.tasks.taskListJson = async r => {
    if (r.limit !== 50n) return servedPage([]);
    return r.cursor ? secondPage() : first(task("A"));
  };
  client.tasks.taskShowJson = async r => {
    if (++shows === failing) throw new Error("No details");
    return { task: { ...detail, id: r.task, desc: "Description " + shows } };
  };
}

test("a failed page read keeps its message over the read of details that had failed", async t => {
  const client = services();
  failingDetails(client, 1, () => { throw new Error("No second page"); });
  const v = await pane(t, client);
  v.send("4");
  await settle();
  assert.match(v.screen(), /No details/);
  v.send("]");
  await settle();
  assert.match(v.screen(), /No second page/);
  assert.match(v.screen(), /Description 2/);
});

test("a page read after a failed read of details reads the details again", async t => {
  const client = services();
  failingDetails(client, 2, () => servedPage([task("B")]));
  const v = await pane(t, client);
  v.send("4");
  await settle();
  v.pane.refresh();
  await settle();
  assert.match(v.screen(), /No details/);
  assert.match(v.screen(), /Description 1/);
  v.send("]");
  await settle();
  assert.match(v.screen(), /Task B/);
  assert.match(v.screen(), /Description 3/);
});

test("the palette offers its first page again after going offline", async t => {
  const client = services();
  const held = Promise.withResolvers();
  let reads = 0;
  client.tasks.taskListJson = async r => {
    if (!r.all || r.limit !== 50n) return servedPage([]);
    return ++reads === 1 ? held.promise : servedPage([task("B")]);
  };
  const v = await pane(t, client);
  v.send(":");
  await settle();
  v.pane.setOnline(false);
  assert.match(v.screen(), /Offline .*retry/);
  v.pane.setOnline(true);
  await settle();
  v.send(end);
  assert(isSelected(v.screen(), "Load more"), v.screen());
  v.send(enter);
  await settle();
  assert(isSelected(v.screen(), "Task B"), v.screen());
});

test("the palette reads its first page again after a failure that can pass", async t => {
  t.mock.timers.enable({ apis: ["setTimeout"] });
  const client = services();
  let reads = 0;
  client.tasks.taskListJson = async r => {
    if (!r.all || r.limit !== 50n) return servedPage([]);
    if (++reads === 1) throw new DOMException("Timeout", "TimeoutError");
    return servedPage([task("B")]);
  };
  const v = await pane(t, client);
  v.send(":");
  await settle();
  assert.match(v.screen(), /Timeout/);
  t.mock.timers.tick(READ_RETRY_MS[0]);
  await settle();
  assert.match(v.screen(), /Task B/);
  assert.doesNotMatch(v.screen(), /Timeout|Load more/);
});

test("a move during a refresh lets the refresh finish", async t => {
  const client = services();
  const gate = Promise.withResolvers();
  let reads = 0;
  client.tasks.taskListJson = async r => {
    if (r.limit !== 50n) return servedPage([]);
    if (++reads === 1) return servedPage([task("A"), task("B")]);
    await gate.promise;
    return servedPage([task("A"), task("B"), task("C")]);
  };
  client.tasks.taskShowJson = async r => ({ task: { ...detail, id: r.task, desc: "About " + r.task } });
  const v = await pane(t, client);
  v.send("4");
  await settle();
  v.pane.refresh();
  await settle();
  v.send(down);
  await settle();
  assert.match(v.screen(), /About B/);
  gate.resolve();
  await settle();
  assert.match(v.screen(), /Task C/);
  assert(isSelected(v.screen(), "Task B"), v.screen());
  assert.equal(reads, 2);
});

test("changes during the first read of an empty Timeline are followed", async t => {
  const client = services();
  const gate = Promise.withResolvers();
  let reads = 0;
  client.activity.timelineJson = async () => {
    if (++reads > 1) return servedPage([event("A")]);
    await gate.promise;
    return servedPage([]);
  };
  const v = await pane(t, client);
  v.send("3");
  await settle();
  v.pane.refresh();
  gate.resolve();
  await settle();
  assert.match(v.screen(), /Title A/);
  assert.doesNotMatch(v.screen(), /New activity/);
});

test("leaving the Timeline during a followed read keeps the notice of new activity", async t => {
  const client = services();
  const gate = Promise.withResolvers();
  let reads = 0;
  client.activity.timelineJson = async () => {
    if (++reads > 1) await gate.promise;
    return servedPage([event("A")]);
  };
  const v = await pane(t, client);
  v.send("3");
  await settle();
  v.pane.refresh();
  await settle();
  v.send("/", "a", enter);
  await settle();
  v.send(back);
  await settle();
  assert.match(v.screen(), /New activity/);
});

test("two links to one task keep their own focus over a refresh", async t => {
  const client = services();
  client.tasks.taskListJson = async r => servedPage(r.limit === 50n ? [task("A")] : []);
  client.tasks.taskLinksJson = async () => ({ items: [link("B"), link("B", "block")] });
  const v = await pane(t, client);
  v.send("4");
  await settle();
  v.send(enter, "}", "}");
  const focused = v.screen();
  assert(isSelected(focused, "Blocks"), focused);
  v.pane.refresh();
  await settle();
  assert.equal(v.screen(), focused);
});

// The rows of the open Actions menu that show a key.
function menuKeys(v) {
  return v.pane.render(106).map(line => line.match(/^│ (?:▌ |  )(\S+) {2,}(\S.*?) {2,}\w+ +│$/)).filter(Boolean).map(([, key, label]) => ({ key, label }));
}

test("the Flows Actions menu keeps the budget root first", async t => {
  const client = services();
  const child = { ...flow("B"), budgetRoot: "A" };
  client.flows.flowListJson = async r => r.state === "active" ? servedPage([child]) : empty();
  client.flows.flowStatusJson = async () => ({ flow: { ...child, openPasses: [], with() { return this; } } });
  const v = await pane(t, client);
  v.send("5");
  await settle();
  v.send("a");
  assert(isSelected(v.screen(), "Open A"), v.screen());
});

for (const [view, key] of [["Timeline", "3"], ["Files", "6"]]) for (const taskId of ["A", undefined]) {
  test("the " + view + " Actions menu starts on Open detail " + (taskId ? "before the owner" : "without an owner"), async t => {
    const client = services();
    const artifact = { ...file, taskId };
    client.artifacts.artifactListJson = async () => servedPage([artifact]);
    client.artifacts.artifactShowJson = async () => ({ artifact });
    const item = taskId ? event(taskId) : timelineEvent("artifact_remove", { project, artifact });
    client.activity.timelineJson = async r => r.task ? empty() : servedPage([item]);
    async function opened(...keys) {
      const v = await pane(t, client);
      v.send(key);
      await settle();
      v.send(...keys);
      await settle();
      return v;
    }
    const browsing = await opened();
    const list = browsing.screen();
    assert.match(list, /→\/Enter open/);
    assert.doesNotMatch(wideFooter(browsing), /o open/);
    const reader = await opened(enter);
    const expanded = reader.screen();
    assert(expanded.includes("[" + key + " " + view + "]"));
    assert.match(expanded, /PgUp\/PgDn scroll/);
    assert.doesNotMatch(wideFooter(reader), /o open/);
    if (taskId) assert(isSelected((await opened(enter, "a")).screen(), "Open A"));
    const menu = await opened("a");
    assert(isSelected(menu.screen(), "Open detail"), menu.screen());
    const entries = menuKeys(menu);
    assert.deepEqual(entries[0], { key: "Enter", label: "Open detail" });
    assert.equal(entries.some(item => item.key === "o"), !!taskId);
    for (const open of [enter, right]) assert.equal((await opened("a", open)).screen(), expanded);
    clickText(menu, "Open detail");
    await settle();
    assert.equal(menu.screen(), expanded);
    menu.send(back);
    await settle();
    assert.equal(menu.screen(), list);
    menu.send(f1);
    assert(isSelected(menu.screen(), "Open detail"));
    if (taskId) {
      assert.deepEqual(entries[1], { key: "o", label: "Open A" });
      const owner = (await opened("o")).screen();
      assert.match(owner, /\[4 Tasks\]/);
      assert.match(owner, /Task A/);
      assert.equal((await opened("a", down, enter)).screen(), owner);
      clickText(menu, "Open A");
      await settle();
      assert.equal(menu.screen(), owner);
      menu.send(back);
      await settle();
      assert.equal(menu.screen(), list);
    }
  });
}

for (const [name, item, keys] of [
  ["a task", task("A"), []], ["an open record", task("A"), [enter]],
  ["a decision", task("A", { type_: "decision", resolution: "open", options: ["East", "West"] }), []],
  ["an expanded decision", task("A", { type_: "decision", resolution: "open", options: Array.from({ length: 9 }, (_, i) => "Option " + (i + 1)) }), [enter]],
  ["an answered decision", task("A", { type_: "decision", resolution: "answered" }), []],
  ["the Timeline", undefined, []],
]) test("the menu of " + name + " shows the keys of the Keys list, and each runs its entry", async t => {
  const client = services();
  client.tasks.taskListJson = async r => servedPage(item && r.limit === 50n ? [item] : []);
  client.decisions.taskDecisionsJson = async r => servedPage(r.task ? [] : [task("A", item)]);
  client.tasks.taskShowJson = async () => ({ task: { ...detail, ...item } });
  client.activity.timelineJson = async r => r.task ? empty() : servedPage([event("A")]);
  const place = !item ? "3" : item.type_ === "decision" ? "2" : "4";
  async function opened(...more) {
    const v = await pane(t, client);
    v.send(place);
    await settle();
    v.send(...keys);
    await settle();
    v.send(...more);
    await settle();
    return v;
  }
  const entries = menuKeys(await opened("a"));
  assert(entries.length > 5);
  const expected = {
    "a task": [["e", "Edit fields"], ["s", "Change status"], ["L", "Append root log"], ["N", "New task"]],
    "an open record": [["Enter", "Back to list"], ["c", "Add note"], ["x", "Archive branch"]],
    "a decision": [["Enter", "Open detail"], ["w", "Write answer"]],
    "an expanded decision": [["1–9", "Choose option"], ["w", "Write answer"]],
    "an answered decision": [["R", "Reopen"]],
    "the Timeline": [["L", "Toggle logs"], ["f", "Filters"], ["o", "Open A"]],
  };
  for (const [key, label] of expected[name]) assert(entries.some(row => row.key === key && row.label === label), label);
  const listed = helpRows.flatMap(row => row.ids.map(keyLabel));
  for (const { key, label } of entries) {
    const chosen = await opened("a", ...Array(await position(label)).fill(down), enter);
    if (key === "1–9") {
      assert.match(chosen.screen(), /▸ 1  Option 1/);
      for (let i = 1; i <= 9; i++) {
        const frame = (await opened(String(i))).screen();
        assert(frame.includes("▸ " + i + "  Option " + i), frame);
      }
      continue;
    }
    assert(listed.includes(key), key + " " + label);
    const input = { Enter: enter, Bksp: back, Tab: tab, "Shift+Tab": shiftTab }[key] ?? key;
    assert.equal((await opened(input)).screen(), chosen.screen(), key + " " + label);
  }
  async function position(label) {
    const v = await opened("a");
    for (let i = 0; ; i++) {
      if (isSelected(v.screen(), label)) return i;
      assert(i < 40, label);
      v.send(down);
    }
  }
});

test("] on Load more during a refresh keeps the changes and selects the first added task", async t => {
  const client = services();
  const gate = Promise.withResolvers();
  let heads = 0;
  client.tasks.taskListJson = async r => {
    if (r.limit !== 50n) return servedPage([]);
    if (r.cursor) return servedPage([task("B")], "third");
    if (++heads === 2) await gate.promise;
    return first(task("A", { title: heads === 1 ? "Before" : "After" }));
  };
  const v = await pane(t, client);
  v.send("4");
  await settle();
  v.pane.refresh();
  await settle();
  v.send(end, "]");
  await settle();
  assert(isSelected(v.screen(), "Task B"), v.screen());
  assert.match(v.screen(), /After/);
  assert.doesNotMatch(v.screen(), /Before/);
});
