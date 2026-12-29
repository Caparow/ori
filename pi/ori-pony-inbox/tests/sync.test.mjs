import assert from "node:assert/strict";
import { readFile, stat } from "node:fs/promises";
import { join } from "node:path";
import test from "node:test";
import { Answer_Literal, Author, DecisionService, input, pages, Refusal, TaskService } from "ori-api";
import { fixture } from "../../tests/fixture.mjs";
import { Sync } from "../dist/sync.js";

const owner = new Author("owner", undefined, undefined);
const agent = new Author("agent", "pi", "session");

async function setup(t) {
  const { client, project, port, dir } = await fixture(t);
  assert.notEqual(port, "7319");
  const nativeProject = "native";
  const items = [];
  const warnings = [];
  const path = join(dir, "links.sqlite");
  const store = {
    project: nativeProject,
    storageKey: "store",
    generation: () => items.map(q => q.revision).join("."),
    list() {
      assert.equal(arguments.length, 0);
      return structuredClone(items);
    },
    get(id) {
      assert.equal(arguments.length, 1);
      return this.list().find(item => item.id === id);
    },
    ask(ask) {
      assert.equal(arguments.length, 1);
      const found = items.find(q => q.sessionId === ask.sessionId && q.toolCallId === ask.toolCallId);
      if (found) return found;
      const number = items.length + 1;
      const q = { ...ask, id: "Q" + number, number, project: nativeProject, revision: 1, createdAt: new Date().toISOString(),
        kind: "question", status: "pending", activity: [], answer: null };
      items.push(q);
      return q;
    },
    resolve(id, revision, change) {
      assert.equal(arguments.length, 3);
      const q = items.find(q => q.id === id);
      if (q.revision !== revision) throw new Error("CAS conflict");
      if (change.answer?.length > 16_000) throw Object.assign(new Error("Answer exceeds limit"), { code: "validation" });
      return Object.assign(q, { answer: null, ...change, revision: revision + 1 });
    },
  };
  const ask = (question, fields) => store.ask({ sessionId: "native-session", toolCallId: question,
    question, options: [], recommended: [], context: "", recommendation: "", ...fields });
  const change = (q, status, answer) => store.resolve(q.id, q.revision, { status, answer: answer ?? null });
  const discuss = (q, kind) => {
    q.activity.push({ kind, revision: ++q.revision });
    if (kind !== "comment") q.status = kind === "block" ? "blocked" : "pending";
  };
  const start = () => new Sync({ project, path, store, warn: m => warnings.push(m) });
  let sync = start();
  t.after(() => sync.close());
  const restart = () => { sync.close(); sync = start(); };
  const run = () => sync.run(client, new AbortController().signal);
  const add = async (title, fields) => (await client.tasks.taskAddJson(input(TaskService.methods.taskadd.In,
    { author: agent, project, type: "decision", title, ...fields }))).task.id;
  const show = async task => (await client.tasks.taskShowJson(input(TaskService.methods.taskshow.In, { project, task }))).task;
  const answer = async (task, text, author) => client.decisions.taskAnswerJson(input(DecisionService.methods.taskanswer.In,
    { project, author, task, answer: new Answer_Literal(text) }));
  const list = async () => (await pages(cursor =>
    client.decisions.taskDecisionsJson(input(DecisionService.methods.taskdecisions.In, { project, cursor }))))
    .flatMap(page => page.items);
  return { run, restart, start, add, show, answer, list, ask, change, discuss, client, project, store, items, warnings, path };
}

test("first-use cutoff and blocked imports survive interruption before the first add", async t => {
  const f = await setup(t);
  f.change(f.ask("History"), "answered", "old");
  const first = f.ask("Pending");
  const blocked = f.ask("Waiting");
  f.discuss(blocked, "block");
  const add = f.client.tasks.taskAddJson;
  f.client.tasks.taskAddJson = async () => { throw new Error("interrupted"); };
  await assert.rejects(f.run(), /interrupted/);
  f.client.tasks.taskAddJson = add;
  f.restart();
  f.change(first, "answered", "offline");
  f.change(blocked, "dismissed");
  const newer = f.ask("Between polls");
  f.change(newer, "answered", "1");
  f.change(newer, "answered", "edited");
  const other = f.start();
  t.after(() => other.close());
  await Promise.all([f.run(), other.run(f.client, new AbortController().signal)]);
  await f.run();
  const all = await f.list();
  assert.equal(all.length, 3);
  assert.deepEqual(Object.fromEntries(all.map(q => [q.title, q.answer])),
    { Pending: "offline", Waiting: undefined, "Between polls": "edited" });
  assert.equal(f.items.length, 4);
  assert.deepEqual(f.warnings, []);
});

test("lost add receipt replays immutable inputs and key, then imports the current literal answer", async t => {
  const f = await setup(t);
  const q = f.ask("Pick one\nwith detail", { options: ["same", "same"], recommended: [2],
    context: "private context", recommendation: "private note" });
  const add = f.client.tasks.taskAddJson.bind(f.client.tasks);
  const calls = [];
  f.client.tasks.taskAddJson = async args => {
    calls.push(args);
    const receipt = await add(args);
    if (calls.length === 1) throw new Error("lost add");
    return receipt;
  };
  await assert.rejects(f.run(), /lost add/);
  f.restart();
  f.change(q, "answered", "2");
  await f.run();
  await f.run();
  assert.deepEqual(calls, [calls[0], calls[0]]);
  const all = await f.list();
  assert.equal(all.length, 1);
  const task = await f.show(all[0].id);
  assert.equal(task.answer, "2");
  assert.equal(task.chosenOption, undefined);
  assert.equal(task.answerer.kind, "owner");
  assert.equal(task.author.session, q.sessionId);
  assert.equal(task.title, "Pick one with detail");
  assert.deepEqual(task.options, []);
  for (const text of [q.question, q.context, q.recommendation, "1. same\n2. same", "Recommended: 2"]) assert(task.desc.includes(text));
  assert.equal((await stat(f.path)).mode & 0o777, 0o600);
  assert(!(await readFile(f.path)).includes("private"));
});

test("allow gapless discussion, preserve withdrawal after a lost resolve receipt", async t => {
  const f = await setup(t);
  const q = f.ask("Original");
  f.discuss(q, "block");
  await f.run();
  const [{ id }] = await f.list();
  await f.answer(id, "exact ".repeat(800), owner);
  await f.run();
  assert.equal(q.status, "blocked");
  f.discuss(q, "unblock");
  f.discuss(q, "comment");
  const resolve = f.store.resolve;
  f.store.resolve = (...args) => { resolve(...args); throw new Error("lost resolve"); };
  await assert.rejects(f.run(), /lost resolve/);
  assert.equal(q.answer, "exact ".repeat(800));
  f.store.resolve = resolve;
  f.change(q, "pending");
  f.discuss(q, "comment");
  f.restart();
  await f.run();
  f.restart();
  await f.run();
  assert.equal(q.status, "pending");
  assert.equal(f.warnings.length, 1);
});

test("an unrelated note permits verified rebind, an answer and reopen supersede unchanged text", async t => {
  const f = await setup(t);
  const id = await f.add("Original");
  const note = await f.add("Note only");
  await f.run();
  const [old, current] = f.items;
  f.change(old, "answered", "obsolete");
  f.change(current, "answered", "still current");
  await f.client.tasks.taskNoteJson(input(TaskService.methods.tasknote.In, { project: f.project, task: note, author: agent, text: "Note" }));
  await f.answer(id, "intervening", owner);
  await f.client.tasks.taskReopenJson(input(TaskService.methods.taskreopen.In,
    { project: f.project, task: id, author: owner, reason: "again" }));
  f.restart();
  await f.run();
  await f.run();
  assert.equal((await f.show(note)).answer, "still current");
  assert.equal((await f.show(id)).resolution, "open");
  assert.equal(f.items.length, 3);
  assert.equal(f.items[2].question, old.question);
  assert.notEqual(f.items[2].toolCallId, old.toolCallId);
  assert.equal(f.warnings.length, 1);
});

test("a native answer winning a resolve CAS race remains untouched and is reported once", async t => {
  const f = await setup(t);
  const id = await f.add("Concurrent");
  await f.run();
  const [q] = f.items;
  await f.answer(id, "Ori", owner);
  const resolve = f.store.resolve;
  f.store.resolve = (...args) => {
    f.store.resolve = resolve;
    f.change(q, "answered", "Inbox");
    return resolve(...args);
  };
  await assert.rejects(f.run(), /CAS conflict/);
  await f.run();
  f.restart();
  await f.run();
  assert.equal(q.answer, "Inbox");
  assert.equal((await f.show(id)).answer, "Ori");
  assert.equal(f.warnings.length, 1);
});

test("refuse agent answers, incomplete history, and a reopen during owner verification", async t => {
  const f = await setup(t);
  const ids = [await f.add("Agent"), await f.add("Missing"), await f.add("Changed")];
  await f.run();
  for (const id of ids) await f.answer(id, "reply", id === ids[0] ? agent : owner);
  const timeline = f.client.activity.timelineJson.bind(f.client.activity);
  f.client.activity.timelineJson = async args => {
    const page = await timeline(args);
    if (args.task === ids[1]) return { ...page, items: [], unavailable: [] };
    if (args.task === ids[2]) await f.client.tasks.taskReopenJson(input(TaskService.methods.taskreopen.In,
      { project: f.project, task: args.task, author: owner, reason: "withdrawn" }));
    return page;
  };
  await f.run();
  assert.deepEqual(f.items.map(q => q.status), ["pending", "pending", "pending"]);
  assert.equal(f.warnings.length, 3);
});

test("paginated publication recovers a lost ask and replaces an edited decision once", async t => {
  const f = await setup(t);
  const first = await f.add("First");
  await f.add("Second");
  await f.add("Third");
  const list = f.client.decisions.taskDecisionsJson.bind(f.client.decisions);
  f.client.decisions.taskDecisionsJson = args => list(args.with({ limit: 1n }));
  const ask = f.store.ask;
  f.store.ask = (...args) => { ask(...args); throw new Error("lost ask"); };
  await assert.rejects(f.run(), /lost ask/);
  f.store.ask = ask;
  f.restart();
  await f.run();
  assert.deepEqual(f.items.map(q => q.question.split(" ")[1]), ["First", "Second", "Third"]);
  await f.client.tasks.taskUpdateJson(input(TaskService.methods.taskupdate.In,
    { project: f.project, task: first, author: agent, title: "Revised" }));
  await f.run();
  await f.run();
  assert.equal(f.items.length, 4);
  assert.equal(f.items[0].status, "dismissed");
  assert.equal(f.items[3].question, first + " Revised");
});

test("a second session importing during the first session's scan does not create a duplicate Q", async t => {
  const f = await setup(t);
  const other = f.start();
  t.after(() => other.close());
  const list = f.client.decisions.taskDecisionsJson.bind(f.client.decisions);
  f.client.decisions.taskDecisionsJson = async args => {
    f.client.decisions.taskDecisionsJson = list;
    f.ask("Concurrent");
    await other.run(f.client, new AbortController().signal);
    return list(args);
  };
  await f.run();
  await f.run();
  assert.equal(f.items.length, 1);
});

test("one oversized owner answer does not prevent subsequent delivery", async t => {
  const f = await setup(t);
  const tooLong = await f.add("First");
  const short = await f.add("Second");
  await f.run();
  await f.answer(tooLong, "z".repeat(16_001), owner);
  await f.answer(short, "ok", owner);
  await f.run();
  await f.run();
  assert.deepEqual(f.items.map(q => q.answer), [null, "ok"]);
  assert.equal(f.warnings.length, 1);
  assert(f.warnings[0].includes(tooLong) && f.warnings[0].includes("/ori"));
});

test("answered edits and withdrawal require review, including dismissal", async t => {
  const f = await setup(t);
  const q = f.ask("Native");
  await f.run();
  f.change(q, "answered", "agreed");
  await f.run();
  await f.run();
  f.change(q, "answered", "changed");
  await f.run();
  f.change(q, "dismissed");
  await f.run();
  await f.run();
  assert.equal((await f.list())[0].answer, "agreed");
  assert.equal(f.warnings.length, 2);
});

test("title controls are flattened without losing the original question or stalling the next import", async t => {
  const f = await setup(t);
  const q = f.ask("Accept\tchanges?\u007f");
  f.ask("Next");
  await f.run();
  const tasks = await f.list();
  assert.deepEqual(tasks.map(task => task.title), ["Accept changes? ", "Next"]);
  assert.equal((await f.show(tasks[0].id)).desc, q.question);
});

test("a refused parent answer waits for the child without stalling unrelated decisions", async t => {
  const f = await setup(t);
  const parent = await f.add("Parent");
  const child = await f.add("Child", { parent });
  const other = await f.add("Unrelated");
  await f.run();
  for (const q of f.items) f.change(q, "answered", "ok");
  await f.run();
  assert.equal((await f.show(other)).answer, "ok");
  assert.equal((await f.show(child)).answer, "ok");
  assert.equal((await f.show(parent)).answer, undefined);
  assert.equal(f.warnings.length, 1);
  assert(f.warnings[0].includes(parent) && f.warnings[0].includes("Q1"));
  await f.run();
  assert.equal((await f.show(parent)).answer, "ok");
  assert.equal(f.warnings.length, 1);
});

test("publishing either side of a note in two sessions yields one question", async t => {
  const f = await setup(t);
  const other = f.start();
  t.after(() => other.close());
  const show = f.client.tasks.taskShowJson.bind(f.client.tasks);
  for (const noteFirst of [true, false]) {
    const id = await f.add("Race");
    const note = () => f.client.tasks.taskNoteJson(input(TaskService.methods.tasknote.In,
      { project: f.project, task: id, author: agent, text: "note" }));
    f.client.tasks.taskShowJson = async args => {
      const result = await show(args);
      if (args.task === id) {
        f.client.tasks.taskShowJson = show;
        if (noteFirst) await note();
        await other.run(f.client, new AbortController().signal);
        if (!noteFirst) await note();
      }
      return result;
    };
    await f.run();
    await f.run();
    assert.equal(f.items.filter(q => q.question.startsWith(id + " ")).length, 1);
  }
});

test("archive retires the old question even when a branch is restored before polling", async t => {
  const f = await setup(t);
  const root = await f.add("Root", { type: "task" });
  const id = await f.add("Child", { parent: root });
  const fields = { project: f.project, task: root, author: owner };
  for (const poll of [true, false]) {
    await f.run();
    const previous = f.items.at(-1);
    await f.client.tasks.taskArchiveJson(input(TaskService.methods.taskarchive.In,
      { ...fields, archiveDisposition: "cancelled" }));
    if (poll) {
      await f.run();
      assert.equal(previous.status, "dismissed");
    } else f.change(previous, "answered", "obsolete");
    await f.client.tasks.taskReopenJson(input(TaskService.methods.taskreopen.In, fields));
    f.restart();
    await f.run();
    assert.equal((await f.show(id)).answer, undefined);
    assert.notEqual(f.items.at(-1).id, previous.id);
    assert.equal(f.items.at(-1).status, "pending");
  }
});

test("a verified unrelated revision needs no repeated reads, and still checks later answers", async t => {
  const f = await setup(t);
  const task = await f.add("Stable");
  await f.run();
  await f.client.tasks.taskNoteJson(input(TaskService.methods.tasknote.In, { project: f.project, task, author: agent, text: "note" }));
  await f.run();
  const show = f.client.tasks.taskShowJson;
  f.client.tasks.taskShowJson = async () => assert.fail("unnecessary repeat task read");
  await f.run();
  f.client.tasks.taskShowJson = show;
  f.change(f.items[0], "answered", "ok");
  await f.run();
  assert.equal((await f.show(task)).answer, "ok");
});

test("after an interrupted publication, a reopen before retry creates only the new version", async t => {
  const f = await setup(t);
  const task = await f.add("Retry");
  const ask = f.store.ask;
  f.store.ask = () => { throw new Error("interrupted before ask"); };
  await assert.rejects(f.run(), /interrupted before ask/);
  f.store.ask = ask;
  f.restart();
  await f.answer(task, "withdrawn", owner);
  await f.client.tasks.taskReopenJson(input(TaskService.methods.taskreopen.In,
    { project: f.project, task, author: owner, reason: "again" }));
  await f.run();
  await f.run();
  assert.deepEqual(f.items.map(q => q.status), ["pending"]);
});

test("a corrected question can supersede an unpublished oversized projection", async t => {
  const f = await setup(t);
  const task = await f.add("Oversized", { options: Array(10).fill("option") });
  const ask = f.store.ask;
  f.store.ask = input => {
    if (input.options.length > 9) throw Object.assign(new Error("Too many options"), { code: "validation" });
    return ask(input);
  };
  await f.run();
  assert.equal(f.items.length, 0);
  await f.client.tasks.taskUpdateJson(input(TaskService.methods.taskupdate.In,
    { project: f.project, task, author: agent, options: ["one", "two"] }));
  f.restart();
  await f.run();
  assert.deepEqual(f.items.map(q => q.options), [["one", "two"]]);
});

test("only deterministic write refusals are isolated to their question", async t => {
  const f = await setup(t);
  f.ask("Rejected");
  f.ask("Next");
  const add = f.client.tasks.taskAddJson.bind(f.client.tasks);
  const invalid = new Refusal({ code: "invalid_argument", message: "Invalid title", fix: "Change it." }, 400);
  f.client.tasks.taskAddJson = async args => {
    if (args.title === "Rejected") throw invalid;
    return add(args);
  };
  await f.run();
  await f.run();
  assert.deepEqual((await f.list()).map(d => d.title), ["Next"]);
  assert.equal(f.warnings.length, 1);
  assert.match(f.warnings[0], /Q1.*Invalid title/);
  for (const failure of [
    new Refusal({ code: "unregistered_project", message: "Missing" }, 400),
    new Refusal({ code: "internal", message: "Unavailable" }, 500),
  ]) {
    f.client.tasks.taskAddJson = async () => { throw failure; };
    await assert.rejects(f.run(), failure);
  }
});

for (const status of ["pending", "blocked", "answered", "withdrawn"]) {
  test("a late projection after a reopen preserves resolutions and retires open questions: " + status, async t => {
    const f = await setup(t);
    const other = f.start();
    t.after(() => other.close());
    const task = await f.add("Question");
    const ask = f.store.ask;
    f.store.ask = () => { throw new Error("before publish"); };
    await assert.rejects(f.run(), /before publish/);
    f.store.ask = ask;
    await f.client.tasks.taskNoteJson(input(TaskService.methods.tasknote.In,
      { project: f.project, task, author: agent, text: "note" }));
    const timeline = f.client.activity.timelineJson.bind(f.client.activity);
    f.client.activity.timelineJson = async args => {
      const page = await timeline(args);
      f.client.activity.timelineJson = timeline;
      await f.answer(task, "first", owner);
      await f.client.tasks.taskReopenJson(input(TaskService.methods.taskreopen.In,
        { project: f.project, task, author: owner, reason: "again" }));
      await other.run(f.client, new AbortController().signal);
      return page;
    };
    await f.run();
    const [current, late] = f.items;
    assert(current && late);
    if (status === "blocked") f.discuss(late, "block");
    if (status === "answered" || status === "withdrawn") f.change(late, "answered", "obsolete");
    if (status === "withdrawn") f.change(late, "pending");
    await f.run();
    await f.run();
    assert.equal(f.items.length, 2);
    assert.equal(current.status, "pending");
    assert.equal(late.status, status === "withdrawn" ? "pending" : status === "answered" ? "answered" : "dismissed");
    assert.equal(late.answer, status === "answered" ? "obsolete" : null);
    assert.equal((await f.show(task)).answer, undefined);
  });
}
