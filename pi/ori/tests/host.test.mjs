import { setImmediate as settle, setTimeout as delay } from "node:timers/promises";
import { execFileSync } from "node:child_process";
import { mkdirSync, writeFileSync } from "node:fs";
import { readFile } from "node:fs/promises";
import assert from "node:assert/strict";
import { test } from "node:test";
import { stripTerminalSequences, visibleWidth } from "@earendil-works/pi-tui";
import { mkdir, rename, symlink, writeFile } from "node:fs/promises";
import { join } from "node:path";
import {
  createAgentSession,
  createToolSearchExtension,
  createMcpExtension,
  DefaultResourceLoader,
  SessionManager,
  SettingsManager,
  ModelRuntime,
  Theme,
} from "@earendil-works/pi-coding-agent";
import { createAssistantMessageEventStream } from "@earendil-works/pi-ai";
import { ActivityService, DecisionService, ProjectService, TaskService, Author, Answer_Literal, input } from "ori-api";
import { workspaceAttention } from "../dist/ui/browse.js";
import { fixture, until } from "../../tests/fixture.mjs";
import ori from "../dist/index.js";
import { add, startFlow, registerProject, projectStatus, servedPage, enter, esc, f4, fakeTheme, owner, save } from "./ui-support.mjs";

const CREATE = "mcp__ori__task_add";
const model = {
  id: "script",
  name: "Script",
  provider: "script",
  api: "script",
  baseUrl: "http://127.0.0.1:0",
  reasoning: false,
  input: ["text"],
  contextWindow: 128000,
  maxTokens: 4096,
  cost: { input: 0, output: 0, cacheRead: 0, cacheWrite: 0 },
};

function hostEnvironment(t, port, directory) {
  const previous = { ORI_PORT: process.env.ORI_PORT, PI_CODING_AGENT_DIR: process.env.PI_CODING_AGENT_DIR };
  t.after(() => {
    for (const [key, value] of Object.entries(previous)) {
      if (value === undefined) delete process.env[key];
      else process.env[key] = value;
    }
  });
  process.env.ORI_PORT = port;
  process.env.PI_CODING_AGENT_DIR = directory;
}

function gateFor(t) {
  const gate = Promise.withResolvers();
  t.after(gate.resolve);
  return gate;
}

async function observed(promise, label) {
  const timer = new AbortController();
  try {
    return await Promise.race([promise, delay(10000, undefined, { signal: timer.signal }).then(() => assert.fail(label))]);
  } finally {
    timer.abort();
  }
}

function observeChanges(response, changed) {
  const decoder = new TextDecoder("utf-8", { fatal: true });
  let pending = "";
  const body = response.body.pipeThrough(new TransformStream({
    transform(bytes, controller) {
      controller.enqueue(bytes);
      pending += decoder.decode(bytes, { stream: true });
      const frames = pending.split(/\r?\n\r?\n/);
      pending = frames.pop();
      for (const frame of frames) {
        const lines = frame.split(/\r?\n/);
        if (!lines.some(line => /^event:\s*change$/.test(line))) continue;
        const data = lines.filter(line => line.startsWith("data:")).map(line => line.slice(5)).join("\n");
        changed(JSON.parse(data).project);
      }
    },
  }));
  return new Response(body, { headers: response.headers });
}

test("change observations use complete stream events across chunk boundaries", async () => {
  const bytes = Buffer.from('event: snapshot\ndata: {"projects":["/change"]}\n\nevent: change\r\ndata: {"project":"/café"}\r\n\r\nevent: change\ndata: {"project":"/B"}\n\n');
  for (let cut = 0; cut <= bytes.length; cut++) {
    const projects = [];
    const response = new Response(ReadableStream.from([bytes.subarray(0, cut), bytes.subarray(cut)]));
    const through = observeChanges(response, project => projects.push(project));
    assert.deepEqual(Buffer.from(await through.arrayBuffer()), bytes);
    assert.deepEqual(projects, ["/café", "/B"]);
  }
});

async function setup(
  t,
  { mcp = true, hooks = [], exposure = "direct", mode = "tui", tokens = 0, cold = false, earlier, later, border = false,
    directory = f => f.project, theme = fakeTheme("plain") } = {},
) {
  const f = await fixture(t);
  const cwd = directory(f);
  await mkdir(cwd, { recursive: true });
  const agentDir = join(f.dir, "agent");
  await mkdir(agentDir);
  hostEnvironment(t, f.port, agentDir);
  await writeFile(
    join(agentDir, "mcp.json"),
    JSON.stringify({
      mcpServers: {
        ori: { type: "http", url: f.origin + "/mcp", exposure },
      },
    }),
  );
  const sessionManager = SessionManager.create(cwd, join(f.dir, "sessions"));
  const settingsManager = SettingsManager.inMemory({ retry: { enabled: false } });
  const modelRuntime = await ModelRuntime.create({
    authPath: join(agentDir, "auth.json"),
    modelsPath: null,
    refreshOnCreate: false,
  });
  modelRuntime.registerNativeProvider({
    id: "script",
    name: "Script",
    baseUrl: model.baseUrl,
    getModels: () => [model],
    auth: { apiKey: { name: "Fixture", resolve: async () => ({ auth: { apiKey: "fixture" }, source: "test" }) } },
    stream: () => assert.fail("live model request"),
    streamSimple: () => assert.fail("live model request"),
  });
  const resourceLoader = new DefaultResourceLoader({
    cwd,
    agentDir,
    settingsManager,
    extensionFactories: [
      ...(mcp ? [createMcpExtension(cold ? { startupWaitMs: 10 } : {})] : []),
      ...hooks,
      ...(earlier ? [{ name: "earlier", factory: earlier }] : []),
      ...(process.env.ORI_PI_PACKAGE ? [] : [ori]),
      ...(later ? [{ name: "later", factory: later }] : []),
    ],
    extensionsOverride(result) {
      // Pi loads packaged paths before inline factories. Exercise either order in both builds.
      const rank = extension =>
        extension.path === "<inline:earlier>" ? -1 : extension.path === "<inline:later>" ? 1 : 0;
      return { ...result, extensions: [...result.extensions].sort((a, b) => rank(a) - rank(b)) };
    },
    additionalExtensionPaths: process.env.ORI_PI_PACKAGE ? [process.env.ORI_PI_PACKAGE] : [],
  });
  await resourceLoader.reload();
  const { session } = await createAgentSession({
    cwd,
    agentDir,
    sessionManager,
    settingsManager,
    modelRuntime,
    resourceLoader,
    model,
  });
  const requests = [];
  const steps = [];
  const errors = [];
  session.agent.streamFunction = (model, context, options) => {
    const stream = createAssistantMessageEventStream();
    requests.push(context);
    const step = steps.shift();
    Promise.resolve(step ? step(options.signal) : [{ type: "text", text: "ok" }]).then(content => {
      const stopped =
        content === null ? "error" : content.some(block => block.type === "toolCall") ? "toolUse" : "stop";
      stream.end({
        role: "assistant",
        content: content ?? [],
        api: model.api,
        provider: model.provider,
        model: model.id,
        usage: {
          input: tokens,
          output: 0,
          cacheRead: 0,
          cacheWrite: 0,
          totalTokens: tokens,
          cost: { ...model.cost, total: 0 },
        },
        stopReason: options.signal?.aborted ? "aborted" : stopped,
        timestamp: Date.now(),
      });
    });
    return stream;
  };
  t.after(async () => {
    try {
      await observed(session.extensionRunner.emit({ type: "session_shutdown", reason: "quit" }), "session shutdown");
    } finally {
      session.dispose();
    }
  });
  let pane;
  const warnings = [];
  const statuses = [];
  const views = [];
  let badge;
  const tui = { terminal: { rows: 40 }, requestRender() {} };
  const uiContext = {
    ...(border ? {
      setFooterOptions() {},
      setWidget(_, factory) { badge = factory?.(tui, theme); },
    } : {}),
    setStatus(key, value) {
      statuses.push([key, value]);
    },
    notify(text) {
      warnings.push(text);
    },
    async confirm() {
      return true;
    },
    custom(factory, options) {
      views.push(options);
      return new Promise(resolve => {
        pane = factory(
          tui,
          theme,
          {},
          result => {
            pane.dispose?.();
            pane = undefined;
            resolve(result);
          },
        );
      });
    },
  };
  await session.bindExtensions({ mode, uiContext, onError: e => errors.push(e) });
  if (mcp && !cold)
    await until(() => session.getAllTools().some(tool => tool.name === CREATE), "Built-in Ori MCP connected");
  const entries = type => sessionManager.getEntries().filter(entry => entry.customType === type);
  const ask = (options = {}) => {
    steps.push(() => [
      {
        type: "toolCall",
        id: "ask-" + requests.length,
        name: CREATE,
        arguments: {
          project: cwd,
          type: "decision",
          title: "Ship?",
          author: { kind: "agent", agent: "pi", session: sessionManager.getSessionId() },
          ...options,
        },
      },
    ]);
    return session.prompt("Ask for a decision");
  };
  const open = async text => {
    const pending = session.prompt("/ori");
    await until(() => pane?.render(120).join("\n").includes(text), "Ori overlay: " + text);
    return {
      pane,
      close: async () => {
        pane.handleInput(esc);
        await pending;
      },
    };
  };
  return { ...f, session, sessionManager, requests, steps, errors, entries, ask, open, warnings, statuses,
    views, get pane() { return pane; }, get badge() { return badge; } };
}

test("a creation from a symlink into a registered subdirectory watches the verified root", async t => {
  const f = await setup(t);
  const nested = join(f.project, "nested");
  await mkdir(join(nested, "src"), { recursive: true });
  await f.client.projects.projectAddJson(new ProjectService.methods.projectadd.In("NEST", nested));
  const alias = join(f.dir, "linked-source");
  await symlink(join(nested, "src"), alias);
  await f.ask({ project: alias });
  assert.deepEqual(f.entries("ori-watch-v1").map(entry => entry.data.project), [nested]);
  assert.deepEqual(f.errors, []);
});

test("stock Pi binds a local MCP decision and wakes on an owner answer", async t => {
  const f = await setup(t);
  await f.ask();
  assert.equal(
    f.entries("ori-watch-v1").length,
    1,
    JSON.stringify([f.errors, f.sessionManager.getEntries()]).slice(-1500),
  );
  const id = f.entries("ori-watch-v1")[0].data.id;
  await f.client.decisions.taskAnswerJson(
    new DecisionService.methods.taskanswer.In(new Answer_Literal("ship"), owner, undefined, f.project, undefined, undefined, id),
  );
  await until(() => f.requests.length === 3, "idle owner answer wakes Pi");
  await f.session.waitForIdle();
  assert.equal(f.entries("ori-answer-v1").length, 1);
  assert.deepEqual(f.errors, []);
  const journal = await readFile(f.sessionManager.getSessionFile(), "utf8");
  assert(journal.includes('"customType":"ori-answer-v1"'));
  const notice = f.entries("ori-answer-v1")[0];
  assert(notice.display);
  assert(!notice.content.includes("ship"));
  assert(JSON.stringify(f.requests[2].messages).includes("Ori recorded owner answers"));
});

test("stock pane saves a choice and CLI answers after reopening and toggling wake", async t => {
  const f = await setup(t);
  await f.ask({ options: ["ship", "hold"] });
  const id = f.entries("ori-watch-v1")[0].data.id;
  const { pane, close } = await f.open("w write answer");
  pane.handleInput(enter);
  await until(() => pane.render(140).join("\n").includes("1–9 choose"), "decision reader");
  pane.handleInput("2");
  pane.handleInput(save);
  await until(() => pane.render(140).join("\n").includes("Ctrl+S confirm"), "answer review");
  pane.handleInput(save);
  await until(() => f.entries("ori-answer-v1").length === 1, "pane answer");
  await f.session.waitForIdle();
  await close();
  assert.equal((await f.client.tasks.taskShowJson(new TaskService.methods.taskshow.In(f.project, id))).task.chosenOption, 2n);
  await f.session.prompt("/ori wake off");
  await f.client.tasks.taskReopenJson(
    new TaskService.methods.taskreopen.In(owner, undefined, undefined, f.project, "again", undefined, id),
  );
  await until(() => f.statuses.at(-1)[1] === "🧙 💬 1 /ori", "reopened question while wake is disabled");
  execFileSync(process.env.ORI_BIN, [
    "--port",
    f.port,
    "task",
    "answer",
    id,
    "--project",
    f.project,
    "--answer-index",
    "1",
  ], { timeout: 10000, killSignal: "SIGKILL" });
  await until(() => f.statuses.at(-1)[1] === "🧙 /ori", "CLI answer observed while wake is disabled");
  assert.equal(f.entries("ori-answer-v1").length, 1);
  assert.equal(f.requests.length, 3);
  await f.session.prompt("/ori wake on");
  await until(() => f.requests.length === 4, "CLI answer after enable");
  await f.session.waitForIdle();
  assert.equal(f.entries("ori-answer-v1").length, 2);
  assert.deepEqual(f.errors, []);
});

test("manual inline pane without MCP makes no provider call", async t => {
  const f = await setup(t, { mcp: false });
  assert.deepEqual(f.statuses, [["ori", "🧙 /ori"]]);
  const commands = f.session.extensionRunner.getRegisteredCommands();
  assert.deepEqual(commands.filter(command => command.name === "ori").map(command => command.invocationName), ["ori"]);
  const { close } = await f.open("Needs you");
  assert(!f.views[0]?.overlay);
  f.pane.handleInput(f4);
  await until(() => f.pane && f.views.length === 2, "stock maximize");
  assert(f.views[1].overlay);
  await close();
  assert.equal(f.requests.length, 0);
  assert(f.warnings.some(text => text.includes("Ori MCP")));
  await f.session.extensionRunner.emit({ type: "session_shutdown", reason: "reload" });
  assert.deepEqual(f.statuses, [["ori", "🧙 /ori"], ["ori", undefined]]);
});

for (const local of [true, false]) test("opening scope and badge in " + (local ? "a registered subtree" : "an unregistered directory"), async t => {
  const f = await setup(t, { border: true, mcp: false, directory: f => local ? join(f.project, "src") : f.dir });
  const other = join(f.dir, "second");
  await registerProject(f, other, "SECOND");
  for (const project of [other, f.project]) {
    await f.client.tasks.taskAddJson(input(TaskService.methods.taskadd.In,
      { project, author: owner, type: "decision", title: project === other ? "Other question" : "Local question" }));
  }
  await add(f.client, other, "Other work");
  const { pane, close } = await f.open("Local question");
  const screen = () => pane.render(140).join("\n");
  const badge = () => f.badge.renderCompact(20);
  assert.equal(badge(), local ? "🧙 💬 1" : "🧙");
  assert(screen().includes(local ? "[1 Needs you (1)]" : "[1 Needs you (2)]"), screen());
  assert.equal(screen().includes("Other question"), !local);
  assert(screen().includes(local ? "All Projects  [project" : "[All Projects]"));
  assert.equal(screen().includes("Tab project"), local);
  pane.handleInput("4");
  await until(() => screen().includes(local ? "[4 Tasks]" : "[4 All tasks]") && !screen().includes("Loading…"), "tasks");
  pane.handleInput("\t");
  await until(() => screen().includes("[All Projects]") && screen().includes("[4 All tasks]"), "workspace tasks");
  if (local) {
    pane.handleInput("2");
    await until(() => screen().includes("Other question"), "workspace decisions");
    assert.equal(badge(), "🧙 💬 1");
    // The pane reads all projects here; the badge follows the change stream on its own.
    const { task: late } = await f.client.tasks.taskAddJson(input(TaskService.methods.taskadd.In,
      { project: f.project, author: owner, type: "decision", title: "Late question" }));
    await until(() => badge() === "🧙 💬 2" && screen().includes("Late question"), "badge after a change in All Projects");
    await answer(f, late.id);
    await until(() => badge() === "🧙 💬 1", "badge after an answer in All Projects");
    pane.handleInput("\t");
    await until(() => screen().includes("Local question") && !screen().includes("Other question"), "local decisions");
  } else {
    assert(!screen().includes("[All Projects]  project"));
  }
  await answer(f, "ORI-Q-1");
  await until(() => screen().includes(local ? "[2 Decisions]" : "1 Needs you (1)"), "answer reflected on view tabs");
  assert.equal(badge(), "🧙");
  await close();
});

test("the badge marks an unreadable project in an unregistered directory", async t => {
  const theme = await editorTheme("light");
  const f = await setup(t, { border: true, mcp: false, directory: f => f.dir, theme });
  const lost = join(f.dir, "lost");
  await registerProject(f, lost, "LOST");
  await f.client.tasks.taskAddJson(input(TaskService.methods.taskadd.In,
    { project: f.project, author: owner, type: "decision", title: "Local question" }));
  await rename(lost, lost + "-moved");
  const { close } = await f.open("Local question");
  await until(() => stripTerminalSequences(f.badge.renderCompact(20)) === "🧙 (!)", "badge with unreadable mark");
  checkBorder(f.badge, theme, "🧙 (!)");
  assert.equal(stripTerminalSequences(f.badge.renderCompact(6)), "🧙 (!)");
  assert.equal(f.badge.renderCompact(5), "🧙");
  await close();
});

test("registering a deeper project during refresh keeps parent rows out of the new scope", async t => {
  const request = fetch;
  const gate = gateFor(t);
  const completed = Promise.withResolvers();
  const nested = gateFor(t);
  let readingNested = false;
  let held;
  let refresh;
  let hold = false;
  t.mock.method(globalThis, "fetch", async (url, options) => {
    const response = await request(url, options);
    if (url instanceof URL && options.method === undefined) {
      return observeChanges(response, project => {
        if (refresh && project === join(f.project, "nested")) {
          setImmediate(refresh);
          refresh = undefined;
        }
      });
    }
    if (held && String(url).endsWith("/projectStatus") && JSON.parse(options.body).project === join(f.project, "nested")) {
      readingNested = true;
      await nested.promise;
    }
    if (hold && String(url).endsWith("/projectStatus")) {
      hold = false;
      held = JSON.parse(options.body).project;
      await gate.promise;
      setImmediate(completed.resolve);
    }
    return response;
  });
  const f = await setup(t, { mcp: false, directory: f => join(f.project, "nested", "src") });
  const view = await f.open("Nothing needs you right now");
  await f.client.tasks.taskAddJson(input(TaskService.methods.taskadd.In,
    { project: f.project, author: owner, type: "decision", title: "Parent question" }));
  await until(() => f.statuses.at(-1)[1] === "🧙 💬 1 /ori" && view.pane.render(140).join("\n").includes("Parent question"),
    "parent scope");
  refresh = () => {
    hold = true;
    view.pane.handleInput("r");
  };
  await f.client.projects.projectAddJson(new ProjectService.methods.projectadd.In("NEST", join(f.project, "nested")));
  await until(() => held !== undefined, "held project status");
  assert.equal(held, f.project);
  await until(() => readingNested, "held status for the nested project");
  assert.equal(f.statuses.at(-1)[1], "🧙 /ori");
  nested.resolve();
  assert(view.pane.render(140).join("\n").includes("[project"));
  await view.close();
  const fresh = await f.open("[nested");
  gate.resolve();
  await observed(completed.promise, "released status reply");
  const screen = () => fresh.pane.render(140).join("\n");
  await until(() => !screen().includes("Loading…"), "nested scope");
  assert(!screen().includes("Parent question"), screen());
  assert(screen().includes("Nothing needs you right now"));
  assert.equal(f.statuses.at(-1)[1], "🧙 /ori");
  assert(!f.warnings.some(message => message.includes("AbortError")));
  await fresh.close();
});

test("a nested unregistered ledger is not scoped to the outer project", async t => {
  const directory = f => {
    const nested = join(f.project, "nested");
    mkdirSync(join(nested, ".ori"), { recursive: true });
    writeFileSync(join(nested, ".ori", "ledger.db"), "");
    return join(nested, "src");
  };
  const f = await setup(t, { mcp: false, directory });
  await f.client.tasks.taskAddJson(input(TaskService.methods.taskadd.In,
    { project: f.project, author: owner, type: "decision", title: "Outer question" }));
  const view = await f.open("[All Projects]");
  const screen = view.pane.render(140).join("\n");
  assert(!screen.includes("Outer question"), screen);
  assert(!screen.includes("All Projects  [project"), screen);
  await view.close();
});

test("a registered project with an unreadable ledger stays scoped", async t => {
  const f = await setup(t, { mcp: false, directory: f => join(f.project, "src") });
  const data = join(f.project, ".ori");
  await rename(data, data + "-away");
  try {
    const view = await f.open("could not be read");
    const screen = view.pane.render(140).join("\n");
    assert(screen.includes("All Projects  [project (!)]  Tab project"), screen);
    await view.close();
  } finally {
    await rename(data + "-away", data);
  }
});

test("renaming the working directory keeps the pane open, hides counters and warns once until recovery", async t => {
  const directory = f => join(f.project, "src");
  const f = await setup(t, { border: true, mcp: false, directory });
  const other = join(f.dir, "second");
  await registerProject(f, other, "SECOND");
  const ask = (project, title) => f.client.tasks.taskAddJson(input(TaskService.methods.taskadd.In,
    { project, author: owner, type: "decision", title }));
  const badge = () => f.badge.renderCompact(20);
  await ask(f.project, "Local question");
  await add(f.client, f.project, "Work");
  const local = await f.open("Local question");
  await until(() => badge() === "🧙 1 💬 1", "initial project counts");
  const moved = join(f.project, "moved");
  await rename(directory(f), moved);
  await ask(other, "Other question");
  await until(() => f.warnings.some(message => message.includes(directory(f))), "resolution failed after rename");
  assert.equal(badge(), "🧙");
  assert(local.pane.render(140).join("\n").includes("All Projects  [project"));
  await local.close();
  const workspace = await f.open("Other question");
  assert(workspace.pane.render(140).join("\n").includes("[All Projects]"));
  await answer(f, "ORI-Q-1");
  await until(() => workspace.pane.render(140).join("\n").includes("[1 Needs you (1)]"), "further workspace change");
  assert.equal(badge(), "🧙");
  await workspace.close();
  assert.equal(f.warnings.filter(message => message.includes(directory(f))).length, 1);
  await rename(moved, directory(f));
  await ask(other, "Another question");
  await until(() => badge() === "🧙 1", "working project count after restore");
  await ask(f.project, "Restored question");
  const restored = await f.open("Restored question");
  assert.equal(badge(), "🧙 1 💬 1");
  assert(restored.pane.render(140).join("\n").includes("All Projects  [project"));
  await restored.close();
});

test("removing the working project hides counters before the workspace read finishes without warnings", async t => {
  const request = fetch;
  const gate = gateFor(t);
  let readingAll = false;
  t.mock.method(globalThis, "fetch", async (url, options) => {
    if (String(url).endsWith("/projectStatus") && JSON.parse(options.body).all) {
      readingAll = true;
      await gate.promise;
    }
    return request(url, options);
  });
  const f = await setup(t, { border: true });
  const other = join(f.dir, "second");
  await registerProject(f, other, "SECOND");
  const ask = (project, title) => f.client.tasks.taskAddJson(input(TaskService.methods.taskadd.In,
    { project, author: owner, type: "decision", title }));
  const badge = () => f.badge.renderCompact(20);
  await ask(other, "Other question");
  await ask(other, "Second question");
  await ask(f.project, "Local question");
  await until(() => badge() === "🧙 💬 1", "project count");
  await f.client.projects.projectRemoveJson(new ProjectService.methods.projectremove.In(f.project));
  await until(() => readingAll, "workspace read after removal");
  assert.equal(badge(), "🧙");
  gate.resolve();
  const view = await f.open("Second question");
  assert.equal(badge(), "🧙");
  assert.deepEqual(f.warnings, []);
  await ask(other, "Third question");
  await until(() => view.pane.render(140).join("\n").includes("Third question"), "later workspace change");
  assert.equal(badge(), "🧙");
  await view.close();
  assert.deepEqual(f.warnings, []);
});

test("opening during project resolution waits for the working project and shares the badge lookup", async t => {
  const request = fetch;
  const gate = gateFor(t);
  const directories = [];
  const scopes = [];
  t.mock.method(globalThis, "fetch", async (url, options) => {
    if (String(url).endsWith("/projectResolve")) {
      directories.push(JSON.parse(options.body).directory);
      await gate.promise;
    }
    if (String(url).endsWith("/projectStatus")) scopes.push(JSON.parse(options.body).project);
    return request(url, options);
  });
  const f = await setup(t, { border: true, mcp: false });
  await until(() => directories.length, "resolving");
  const opening = f.open("All Projects  [project");
  await until(() => f.pane, "open while resolving");
  assert.deepEqual(scopes, []);
  const held = f.pane.render(140).join("\n");
  assert(!held.includes("OFFLINE"), held);
  assert(!held.includes("Nothing needs you right now"), held);
  assert.equal(held.split("Loading…").length - 1, 2, held);
  gate.resolve();
  const view = await opening;
  const screen = () => view.pane.render(140).join("\n");
  await until(() => screen().includes("Nothing needs you right now") && !screen().includes("Loading…"), "settled");
  assert(screen().includes("All Projects  [project"));
  assert.deepEqual(directories, [f.project]);
  assert.deepEqual(scopes, [f.project]);
  await view.close();
});

test("a pane opened while the working project is resolved again pins what that resolution returns", async t => {
  const request = fetch;
  let gate;
  let held = 0;
  t.mock.method(globalThis, "fetch", async (url, options) => {
    if (gate && String(url).endsWith("/projectResolve")) {
      held++;
      await gate.promise;
    }
    return request(url, options);
  });
  const directory = f => join(f.project, "nested");
  const f = await setup(t, { border: true, mcp: false, directory });
  const first = await f.open("All Projects  [project");
  await first.close();
  gate = gateFor(t);
  await f.client.projects.projectAddJson(new ProjectService.methods.projectadd.In("NESTED", directory(f)));
  await until(() => held, "resolving again");
  const opening = f.open("All Projects  [nested");
  await until(() => f.pane, "open while resolving");
  gate.resolve();
  const view = await opening;
  const screen = () => view.pane.render(140).join("\n");
  await until(() => screen().includes("Nothing needs you right now") && !screen().includes("Loading…"), "settled");
  assert(!screen().includes("[project"), screen());
  await view.close();
});

test("the live badge shares project reads, toggles inline and preserves editing across resizing", async t => {
  const request = fetch;
  let reads = 0;
  const gate = gateFor(t);
  t.mock.method(globalThis, "fetch", async (url, options) => {
    if (String(url).endsWith("/projectStatus") && ++reads === 1) await gate.promise;
    return request(url, options);
  });
  const f = await setup(t, { border: true, mcp: false });
  await until(() => reads === 1, "initial badge read");
  const click = () => f.badge.handleMouse({ type: "click", button: "left" });
  click();
  assert(f.views[0].retainEditorBorders);
  gate.resolve();
  const shows = text => f.pane?.render(120).join("\n").includes(text);
  await until(() => shows("Nothing needs you right now"), "initial attention");
  assert.equal(reads, 1);
  assert.equal(f.badge.renderCompact(8), "🧙");
  const { task } = await f.client.tasks.taskAddJson(input(TaskService.methods.taskadd.In,
    { project: f.project, author: owner, type: "decision", title: "Which bridge?" }));
  await until(() => f.badge.renderCompact(7) === "🧙 💬 1" && shows("w write answer"), "decision count");
  assert.equal(f.badge.renderCompact(6), "🧙");
  assert.equal(f.badge.renderCompact(2), "🧙");
  assert.equal(reads, 2);
  for (const key of "wWest") f.pane.handleInput(key);
  f.pane.handleInput(f4);
  await until(() => f.views.length === 2 && shows("West"), "maximize keeps draft");
  assert(f.views[1].fullscreen);
  f.pane.handleInput(f4);
  await until(() => f.views.length === 3 && shows("West"), "restore keeps draft");
  assert(f.views[2].retainEditorBorders);
  click();
  await until(() => !f.pane, "badge closed pane");
  assert.equal(reads, 2);
  await answer(f, task.id);
  await until(() => f.badge.renderCompact(8) === "🧙", "badge clears after the last decision");
  assert.equal(reads, 3);
  assert.deepEqual(f.requests, []);
});

test("changes during a workspace read coalesce without publishing the stale count", async t => {
  const request = fetch;
  const gate = gateFor(t);
  const held = Promise.withResolvers();
  // The pane asks for the projects as soon as it is told of a change, once for each.
  let refreshes = 0;
  let reads = 0;
  let hold = false;
  t.mock.method(globalThis, "fetch", async (url, options) => {
    if (String(url).endsWith("/projectList")) refreshes++;
    const response = await request(url, options);
    if (String(url).endsWith("/projectStatus")) {
      reads++;
      if (hold) {
        hold = false;
        held.resolve();
        await gate.promise;
      }
    }
    return response;
  });
  const f = await setup(t, { mcp: false });
  const { close } = await f.open("Nothing needs you right now");
  const add = title => f.client.tasks.taskAddJson(input(TaskService.methods.taskadd.In,
    { project: f.project, author: owner, type: "decision", title }));
  const initial = reads;
  hold = true;
  for (const title of ["First", "Second", "Third"]) {
    const before = refreshes;
    await add(title);
    await until(() => refreshes > before, "pane saw " + title);
    await observed(held.promise, "held workspace status");
  }
  assert.equal(reads, initial + 1);
  gate.resolve();
  await until(() => f.statuses.at(-1)[1] === "🧙 💬 3 /ori", "current project count");
  assert.equal(reads, initial + 2);
  assert.deepEqual(f.statuses, [["ori", "🧙 /ori"], ["ori", "🧙 💬 3 /ori"]]);
  await close();
});

test("workspace attention uses the server total without reading flow pages", async () => {
  const status = projectStatus({ counts: { openDecisions: 15n, blocked: 2n, attention: 19n }, projects: [] });
  const second = servedPage([{}]);
  let flowReads = 0;
  const client = {
    projects: { projectStatusJson: async () => status },
    flows: { flowListJson: async ({ state, all, cursor }) => {
      flowReads++;
      assert.equal(state, "waiting");
      assert.equal(all, true);
      return cursor ? second : servedPage([{}], "next");
    } },
  };
  const count = async () => (await workspaceAttention(client)).status.counts.attention;
  assert.equal(await count(), 19n);
  status.countsComplete = false;
  assert.equal(await count(), 19n);
  status.countsComplete = true;
  second.unavailable = [{ project: "/missing" }];
  assert.equal(await count(), 19n);
  assert.equal(flowReads, 0);
});

test("a change frame invalidates a delayed badge before the coalesced refresh", async t => {
  const request = fetch;
  const held = Promise.withResolvers();
  const gate = gateFor(t);
  let hold = false;
  let release = false;
  t.mock.method(globalThis, "fetch", async (url, options) => {
    const response = await request(url, options);
    if (url instanceof URL && options.method === undefined) {
      return observeChanges(response, project => {
        if (release && project === f.project) setImmediate(gate.resolve);
      });
    }
    if (hold && String(url).endsWith("/projectStatus")) {
      hold = false;
      held.resolve();
      await gate.promise;
    }
    return response;
  });
  const f = await setup(t, { mcp: false });
  const { close } = await f.open("Nothing needs you right now");
  hold = true;
  const add = title => f.client.tasks.taskAddJson(input(TaskService.methods.taskadd.In,
    { project: f.project, author: owner, type: "decision", title }));
  await add("First");
  await observed(held.promise, "held badge response");
  release = true;
  await add("Second");
  await until(() => f.statuses.at(-1)[1] === "🧙 💬 2 /ori", "current project count");
  assert.deepEqual(f.statuses, [["ori", "🧙 /ori"], ["ori", "🧙 💬 2 /ori"]]);
  await close();
});

async function editorTheme(name) {
  const sdk = import.meta.resolve("@earendil-works/pi-coding-agent");
  const { getThemeByName } = await import(new URL("./modes/interactive/theme/theme.js", sdk));
  return getThemeByName(name);
}

function checkBorder(widget, theme, label) {
  const [narrow] = widget.render(119);
  assert.equal(stripTerminalSequences(narrow), " " + label + " ");
  assert(!narrow.includes("\x1b[48;"));
  for (const width of [120, 160]) {
    const [wide] = widget.render(width);
    assert.equal(stripTerminalSequences(wide), " " + label + " · ⌃⌥O ");
    assert(visibleWidth(wide) <= width);
    assert.doesNotMatch(wide, /\x1b\[[12]m/);
    const ink = text => {
      const at = wide.indexOf(text);
      assert(at >= 0, text);
      const fg = wide.slice(0, at).match(/\x1b\[(?:38;[\d;]+|39|0)m/g)?.at(-1);
      assert.match(fg, /^\x1b\[38;/);
      return fg;
    };
    const muted = ink("⌃⌥O");
    assert.notEqual(muted, theme.getFgAnsi("text"));
    assert.equal(ink("·"), muted);
    const tasks = label.match(/^🧙 (\d+)/)?.[1];
    if (tasks) assert.equal(ink(tasks + "\x1b"), muted);
    if (label.includes("(!)")) assert.equal(ink("(!)"), muted);
    if (label.includes("💬")) assert.notEqual(ink(label.slice(label.indexOf("💬"))), muted);
    assert(wide.indexOf("\x1b[48;") >= 0 && wide.indexOf("\x1b[48;") < wide.indexOf("🧙"));
    assert(wide.indexOf("\x1b[49m") > wide.indexOf("⌃⌥O"));
  }
}

test("shortcut, command and ordered editor launcher share one pane in the current session", async t => {
  const isolated = await fixture(t);
  hostEnvironment(t, isolated.port, isolated.dir);
  const hooks = new Map();
  const theme = await editorTheme("light");
  const widgets = [];
  const messages = [];
  const pending = [];
  const request = t.mock.method(globalThis, "fetch", (_, { signal }) =>
    new Promise((_, reject) => signal.addEventListener("abort", () => reject(signal.reason))));
  const ui = {
    setFooterOptions() {},
    setStatus() { assert.fail("Expected the launcher on the ordered editor border"); },
    setWidget(key, factory, options) {
      widgets.push({ key, widget: factory?.({}, theme), options });
    },
    custom(factory) {
      const gate = gateFor(t);
      pending.push({ ...gate, factory });
      return gate.promise;
    },
    notify(message) { messages.push(message); },
  };
  const ctx = {
    ui, mode: "tui", sessionManager: { getSessionId: () => "local", getEntries: () => [] },
  };
  let command;
  const shortcuts = new Map();
  ori({
    on(event, handler) { hooks.set(event, handler); },
    registerCommand(_, spec) { command = spec.handler; },
    registerShortcut(key, spec) { shortcuts.set(key, spec.handler); },
    getAllTools: () => [{ name: CREATE }],
  });
  const start = () => hooks.get("session_start")({}, ctx);
  t.after(() => hooks.get("session_shutdown")());
  start();
  const { widget, key, options } = widgets[0];
  assert.equal(key, "ori");
  assert.deepEqual(options, { placement: "borderBottomLeft", order: 55 });
  for (const [width, label] of ["", "", "🧙", "🧙", "🧙"].entries()) {
    assert.deepEqual(widget.render(width), [width === 4 ? " 🧙 " : label]);
    assert.equal(widget.renderCompact(width), label);
  }
  checkBorder(widget, theme, "🧙");
  const shortcut = shortcuts.get("ctrl+alt+o");
  assert.equal(widget.handleMouse({ type: "click", button: "right" }), undefined);
  assert.equal(widget.handleMouse({ type: "press", button: "left" }), undefined);
  assert.equal(pending.length, 0);
  const click = current => current.handleMouse({ type: "click", button: "left" });
  assert(click(widget).handled);
  const duplicates = Promise.all([command("", ctx), shortcut(ctx)]);
  assert.equal(pending.length, 1);
  await observed(duplicates, "command and shortcut while opening by click");
  pending[0].reject(new Error("cannot open"));
  await until(() => messages.some(message => message.includes("cannot open")), "click failure");
  click(widget);
  assert.equal(pending.length, 2);
  start();
  assert.equal(widgets[1].widget, undefined);
  click(widget);
  assert.equal(pending.length, 2);
  pending[1].factory({}, {}, {}, pending[1].resolve);
  await observed(pending[1].promise, "old session released its pane");
  assert.equal(request.mock.callCount(), 2);
  const opening = shortcut(ctx);
  assert.equal(pending.length, 3);
  const repeats = Promise.all([shortcut(ctx), command("", ctx)]);
  assert.equal(pending.length, 3);
  await observed(repeats, "shortcut and command while opening by shortcut");
  click(widgets[2].widget);
  pending[2].factory({}, {}, {}, pending[2].resolve);
  await observed(opening, "click closed the shortcut pane");
  hooks.get("session_shutdown")();
  assert(request.mock.calls.every(call => call.arguments[1].signal.aborted));
  click(widgets[2].widget);
  const retired = shortcut(ctx);
  assert.equal(pending.length, 3);
  await observed(retired, "shortcut after shutdown");
  assert.equal(widgets[3].widget, undefined);
  assert.deepEqual(widgets.map(item => item.key), ["ori", "ori", "ori", "ori"]);
});

test("answer during a busy turn appends one visible message and preserves hook order", async t => {
  const hooks = [
    pi =>
      pi.on("turn_end", event => ({
        entries: [...event.entries, { type: "custom", customType: "probe", data: { fixture: true } }],
      })),
  ];
  const f = await setup(t, { hooks });
  await f.ask();
  const id = f.entries("ori-watch-v1")[0].data.id;
  const hold = gateFor(t);
  f.steps.push(async () => {
    await hold.promise;
    return [{ type: "text", text: "work" }];
  });
  const run = f.session.prompt("independent work");
  await until(() => f.requests.length === 3, "busy provider");
  const view = await f.open("w write answer");
  await f.client.decisions.taskAnswerJson(
    new DecisionService.methods.taskanswer.In(new Answer_Literal("ship"), owner, undefined, f.project, undefined, undefined, id),
  );
  // Finish the stream refresh before testing the order of simultaneous turn_end drafts.
  await until(() => view.pane.render(120).join("\n").includes("Nothing needs you right now"), "answer reached the pane");
  await view.close();
  await f.session.prompt("/ori wake on");
  f.session.clearQueue();
  hold.resolve();
  await run;
  await until(() => f.requests.length === 4, "single continuation");
  await f.session.waitForIdle();
  assert.equal(f.entries("ori-answer-v1").length, 1);
  assert.equal(f.entries("probe").length, 4);
  const log = f.sessionManager.getEntries();
  const attempt = log.indexOf(f.entries("ori-attempt-v1")[0]);
  // Stock Pi loads extension paths before factories. Our probe precedes Ori only in the factory build.
  assert.deepEqual(
    log.slice(attempt, attempt + 3).map(entry => entry.customType),
    process.env.ORI_PI_PACKAGE
      ? ["ori-attempt-v1", "ori-answer-v1", "probe"]
      : ["ori-attempt-v1", "probe", "ori-answer-v1"],
  );
  assert.deepEqual(f.errors, []);
});

async function answer(f, id, author = owner) {
  return f.client.decisions.taskAnswerJson(
    new DecisionService.methods.taskanswer.In(
      new Answer_Literal("Private answer"),
      author,
      undefined,
      f.project,
      undefined,
      undefined,
      id,
    ),
  );
}

test("an answer at pre-settlement continues a completed run despite empty initial continuation context", async t => {
  const blocked = Promise.withResolvers();
  const resume = gateFor(t);
  let armed = false;
  const f = await setup(t, {
    hooks: [
      pi =>
        pi.on("agent_before_settle", async event => {
          if (!armed) return;
          armed = false;
          blocked.resolve(event.context.canContinue);
          await resume.promise;
        }),
    ],
  });
  await f.ask();
  armed = true;
  const run = f.session.prompt("Another task");
  assert.equal(await observed(blocked.promise, "pre-settlement hook"), false);
  await answer(f, f.entries("ori-watch-v1")[0].data.id);
  await f.session.prompt("/ori wake on");
  resume.resolve();
  await run;
  await until(() => f.requests.length === 4, "answer after pre-settlement");
  await f.session.waitForIdle();
  assert.equal(f.requests.length, 4);
  assert.equal(f.entries("ori-answer-v1").length, 1);
  assert.deepEqual(f.errors, []);
});

test("wake receipts survive compaction and reload, agent replies stay silent", async t => {
  const f = await setup(t);
  await f.ask();
  const id = f.entries("ori-watch-v1")[0].data.id;
  await answer(f, id);
  await until(() => f.requests.length === 3, "first answer");
  await f.session.waitForIdle();
  f.sessionManager.appendCompaction("Summary", null, 80);
  await f.session.reload();
  await until(() => f.session.getActiveToolNames().includes(CREATE), "MCP after reload");
  await f.ask();
  const second = f.entries("ori-watch-v1")[1].data.id;
  await answer(f, second, new Author("agent", "worker", "other"));
  await f.session.prompt("/ori wake on");
  await f.session.prompt("Check");
  await f.session.waitForIdle();
  assert.equal(f.entries("ori-answer-v1").length, 1);
  assert.equal(f.requests.length, 6);
  assert.deepEqual(f.errors, []);
});

test("six notices drain as two messages without repeating earlier keys", async t => {
  const f = await setup(t);
  await f.session.prompt("/ori wake off");
  for (let n = 0; n < 6; n++) {
    await f.ask();
    await answer(f, f.entries("ori-watch-v1")[n].data.id);
  }
  await f.session.prompt("/ori wake on");
  await until(() => f.entries("ori-answer-v1").length === 2, "two batches");
  await f.session.waitForIdle();
  assert.deepEqual(
    f.entries("ori-answer-v1").map(x => x.details.length),
    [5, 1],
  );
  assert.equal(new Set(f.entries("ori-answer-v1").flatMap(x => x.details.map(row => row.eventId))).size, 6);
  assert.equal(f.requests.length, 14);
  assert.deepEqual(f.errors, []);
});

test("mismatched agent session cannot bind another session's creation", async t => {
  const f = await setup(t);
  await f.ask({ author: { kind: "agent", agent: "pi", session: "different" } });
  assert.equal(f.entries("ori-watch-v1").length, 0);
  assert(f.warnings.some(text => text.includes("No watch")));
  assert.equal(f.requests.length, 2);
});

for (const mode of ["abort", "error"]) {
  test(mode + " does not request a continuation at a busy boundary", async t => {
    let slow = false;
    const request = fetch;
    let statuses = 0;
    t.mock.method(globalThis, "fetch", async (url, init) => {
      const response = await request(url, init);
      if (String(url).endsWith("/projectStatus")) statuses++;
      return response;
    });
    const f = await setup(t, {
      earlier: pi =>
        pi.on("agent_settled", async () => {
          if (slow) await until(() => f.statuses.at(-1)[1] === "🧙 /ori", "answer processed during settlement");
        }),
    });
    await f.ask();
    await until(() => f.statuses.at(-1)[1] === "🧙 💬 1 /ori", "open question before settlement");
    slow = true;
    const release = gateFor(t);
    f.steps.push(async signal => {
      signal.addEventListener("abort", () => release.resolve(), { once: true });
      await release.promise;
      return mode === "abort" ? [] : null;
    });
    const run = f.session.prompt("independent work");
    await until(() => f.requests.length === 3, "run started");
    await answer(f, f.entries("ori-watch-v1")[0].data.id);
    if (mode === "abort") await f.session.abort();
    else release.resolve();
    await run;
    await f.session.waitForIdle();
    slow = false;
    await settle();
    assert.equal(f.requests.length, 3);
    assert.equal(f.entries("ori-answer-v1").length, 0);
    const id = f.entries("ori-watch-v1")[0].data.id;
    const prior = statuses;
    await f.session.reload();
    await until(() => statuses > prior, "post-reload status");
    const before = statuses;
    await f.client.tasks.taskAddJson(
      TaskService.methods.taskadd.In.fromPlain({ author: owner, type: "task", project: f.project, title: "Unrelated" }),
    );
    await until(() => statuses > before, "refresh after unrelated change");
    await settle();
    assert.equal(f.requests.length, 3);
    await f.client.tasks.taskReopenJson(
      new TaskService.methods.taskreopen.In(owner, undefined, undefined, f.project, "new decision", undefined, id),
    );
    await answer(f, id);
    await until(() => f.entries("ori-answer-v1").length === 1, "new answer wakes");
    await f.session.waitForIdle();
    assert.equal(f.requests.length, 4);
    assert.deepEqual(f.errors, []);
  });
}

test("a prompt preparation race never forces duplicate submission", async t => {
  const preparing = Promise.withResolvers();
  const resume = gateFor(t);
  const f = await setup(t, {
    hooks: [
      pi =>
        pi.on("input", async event => {
          if (event.text === "contested") {
            preparing.resolve();
            await resume.promise;
          }
        }),
    ],
  });
  await f.ask();
  const pending = f.session.prompt("contested", { streamingBehavior: "steer" });
  await observed(preparing.promise, "prompt input hook");
  const release = gateFor(t);
  f.steps.push(async () => {
    await release.promise;
    return [{ type: "text", text: "noted" }];
  });
  await answer(f, f.entries("ori-watch-v1")[0].data.id);
  await until(() => f.requests.length === 3, "answer submitted while prompt still preparing");
  resume.resolve();
  release.resolve();
  await observed(pending, "contested prompt completion");
  await f.session.waitForIdle();
  assert.equal(f.entries("ori-answer-v1").length, 1);
  assert.equal(f.entries("ori-attempt-v1").length, 1);
  assert.deepEqual(f.errors, []);
});

test("an interrupted attempt after reservation stays uncertain until confirmed retry", async t => {
  const f = await setup(t);
  await f.ask();
  await f.session.prompt("/ori wake off");
  const id = f.entries("ori-watch-v1")[0].data.id;
  await answer(f, id);
  const page = await f.client.activity.timelineJson(
    input(ActivityService.methods.timeline.In, { project: f.project, task: id, event: ["task_answer"], limit: 1n }),
  );
  const delivery = { project: f.project, id, session: f.sessionManager.getSessionId(), eventId: page.items[0].eventId };
  f.sessionManager.appendCustomEntry("ori-attempt-v1", [delivery]);
  await f.session.reload();
  assert(f.warnings.some(x => x.includes("Unconfirmed")));
  await f.session.prompt("/ori wake on");
  await f.session.prompt("Check");
  assert.equal(f.entries("ori-answer-v1").length, 0);
  await f.session.prompt("/ori wake retry");
  await until(() => f.entries("ori-answer-v1").length === 1, "explicit retry");
  await f.session.waitForIdle();
  assert.equal(f.entries("ori-attempt-v1").length, 2);
  assert.equal(f.requests.length, 4);
  assert.deepEqual(f.errors, []);
});

test("deferred MCP decisions bind when discovered through stock tool search", async t => {
  const f = await setup(t, { exposure: "deferred", hooks: [createToolSearchExtension()] });
  f.steps.push(() => [{ type: "toolCall", id: "discover", name: "tool_search", arguments: { query: CREATE } }]);
  await f.ask();
  assert.equal(f.entries("ori-watch-v1").length, 1, JSON.stringify(f.requests.at(-1).messages).slice(-800));
  assert(JSON.stringify(f.requests[0]).includes(f.sessionManager.getSessionId()));
  await answer(f, f.entries("ori-watch-v1")[0].data.id);
  await until(() => f.requests.length === 4, "deferred MCP answer");
  await f.session.waitForIdle();
  assert.equal(f.entries("ori-answer-v1").length, 1);
  assert.deepEqual(f.errors, []);
});

function streamTimeout(t) {
  const schedule = setTimeout;
  let expire;
  t.mock.method(globalThis, "setTimeout", (callback, ms, ...args) => {
    if (ms === 45_000) expire = callback;
    return schedule(callback, ms, ...args);
  });
  return () => expire();
}

test("idle disconnect cancels attention and blocks writes until a fresh snapshot, but retry failures warn", async t => {
  const request = fetch;
  const idle = streamTimeout(t);
  const streams = [];
  const gate = gateFor(t);
  let hold, pending;
  t.mock.method(globalThis, "fetch", async (url, options) => {
    if (url instanceof URL && options?.method === undefined) {
      if (streams.length === 2) throw new Error("reconnect refused");
      return new Response(new ReadableStream({
        start(controller) {
          streams.push(controller);
          options.signal.addEventListener("abort", () => controller.error(options.signal.reason), { once: true });
        },
      }), { headers: { "Content-Type": "text/event-stream" } });
    }
    if (hold && String(url).endsWith("/projectStatus")) {
      pending = options.signal;
      await gate.promise;
    }
    return request(url, options);
  });
  const f = await setup(t, { mcp: false });
  const add = title => f.client.tasks.taskAddJson(input(TaskService.methods.taskadd.In,
    { project: f.project, author: owner, type: "decision", title }));
  const snapshot = () => streams.at(-1).enqueue(Buffer.from("event: snapshot\ndata: " +
    JSON.stringify({ projects: [{ project: f.project, generation: 1 }] }) + "\n\n"));
  await add("First decision");
  await until(() => streams.length === 1, "subscribed");
  snapshot();
  const { pane } = await f.open("w write answer");
  const screen = () => pane.render(140).join("\n");
  for (const key of "wYes") pane.handleInput(key);
  pane.handleInput(save);
  await until(() => screen().includes("Ctrl+S confirm"), "answer review");
  const notices = f.warnings.length;
  hold = true;
  snapshot();
  await until(() => pending, "pending badge read");
  idle();
  await settle();
  assert(pending.aborted);
  assert.equal(f.statuses.at(-1)[1], "🧙 /ori");
  pane.handleInput(save);
  assert.match(screen(), /Offline · cannot save/);
  assert.equal(f.warnings.length, notices);
  hold = false;
  await add("Second decision");
  await until(() => streams.length === 2, "retry");
  snapshot();
  await until(() => f.statuses.at(-1)[1] === "🧙 💬 2 /ori", "same generation reread with both decisions open");
  gate.resolve();
  await settle();
  assert.doesNotMatch(screen(), /Offline · cannot save/);
  assert.equal(f.warnings.length, notices);
  idle();
  await until(() => f.warnings.some(text => text.includes("reconnect refused")), "retry warning");
  assert.equal(f.warnings.length, notices + 1);
  assert.deepEqual(f.errors, []);
});

test("one stream per session survives repeated opens and closes on shutdown", async t => {
  const streams = [];
  const request = fetch;
  t.mock.method(globalThis, "fetch", (url, options) => {
    if (url instanceof URL && options?.method === undefined) streams.push(options.signal);
    return request(url, options);
  });
  const count = () => streams.filter(signal => !signal.aborted).length;
  const f = await setup(t);
  const first = await f.open("Needs you");
  await until(() => count() === 1, "open stream");
  await first.close();
  assert.equal(count(), 1);
  const second = await f.open("Needs you");
  await until(() => count() === 1, "reopened");
  await second.close();
  const third = await f.open("Needs you");
  await until(() => count() === 1, "repeated invocation");
  await third.close();
  assert.equal(count(), 1);
  assert.equal(streams.length, 1);
  const original = streams[0];
  await f.ask();
  assert.equal(f.entries("ori-watch-v1").length, 1);
  assert.deepEqual(streams, [original]);
  await until(() => count() === 1, "watch stream");
  const watched = await f.open("Needs you");
  await watched.close();
  assert.equal(count(), 1);
  assert.equal(streams.length, 1);
  assert.equal(streams[0], original);
  await f.session.extensionRunner.emit({ type: "session_shutdown", reason: "quit" });
  assert.equal(count(), 0);
  assert.deepEqual(f.errors, []);
});

test("noninteractive mode has no pane, watch or automatic model call", async t => {
  const f = await setup(t, { mode: "rpc" });
  assert.deepEqual(f.statuses, []);
  await f.session.prompt("/ori");
  assert.equal(f.requests.length, 0);
  assert(f.warnings.some(text => text.includes("interactive")));
  await f.ask();
  assert.equal(f.entries("ori-watch-v1").length, 0);
  assert.deepEqual(f.errors, []);
});

test("manual compaction reconciles an answer received during the summary", async t => {
  const f = await setup(t, {
    tokens: 45000,
    hooks: [
      pi =>
        pi.on("session_before_compact", async event => {
          await answer(f, f.entries("ori-watch-v1")[0].data.id);
          await until(() => f.statuses.at(-1)[1] === "🧙 /ori", "answer received before summary");
          assert.equal(f.entries("ori-answer-v1").length, 0);
          return {
            compaction: {
              summary: "Fixture",
              firstKeptEntryId: event.preparation.firstKeptEntryId,
              tokensBefore: event.preparation.tokensBefore,
            },
          };
        }),
    ],
  });
  await f.ask();
  await until(() => f.statuses.at(-1)[1] === "🧙 💬 1 /ori", "open question before summary");
  await f.session.prompt("a".repeat(90000));
  await f.session.prompt("b".repeat(90000));
  await f.session.compact();
  await until(() => f.entries("ori-answer-v1").length === 1, "answer after compaction");
  await f.session.waitForIdle();
  assert.equal(f.entries("ori-answer-v1").length, 1);
  assert.equal(f.requests.length, 5);
  assert.deepEqual(f.errors, []);
});

test("a transient taskShow failure retries reads on a healthy subscription", async t => {
  const request = fetch;
  let fail = false;
  const streams = [];
  t.mock.method(globalThis, "fetch", async (url, init) => {
    if (url instanceof URL && init.method === undefined) streams.push(init.signal);
    if (fail && String(url).endsWith("/taskShow")) {
      fail = false;
      return new Response("busy", { status: 503 });
    }
    return request(url, init);
  });
  const f = await setup(t);
  await f.ask();
  await until(() => f.entries("ori-watch-v1").length === 1, "decision watch registered");
  await f.session.waitForIdle();
  assert.equal(streams.length, 1);
  const original = streams[0];
  fail = true;
  await answer(f, f.entries("ori-watch-v1")[0].data.id);
  await until(() => f.entries("ori-answer-v1").length > 0, "answer delivered after read retry");
  await f.session.waitForIdle();
  assert.equal(fail, false);
  assert.equal(streams.length, 1);
  assert.equal(original.aborted, false);
  assert.equal(f.entries("ori-answer-v1").length, 1);
  assert.equal(f.entries("ori-attempt-v1").length, 1);
  assert.equal(f.requests.length, 3);
});

test("a pending turn waits for a fresh snapshot before checking answers after disconnect", async t => {
  const request = fetch;
  const idle = streamTimeout(t);
  const reconnect = gateFor(t);
  const finish = gateFor(t);
  let stream;
  let offlineReads = 0;
  t.mock.method(globalThis, "fetch", async (url, init) => {
    if (url instanceof URL && init.method === undefined) {
      if (stream) await reconnect.promise;
      stream = init.signal;
    } else if (stream?.aborted && String(url).endsWith("/taskShow")) offlineReads++;
    return request(url, init);
  });
  const f = await setup(t);
  await f.ask();
  await f.ask();
  const [a, b] = f.entries("ori-watch-v1").map(entry => entry.data.id);
  await until(() => f.statuses.at(-1)?.[1] === "🧙 💬 2 /ori", "two pending decisions");
  const started = Promise.withResolvers();
  f.steps.push(async () => {
    started.resolve();
    await finish.promise;
    return [{ type: "text", text: "done" }];
  });
  const turn = f.session.prompt("Continue");
  await observed(started.promise, "turn started");
  await answer(f, a);
  await answer(f, b);
  await until(() => f.statuses.at(-1)?.[1] === "🧙 /ori", "answers observed during turn");
  idle();
  await until(() => stream.aborted, "stream disconnected");
  await settle();
  finish.resolve();
  await turn;
  assert.equal(offlineReads, 0);
  assert.deepEqual(f.entries("ori-attempt-v1"), []);
  await f.client.tasks.taskReopenJson(
    new TaskService.methods.taskreopen.In(owner, undefined, undefined, f.project, "again", undefined, a),
  );
  reconnect.resolve();
  await until(() => f.entries("ori-answer-v1").length, "revalidated notice");
  await f.session.waitForIdle();
  assert.deepEqual(f.entries("ori-answer-v1").flatMap(entry => entry.details.map(d => d.id)), [b]);
  assert.deepEqual(f.errors, []);
});

for (const event of ["change frame", "idle disconnect"]) test(event + " invalidates an idle read immediately, before refresh", async t => {
  const request = fetch;
  const idle = streamTimeout(t);
  let connection;
  let armed = false;
  let checkReopen = false;
  const counts = new Map();
  const hold = gateFor(t);
  let observed = false;
  let a, b;
  t.mock.method(globalThis, "fetch", async (url, init) => {
    const response = await request(url, init);
    if (url instanceof URL && init.method === undefined) {
      connection = init.signal;
      return observeChanges(response, project => {
        if (checkReopen && project === f.project) observed = true;
      });
    }
    if (armed && String(url).endsWith("/taskShow")) {
      const id = JSON.parse(init.body).task;
      counts.set(id, (counts.get(id) ?? 0) + 1);
      if (id === b && counts.get(id) === 2) await hold.promise;
    }
    return response;
  });
  const f = await setup(t);
  await f.session.prompt("/ori wake off");
  await f.ask();
  await f.ask();
  [a, b] = f.entries("ori-watch-v1").map(entry => entry.data.id);
  await answer(f, a);
  await answer(f, b);
  armed = true;
  await f.session.prompt("/ori wake on");
  await until(() => counts.get(a) === 2 && counts.get(b) === 2, "both answers verified");
  if (event === "idle disconnect") {
    idle();
    await until(() => connection.aborted, "stream disconnected");
    await settle();
  } else checkReopen = true;
  await f.client.tasks.taskReopenJson(
    new TaskService.methods.taskreopen.In(owner, undefined, undefined, f.project, "again", undefined, a),
  );
  if (checkReopen) await until(() => observed, "SSE change");
  else assert(connection.aborted);
  await settle();
  hold.resolve();
  await until(() => f.entries("ori-answer-v1").length > 0, "fresh notice");
  assert.deepEqual(
    f.entries("ori-answer-v1").flatMap(e => e.details.map(d => d.id)),
    [b],
  );
});

async function interruptedAnswers(t, count, uncertain, intercept) {
  const request = fetch;
  t.mock.method(globalThis, "fetch", async (url, init) => {
    if (String(url).endsWith("/taskShow")) {
      const response = await intercept(JSON.parse(init.body).task);
      if (response) return response;
    }
    return request(url, init);
  });
  const f = await setup(t);
  await f.session.prompt("/ori wake off");
  for (let i = 0; i < count; i++) await f.ask();
  const ids = f.entries("ori-watch-v1").map(entry => entry.data.id);
  for (const [index, id] of ids.entries()) {
    await answer(f, id);
    if (index >= uncertain) continue;
    const page = await f.client.activity.timelineJson(
      input(ActivityService.methods.timeline.In, { project: f.project, task: id, event: ["task_answer"], limit: 1n }),
    );
    const delivery = {
      project: f.project,
      id,
      session: f.sessionManager.getSessionId(),
      eventId: page.items[0].eventId,
    };
    f.sessionManager.appendCustomEntry("ori-attempt-v1", [delivery]);
  }
  return { ...f, ids, notices: () => f.entries("ori-answer-v1").flatMap(entry => entry.details.map(d => d.id)) };
}

test("retrying an interrupted notice preserves concurrent fresh answers", async t => {
  const held = gateFor(t);
  let block = false;
  let reads = 0;
  const f = await interruptedAnswers(t, 2, 1, async () => {
    if (block) {
      reads++;
      await held.promise;
    }
  });
  block = true;
  await f.session.prompt("/ori wake on");
  await until(() => reads > 0, "initial answer read pending");
  await f.session.prompt("/ori wake retry");
  held.resolve();
  await until(() => f.notices().length > 0, "confirmed notice");
  await f.session.waitForIdle();
  assert.deepEqual(f.notices().sort(), f.ids);
  assert.equal(f.entries("ori-attempt-v1").flatMap(e => e.data).length, 3);
  assert.deepEqual(f.errors, []);
});

test("confirmed retry survives a transient read failure without replaying committed answers", async t => {
  let fail = false;
  const f = await interruptedAnswers(t, 2, 1, id => {
    if (fail && id === f.ids[0]) {
      fail = false;
      return new Response("busy", { status: 503 });
    }
  });
  await f.session.prompt("/ori wake on");
  await until(() => f.notices().length === 1, "fresh notice");
  await f.session.waitForIdle();
  assert.deepEqual(f.notices(), [f.ids[1]]);
  fail = true;
  await f.session.prompt("/ori wake retry");
  await until(() => f.notices().includes(f.ids[0]), "confirmed answer delivered after read retry");
  await f.session.waitForIdle();
  assert.equal(fail, false);
  assert.deepEqual(f.notices(), [f.ids[1], f.ids[0]]);
  assert.deepEqual(f.entries("ori-attempt-v1").flatMap(e => e.data.map(d => d.id)), [f.ids[0], f.ids[1], f.ids[0]]);
  assert.deepEqual(f.errors, []);
});

test("confirmed uncertain keys span batches without a second confirmation", async t => {
  const f = await interruptedAnswers(t, 6, 6, () => undefined);
  await f.session.prompt("/ori wake on");
  await f.session.prompt("Check before retry");
  assert.deepEqual(f.notices(), []);
  await f.session.prompt("/ori wake retry");
  await until(() => f.notices().length > 0, "first retry batch");
  await f.session.waitForIdle();
  assert.deepEqual(f.notices().sort(), f.ids);
  assert.deepEqual(
    f.entries("ori-answer-v1").map(e => e.details.length),
    [5, 1],
  );
});

for (const during of [false, true])
  test("aborting " + (during ? "during verification" : "before a completed boundary") + " blocks a wake", async t => {
    let armed = false;
    let active;
    let reads = 0;
    let aborted = false;
    const request = fetch;
    t.mock.method(globalThis, "fetch", async (url, init) => {
      const response = await request(url, init);
      if (active && String(url).endsWith("/taskShow") && ++reads === 2 && during) {
        active.abort();
        aborted = active.signal.aborted;
      }
      return response;
    });
    const f = await setup(t, {
      earlier: pi =>
        pi.on("turn_end", async (event, ctx) => {
          if (!armed) return;
          armed = false;
          await answer(f, f.entries("ori-watch-v1")[0].data.id);
          await until(() => f.statuses.at(-1)[1] === "🧙 /ori", "answer received before abort");
          active = ctx;
          if (!during) {
            ctx.abort();
            aborted = ctx.signal.aborted;
          }
        }),
    });
    await f.ask();
    await until(() => f.statuses.at(-1)[1] === "🧙 💬 1 /ori", "open question before abort");
    armed = true;
    await f.session.prompt("Independent work");
    await f.session.waitForIdle();
    assert.deepEqual(f.errors, []);
    assert(aborted);
    assert.equal(f.entries("ori-attempt-v1").length, 0);
    assert.equal(f.entries("ori-answer-v1").length, 0);
    assert.equal(f.requests.length, 3);
  });

test("transient verification of a creation retries only the read", async t => {
  const creates = [];
  let reads = 0;
  const request = fetch;
  t.mock.method(globalThis, "fetch", async (url, init) => {
    if (String(url).endsWith("/mcp") && init.body) {
      const message = JSON.parse(init.body);
      if (message.method === "tools/call" && message.params.name === "task_add") creates.push(message.params.arguments);
    }
    if (String(url).endsWith("/taskShow") && ++reads === 1) return new Response("busy", { status: 503 });
    return request(url, init);
  });
  const f = await setup(t);
  await f.ask();
  assert.equal(f.entries("ori-watch-v1").length, 1);
  assert.deepEqual(creates.map(item => [item.project, item.title]), [[f.project, "Ship?"]]);
  const { items } = await f.client.decisions.taskDecisionsJson(input(DecisionService.methods.taskdecisions.In, { project: f.project }));
  assert.deepEqual(items.map(item => item.id), [f.entries("ori-watch-v1")[0].data.id]);
  assert(reads >= 2);
  assert.equal(f.requests.length, 2);
  await answer(f, "ORI-Q-1");
  await until(() => f.entries("ori-answer-v1").length === 1, "answer wakes session");
  await f.session.waitForIdle();
  assert.equal(f.requests.length, 3);
});

for (const exposure of ["direct", "deferred"])
  test("cold " + exposure + " prompt identifies the session before MCP registration", async t => {
    const connected = gateFor(t);
    const request = fetch;
    t.mock.method(globalThis, "fetch", async (url, options) => {
      if (String(url).endsWith("/mcp")) await connected.promise;
      return request(url, options);
    });
    const f = await setup(t, { cold: true, exposure, hooks: [createToolSearchExtension()] });
    try {
      await f.session.prompt("Prepare to ask");
      assert(!f.session.getAllTools().some(tool => tool.name === CREATE));
    } finally {
      connected.resolve();
    }
    assert(JSON.stringify(f.requests[0].messages).includes(f.sessionManager.getSessionId()));
    await until(() => f.session.getAllTools().some(tool => tool.name === CREATE), "MCP ready");
    if (exposure === "deferred")
      f.steps.push(() => [{ type: "toolCall", id: "discover", name: "tool_search", arguments: { query: CREATE } }]);
    await f.ask();
    assert.equal(f.entries("ori-watch-v1").length, 1);
  });

for (const earlier of [true, false])
  for (const forced of [true, false])
    test(
      "guidance composes with a " +
        (forced ? "forced" : "structured") +
        " prompt registered " +
        (earlier ? "before" : "after") +
        " Ori",
      async t => {
        const sibling = pi =>
          pi.on("before_agent_start", event => {
            if (forced) return { systemPrompt: event.systemPrompt + "\nSibling guidance" };
            event.systemPromptOptions.sections.companion = "Sibling guidance";
          });
        const f = await setup(t, earlier ? { earlier: sibling } : { later: sibling });
        await f.session.prompt("Prompt check");
        const messages = JSON.stringify(f.requests[0].messages);
        assert.deepEqual(f.errors, []);
        assert(messages.includes("Sibling guidance"));
        assert(messages.includes(f.sessionManager.getSessionId()));
        if (!forced) assert(messages.includes("<ori>"));
      },
    );

test("abort cancels verification backoff and leaves no unverified watch", async t => {
  const request = fetch;
  let reads = 0;
  let verification;
  t.mock.method(globalThis, "fetch", async (url, init) => {
    if (String(url).endsWith("/taskShow") && ++reads === 1) {
      verification = init.signal;
      return new Response("busy", { status: 503 });
    }
    return request(url, init);
  });
  const f = await setup(t);
  const run = f.ask();
  await until(() => reads === 1, "origin verification failed");
  await f.session.abort();
  await run;
  assert(verification.aborted, "origin verification canceled");
  await f.session.waitForIdle();
  assert.equal(reads, 1);
  assert.equal(f.entries("ori-watch-v1").length, 0);
  assert.deepEqual(f.errors, []);
});

test("the badge separates active roots and pending decisions from tab attention", async t => {
  const theme = await editorTheme("light");
  const f = await setup(t, { border: true, mcp: false, theme });
  const { client, project, badge } = f;
  const fill = () => badge.render(120)[0].match(/\x1b\[48;[\d;]+m/)[0];
  const settled = fill();
  const root = await add(client, project, "Bridge");
  await add(client, project, "Child", { parent: root.id });
  await add(client, project, "Stuck", { status: "blocked" });
  await startFlow(client, project, "Waiting", "crew");
  await add(client, project, "Pier");
  const question = await add(client, project, "Which bridge?", { type: "decision", parent: root.id });
  const view = await f.open("Which bridge?");
  assert(view.pane.render(140).join("\n").includes("[1 Needs you (3)]"));
  checkBorder(badge, theme, "🧙 4 💬 1");
  assert.notEqual(fill(), settled);
  const compact = width => stripTerminalSequences(badge.renderCompact(width));
  assert.equal(compact(9), "🧙 4 💬 1");
  assert.equal(compact(8), "🧙 💬 1");
  for (const label of [badge.render(80)[0], badge.renderCompact(9)]) {
    assert(label.includes(theme.fg("muted", "4")));
    assert(label.includes(theme.fg("warning", "💬 1")));
  }
  await answer(f, question.id);
  await until(() => compact(9) === "🧙 4", "tasks remain after answer");
  checkBorder(badge, theme, "🧙 4");
  assert.equal(fill(), settled);
  assert.equal(compact(3), "🧙");
  await add(client, project, "Road");
  await until(() => compact(9) === "🧙 5", "another root without new attention");
  await view.close();
});

test("the ordered badge keeps whole numbers and prioritizes pending decisions in tight spaces", async t => {
  const theme = await editorTheme("dark");
  const { client, project, badge } = await setup(t, { border: true, mcp: false, theme });
  for (let i = 0; i < 12; i++) await add(client, project, "Task " + i);
  for (let i = 0; i < 34; i++) await add(client, project, "Question " + i, { type: "decision" });
  await until(() => stripTerminalSequences(badge.renderCompact(160)).endsWith("34"), "all decisions counted");
  checkBorder(badge, theme, "🧙 12 💬 34");
  assert.equal(stripTerminalSequences(badge.renderCompact(160)), "🧙 12 💬 34");
  for (const [width, text] of [[11, "🧙 12 💬 34"], [10, "🧙 💬 34"], [8, "🧙 💬 34"], [7, "🧙"], [1, ""]]) {
    for (const line of [badge.renderCompact(width), badge.render(width)[0]]) {
      assert.equal(stripTerminalSequences(line), text);
      assert(visibleWidth(line) <= width);
    }
  }
});

for (const warning of ["", 7]) test(`terminal-defined warning ${JSON.stringify(warning)} keeps the full badge hit span`, async t => {
  const base = await editorTheme("dark");
  const colors = Object.fromEntries(Object.keys(base.colors).map(key => [key, "#abcdef"]));
  const theme = new Theme({ ...colors, warning }, {}, "truecolor", { appearance: "dark", dim: warning === "" ? ["warning"] : [] });
  const { client, project, badge } = await setup(t, { border: true, mcp: false, theme });
  assert.match(badge.render(120)[0], /\x1b\[48;/, "unused warning does not suppress the settled fill");
  await add(client, project, "Which route?", { type: "decision" });
  await until(() => stripTerminalSequences(badge.renderCompact(20)).endsWith("1"), "pending decision");
  const [line] = badge.render(120);
  assert.doesNotMatch(line, /\x1b\[48;/);
  assert.equal(stripTerminalSequences(line.trimEnd()), " 🧙 💬 1 · ⌃⌥O ");
  assert(line.includes(theme.fg("warning", "💬 1")));
  assert(line.includes(theme.fg("muted", " · ⌃⌥O")));
});
