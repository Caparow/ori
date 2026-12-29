import assert from "node:assert/strict";
import { execFileSync } from "node:child_process";
import { mkdirSync } from "node:fs";
import { isAbsolute, join, resolve } from "node:path";
import test from "node:test";
import { stripVTControlCharacters as plain } from "node:util";
import { Answer_Literal, Author, DecisionService, ProjectService, TaskService, input } from "ori-api";
import { fixture, until } from "./fixture.mjs";

function required(name) {
  const path = process.env[name];
  assert(path && isAbsolute(path), name + " must be an absolute path");
  return path;
}

async function start(pi, paths, cwd, agentDir, manager) {
  const { extensions, runtime, errors } = await pi.discoverAndLoadExtensions(paths, cwd, agentDir);
  assert.deepEqual(errors, []);
  assert.equal(extensions.length, paths.length);
  const runner = new pi.ExtensionRunner(extensions, runtime, cwd, manager, undefined);
  const messages = [];
  const notifications = [];
  const statuses = [];
  const commands = runner.getRegisteredCommands();
  let tools = [];
  Object.assign(runtime, {
    getActiveTools: () => tools,
    setActiveTools: names => { tools = names; },
    getAllTools: () => runner.getAllRegisteredTools().map(tool => tool.definition),
    getCommands: () => commands.map(({ invocationName, sourceInfo }) => ({ name: invocationName, sourceInfo, source: "extension" })),
    enqueueMessage: message => messages.push(message),
    sendMessage: message => messages.push(message),
    sendUserMessage: message => messages.push(message),
    appendEntry: (type, data) => manager.appendCustomEntry(type, data),
  });
  runner.onError(error => errors.push(error));
  const tui = { terminal: { columns: 140, rows: 40 }, requestRender() {} };
  let pane;
  const { theme } = await import(join(required("PONY_PI_ROOT"), "dist/modes/interactive/theme/theme.js"));
  const { KeybindingsManager } = await import(join(required("PONY_PI_ROOT"), "dist/core/keybindings.js"));
  const keys = KeybindingsManager.create(agentDir);
  runner.setUIContext({
    setWidget() {},
    setStatus(key, text) { if (key === "ori") statuses.push(text); },
    notify: (text, level) => notifications.push({ text, level }),
    custom: factory => new Promise(resolve => {
      pane = factory(tui, theme, keys, result => {
        pane.dispose?.();
        pane = undefined;
        resolve(result);
      });
    }),
  }, "tui");
  const command = (name, args) => runner.getCommand(name).handler(args, runner.createCommandContext());
  const { buildSystemPrompt } = await import(join(required("PONY_PI_ROOT"), "dist/core/system-prompt.js"));
  async function prompt(forceSystemPrompt) {
    const result = await runner.emitBeforeAgentStart({ messageType: "user", prompt: "Plan the release" },
      { cwd, selectedTools: tools, forceSystemPrompt });
    return buildSystemPrompt(result.systemPromptOptions);
  }
  const screen = () => pane ? plain(pane.render(140).join("\n")) : "";
  async function open(name, text) {
    const pending = command(name, "");
    await until(() => screen().includes(text), "/" + name + " shows " + text);
    return async () => {
      pane.handleInput("\x1b");
      await until(() => !pane, "closed /" + name);
      await pending;
    };
  }
  const shutdown = async () => {
    await runner.emit({ type: "session_shutdown", reason: "quit" });
    assert.deepEqual(errors, []);
    assert.deepEqual(notifications.filter(n => n.level === "error"), []);
  };
  await runner.emit({ type: "session_start", reason: "startup" });
  return { runner, runtime, statuses, command, prompt, open, screen, messages, notifications, shutdown,
    key: data => pane.handleInput(data) };
}

test("Ponygirls with a private Ori daemon and native SQLite Inbox", async t => {
  required("ORI_BIN");
  const sdk = required("PONY_PI_ROOT");
  const source = required("PONYGIRLS_EXTENSIONS");
  const f = await fixture(t);
  const agentDir = join(f.dir, "agent");
  mkdirSync(agentDir);
  process.env.HOME = f.dir;
  process.env.PI_CODING_AGENT_DIR = agentDir;
  process.env.ORI_PORT = f.port;
  process.env.ORI_ANIMATION = "off";
  for (const name of ["PI_INBOX_POSTGRES_CONFIG", "PI_SUBAGENTS_WORKER", "PI_SUBAGENTS_AGENT_ID", "PI_SESSION_ID", "SMIND_EXCHANGE_DIR"])
    delete process.env[name];
  execFileSync("git", ["init", "--quiet", f.project], { env: { HOME: f.dir, PATH: process.env.PATH } });
  const pi = await import(join(sdk, "dist/index.js"));
  pi.initTheme("dark");
  const { inboxOpener } = await import(join(source, "ponygirls-inbox/src/backend.ts"));
  const { resolveProject } = await import(join(source, "ponygirls-inbox/src/project.ts"));
  const db = inboxOpener(undefined)(join(agentDir, "decisions", "questions.sqlite"));
  const paths = [join(source, "ponygirls-inbox"), join(source, "ponygirls-cuckoo"),
    ...["ori", "ori-pony-cuckoo", "ori-pony-inbox"].map(name => resolve(import.meta.dirname, "..", name, "dist/index.js"))];
  const { project, client } = f;
  const cwd = join(project, "src");
  mkdirSync(cwd);
  const manager = pi.SessionManager.inMemory(cwd);
  const native = resolveProject(cwd);
  assert.equal(native, join(project, ".git"));
  const owner = new Author("owner", undefined, undefined);
  const agent = new Author("agent", "pi", manager.getSessionId());
  const add = async fields => (await client.tasks.taskAddJson(input(TaskService.methods.taskadd.In,
    { project, author: agent, ...fields }))).task;
  const read = async task => (await client.tasks.taskShowJson(input(TaskService.methods.taskshow.In, { project, task }))).task;
  const decisions = async state => (await client.decisions.taskDecisionsJson(input(DecisionService.methods.taskdecisions.In,
    { project, state }))).items;
  const answer = (task, author, text) => client.decisions.taskAnswerJson(input(DecisionService.methods.taskanswer.In,
    { project, task: task.id, ifRevision: task.revision, author, answer: new Answer_Literal(text) }));
  const ask = fields => db.ask(native, {
    context: "Failover", sessionId: "other", options: ["London", "Kyiv", "Paris"], recommended: [],
    recommendation: "", toolCallId: fields.question, ...fields,
  });
  const questions = () => db.list(native).filter(item => item.kind === "question");
  const copies = task => questions().filter(q => q.question.startsWith(task.id + " "));
  const value = item => db.get(native, item.id);
  const run = async (session, check) => {
    const host = await start(pi, paths, session.getCwd(), agentDir, session);
    try {
      await check(host);
    } finally {
      await host.shutdown();
    }
  };
  try {
    const past = ask({ question: "History" });
    db.resolve(native, past.id, past.revision, { status: "answered", answer: "Old reply" });
    const action = db.request(native, {
      sessionId: "other", toolCallId: "act", request: "Deploy", instructions: "Inspect logs", context: "", marker: null,
    });
    const model = db.respond(native, {
      sessionId: "other", toolCallId: "model", question: "Explain", answer: "Report", context: "", id: null, entryId: null,
    });
    const q = ask({ question: "Which?\nChoose region", recommended: [2], recommendation: "Lower latency", sessionId: agent.session });
    await run(manager, async host => {
      const normal = await host.prompt();
      const guidance = normal.match(/<ori-pony-inbox>\n([\s\S]+?)\n<\/ori-pony-inbox>/)?.[1];
      assert(guidance, "Inbox routing guidance before Ori MCP discovery");
      assert(normal.includes(agent.session));
      const forced = await host.prompt("Keep this instruction.");
      assert(forced.startsWith("Keep this instruction.") && forced.includes(agent.session) && forced.includes(guidance));
      await host.command("inbox", "off");
      assert(!(await host.prompt()).includes(guidance));
      await host.command("inbox", "on");
      assert.equal((await host.prompt()).split(guidance).length, 2);
      const close = await host.open("ori", "Which?");
      host.key("\x1bOS");
      await until(() => host.screen().includes("Which?") && host.screen().includes("Restore"), "maximized /ori");
      host.key("\r");
      await until(() => host.screen().includes(q.recommendation), "full recommendation in /ori");
      assert.match(host.screen(), /1\. London.*2\. Kyiv.*3\. Paris.*Recommended: 2/s);
      assert.doesNotMatch(host.screen(), /1–9 choose/);
      await close();
      const pending = await decisions("any");
      assert.deepEqual(pending.map(d => d.title), ["Which? Choose region"]);
      const imported = await read(pending[0].id);
      assert.equal(imported.author.agent, "ori-pony-inbox");
      assert.equal(imported.author.session, q.sessionId);
      assert.equal(imported.parent, undefined);
      assert(imported.desc.includes(q.question) && imported.desc.includes(q.context));
      assert.equal(imported.optionsTotal, 0n);
      await answer(imported, owner, "Kyiv with failover");
      await until(() => host.messages.length, "native notice for an owner answer");
      assert.equal(value(q).answer, "Kyiv with failover");
      assert.deepEqual(host.messages.map(m => [m.customType, m.details.id]), [["inbox-notice", q.id]]);
    });

    const root = await add({ type: "task", title: "Release" });
    const child = await add({ type: "task", title: "Child task", parent: root.id });
    const nested = await add({ type: "decision", title: "Ship?", parent: child.id, desc: "Deployment", options: ["Yes", "No"] });
    const deferred = await add({ type: "decision", title: "When?" });
    const blocked = ask({ question: "Blocked", recommended: [1] });
    db.discuss(native, blocked.id, blocked.revision, { kind: "block", comment: "Wait" });
    const offline = ask({ question: "No recommendation", options: ["Same", "Same"] });
    db.resolve(native, offline.id, offline.revision, { status: "answered", answer: "My own text" });
    const next = pi.SessionManager.inMemory(cwd);
    const multi = ask({ question: "Multiple recommendations", recommended: [2, 3], sessionId: next.getSessionId() });

    paths.reverse(); // Load the adapters before the native extensions for the next session.
    await run(next, async host => {
      await until(() => copies(deferred).length, "existing decisions projected in order");
      const [ship] = copies(nested);
      const [later] = copies(deferred);
      assert.deepEqual(questions().slice(-2).map(item => item.question), [nested, deferred].map(d => d.id + " " + d.title));
      assert.deepEqual(ship.options, ["Yes", "No"]);
      assert.deepEqual(ship.recommended, [1]);
      assert(ship.context.includes(project) && ship.context.includes("Deployment"));
      const closeInbox = await host.open("inbox", multi.question);
      assert.match(host.screen(), /\[this session\]\s+Multiple recommendations.*Blocked.*Ship\?.*When\?/s);
      await closeInbox();
      const pending = await decisions("open");
      assert.equal(pending.length, 4);
      const completed = await decisions("answered");
      assert.equal(completed.length, 2);
      const reply = await read(completed.find(d => d.title === offline.question).id);
      assert.equal(reply.answer, "My own text");
      assert.match(reply.desc, /1\. Same\n2\. Same.*Recommended: none/s);
      const imported = await read(pending.find(d => d.title === blocked.question).id);
      assert.deepEqual(imported.options, blocked.options);
      const choices = await read(pending.find(d => d.title === multi.question).id);
      assert.match(choices.desc, /Recommended: 2, 3/);
      assert.equal(choices.optionsTotal, 0n);
      const closeCuckoo = await host.open("cuckoo", multi.question);
      assert.match(host.screen(), new RegExp(nested.id + " DECISION Ship.*" + root.id + " " + root.status.toUpperCase() + " Release", "s"));
      assert(!host.screen().includes(child.id));
      await answer(choices, agent, "Agent response");
      await until(() => host.screen().includes(nested.title) && !host.screen().includes(multi.question),
        "open Cuckoo view refreshes");
      const arrival = ask({ question: "New arrival", options: [] });
      await until(() => host.screen().includes(arrival.question), "Inbox change appears in open Cuckoo view");
      await closeCuckoo();
      const closeUpdated = await host.open("inbox", arrival.question);
      assert.match(host.screen(), /Multiple recommendations.*Ship\?.*When\?.*New arrival/s);
      await closeUpdated();
      await host.command("inbox", "dismiss " + later.id);
      await host.command("inbox", "answer " + ship.id + " 2");
      await until(async () => (await read(nested.id)).answer === "2", "numeric Inbox answer is literal");
      const saved = await read(nested.id);
      assert.equal(saved.chosenOption, undefined);
      assert.equal(saved.answerer.kind, "owner");
      assert.equal((await read(deferred.id)).resolution, "open");
      assert.equal(value(later).status, "dismissed");
      assert.equal(value(multi).status, "pending");
      assert.equal(value(blocked).status, "blocked");
      assert.deepEqual(host.messages, []);
    });
    const [old] = copies(nested);
    await client.tasks.taskReopenJson(input(TaskService.methods.taskreopen.In,
      { project, task: nested.id, author: owner, reason: "Reconsider" }));
    db.resolve(native, old.id, old.revision, { status: "answered", answer: "Obsolete" });
    await run(pi.SessionManager.inMemory(cwd), async host => {
      await until(() => copies(nested).length === 2, "reopened decision receives a new native question");
      assert.equal((await read(nested.id)).resolution, "open");
      const fresh = copies(nested)[1];
      assert.equal(fresh.status, "pending");
      assert.equal(value(old).answer, "Obsolete");
      await host.command("inbox", "answer " + fresh.id + " Yes, with monitoring");
      await until(async () => (await read(nested.id)).answer === "Yes, with monitoring", "edited answer from fresh projection");
      assert.equal(copies(deferred).length, 1);
      assert.equal(value(action).status, "pending");
      assert.equal(value(model).status, "unread");
      assert.equal((await decisions("any")).length, 7);
      assert.deepEqual(host.messages, []);
    });

    const imported = async q => (await decisions("open")).find(d => d.title === q.question);
    await t.test("an owner answer resolves a question reopened before import", async () => {
      const reopened = ask({ question: "Reopened" });
      const closed = db.resolve(native, reopened.id, reopened.revision, { status: "dismissed", note: null });
      db.resolve(native, reopened.id, closed.revision, { status: "pending" });
      await run(pi.SessionManager.inMemory(cwd), async () => {
        await until(() => imported(reopened), "reopened question imported");
        await answer(await imported(reopened), owner, "Kyiv");
        await until(() => value(reopened).status === "answered", "owner answer reached the reopened question");
        assert.equal(value(reopened).answer, "Kyiv");
      });
    });

    await t.test("an owner edit retires the original native question before replacement", async () => {
      const original = ask({ question: "Original" });
      await run(pi.SessionManager.inMemory(cwd), async () => {
        await until(() => imported(original), "original question imported");
        const edited = await imported(original);
        await client.tasks.taskUpdateJson(input(TaskService.methods.taskupdate.In,
          { project, task: edited.id, author: owner, title: "Updated" }));
        await until(() => copies(edited).length, "replacement published");
        assert.equal(value(original).status, "dismissed");
        assert.deepEqual(copies(edited).map(q => [q.question, q.status]), [[edited.id + " Updated", "pending"]]);
        assert.equal((await read(edited.id)).resolution, "open");
      });
    });

    const fresh = join(f.dir, "new-repo");
    mkdirSync(fresh);
    await client.projects.projectAddJson(new ProjectService.methods.projectadd.In("NEW", fresh));
    const first = await add({ project: fresh, type: "decision", title: "Before git init" });
    await run(pi.SessionManager.inMemory(fresh), async host => {
      await until(() => db.list(fresh).length === 1, "bind a non-Git project");
      const before = db.list(fresh);
      assert(before[0].question.startsWith(first.id + " "));
      execFileSync("git", ["init", "--quiet", fresh], { env: { HOME: f.dir, PATH: process.env.PATH } });
      await add({ project: fresh, type: "decision", title: "After git init" });
      await until(() => host.notifications.some(n => n.text.includes("/reload")), "detect changed Git identity");
      assert.deepEqual(db.list(fresh), before);
      assert.deepEqual(db.list(resolveProject(fresh)), []);
    });

    const repo = join(f.dir, "other");
    const subdir = join(repo, "nested");
    mkdirSync(subdir, { recursive: true });
    execFileSync("git", ["init", "--quiet", repo], { env: { HOME: f.dir, PATH: process.env.PATH } });
    await client.projects.projectAddJson(new ProjectService.methods.projectadd.In("SUB", subdir));
    const other = await add({ project: subdir, type: "decision", title: "Other release" });
    const shared = resolveProject(repo);
    const foreign = db.ask(shared, {
      sessionId: "external", toolCallId: "external", question: "Shared project?", context: "",
      recommended: [], recommendation: "", options: [],
    });
    await run(pi.SessionManager.inMemory(subdir), async host => {
      await until(() => host.notifications.some(n => n.text.includes("Git worktree root")),
        "refuse to bind shared Inbox to a registered subdirectory");
      const close = await host.open("cuckoo", other.title);
      assert(!host.screen().includes(root.title));
      await close();
      assert.deepEqual(db.list(shared), [foreign]);
      const { items } = await client.decisions.taskDecisionsJson(input(DecisionService.methods.taskdecisions.In,
        { project: subdir, state: "any" }));
      assert.deepEqual(items.map(d => d.id), [other.id]);
    });

    for (const first of ["cuckoo", "ori"]) await t.test(first + " first keeps the answer out of a checkpoint", async () => {
      const session = pi.SessionManager.inMemory(cwd);
      const id = session.getSessionId();
      const task = await add({ author: new Author("agent", "pi", id), type: "decision", title: "Ready?" });
      session.appendCustomEntry("ori-watch-v1", { session: id, agent: "pi", project, id: task.id, revision: Number(task.revision) });
      const pair = [join(source, "ponygirls-cuckoo"), resolve(import.meta.dirname, "../ori/dist/index.js")];
      if (first === "ori") pair.reverse();
      const host = await start(pi, pair, cwd, agentDir, session);
      try {
        await until(() => host.statuses.length > 1, "initial Ori count");
        const count = host.statuses.at(-1);
        host.runner.bindCore(host.runtime, {
          isIdle: () => false, isProjectTrusted: () => true, getSignal: () => undefined, getModel: () => undefined,
          getContextUsage: () => ({ tokens: 1000, contextWindow: 100000 }),
        });
        await host.runner.emit({ type: "agent_start" });
        await host.command("cuckoo", "inquire now");
        await answer(task, owner, "Yes");
        await until(() => host.statuses.at(-1) !== count, "owner answer during the turn");
        const report = JSON.stringify({ objectives: [], rules: [], answers: [{ id: "limit", answer: "No blocker." }] });
        const expected = ["cuckoo.inquiry", "ori-answer-v1"];
        if (first === "ori") expected.reverse();
        let text = "ordinary";
        for (const [turnIndex, next] of [...expected, undefined].entries()) {
          const message = { role: "assistant", content: [{ type: "text", text }], stopReason: "stop", timestamp: Date.now() };
          const boundary = await host.runner.emitBoundary({
            type: "turn_end", outcome: "completed", turnIndex, message, messageEntryId: session.appendMessage(message),
            toolResults: [], toolResultEntryIds: [],
          }, () => ({ pendingMessages: [] }));
          assert.equal(boundary.continue, !!next);
          const messages = boundary.entries.filter(e => e.type === "custom_message");
          assert.deepEqual(messages.map(e => e.customType), next ? [next] : []);
          for (const entry of boundary.entries) {
            if (entry.type === "custom") session.appendCustomEntry(entry.customType, entry.data);
            else session.appendCustomMessageEntry(entry.customType, entry.content, entry.display, entry.details);
          }
          text = next === "cuckoo.inquiry" ? report : "ordinary";
        }
        assert.deepEqual(session.getEntries().filter(e => e.customType === "cuckoo.report").map(e => e.data.error), [null]);
      } finally {
        await host.shutdown();
      }
    });
  } finally {
    db.close();
  }
});
