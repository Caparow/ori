import assert from "node:assert/strict";
import { readFile, stat } from "node:fs/promises";
import { join } from "node:path";
import { DatabaseSync } from "node:sqlite";
import test from "node:test";
import { Answer_Literal, Author, DecisionService, input, pages, Refusal, TaskService } from "ori-api";
import { fixture } from "../../tests/fixture.mjs";
import { source } from "../dist/links.js";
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
    askIfUnchanged(input, guard) {
      const existing = items.find(q => q.sessionId === input.sessionId && q.toolCallId === input.toolCallId);
      if (existing) return existing;
      if (this.get(guard.id).revision !== guard.revision)
        throw Object.assign(new Error("Question changed"), { code: "conflict" });
      return this.ask(input);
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

test("first observed revision admits earlier reopens but preserves later withdrawals", async t => {
  const f = await setup(t);
  const reopen = (name, status) => {
    const q = f.ask(name);
    f.change(q, status, "previous");
    f.change(q, "pending");
    return q;
  };
  const initial = reopen("First scan", "dismissed");
  await f.run();
  const pending = reopen("Between polls", "answered");
  const blocked = reopen("Blocked", "dismissed");
  f.discuss(blocked, "block");
  const withdrawn = f.ask("Withdrawn after capture");
  await f.run();
  f.change(withdrawn, "answered", "previous");
  f.change(withdrawn, "pending");
  f.discuss(pending, "comment");
  f.restart();
  for (const task of await f.list()) await f.answer(task.id, task.title, owner);
  await f.run();
  assert.equal(blocked.status, "blocked");
  f.discuss(blocked, "unblock");
  await f.run();
  f.restart();
  await f.run();
  assert.deepEqual([initial, pending, blocked].map(q => q.answer), ["First scan", "Between polls", "Blocked"]);
  assert.equal(withdrawn.status, "pending");
  assert.equal(f.warnings.length, 1);
  assert(f.warnings[0].includes(withdrawn.id));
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

function edit(f, task, author, fields) {
  return f.client.tasks.taskUpdateJson(input(TaskService.methods.taskupdate.In, { project: f.project, task, author, ...fields }));
}

test("owner edits dismiss only the original native prompt and publish one bridge question", async t => {
  const f = await setup(t);
  const title = f.ask("Title");
  const desc = f.ask("Description");
  const options = f.ask("Options");
  await f.run();
  const [a, b, c] = await f.list();
  f.discuss(title, "comment");
  f.discuss(options, "block");
  const draft = title.revision;
  await edit(f, a.id, owner, { title: "Revised" });
  await edit(f, b.id, owner, { desc: "long".repeat(500) });
  await edit(f, c.id, owner, { options: ["one", "two"] });
  await f.client.tasks.taskNoteJson(input(TaskService.methods.tasknote.In,
    { project: f.project, task: a.id, author: agent, text: "Note" }));
  await f.run();
  f.restart();
  await f.run();
  assert.deepEqual([title, desc, options].map(q => [q.status, q.answer]), Array(3).fill(["dismissed", null]));
  assert.throws(() => f.store.resolve(title.id, draft, { status: "answered", answer: "old draft" }), /CAS conflict/);
  assert.equal(f.items.length, 6);
  const [first, second, third] = f.items.slice(3);
  assert.equal(first.question, a.id + " Revised");
  assert(second.context.endsWith("long".repeat(500)));
  assert.deepEqual(third.options, ["one", "two"]);
  assert(!second.context.includes("Current choices"));
  assert(!third.context.includes("Current choices"));
  for (const q of [first, second, third]) {
    assert.equal(q.sessionId, "ori-pony-inbox");
    assert.equal(q.status, "pending");
  }
  assert.deepEqual(f.warnings, []);
  f.change(title, "answered", "deliberate correction by original ID");
  await f.run();
  assert.equal((await f.show(a.id)).resolution, "open");
  f.change(first, "answered", "new choice");
  await f.answer(b.id, "written", owner);
  await f.run();
  await f.run();
  assert.equal((await f.show(a.id)).answer, "new choice");
  assert.equal(second.answer, "written");
  assert.equal((await f.list()).length, 3);
  assert.equal(f.warnings.length, 1);
  assert(first.context.startsWith("Edited in Ori. Previous prompt retired.\n\n"));
});

test("edited choices distinguish current options from unchanged and owner-written descriptions", async t => {
  const f = await setup(t);
  const original = f.ask("Select site", { context: "First deployment", options: ["Paris", "Kyiv"] });
  f.ask("Second site");
  await f.run();
  const [imported, written] = await f.list();
  const description = (await f.show(imported.id)).desc;
  const prose = "1. Preserve this list.\n2. Keep the original spacing.\n\nRecommended: none";
  const options = ["Prague", "Berlin"];
  const ordinary = await f.add("Ordinary", { desc: prose, options });
  await edit(f, imported.id, owner, { title: "Select backup site", options });
  await edit(f, written.id, owner, { desc: prose, options });
  await f.run();
  f.restart();
  await f.run();
  assert.deepEqual(original.options, ["Paris", "Kyiv"]);
  assert.equal(description, "First deployment\n\n1. Paris\n2. Kyiv\n\nRecommended: none");
  assert.equal(f.items.length, 5);
  assert.equal(f.items.find(q => q.question.startsWith(ordinary + " ")).context, f.project + " · ori decision\n\n" + prose);
  for (const [id, text] of [[imported.id, description], [written.id, prose]]) {
    const replacement = f.items.find(q => q.question.startsWith(id + " "));
    assert.equal((await f.show(id)).desc, text);
    assert.deepEqual(replacement.options, options);
    assert.equal(replacement.context, "Edited in Ori. Previous prompt retired.\n\n" +
      "Ori shows the description as written. Current choices are in Options below.\n\n" +
      f.project + " · ori decision\n\n" + text);
  }
});

test("optional notices yield to the full description at the Inbox context limit", async t => {
  const f = await setup(t);
  const limit = 12_000;
  const retired = "Edited in Ori. Previous prompt retired.\n\n";
  const hint = "Ori shows the description as written. Current choices are in Options below.\n\n";
  const project = f.project + " · ori decision\n\n";
  const exact = "🚀".padEnd(limit - retired.length - hint.length - project.length, "x");
  const plain = "🚀".padEnd(limit - project.length, "x");
  f.ask("Exact", { context: exact });
  f.ask("Over", { context: exact + "x" });
  f.ask("Plain", { context: plain });
  f.ask("Too long", { context: plain + "x" });
  await f.run();
  const publish = f.store.askIfUnchanged.bind(f.store);
  f.store.askIfUnchanged = (input, guard) => {
    if (input.context.length > limit) throw Object.assign(new Error("Context too long"), { code: "validation" });
    return publish(input, guard);
  };
  const tasks = await f.list();
  for (const { id } of tasks) await edit(f, id, owner, { options: ["Prague", "Berlin"] });
  await f.run();
  f.restart();
  await f.run();
  assert.equal(f.items.length, 7);
  assert.equal(f.items[4].context, retired + hint + project + exact);
  assert.equal(f.items[5].context, retired + project + exact + "x");
  assert.equal(f.items[6].context, project + plain);
  assert.deepEqual(f.warnings, [tasks[3].id + " exceeds Inbox limits. Answer in /ori."]);
});

test("a pre-upgrade reservation with a description and options retains its exact context and key", async t => {
  const f = await setup(t);
  f.ask("Original", { context: "First deployment" });
  await f.run();
  const [{ id }] = await f.list();
  await edit(f, id, owner, { options: ["Prague", "Berlin"] });
  const publish = f.store.askIfUnchanged;
  let reserved;
  f.store.askIfUnchanged = input => { reserved = input; throw new Error("before ask"); };
  await assert.rejects(f.run(), /before ask/);
  const context = "Edited in Ori. Previous prompt retired.\n\n" + f.project + " · ori decision\n\nFirst deployment";
  const db = new DatabaseSync(f.path);
  try {
    const result = db.prepare("UPDATE links SET fingerprint = ? WHERE key = ? AND question IS NULL")
      .run(source({ ...reserved, context }), reserved.toolCallId);
    assert.equal(result.changes, 1);
  } finally {
    db.close();
  }
  f.store.askIfUnchanged = publish;
  f.restart();
  await f.run();
  assert.equal(f.items.length, 2);
  assert.equal(f.items[1].toolCallId, reserved.toolCallId);
  assert.equal(f.items[1].context, context);
});

test("hold replacement and answer transfer when a native edit lacks authority", async t => {
  const f = await setup(t);
  const originals = ["Agent", "Missing", "Withdrawal", "Reopened", "Stale"].map(name => f.ask(name));
  await f.run();
  const [agentEdit, missing, withdrawn, reopened, stale] = await f.list();
  await edit(f, agentEdit.id, agent, { title: "Agent edit" });
  await edit(f, missing.id, owner, { title: "Unverified" });
  f.change(originals[2], "dismissed");
  f.change(originals[2], "pending");
  await edit(f, withdrawn.id, owner, { title: "After withdrawal" });
  await f.answer(reopened.id, "intervening", owner);
  await f.client.tasks.taskReopenJson(input(TaskService.methods.taskreopen.In,
    { project: f.project, task: reopened.id, author: owner, reason: "again" }));
  await edit(f, reopened.id, owner, { title: "After reopen" });
  await edit(f, stale.id, owner, { title: "Earlier wording" });
  await edit(f, stale.id, agent, { title: "Later wording" });
  const timeline = f.client.activity.timelineJson.bind(f.client.activity);
  f.client.activity.timelineJson = async args => {
    const page = await timeline(args);
    if (args.task === stale.id) return page.with({ items: page.items.filter(event => event.author.kind === "owner") });
    return args.task === missing.id ? page.with({ items: [] }) : page;
  };
  await f.run();
  f.restart();
  await f.run();
  assert.deepEqual(f.items.map(q => q.status), Array(originals.length).fill("pending"));
  assert.equal(f.warnings.length, originals.length);
  assert((await f.list()).every(d => d.resolution === "open"));
});

for (const status of ["answered", "dismissed"]) {
  test("replacement context preserves an original already " + status + " by the user", async t => {
    const f = await setup(t);
    const q = f.ask("Original");
    await f.run();
    const [{ id }] = await f.list();
    f.change(q, status, status === "answered" ? "original answer" : null);
    await edit(f, id, status === "answered" ? owner : agent, { title: "Edited" });
    await f.run();
    f.restart();
    await f.run();
    assert.equal(q.status, status);
    assert.equal(f.items.length, 2);
    assert.equal(f.items[1].context, f.project + " · ori decision");
    assert.equal((await f.show(id)).resolution, "open");
  });
}

test("only verified net changes to the imported fields authorize dismissal", async t => {
  const f = await setup(t);
  const originals = ["Reverted", "Missing", "Mixed", "Overwritten", "Agent first", "Owner last"].map(name =>
    f.ask(name, { context: "Initial" }));
  await f.run();
  const [reverted, missing, mixed, overwritten, agentFirst, ownerLast] = await f.list();
  for (const task of [reverted, missing, mixed, overwritten]) {
    await edit(f, task.id, owner, { desc: "Edited" });
    await edit(f, task.id, agent, { title: "Agent wording" });
  }
  await edit(f, reverted.id, owner, { desc: "Initial" });
  await edit(f, overwritten.id, agent, { desc: "Agent context" });
  for (const task of [agentFirst, ownerLast]) {
    await edit(f, task.id, agent, { title: "Agent wording" });
    await edit(f, task.id, owner, { options: ["one", "two"] });
  }
  await edit(f, ownerLast.id, owner, { title: "Owner wording" });
  const timeline = f.client.activity.timelineJson.bind(f.client.activity);
  f.client.activity.timelineJson = async args => {
    const page = await timeline(args);
    return args.task === missing.id ? page.with({ items: page.items.filter(e => e.author.kind === "owner") }) : page;
  };
  await f.run();
  f.restart();
  await f.run();
  assert.deepEqual(originals.map(q => q.status), ["pending", "pending", "pending", "pending", "pending", "dismissed"]);
  assert.deepEqual(f.items.slice(originals.length).map(q => q.question), [ownerLast.id + " Owner wording"]);
  assert.equal(f.warnings.length, 5);
});

for (const stage of ["history", "publication", "restart"]) {
  test("a native reopen holds the replacement during " + stage, async t => {
    const f = await setup(t);
    const q = f.ask("Original");
    await f.run();
    const [{ id }] = await f.list();
    await edit(f, id, owner, { title: "Edited" });
    if (stage === "history") {
      f.change(q, "dismissed");
      const timeline = f.client.activity.timelineJson.bind(f.client.activity);
      f.client.activity.timelineJson = async args => {
        const page = await timeline(args);
        f.client.activity.timelineJson = timeline;
        f.change(q, "pending");
        return page;
      };
    } else if (stage === "publication") {
      const show = f.client.tasks.taskShowJson.bind(f.client.tasks);
      f.client.tasks.taskShowJson = async args => {
        const result = await show(args);
        if (q.status === "dismissed") {
          f.client.tasks.taskShowJson = show;
          f.change(q, "pending");
        }
        return result;
      };
    }
    if (stage === "restart") {
      const ask = f.store.ask;
      f.store.ask = () => { throw new Error("before ask"); };
      await assert.rejects(f.run(), /before ask/);
      f.store.ask = ask;
      f.change(q, "pending");
    } else await f.run();
    f.restart();
    await f.run();
    await f.run();
    assert.equal(q.status, "pending");
    assert.equal(f.items.length, 1);
    assert.equal(f.warnings.length, 1);
    assert.equal((await f.show(id)).resolution, "open");
  });
}

test("a reopen at insertion holds the exact reservation until the original closes", async t => {
  const f = await setup(t);
  const q = f.ask("Original");
  await f.run();
  const [{ id }] = await f.list();
  await edit(f, id, owner, { title: "Edited" });
  const publish = f.store.askIfUnchanged.bind(f.store);
  const calls = [];
  f.store.askIfUnchanged = (input, guard) => {
    calls.push({ input, guard });
    if (calls.length === 1) f.change(q, "pending");
    return publish(input, guard);
  };
  await f.run();
  assert.equal(f.items.length, 1);
  assert.equal(f.warnings.length, 1);
  assert.match(f.warnings[0], /Dismiss it to release any held replacement\. Review in \/inbox and \/ori\./);
  f.restart();
  await f.run();
  assert.equal(q.status, "pending");
  assert.equal(f.items.length, 1);
  assert.equal(f.warnings.length, 1);
  f.change(q, "dismissed");
  await f.run();
  assert.deepEqual(calls.map(c => c.guard), [{ id: q.id, revision: 2 }, { id: q.id, revision: 4 }]);
  assert.deepEqual(calls[1].input, calls[0].input);
  assert.equal(f.items.length, 2);
  assert.equal((await f.show(id)).resolution, "open");
});

test("a deliberate reopen after publication warns once without dismissing or transferring", async t => {
  const f = await setup(t);
  const q = f.ask("Original");
  await f.run();
  const [{ id }] = await f.list();
  await edit(f, id, owner, { title: "Edited" });
  await f.run();
  f.change(q, "pending");
  await f.run();
  f.restart();
  await f.run();
  assert.equal(f.warnings.length, 1);
  assert.match(f.warnings[0], /superseded\. This reopened question cannot answer Ori\. Dismiss it to release any held replacement\./);
  assert.deepEqual(f.items.map(item => item.status), ["pending", "pending"]);
  f.change(q, "answered", "obsolete");
  await f.run();
  assert.equal((await f.show(id)).resolution, "open");
  f.change(f.items[1], "answered", "current");
  await f.run();
  assert.equal((await f.show(id)).answer, "current");
  assert.equal(q.answer, "obsolete");
});

for (const state of ["archived", "closed"]) {
  test("older Inbox retires resolved originals without prompting an upgrade when the ancestor is " + state, async t => {
    const f = await setup(t);
    delete f.store.askIfUnchanged;
    const parent = await f.add("Parent", { type: "task" });
    const dismissed = f.ask("Dismissed");
    const answered = f.ask("Answered");
    await f.run();
    f.change(dismissed, "dismissed");
    f.change(answered, "answered", "Earlier");
    for (const { id, title } of await f.list()) {
      await edit(f, id, owner, { title: "Edited " + title });
      await f.client.tasks.taskMoveJson(input(TaskService.methods.taskmove.In, { project: f.project, task: id, parent, author: owner }));
    }
    if (state === "archived") await f.client.tasks.taskArchiveJson(input(TaskService.methods.taskarchive.In,
      { project: f.project, task: parent, author: owner, archiveDisposition: "cancelled" }));
    else await edit(f, parent, owner, { status: "closed", disposition: "rejected", reason: "No longer needed" });
    await f.run();
    f.restart();
    await f.run();
    assert.deepEqual(f.items.map(q => q.status), ["dismissed", "answered"]);
    const db = new DatabaseSync(f.path, { readOnly: true });
    try {
      assert.equal(db.prepare("SELECT count(*) AS n FROM links WHERE obsolete = 1").get().n, 2);
    } finally {
      db.close();
    }
    assert.equal(f.warnings.length, 1);
    assert.match(f.warnings[0], /Q2.*superseded/);
  });
}

for (const state of ["pending", "dismissed", "reserved"]) {
  test("older Inbox holds a native replacement and continues ordinary sync: " + state, async t => {
    const f = await setup(t);
    const q = f.ask("Original");
    await f.run();
    const [{ id }] = await f.list();
    if (state === "dismissed") f.change(q, "dismissed");
    await edit(f, id, owner, { title: "Edited" });
    const publish = f.store.askIfUnchanged;
    if (state === "reserved") {
      f.store.askIfUnchanged = () => { throw new Error("publication interrupted"); };
      await assert.rejects(f.run(), /publication interrupted/);
    }
    delete f.store.askIfUnchanged;
    const other = await f.add("Ordinary");
    await f.run();
    f.restart();
    await f.run();
    assert.equal(q.status, state === "pending" ? "pending" : "dismissed");
    assert.deepEqual(f.items.map(item => item.question), ["Original", other + " Ordinary"]);
    assert.equal(f.warnings.length, 1);
    assert.match(f.warnings[0], /replacement held\. Update ponygirls-inbox to a matching build and restart Pi\./);
    f.change(f.items[1], "answered", "yes");
    await f.run();
    assert.equal((await f.show(other)).answer, "yes");
    f.store.askIfUnchanged = publish;
    f.restart();
    await f.run();
    assert.equal(q.status, "dismissed");
    assert.equal(f.items[2].question, id + " Edited");
  });
}

test("a reserved replacement replays the confirmed dismissal notice after restart", async t => {
  const f = await setup(t);
  const q = f.ask("Original", { context: "Initial" });
  await f.run();
  const [{ id }] = await f.list();
  await edit(f, id, owner, { desc: "" });
  const ask = f.store.ask;
  let reserved;
  f.store.ask = input => { reserved = input; throw new Error("before ask"); };
  await assert.rejects(f.run(), /before ask/);
  assert.equal(q.status, "dismissed");
  f.store.ask = ask;
  f.restart();
  await f.run();
  assert.equal(f.items.length, 2);
  assert.equal(f.items[1].toolCallId, reserved.toolCallId);
  assert.equal(f.items[1].context, reserved.context);
  assert.equal(reserved.context, "Edited in Ori. Previous prompt retired.\n\n" + f.project + " · ori decision");
});

test("recheck an owner edit before dismissal and recover a lost dismissal receipt", async t => {
  const f = await setup(t);
  const q = f.ask("Original");
  await f.run();
  const [{ id }] = await f.list();
  await edit(f, id, owner, { title: "First" });
  const timeline = f.client.activity.timelineJson.bind(f.client.activity);
  f.client.activity.timelineJson = async args => {
    const page = await timeline(args);
    f.client.activity.timelineJson = timeline;
    await edit(f, id, owner, { title: "Second" });
    return page;
  };
  await f.run();
  assert.deepEqual(f.items.map(item => item.status), ["pending"]);
  const resolve = f.store.resolve;
  f.store.resolve = (...args) => { resolve(...args); throw new Error("lost dismissal"); };
  await assert.rejects(f.run(), /lost dismissal/);
  assert.equal(q.status, "dismissed");
  assert.equal(f.items.length, 1);
  f.store.resolve = resolve;
  f.restart();
  const other = f.start();
  t.after(() => other.close());
  await Promise.all([f.run(), other.run(f.client, new AbortController().signal)]);
  await f.run();
  assert.deepEqual(f.items.map(item => item.question), ["Original", id + " Second"]);
  assert.equal(f.items[1].context, f.project + " · ori decision");
  assert.equal((await f.show(id)).resolution, "open");
});

test("a concurrent original answer wins dismissal CAS without answering the replacement", async t => {
  const f = await setup(t);
  const q = f.ask("Original");
  await f.run();
  const [{ id }] = await f.list();
  await edit(f, id, owner, { title: "Edited" });
  const resolve = f.store.resolve;
  f.store.resolve = (...args) => {
    f.store.resolve = resolve;
    f.change(q, "answered", "old");
    return resolve(...args);
  };
  await assert.rejects(f.run(), /CAS conflict/);
  assert.equal(f.items.length, 1);
  f.restart();
  await f.run();
  await f.run();
  assert.equal(q.answer, "old");
  assert.equal((await f.show(id)).resolution, "open");
  assert.deepEqual(f.items.map(item => item.status), ["answered", "pending"]);
  assert.equal(f.warnings.length, 1);
});

test("cancellation during the last native read prevents dismissal and publication", async t => {
  const f = await setup(t);
  const q = f.ask("Original");
  await f.run();
  const [{ id }] = await f.list();
  await edit(f, id, owner, { title: "Edited" });
  const other = f.start();
  t.after(() => other.close());
  const abort = new AbortController();
  const get = f.store.get.bind(f.store);
  f.store.get = key => { abort.abort(); return get(key); };
  await assert.rejects(other.run(f.client, abort.signal), { name: "AbortError" });
  assert.equal(q.status, "pending");
  assert.equal(f.items.length, 1);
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
