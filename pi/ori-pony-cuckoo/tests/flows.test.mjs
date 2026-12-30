import assert from "node:assert/strict";
import { mkdir, rename } from "node:fs/promises";
import { join } from "node:path";
import test from "node:test";
import { Author, Daemon, FlowService, ProjectService, TaskService, TextChange, input } from "ori-api";
import { fixture } from "../../tests/fixture.mjs";
import { flowSection } from "../dist/flows.js";

const project = "/work";
const task = "ORI-T-8";
const generation = 7n;

function ledger() {
  const observed = Date.now();
  const at = minutes => new Date(observed - minutes * 60_000).toISOString();
  const since = at(5);
  const flow = { state: "waiting", since, revision: 5 };
  const summary = { taskId: task, ...flow, title: "Task", ancestors: [], ancestorsOmitted: 0 };
  const context = {
    task: { id: task, rootId: task, type: "task", title: "Task", status: "planned", revision: 4,
      historical: false, archived: false, reasonTruncated: false },
    flow: { ...flow, wait: { key: "owner", reason: "Which?" }, budgetRoot: task, budgetRevision: 9,
      budget: { used: 5, cap: 9, adopted: 2, open: 1 } },
    historyCursor: "pinned", decisions: [], blockers: [], findings: [], evidence: [],
    openPasses: [{ round: 5, key: "retry", keyTruncated: false, assignment: "Retry", assignmentTruncated: false }],
  };
  const events = [];
  function event(type, recordedAt, payload, fields) {
    events.unshift({ id: events.length + 1, taskId: task, type, recordedAt, payload, ...fields });
  }
  const change = (type, time, previousState, state) => event(type, time, { FlowChange: { instance: 2, previousState, state } });
  const pass = (type, minutes, round, key) => event(type, at(minutes), { Pass: { key, round, assignment: "Inspect" } });
  const log = (minutes, lens, verdict) => event("log", at(minutes), { Log: { text: "review: pass" } }, { lens, verdict });
  log(90, "style", "fail");
  event("flow_retired", at(80), { Retirement: { retiredInstance: 1, root: task } });
  change("flow_start", at(60), "absent", "running");
  pass("flow_pass_reserve", 55, 3, "plan");
  pass("flow_pass_reserve", 50, 4, "review");
  change("flow_pause", at(45), "running", "paused");
  pass("flow_pass_finish", 43, 4, "review");
  pass("flow_pass_finish", 40, 3, "plan");
  change("flow_resume", at(36), "paused", "running");
  log(32, "style", "fail");
  log(29, "style", "pass");
  log(25, "other", undefined);
  event("updated", at(22), { Update: { patch: { verdict: { value: "blocked" } } } }, { lens: "UX", verdict: "blocked", newVerdict: "blocked" });
  event("updated", at(20), { Update: { patch: { lens: { value: "style" } } } }, { lens: "style", verdict: "blocked" });
  pass("flow_pass_reserve", 15, 5, "retry");
  change("flow_await", since, "running", "waiting");
  const reads = [];
  const replies = {
    flowList: () => ({ items: [summary], unavailable: [] }),
    taskContext: () => context,
    taskHistory: () => ({ taskId: task, events }),
  };
  const signal = new AbortController().signal;
  const client = new Daemon("65531", async (url, { body }) => {
    const method = new URL(url).pathname.split("/").at(-1);
    const query = JSON.parse(body);
    reads.push({ method, ...query });
    const value = replies[method](query);
    return value instanceof Response ? value : Response.json({ project, generation: Number(generation), ...value });
  }).client(signal);
  const read = () => flowSection({ client, project, generation, signal, populated: true });
  return { context, summary, events, replies, reads, read };
}

function verify(section, id) {
  assert.match(section.heading, /^Flows · observed \d\d:\d\d · partial$/);
  assert(section.lines[0].startsWith(id + " ◐ Waiting · 3 local rounds · 1 open"));
  const lines = section.lines.join("\n");
  assert.match(lines, /Budget 5\/9r .*2 adopted/);
  assert.match(lines, /Reviews 3 · 1 recheck · 2 open findings/);
  assert.match(lines, /await: owner.*Which\?/s);
  return lines;
}

test("pinned pages across ties and retirement: overlapping reservations, not worker or running time", async () => {
  const { context, events, replies, reads, read } = ledger();
  const finding = id => ({ id, revision: 1, title: "Error", titleTruncated: false, affected: task, findingKind: "defect", status: "planned" });
  replies.taskContext = ({ cursor }) => cursor
    ? { ...context, findings: [finding("F-2")], openPasses: [] }
    : { ...context, findings: [finding("F-1")], nextCursor: "more" };
  replies.taskHistory = ({ cursor }) => cursor === context.historyCursor
    ? { taskId: task, events: events.slice(0, 8), nextCursor: "earlier" }
    : { taskId: task, events: events.slice(8), nextCursor: "retired" };
  events.find(e => e.type === "flow_pause").recordedAt = events.find(e => e.payload.Pass?.key === "review" && e.type === "flow_pass_reserve").recordedAt;
  const lines = verify(await read(), task);
  assert.match(lines, /Elapsed 1h · waiting 5m · paused 14m/);
  assert.match(lines, /Pass activity 30m · overlaps counted once/);
  assert.equal(reads[0].state, "active");
  assert.deepEqual(reads.filter(r => r.method === "taskHistory").map(r => r.cursor), ["pinned", "earlier"]);
  assert(reads.every(r => r.project === project && (r.method === "flowList" || r.task === task)));
});

test("private ledger: idempotent retry, explicit logs and task edits, live findings and adopted rounds", async t => {
  const { client, project } = await fixture(t);
  const author = new Author("owner", undefined, undefined);
  const add = fields => client.tasks.taskAddJson(input(TaskService.methods.taskadd.In, { project, author, ...fields }));
  const { task: { id } } = await add({ type: "task", title: "Work" });
  const target = { project, task: id, author };
  const { flows, tasks } = client;
  const methods = FlowService.methods;
  await flows.flowStartPassJson(input(methods.flowstartpass.In, { ...target, used: 2n, cap: 9n, key: "plan", assignment: "Plan" }));
  const key = "review".repeat(1500); // Both endpoints need a field continuation.
  const review = input(methods.flowpassreserve.In, { ...target, key, assignment: "Inspect" });
  await flows.flowPassReserveJson(review);
  await flows.flowPassReserveJson(review);
  await flows.flowPassFinishJson(input(methods.flowpassfinish.In, { ...target, key: "plan", outcome: "Done" }));
  await flows.flowPassAdvanceJson(input(methods.flowpassadvance.In, { ...target, key, outcome: "Retry", nextKey: "retry", assignment: "Retry" }));
  for (const verdict of ["fail", "pass", undefined])
    await tasks.taskLogJson(input(TaskService.methods.tasklog.In, { ...target, lens: "style", verdict, text: "review: pass" }));
  await tasks.taskUpdateJson(input(TaskService.methods.taskupdate.In, { ...target, lens: new TextChange("UX"), verdict: new TextChange("blocked") }));
  await tasks.taskUpdateJson(input(TaskService.methods.taskupdate.In, { ...target, lens: new TextChange("style") }));
  await add({ type: "defect", parent: id, title: "First" });
  await add({ type: "backlog_item", parent: id, title: "Second" });
  await flows.flowAwaitJson(input(methods.flowawait.In, { ...target, waitKey: "owner", reason: "Which?" }));
  const { generation } = await tasks.taskListJson(input(TaskService.methods.tasklist.In, { project, root: true }));
  const section = await flowSection({ client, project, generation, signal: new AbortController().signal, populated: true });
  const lines = verify(section, id);
  assert(!lines.includes("—"));
});

test("a transferred flow keeps verified destination context without attributing old addresses", async t => {
  const { client, project, dir } = await fixture(t);
  const author = new Author("owner", undefined, undefined);
  const toProject = join(dir, "destination");
  await mkdir(toProject);
  await client.projects.projectAddJson(input(ProjectService.methods.projectadd.In, { project: toProject, key: "DST" }));
  const { task: { id } } = await client.tasks.taskAddJson(input(TaskService.methods.taskadd.In, { project, author, type: "task", title: "Move" }));
  const target = { project, task: id, author };
  await client.flows.flowStartPassJson(input(FlowService.methods.flowstartpass.In, { ...target, key: "review", assignment: "Inspect", used: 0n, cap: 4n }));
  await client.flows.flowAwaitJson(input(FlowService.methods.flowawait.In, { ...target, reason: "Release?" }));
  await client.tasks.taskAddJson(input(TaskService.methods.taskadd.In, { project, author, type: "defect", parent: id, title: "Bug" }));
  const moved = await client.tasks.taskMoveJson(input(TaskService.methods.taskmove.In, { ...target, toProject, requestKey: "move" }));
  const destination = { project: toProject, task: moved.task.id };
  assert.notEqual(destination.task, id);
  const context = await client.tasks.taskContextJson(input(TaskService.methods.taskcontext.In, destination));
  const { events } = await client.tasks.taskHistoryJson(input(TaskService.methods.taskhistory.In, { ...destination, cursor: context.historyCursor }));
  assert(events.some(e => e.taskId === id));
  const section = await flowSection({ client, project: toProject, generation: context.generation, signal: new AbortController().signal, populated: true });
  assert.equal(section.lines[0], `${destination.task} ◐ Waiting · — local rounds · 1 open`);
  const lines = section.lines.join("\n");
  assert.match(lines, /Budget 1\/4r/);
  assert.match(lines, /Pass activity —/);
  assert.match(lines, /Reviews — · 1 open finding/);
  assert.match(lines, /Release\?/);
  assert(!lines.includes(id));
});

test("a repeated explicit verdict uses the task lens, not an unrelated log or a lens-only edit", async t => {
  const { client, project } = await fixture(t);
  const author = new Author("owner", undefined, undefined);
  const { task: { id } } = await client.tasks.taskAddJson(input(TaskService.methods.taskadd.In, { project, author, type: "task", title: "Inspect" }));
  const target = { project, task: id, author };
  const update = fields => client.tasks.taskUpdateJson(input(TaskService.methods.taskupdate.In, { ...target, ...fields }));
  async function lines() {
    const { generation } = await client.tasks.taskContextJson(input(TaskService.methods.taskcontext.In, { project, task: id }));
    const section = await flowSection({ client, project, generation, signal: new AbortController().signal, populated: true });
    return section.lines.join("\n");
  }
  await client.flows.flowStartJson(input(FlowService.methods.flowstart.In, target));
  const verdict = new TextChange("pass");
  await update({ lens: new TextChange("UX"), verdict });
  await client.tasks.taskLogJson(input(TaskService.methods.tasklog.In, { ...target, text: "Notes", lens: "style" }));
  await update({ verdict });
  assert.match(await lines(), /Reviews 2 · 1 recheck/);
  await update({ lens: new TextChange("style") });
  await update({ verdict });
  assert.match(await lines(), /Reviews 3 · 1 recheck/);
  await update({ lens: new TextChange(undefined) });
  await update({ verdict });
  assert.match(await lines(), /Reviews 4 · — rechecks/);
});

test("replacing a private project between context and history cannot mix generations with the same number", async t => {
  const { client, project, dir, port } = await fixture(t);
  const author = new Author("owner", undefined, undefined);
  const create = () => client.tasks.taskAddJson(input(TaskService.methods.taskadd.In, { project, author, type: "task", title: "Work" }));
  const { task: { id } } = await create();
  const target = { project, author, task: id };
  await client.flows.flowStartJson(input(FlowService.methods.flowstart.In, target));
  const query = input(TaskService.methods.taskcontext.In, { project, task: id });
  const before = await client.tasks.taskContextJson(query);
  async function replace() {
    await client.projects.projectRemoveJson(input(ProjectService.methods.projectremove.In, { project }));
    await rename(join(project, ".ori"), join(dir, "previous"));
    await client.projects.projectAddJson(input(ProjectService.methods.projectadd.In, { project, key: "ORI" }));
    await create();
    await client.tasks.taskLogJson(input(TaskService.methods.tasklog.In, { ...target, text: "Different history" }));
    return client.tasks.taskContextJson(query);
  }
  const signal = new AbortController().signal;
  const cursors = [];
  let replacement;
  const changing = new Daemon(port, async (url, options) => {
    if (url.endsWith("/taskHistory")) {
      cursors.push(JSON.parse(options.body).cursor);
      replacement ??= replace();
      await replacement;
    }
    return fetch(url, options);
  }).client(signal);
  const scope = { project, generation: before.generation, signal, populated: true };
  const mixed = await flowSection({ ...scope, client: changing });
  assert.deepEqual(cursors, [before.historyCursor]);
  const after = await replacement;
  assert.equal(after.generation, before.generation);
  assert.notEqual(after.historyCursor, before.historyCursor);
  assert.equal(after.flow.state, "absent");
  assert.deepEqual(mixed.lines, [id + " · unavailable"]);
  const empty = await flowSection({ ...scope, client });
  assert.match(empty.heading, /partial/);
  assert.deepEqual(empty.lines, ["No flows observed"]);
});

test("discovery is bounded and paged; a gap in one task does not hide the other observations", async () => {
  const { summary, context, reads, replies, read } = ledger();
  const more = Array.from({ length: 7 }, (_, index) => ({ ...summary, taskId: `ORI-T-${index + 1}` }));
  replies.flowList = ({ cursor }) => cursor
    ? { items: more, nextCursor: "beyond limit", unavailable: [] }
    : { items: [summary], nextCursor: "more", unavailable: [] };
  replies.taskContext = query => query.task === task ? context : new Response("offline", { status: 503 });
  const section = await read();
  assert.match(section.lines[0], /3 local rounds · 1 open/);
  assert.equal(section.lines.filter(line => line.includes("unavailable")).length, more.length);
  assert.deepEqual(reads.filter(r => r.method === "flowList").map(r => r.cursor), [null, "more"]);
  assert.equal(reads.filter(r => r.method === "taskContext").length, 8);
  assert.match(section.lines.at(-1), /not shown/);
});

test("a wider evidence group proves both lists exhausted; a shared budget and long wait stay separate", async () => {
  const { context, summary, reads, read } = ledger();
  context.task.parent = context.task.rootId = context.flow.budgetRoot = summary.budgetRoot = "ORI-T-1";
  context.flow.budget.open = 3;
  context.flow.wait = { key: "key".repeat(50), reason: "Check\n\u001b[31mthis\u001b[0m" };
  context.evidence = [1, 2].map(i => ({ eventId: `log${i}`, taskId: task, type: "log", truncated: false }));
  context.nextCursor = "logs only";
  const section = await read();
  assert.equal(reads.filter(r => r.method === "taskContext").length, 1);
  assert.match(section.lines[0], /3 local rounds · 1 open/);
  assert.match(section.lines[1], /shared ORI-T-1/);
  assert.equal(section.lines.at(-1), "Reason: Check this");
});

test("an incomplete list never becomes a total, even if the other list has a complete history", async () => {
  const { context, replies, reads, read } = ledger();
  let count = 0;
  replies.taskContext = () => ({ ...context, openPasses: [{ ...context.openPasses[0], round: ++count }],
    findings: [{ id: `F-${count}`, revision: 1, title: "Bug", titleTruncated: false, affected: task, findingKind: "defect", status: "planned" }],
    nextCursor: `more-${count}` });
  const incomplete = (await read()).lines.join("\n");
  assert.equal(reads.filter(r => r.method === "taskContext").length, 8);
  assert.match(incomplete, /— open\n/);
  assert.match(incomplete, /Pass activity —/);
  assert.match(incomplete, /Reviews 3 · 1 recheck · — open findings/);
  replies.taskContext = () => context;
  replies.taskHistory = () => ({ taskId: task, events: [], nextCursor: `older-${++count}` });
  reads.length = 0;
  const stopped = (await read()).lines.join("\n");
  assert.equal(reads.filter(r => r.method === "taskHistory").length, 8);
  assert.match(stopped, /— local rounds · 1 open/);
  assert.match(stopped, /Reviews — · 0 open findings/);
});

test("foreign, historical or changed contexts never contribute data even with a matching project generation", async () => {
  const { context, replies, read } = ledger();
  for (const value of [
    { project: "/other" }, { generation: 8 }, { task: { ...context.task, id: "OTH-T-8" } },
    { task: { ...context.task, historical: true } }, { flow: { ...context.flow, revision: 6 } },
    { flow: { ...context.flow, state: "absent" } }, { flow: { ...context.flow, budgetRoot: "OTHER" } },
  ]) {
    replies.taskContext = () => ({ ...context, ...value });
    assert.deepEqual((await read()).lines, [task + " · unavailable"]);
  }
  replies.flowList = () => ({ generation: 8, unavailable: [], items: [] });
  assert.deepEqual((await read()).lines, ["Flow list unavailable"]);
});

test("a verdict after the observation cutoff cannot contribute to the displayed totals", async t => {
  const now = Date.now();
  t.mock.timers.enable({ apis: ["Date"], now });
  const { events, read } = ledger();
  events.unshift({ id: events[0].id + 1, taskId: task, type: "log", recordedAt: new Date(now + 1).toISOString(),
    lens: "style", verdict: "pass", payload: { Log: { text: "Rechecked" } } });
  const section = await read();
  assert.match(section.heading, /partial/);
  assert.match(section.lines.join("\n"), /Reviews —/);
});

test("broken pass endpoints, truncated keys and wrong instances are not credited as activity", async () => {
  for (const breakHistory of [
    ({ context }) => { context.openPasses[0].round = 6; },
    ({ context }) => { context.openPasses[0].keyTruncated = true; },
    ({ events }) => { events.find(e => e.type === "flow_pass_finish").payload.Pass.key = "other"; },
    ({ events }) => { delete events.find(e => e.type === "flow_pass_reserve").recordedAt; },
    ({ events }) => { events.find(e => e.type === "flow_start").payload.FlowChange.instance = 1; },
    ({ events }) => { events.splice(events.findIndex(e => e.type === "flow_start"), 1); },
    ({ events }) => { events[0].recordedAt = events.at(-1).recordedAt; },
  ]) {
    const broken = ledger();
    breakHistory(broken);
    assert.match((await broken.read()).lines.join("\n"), /Pass activity —/);
  }
});
