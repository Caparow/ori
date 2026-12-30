import assert from "node:assert/strict";
import { execFileSync } from "node:child_process";
import { once } from "node:events";
import { mkdirSync, writeFileSync } from "node:fs";
import { createServer } from "node:http";
import { isAbsolute, join } from "node:path";

export function required(name) {
  const path = process.env[name];
  assert(path && isAbsolute(path), name + " must be an absolute path");
  return path;
}

export function call(id, name, args) {
  return { type: "toolCall", id, name, arguments: args };
}

export const worker = { provider: "campaign-fixture", id: "scripted" };
const modelId = "gpt-6.2-sol";
const model = {
  name: "Scripted", input: ["text"], contextWindow: 100000, maxTokens: 8192,
  cost: { input: 0, output: 0, cacheRead: 0, cacheWrite: 0 },
};

function workerReply(request) {
  const prompt = request.messages.flatMap(({ content }) =>
    Array.isArray(content) ? content.map(block => block.text) : content).join("\n");
  assert.doesNotMatch(prompt, /ori-pony-campaign|\/ori-campaign/);
  if (!request.tools?.some(tool => tool.function.name === "submit_gate_decision")) return { content: "private child output" };
  const candidateId = prompt.match(/candidateId "([^"]+)"/)?.[1];
  assert.ok(candidateId, "native reviewer assigned a candidate");
  const args = { schemaVersion: 1, candidateId, decision: "approve", advisories: [] };
  return { tool_calls: [{ index: 0, id: "judge", type: "function",
    function: { name: "submit_gate_decision", arguments: JSON.stringify(args) } }] };
}

async function serveWorkers(errors) {
  const server = createServer(async (req, res) => {
    try {
      let body = "";
      req.setEncoding("utf8");
      for await (const chunk of req) body += chunk;
      const reply = workerReply(JSON.parse(body));
      const chunks = [
        { choices: [{ index: 0, delta: { role: "assistant", ...reply }, finish_reason: null }] },
        { choices: [{ index: 0, delta: {}, finish_reason: reply.tool_calls ? "tool_calls" : "stop" }] },
        { choices: [], usage: { prompt_tokens: 1, completion_tokens: 1, total_tokens: 2 } },
      ];
      res.writeHead(200, { "Content-Type": "text/event-stream" });
      res.end(chunks.map(chunk => "data: " + JSON.stringify({
        id: "fixture", object: "chat.completion.chunk", model: worker.id, ...chunk,
      }) + "\n\n").join("") + "data: [DONE]\n\n");
    } catch (error) {
      errors.push(error);
      res.writeHead(400).end();
    }
  });
  server.listen(0, "127.0.0.1");
  await once(server, "listening");
  return server;
}

export async function profile(t, { dir, project, port }) {
  const sdk = required("PI_SDK_ROOT");
  const extensions = required("PI_PONY_EXTENSIONS");
  const adapter = required("ORI_PONY_CAMPAIGN");
  const native = ["codex-goals", "subagents", "verify-review"].map(name => join(extensions, "ponygirls-" + name));
  const agentDir = join(dir, "agent");
  const sessions = join(agentDir, "sessions");
  mkdirSync(sessions, { recursive: true });
  const original = process.env;
  process.env = {
    PATH: original.PATH, HOME: dir, TMPDIR: dir, GIT_CONFIG_NOSYSTEM: "1", PI_CODING_AGENT_DIR: agentDir,
    PI_SUBAGENTS_SDK_ROOT: sdk, ORI_PORT: port, ORI_ANIMATION: "off",
  };
  t.after(() => { process.env = original; });
  const git = (...args) => execFileSync("git", ["-c", "user.name=test", "-c", "user.email=test@example.invalid",
    "-c", "commit.gpgSign=false", "-c", "core.hooksPath=/dev/null", ...args], { cwd: project });
  git("init", "-q");
  git("commit", "--allow-empty", "-qm", "base");
  writeFileSync(join(project, "source"), "initial\n");

  const pi = await import(join(sdk, "dist/index.js"));
  const { createAssistantMessageEventStream } = await import(join(sdk, "node_modules/@earendil-works/pi-ai/dist/utils/event-stream.js"));
  pi.initTheme("dark", false);
  const errors = [];
  const server = await serveWorkers(errors);
  t.after(() => {
    server.closeAllConnections();
    server.close();
    assert.deepEqual(errors, []);
  });
  const provider = { api: "openai-completions", apiKey: "fixture-only", baseUrl: "http://127.0.0.1:" + server.address().port + "/v1" };
  const childProvider = { ...provider, models: [{ ...model, id: worker.id, reasoning: false }] };
  writeFileSync(join(agentDir, "models.json"), JSON.stringify({ providers: { [worker.provider]: childProvider } }));
  writeFileSync(join(agentDir, "subagents-policy.json"), JSON.stringify({ allowedModels: [worker] }));

  async function run(manager, paths, start, check, configure) {
    const settingsManager = pi.SettingsManager.inMemory({ retry: { enabled: false }, compaction: { enabled: false } });
    const notices = [], commands = [], prompts = [], reviews = [], inputs = [];
    let bus;
    const resourceLoader = new pi.DefaultResourceLoader({
      cwd: project, agentDir, settingsManager, noExtensions: true, noSkills: true, noThemes: true,
      noPromptTemplates: true, noContextFiles: true, additionalExtensionPaths: paths,
      extensionFactories: [api => {
        bus = api.events;
        configure?.(api);
        api.on("tool_call", event => {
          if (event.toolName === "bash") commands.push(event);
        });
        // Hold the native kickoff so we can observe a goal commit before the first model request.
        api.on("input", event => {
          if (event.source === "extension") {
            inputs.push(event.text);
            return { action: "handled" };
          }
        });
      }],
    });
    await resourceLoader.reload();
    const loaded = resourceLoader.getExtensions();
    assert.deepEqual(loaded.errors, []);
    assert.deepEqual(loaded.extensions.filter(ext => paths.some(p => ext.path.startsWith(p)))
      .map(ext => paths.find(p => ext.path.startsWith(p))), paths);
    const runtime = await pi.ModelRuntime.create({ authPath: join(agentDir, "auth.json"), modelsPath: join(agentDir, "models.json"),
      refreshOnCreate: false, allowModelNetwork: false });
    const script = [];
    runtime.registerProvider("openai", {
      ...provider, models: [{ ...model, id: modelId, reasoning: true }],
      streamSimple(current, context) {
        const last = context.messages.at(-1);
        let response;
        if (context.messages.some(m => m.role === "system" && m.toolsAdded?.some(tool => tool.name === "verdict"))) {
          const packet = JSON.parse(last.content);
          reviews.push(packet.role);
          response = call("decision-" + reviews.length, "verdict", {
            verdict: packet.role === "initial" ? "revise" : "approve", note: "Review the empty case",
          });
        } else {
          prompts.push(session.systemPrompt);
          assert.ok(script.length, "Unexpected governor request");
          const next = script.shift();
          response = typeof next === "function" ? next(last) : next;
        }
        const stream = createAssistantMessageEventStream();
        const stopReason = response ? "toolUse" : "stop";
        const message = { role: "assistant", provider: current.provider, model: current.id, api: current.api, timestamp: Date.now(),
          content: Array.isArray(response) ? response : [response ?? { type: "text", text: "done" }], stopReason,
          usage: { input: 2, output: 1, totalTokens: 3, cacheRead: 0, cacheWrite: 0, cost: { ...model.cost, total: 0 } } };
        queueMicrotask(() => {
          stream.push({ type: "start", partial: message });
          stream.push({ type: "done", reason: stopReason, message });
          stream.end();
        });
        return stream;
      },
    });
    const governor = runtime.getModel("openai", modelId);
    assert.ok(governor);
    const { session } = await pi.createAgentSession({ cwd: project, agentDir, settingsManager, resourceLoader,
      sessionManager: manager, modelRuntime: runtime, model: governor, thinkingLevel: "high", sessionStartEvent: start });
    try {
      await session.bindExtensions({ mode: "tui", onError: error => errors.push(error),
        uiContext: { ...session.extensionRunner.getUIContext(), notify: text => notices.push(text) } });
      const prompt = async (text, ...replies) => {
        script.push(...replies, null);
        await session.prompt(text);
        await session.waitForIdle();
        assert.equal(script.length, 0, JSON.stringify(session.messages.at(-1)));
        assert.deepEqual(errors, []);
        return prompts.at(-1);
      };
      const command = async text => {
        const count = notices.length;
        await session.prompt(text);
        await session.waitForIdle();
        assert.deepEqual(errors, []);
        return notices.slice(count).join("\n");
      };
      const feed = channel => {
        const results = [];
        bus.emit(channel, { rootSessionId: manager.getSessionId(), respond: value => results.push(value) });
        assert.equal(results.length, 1, channel);
        return results[0];
      };
      await check({ command, prompt, feed, prompts, inputs, reviews, commands, session });
    } finally {
      try { await session.extensionRunner.emit({ type: "session_shutdown", reason: "quit" }); }
      finally { session.dispose(); }
    }
    assert.deepEqual(errors, []);
  }
  return {
    fresh: () => pi.SessionManager.create(project, sessions),
    open: file => pi.SessionManager.open(file, sessions),
    fork: file => pi.SessionManager.forkFrom(file, project, sessions),
    adapterFirst: [adapter, ...native], nativeFirst: [...native, adapter], run,
  };
}
