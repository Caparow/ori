import assert from "node:assert/strict";
import { createHash } from "node:crypto";
import { execFileSync } from "node:child_process";
import { once } from "node:events";
import { copyFile, mkdir, mkdtemp, realpath, rm, symlink, writeFile } from "node:fs/promises";
import { request } from "node:http";
import { tmpdir } from "node:os";
import { resolve } from "node:path";
import { setTimeout as sleep } from "node:timers/promises";
import { BaboonBinReader, BaboonBinWriter, BaboonCodecContext, BinTools, Failure } from "../api/browser.mjs";
import { startDaemon, stopProcess } from "./support/daemon.mjs";
import { binding } from "./support/baboon.mjs";
import { fileURLToPath, pathToFileURL } from "node:url";

const DAEMON_POLLS = 300;
const DAEMON_POLL_MS = 100;
const binary = resolve(process.argv[2]);
const ctx = BaboonCodecContext.Default;
const camel = (key) => key.replace(/_(.)/g, (_, c) => c.toUpperCase());
const snake = (key) => key.replace(/[A-Z]/g, (c) => "_" + c.toLowerCase());
const owner = { kind: "owner" };
const agent = { kind: "agent", agent: "reviewer", session: "session-1" };

async function daemon(folder, vectors, check) {
  const dir = await realpath(await mkdtemp(resolve(folder, "instance-")));
  await serve(binary, dir, vectors, check);
}

async function serve(executable, dir, vectors, check) {
  const { daemon: proc, base, log } = await startDaemon({ binary: executable, home: dir + "/home", port: "0",
    extraArguments: ["--search-vectors", vectors], wait: poll, name: "Ori" });
  try {
    await check(dir, new URL(base).origin);
  } finally {
    await stopProcess(proc, "SIGINT");
    assert.equal(proc.exitCode, 0, log());
  }
}

async function poll(check, description) {
  for (let attempt = 0; attempt < DAEMON_POLLS; attempt++) {
    const value = await check();
    if (value) return value;
    await sleep(DAEMON_POLL_MS);
  }
  throw new Error("Timed out: " + description);
}

async function control(origin) {
  const headers = { "Content-Type": "application/json", Accept: "application/json, text/event-stream" };
  async function send(method, params) {
    const notification = method === "notifications/initialized";
    const response = await fetch(origin + "/mcp", {
      method: "POST",
      headers,
      signal: AbortSignal.timeout(15000),
      body: JSON.stringify({ jsonrpc: "2.0", id: notification ? undefined : 1, method, params }),
    });
    assert(response.ok, String(response.status));
    if (notification) return;
    return (await response.json()).result;
  }
  const info = await send("initialize", {
    protocolVersion: "2025-11-25",
    capabilities: {},
    clientInfo: { name: "comparison", version: "1" },
  });
  headers["MCP-Protocol-Version"] = info.protocolVersion;
  await send("notifications/initialized", {});
  const catalog = (await send("tools/list", {})).tools.map((t) => t.name);
  return {
    catalog,
    async call(name, args) {
      const result = await send("tools/call", { name, arguments: args });
      if (result.isError) throw new Error(JSON.stringify(result.structuredContent));
      return result.structuredContent;
    },
  };
}

function inputs(name, args) {
  const wire = {};
  for (const [k, v] of Object.entries(args)) {
    if (name === "task_answer" && k === "answer")
      wire.answer = typeof v === "string" ? { Literal: { text: v } } : { Choice: { option: v } };
    else if (k === "items") wire.items = v.map(item => inputs(name, item));
    else if (
      (name === "task_update_bulk" && k === "assignee") ||
      (["task_add", "task_update"].includes(name) && ["assignee", "position", "next", "pr_url"].includes(k)) ||
      (name === "task_update" && ["lens", "verdict", "revision_reviewed"].includes(k)) ||
      (["flow_budget_adopt", "flow_start_pass"].includes(name) && k === "deadline") ||
      (["task_reopen", "flow_pause", "flow_await", "flow_pass_finish", "flow_pass_advance"].includes(name) && k === "next")
    )
      wire[camel(k)] = { value: v };
    else wire[camel(k)] = v;
  }
  return wire;
}

function flatten(value, typed) {
  if (typeof typed === "bigint") {
    assert.equal(value, typed.toString());
    assert(Number.isSafeInteger(Number(typed)));
    return Number(typed);
  }
  if (Array.isArray(value)) return value.map((item, i) => flatten(item, typed[i]));
  if (value === null || typeof value !== "object") return value;
  const result = {};
  for (const [k, v] of Object.entries(value)) {
    if (k === "patch" && v) {
      result.patch = flatten(Object.fromEntries(Object.entries(v).filter(([, field]) => field !== null)), typed.patch);
      for (const key of ["assignee", "next", "position", "pr_url", "lens", "verdict", "revision_reviewed"])
        if (result.patch[key]) result.patch[key] = result.patch[key].value;
    } else if (k === "payload") {
      if (v) {
        const payload = flatten(Object.values(v)[0], typed.payload);
        for (const [field,item] of Object.entries(payload)) if (item !== null) result[field]=item;
      }
    } else result[snake(k)] = flatten(v, typed[k]);
  }
  return result;
}

function decode(name, wire, typed) {
  const row = flatten(wire, typed);
  if (["task_context", "flow_start_pass", "flow_pass_advance"].includes(name)) return row;
  if (name === "task_move") return { ...row.task, mapping: row.mapping };
  if (name.startsWith("task_") && row.task) return row.task;
  if (name === "artifact_show") return { ...row.artifact, next_cursor: row.next_cursor };
  if (name.startsWith("artifact_")) return row.artifact ?? row.upload ?? row;
  if (name.startsWith("flow_")) return row.flow ?? row.receipt ?? row;
  return row;
}

function remote(peer, format) {
  return async (name, args) => {
    const method = camel(name);
    const { In, Out, Client } = binding(method);
    const request = In.jsonCodec().decode(ctx, inputs(name, args));
    const client = new Client(peer.ueba, peer.json);
    const output = await client[method + (format === "json" ? "Json" : "")](request);
    return decode(name, Out.jsonCodec().encode(ctx, output), output);
  };
}

function normalize(value, dir, key, mcp) {
  if (value == null) return value;
  if (Array.isArray(value)) return value.map((item, i) => normalize(item, dir, "", mcp?.[i]));
  if (typeof value === "object") {
    if (key === "note") return value.text;
    return Object.fromEntries(
      Object.entries(value)
        // Generated optionals encode absent fields as null. Patch presence indicates an edit.
        .filter(([k, v]) => v !== null || key === "patch" || !mcp || Object.hasOwn(mcp, k))
        .map(([k, v]) => [k === "note" ? "text" : k, normalize(v, dir, k, mcp?.[k])]),
    );
  }
  if (
    [
      "recorded_at",
      "last_activity_at",
      "since",
      "created_at",
      "updated_at",
      "answered_at",
      "event_id",
      "flow_start_event",
      "upload",
      "cursor",
      "next_cursor",
      "history_cursor",
      "snapshot",
      "hit",
    ].includes(key)
  ) {
    assert.equal(typeof value, "string");
    assert(value.length > 0);
    return "<" + key + ">";
  }
  if (key === "source_id" && typeof value === "number") {
    assert(Number.isSafeInteger(value) && value > 0);
    return 0;
  }
  return typeof value === "string" ? value.replaceAll(dir, "$dir") : value;
}

function encoded(method, request) {
  const { In } = binding(method);
  const writer = new BaboonBinWriter();
  In.binCodec().encode(ctx, In.jsonCodec().decode(ctx, request), writer);
  return writer.toBytes();
}

async function rejectHeaders(origin, link) {
  for (const [headers, status] of [
    [{ Host: "wrong.example", "Content-Type": "application/json" }, 403],
    [{ Origin: "https://wrong.example", "Content-Type": "application/json" }, 403],
    [{ "Content-Type": "text/plain" }, 415],
    [{ "Content-Type": "application/json; charset" }, 400],
    [{ Origin: origin }, 415],
  ]) {
    const req = request(origin + "/api/TaskService/taskLink", {
      method: "POST",
      headers,
      signal: AbortSignal.timeout(15000),
    });
    const response = once(req, "response");
    req.end(JSON.stringify(link));
    const [res] = await response;
    res.resume();
    assert.equal(res.statusCode, status);
  }
}

async function rejectWrites(peer, format, control, scope, target, decision, origin) {
  async function snapshot() {
    const { generation } = await control("project_status", { project: scope.project });
    assert(Number.isInteger(generation));
    const revisions = [];
    for (const task of [scope.task, target, decision]) {
      const { revision } = await control("task_show", { project: scope.project, task });
      assert(Number.isInteger(revision));
      revisions.push(revision);
    }
    return { generation, revisions };
  }
  const before = await snapshot();
  const link = { ...scope, author: owner, relation: "block", targets: [target] };
  const answer = {
    project: scope.project,
    task: decision,
    author: owner,
    answer: { Literal: { text: "1" } },
  };
  const reject = (method, body) =>
    assert.rejects(
      peer[format](binding(method).service, method, body),
      (e) => {
        assert.equal(e.failure.code, "invalid_argument");
        assert.equal(e.status, peer.protocol === "http" ? 400 : undefined);
        return true;
      },
    );
  const body = format === "json" ? JSON.stringify(answer) : encoded("taskAnswer", answer);
  for (const [service, message] of [["TaskService", "Unknown method"], ["Ledger", "Unknown service"]]) {
    if (peer.protocol === "http") {
      const response = await fetch(origin + "/api/" + service + "/taskAnswer", {
        method: "POST",
        headers: { "Content-Type": format === "json" ? "application/json" : "application/octet-stream" },
        body,
        signal: AbortSignal.timeout(15000),
      });
      assert.equal(response.status, 404);
      assert.equal(await response.text(), message);
    } else {
      await assert.rejects(peer[format](service, "taskAnswer", body), { message });
    }
  }
  if (format === "json") {
    await rejectHeaders(origin, link);
    await reject("taskLink", "{");
    await reject("taskLink", JSON.stringify({ ...link, author: undefined }));
    await reject("taskLink", JSON.stringify({ ...link, targets: 1 }));
    await reject("taskAnswer", JSON.stringify({ ...answer, answer: { Unknown: {} } }));
  } else {
    const bytes = encoded("taskLink", link);
    await reject("taskLink", bytes.slice(0, -1));
    await reject("taskLink", Uint8Array.from([...bytes, 0]));
    const bad = encoded("taskAnswer", answer);
    bad[1] = 2;
    await reject("taskAnswer", bad);
  }
  assert.deepEqual(await snapshot(), before);
}

async function cleanup(run, project, peer, format) {
  const write = {project, author: agent};
  const task = (await run("task_add", {...write, type: "task", title: "Temporary"})).id;
  const targets = async () => [{task, if_revision: (await run("task_show", {project, task})).revision}];
  for (const patch of [
    {assignee: "Pat"}, {add_tags: ["checked"], status: "blocked", reason: "Waiting"},
    {assignee: null}, {status: "closed", disposition: "rejected"}, {status: "planned"},
  ]) {
    const receipt = await run("task_update_bulk", {...write, items: await targets(), ...patch});
    assert.equal(receipt.updated, 1);
    const result = await run("task_show", {project, task});
    if (patch.status) assert.equal(result.status, patch.status);
    if (patch.disposition) assert.equal(result.disposition, patch.disposition);
    if (patch.status === "blocked") assert.equal(result.assignee, "Pat");
    if (Object.hasOwn(patch, "assignee")) assert.equal(result.assignee, patch.assignee);
  }
  const file = {...write, name: "draft", bytes_base64: "YQ=="};
  const first = await run("artifact_add", file);
  const last = await run("artifact_add", {...file, bytes_base64: "Yg==", if_revision: first.revision});
  const items = [{name: file.name, if_revision: last.revision}];
  const prune = {...write, items, keep_current: true};
  const removeTask = {...write, items: await targets(), recursive: true};
  const generation = async () => (await run("project_status", {project})).generation;
  const before = await generation();
  if (format === "json") {
    const taskItems = inputs("task_delete", removeTask).items;
    const fileItems = [{name: file.name, ifRevision: last.revision, taskId: task}];
    for (const [method, field, fields] of [
      ["taskUpdateBulk", "assignee.text", {items: taskItems, assignee: {text: "Pat"}}],
      ["taskDelete", "author.user", {items: taskItems, dryRun: false, author: {...agent, user: "Pat"}}],
      ["artifactDelete", "items[0].taskId", {items: fileItems, dryRun: false, keepCurrent: false}],
      ["artifactUpdate", "items[0].taskId", {items: [{...fileItems[0], newName: "final"}]}],
    ]) {
      const body = JSON.stringify({...write, ...fields});
      await assert.rejects(peer.json(binding(method).service, method, body), e =>
        e.failure.code === "invalid_argument" && e.failure.fix.includes("camelCase") &&
        e.failure.message === `unknown field ${method}.${field}`);
    }
    for (const [method, args, key] of [
      ["taskDelete", removeTask, "dryRun"],
      ["artifactDelete", prune, "dryRun"],
      ["artifactDelete", prune, "keepCurrent"],
    ]) {
      const request = {...inputs(method, args), dryRun: false};
      const snakeKey = snake(key);
      for (const invalid of [{}, {[snakeKey]: true}, {[key]: null}, {[key]: "true"}]) {
        const body = JSON.stringify({...request, [key]: undefined, ...invalid});
        await assert.rejects(peer.json(binding(method).service, method, body), e =>
          e.failure.code === "invalid_argument" && e.status === (peer.protocol === "http" ? 400 : undefined));
      }
    }
  }
  assert.equal(await generation(), before);
  for (const version of [first, last]) {
    const bytes = await run("artifact_read", {project, name: file.name, revision: version.revision});
    assert.equal(bytes.bytes_base64, version === first ? "YQ==" : "Yg==");
  }
  async function remove(name, args, tasks, artifacts, versions) {
    const preview = await run(name, {...args, dry_run: true});
    assert(preview.dry_run && preview.snapshot);
    assert.deepEqual([preview.tasks, preview.artifacts, preview.versions], [tasks, artifacts, versions]);
    const apply = {...args, dry_run: false, snapshot: preview.snapshot, request_key: args.keep_current ? "prune" : name};
    const result = await run(name, apply);
    assert(!result.dry_run && !result.snapshot && !result.cleanup_pending);
    assert.deepEqual([result.tasks, result.artifacts, result.versions], [tasks, artifacts, versions]);
    assert.deepEqual(await run(name, apply), result);
  }
  await remove("artifact_delete", prune, 0, 1, 1);
  const renamed = await run("artifact_update", {...write, items: [{...items[0], new_name: "final"}]});
  assert.equal(renamed.updated, 1);
  const retired = await run("artifact_list", {project, retired: true});
  assert(retired.items.some(row => row.name === file.name && row.revision === last.revision));
  await remove("artifact_delete", {...write, items, keep_current: false}, 0, 1, 1);
  await remove("task_delete", removeTask, 1, 0, 0);
}

async function passTransitions(run, call, project, peer, format) {
  const desc = "Check αβ\n".repeat(1000);
  const { id: task } = await run("task_add", {project, type: "task", title: "Release", author: agent, desc, next: "Draft"});
  const scope = {project, task};
  const write = {...scope, author: agent};
  const decision = await run("task_add", {project, type: "decision", title: "Go?", parent: task, author: owner});
  const branch = await run("task_add", {project, type: "sub_task", title: "Alternative", parent: task, author: agent});
  const older = await run("task_add", {project, type: "decision", title: "Use it?", parent: branch.id, author: owner});
  await run("task_update", {project, task: branch.id, status: "closed", disposition: "rejected", author: owner});
  const source = await run("task_add", {project, type: "task", title: "Dependency", author: agent});
  await run("task_link", {project, task: source.id, targets: [task], relation: "block", author: agent});
  const problem = await run("task_add", {project, type: "defect", title: "External finding", affected: task,
    severity: "high", blocking: true, author: agent});
  const log = await run("task_log", {...write, text: "Build report", evidence: "First build", working_revision: "r1"});
  const initial = await run("task_context", scope);
  assert.equal(initial.flow.state, "absent");
  assert.equal(initial.flow.budget_root, task);
  assert.equal(initial.flow.budget, null);
  assert.deepEqual(initial.decisions.map(row => [row.id, row.resolution, row.status, row.archived, row.ancestor_historical]), [
    [decision.id, "open", decision.status, false, false], [older.id, "open", older.status, false, true],
  ]);
  assert.equal(initial.blockers[0].link.peer.id, source.id);
  assert.equal(initial.findings[0].id, problem.id);
  assert.equal(initial.evidence[0].event_id, log.event_id);
  const [part] = initial.task.continuations;
  assert.equal(part.field, "/desc");
  const tail = await call("task_read", {...scope, cursor: part.cursor, limit: 65536});
  assert(tail.eof);
  assert.equal(initial.task.desc + tail.text, desc);
  const guards = page => ({if_flow_revision: page.flow.revision, if_budget_revision: page.flow.budget_revision,
    if_task_revision: page.task.revision});
  const start = {...write, ...guards(initial), used: 1, cap: 5, deadline: "2400-02-29T23:59:59Z",
    key: "first", assignment: "Draft", request_key: "first-pass"};
  const refusal = async (name, request, code) => {
    await assert.rejects(call(name, request), error => {
      const failure = peer ? error.failure : JSON.parse(error.message);
      assert.equal(failure.code, code);
      assert(failure.fix);
      return true;
    });
  };
  if (format === "json") {
    for (const unknown of [{ifRevision: "1"}, {deadline: {text: start.deadline}}, {author: {...agent, user: "owner"}}]) {
      const raw = JSON.stringify({...inputs("flow_start_pass", start), ...unknown});
      await assert.rejects(peer.json("FlowService", "flowStartPass", raw), e => e.failure.code === "invalid_argument");
    }
  }
  await refusal("flow_start_pass", {...start, deadline: "2000-02-29T00:00:00Z"}, "deadline_reached");
  for (const [guard, revision] of Object.entries(guards(initial))) {
    await refusal("flow_start_pass", {...start, [guard]: revision + 1}, "conflict");
  }
  assert.deepEqual(await call("task_context", scope), initial);
  const first = await run("flow_start_pass", start);
  assert.deepEqual(first.flow, await call("flow_status", scope));
  assert.equal(first.receipt.used, 2);
  assert.equal(first.receipt.deadline, start.deadline);
  const running = await run("task_context", scope);
  assert.equal(running.open_passes[0].key, start.key);
  assert.equal(running.flow.budget_revision, first.receipt.revision);
  const advance = {...write, ...guards(running), key: "first", outcome: "Drafted", next_key: "second",
    assignment: "Review", request_key: "second-pass", next: "Inspect report", note: "Ready to review"};
  if (format === "json") {
    const raw = JSON.stringify({...inputs("flow_pass_advance", advance), next: {text: advance.next}});
    await assert.rejects(peer.json("FlowService", "flowPassAdvance", raw), e => e.failure.code === "invalid_argument");
  }
  for (const [guard, revision] of Object.entries(guards(running))) {
    await refusal("flow_pass_advance", {...advance, [guard]: revision + 1}, "conflict");
  }
  const second = await run("flow_pass_advance", advance);
  assert.equal(second.receipt.key, advance.next_key);
  assert.deepEqual(second.flow, await call("flow_status", scope));
  const page = await run("task_context", {...scope, limit: 1});
  assert.equal(page.task.revision, second.receipt.task_revision);
  assert.equal(page.task.next, advance.next);
  assert.equal(page.evidence[0].text, advance.note);
  assert(page.next_cursor);
  const more = await run("task_context", {...scope, limit: 1, cursor: page.next_cursor});
  assert.equal(more.evidence[0].event_id, log.event_id);
  assert.deepEqual(await run("task_history", {...scope, cursor: page.history_cursor}), await call("task_history", scope));
  const assignment = "Check αβ ".repeat(1000);
  const third = await run("flow_pass_advance", {...write, key: "second", outcome: "Reviewed", next_key: "third", assignment});
  const [passes] = third.flow.continuations;
  assert.equal(passes.field, "/open_passes");
  const open = await call("task_read", {...scope, cursor: passes.cursor, limit: 65536});
  assert(open.eof);
  assert.equal(JSON.parse(open.text)[0].assignment, assignment);
  assert.equal((await call("task_show", scope)).next, advance.next);
  await run("flow_pass_advance", {...write, key: "third", outcome: "Checked", next_key: "last", assignment: "Verify", next: null});
  assert.equal((await call("task_show", scope)).next, null);
  await refusal("task_context", {...scope, cursor: page.next_cursor}, "cursor_stale");
  const before = await call("task_context", scope);
  await refusal("flow_pass_advance", {...write, key: "last", outcome: "Done", next_key: "excess", assignment: "One more"}, "budget_exhausted");
  assert.deepEqual(await run("flow_start_pass", start), first);
  assert.deepEqual(await run("flow_pass_advance", advance), second);
  await refusal("flow_pass_advance", {...advance, next: null}, "conflict");
  assert.deepEqual(await call("task_context", scope), before);
  await run("flow_pass_finish", {...write, key: "last", outcome: "Done"});
  const noDeadline = {project, task: source.id, author: owner, key: "empty", assignment: "Check", used: 0, request_key: "no-deadline"};
  const cleared = await run("flow_start_pass", {...noDeadline, deadline: null});
  assert.equal(cleared.receipt.deadline, null);
  await refusal("flow_start_pass", noDeadline, "conflict");
}

async function guardedPasses(run, call, project, peer, format) {
  const {id: task} = await run("task_add", {project, type: "task", title: "Guarded root", author: owner});
  const scope = {project, task};
  const write = {...scope, author: agent};
  assert.equal((await run("task_show", scope)).flow_start_event ?? null, null);
  await run("flow_start", write);
  await run("flow_budget_adopt", {...write, used: 0});
  const [start] = (await run("timeline", {...scope, event: ["flow_start"]})).items;
  const [other] = (await call("timeline", {...scope, event: ["flow_budget_adopt"]})).items;
  assert(start.event_id && other.event_id && start.event_id !== other.event_id);
  const detail = await run("task_show", scope);
  assert.equal(detail.flow_start_event, start.event_id);
  const requests = [];
  for (const [name, change] of [
    ["flow_pass_reserve", {assignment: "Review"}],
    ["flow_pass_finish", {outcome: "Reviewed", if_task_revision: detail.revision, note: "Proof", next: null}],
  ]) {
    const status = await run("flow_status", scope);
    assert.equal(status.flow_start_event, detail.flow_start_event);
    const request = {...write, ...change, key: "review", request_key: "guard-" + name, if_revision: status.budget_revision};
    const before = await call("task_context", scope);
    if (format === "json") {
      const method = camel(name);
      for (const bad of [{if_flow_start_event: other.event_id}, {ifFlowStartEvent: {id: start.event_id}}]) {
        const raw = JSON.stringify({...inputs(name, request), ...bad});
        await assert.rejects(peer.json("FlowService", method, raw), e => e.failure.code === "invalid_argument");
      }
    }
    await assert.rejects(call(name, {...request, if_flow_start_event: other.event_id}), error => {
      const failure = peer ? error.failure : JSON.parse(error.message);
      return failure.code === "conflict" && !!failure.fix;
    });
    assert.deepEqual(await call("task_context", scope), before);
    const guarded = {...request, if_flow_start_event: start.event_id};
    requests.push([name, guarded, await run(name, guarded)]);
  }
  const after = await call("task_context", scope);
  assert.equal(after.flow.budget.used, 1);
  assert.equal(after.flow.budget.open, 0);
  for (const [name, request, reply] of requests) assert.deepEqual(await run(name, request), reply);
  assert.deepEqual(await call("task_context", scope), after);
}

async function previousPasses(folder, connection, previousBinary, previousBinding) {
  const prior = await import(pathToFileURL(resolve(previousBinding)).href);
  const dir = await realpath(await mkdtemp(resolve(folder, "previous-")));
  const project = dir + "/project";
  await mkdir(project);
  const receipts = [];
  await serve(resolve(previousBinary), dir, "off", async (_, origin) => {
    const {call} = await control(origin);
    await call("project_add", {project});
    const {id: task, revision} = await call("task_add", {project, type: "task", title: "Original", author: owner});
    const scope = {project, task};
    const write = {...scope, author: agent};
    await call("flow_start", write);
    await call("flow_budget_adopt", {...write, used: 0});
    const [start] = (await call("timeline", {...scope, event: ["flow_start"]})).items;
    const peer = connection(origin, "http");
    try {
      for (const [name, change] of [
        ["flow_pass_reserve", {assignment: "Review"}],
        ["flow_pass_finish", {outcome: "Done", if_task_revision: revision, note: "Proof", next: "Publish"}],
      ]) {
        const before = await call("task_context", scope);
        const method = camel(name);
        const args = {...write, ...change, key: "check", if_revision: before.flow.budget_revision, request_key: name};
        const wire = inputs(name, args);
        const {In} = prior.FlowService.methods[method.toLowerCase()];
        const writer = new prior.BaboonBinWriter();
        const context = prior.BaboonCodecContext.Default;
        In.binCodec().encode(context, In.jsonCodec().decode(context, wire), writer);
        const prefix = writer.toBytes();
        const guarded = encoded(method, {...wire, ifFlowStartEvent: start.event_id});
        assert.deepEqual(guarded.slice(0, prefix.length), prefix);
        const suffix = new BaboonBinReader(guarded.slice(prefix.length));
        assert(BinTools.readBool(suffix));
        assert.equal(BinTools.readString(suffix), start.event_id);
        assert.equal(suffix.remaining(), 0);
        await assert.rejects(peer.ueba("FlowService", method, guarded), e =>
          e.failure.code === "invalid_argument" && e.status === 400);
        assert.deepEqual(await call("task_context", scope), before);
        // The prefix alone must be a valid write, not a refusal for unrelated reasons.
        await peer.ueba("FlowService", method, prefix);
        receipts.push([name, args, await call(name, args)]);
      }
    } finally {
      peer.close();
    }
  });
  await serve(binary, dir, "off", async (_, origin) => {
    const peer = connection(origin, "http");
    try {
      for (const format of ["json", "ueba"]) {
        for (const [name, args, receipt] of receipts) {
          const replay = await remote(peer, format)(name, args);
          assert.deepEqual(normalize(replay, dir, "", receipt), normalize(receipt, dir, ""));
        }
      }
    } finally {
      peer.close();
    }
  });
  console.log("Guard suffix, previous daemon refusal and unguarded receipt replay verified");
}

async function rejectAuthors(peer, mcp, name, args) {
  const method = camel(name);
  const { service } = binding(method);
  for (const author of [undefined, { kind: "agent", agent: "probe" }]) {
    const invalid = { ...args, author };
    let refusal;
    await assert.rejects(peer.json(service, method, JSON.stringify(inputs(name, invalid))), error => {
      assert.equal(error.status, 400, name);
      refusal = error.failure;
      assert.equal(refusal.code, "invalid_argument", name);
      assert.match(refusal.message, /author/, name);
      assert(refusal.fix, name);
      return true;
    });
    if (author) {
      await assert.rejects(mcp.call(name, invalid), error => {
        assert.deepEqual(Failure.jsonCodec().decode(ctx, JSON.parse(error.message)), refusal, name);
        return true;
      });
    }
  }
}

async function exercise(dir, origin, baseline, protocol, format, connection) {
  const mcp = await control(origin);
  const project = dir + "/main";
  const other = dir + "/other";
  await mkdir(project);
  await mkdir(other);
  const peer = protocol && (await connection(origin, protocol));
  const call = peer ? remote(peer, format) : mcp.call;
  const checked = new Set();
  const checkAuthors = protocol === "http" && format === "json";
  const authored = new Set();
  let index = 0;
  async function run(name, args) {
    if (checkAuthors && args.author && !authored.has(name)) {
      await rejectAuthors(peer, mcp, name, args);
      authored.add(name);
    }
    const result = await call(name, args).catch((e) => {
      throw new Error(name + " " + protocol + " " + format + " " + e.message);
    });
    const sample = [name, normalize(result, dir, "", baseline[index]?.[1])];
    if (name === "task_read") {
      assert(result.eof);
      const event = JSON.parse(result.text);
      assert(result.text.includes("UniqueNeedle"));
      sample[1].text = normalize(event, dir, "");
    }
    if (peer) assert.deepEqual(sample, baseline[index]);
    else baseline.push(sample);
    checked.add(name);
    index++;
    return result;
  }
  try {
    if (peer) {
      const version = await call("get_version_info", {});
      assert.deepEqual(version, { current: "1.0.0", minimum: "1.0.0" });
      assert.equal((await call("settings", {})).semantic_search, false);
      assert.deepEqual(await call("streams", {}), {
        events: "/admin/api/events",
        upload: "/admin/api/artifacts/upload",
        download: "/admin/api/artifacts/download",
      });
    }
    await run("project_list", {});
    await run("project_add", { project, key: "ORI" });
    assert.deepEqual(await run("project_resolve", {directory: project}), {root: project, registered: true});
    await run("project_add", { project: other, key: "DST" });
    await run("project_status", { project });
    const root = await run("task_add", { project, type: "task", title: "Main", author: owner });
    const task = root.id;
    const scope = { project, task };
    assert.deepEqual((await run("task_projects",{all:true,task})).projects,[project]);
    const write = { ...scope, author: agent };
    const otherTask = await run("task_add", { project, type: "task", title: "Second", author: agent });
    const update = { ...write, next: "read", request_key: "one", if_revision: Number(root.revision) };
    const updated = await run("task_update", update);
    await run("task_update", update);
    const before = await run("project_status", { project });
    await assert.rejects(call("task_update", { ...update, request_key: "two", next: "stale" }), (error) => {
      if (peer) assert.equal(error.status, protocol === "http" ? 409 : undefined);
      const refusal = peer ? flatten(Failure.jsonCodec().encode(ctx, error.failure), error.failure) : JSON.parse(error.message);
      assert.equal(refusal.code, "conflict");
      assert.deepEqual(refusal.detail.changed_fields, ["next"]);
      assert.equal(Number(refusal.detail.current_revision), Number(updated.revision));
      return true;
    });
    assert.equal((await run("project_status", { project })).generation, before.generation);
    await run("task_update", { ...write, next: null });
    await run("task_note", { ...write, text: "note" });
    await run("task_log", { ...write, text: "log" });
    await run("task_link", { ...write, relation: "block", targets: [otherTask.id] });
    const [listed] = (await run("task_links", scope)).items;
    assert.equal(listed.edge.target, otherTask.id);
    assert.equal(listed.peer.id, otherTask.id);
    await run("task_unlink", { ...write, relation: "block", targets: [otherTask.id] });
    const q = await run("task_add", {
      project,
      parent: task,
      type: "decision",
      title: "Choose",
      author: agent,
      options: ["First", "Second"],
    });
    if (peer) await rejectWrites(peer, format, mcp.call, scope, otherTask.id, q.id, origin);
    await run("task_list", { project });
    const context = await run("task_list", { project, words: "choose " + q.id, tree_context: true });
    assert.deepEqual(context.items.map(row => row.id), [task, q.id]);
    assert.equal(context.items[0].context, true);
    assert.equal(context.items[1].context, false);
    assert.deepEqual((await run("task_list", {project, text:q.id, tree_context:true})).items.map(i=>i.context), [true,false]);
    await run("project_status", { project });
    const [preview] = (await run("task_decisions", { project })).items;
    assert.equal(preview.desc_truncated,false);
    assert.deepEqual(preview.option_previews.map(v=>v.label),["First","Second"]);
    assert(!("options" in preview));
    await run("task_decisions", { all: true, state: "open", interleave: true });
    await run("task_answer", { project, task: q.id, answer: 2, author: owner });
    const answered = await run("task_show", {project, task:q.id});
    assert(answered.answered_at && Number(answered.options_total) === 2 && !("asker" in answered));
    await run("task_reopen", { project, task: q.id, author: owner });
    await run("task_answer", { project, task: q.id, answer: "2", author: owner });
    await run("task_show", { project, task: q.id });
    await run("task_move", { project, task: otherTask.id, parent:task, author:agent });
    const activity = await run("project_status", {project});
    assert.equal(activity.recent[0].id,otherTask.id);
    await run("task_update", { project, task: otherTask.id, author: agent, status: "blocked", reason: "Needs keys" });
    const [stuck] = (await run("task_list", { project, attention: "blocked" })).items;
    assert.equal(stuck.reason, "Needs keys");
    assert.deepEqual([stuck.root.id, stuck.ancestors.map(row => row.id)], [task, [task]]);
    assert.equal(stuck.status_history, peer ? null : undefined);
    const withHistory = { project, attention: "blocked", include_status_history: true };
    const [dated] = (await run("task_list", withHistory)).items;
    assert.equal(dated.id, otherTask.id);
    assert.equal(dated.status_history.current, true);
    assert.equal(dated.status_history.truncated, false);
    assert.deepEqual(dated.status_history.changes.map(change => change.status), [otherTask.status, "blocked"]);
    assert.deepEqual(dated.status_history, (await mcp.call("task_list", withHistory)).items[0].status_history);
    const counts = (await run("task_show", scope)).counts;
    assert.equal(Number(counts.child_total), 1);
    assert.equal(Number(counts.child_done), 0);
    const local = await run("timeline", {project, event:["move"]});
    assert.equal(local.items[0].id,otherTask.id);
    const changes = await run("task_history", {project, task:otherTask.id});
    assert(Number(changes.events[0].id) > 0);
    await run("task_move", { project, task: otherTask.id, to_project: other, root: true, author: agent });
    const moved = { project: other, task: "DST-T-1", author: agent };
    await run("task_archive", { ...moved, archive_disposition: "cancelled" });
    await run("task_reopen", moved);
    const ordered = await run("task_list", {all:true, root:true, project_order:[other], limit:1});
    assert.equal(ordered.next_project, project);
    assert.deepEqual(ordered.unavailable, []);
    await run("task_decisions", {all:true, project_order:[]});
    const first = await run("task_list", { all: true, limit: 1 });
    assert(first.next_cursor);
    await run("task_list", { all: true, limit: 1, cursor: first.next_cursor });
    await run("flow_status", scope);
    await run("flow_budget_adopt", { ...write, used: 0, cap: 3 });
    await run("flow_start", write);
    await run("flow_pass_reserve", { ...write, key: "round", assignment: "read" });
    assert.equal(Number((await run("flow_pass_reserve", { ...write, key: "round", assignment: "read" })).used), 1);
    const finish = await run("flow_pass_finish", { ...write, key: "round", outcome: "verified",
      note: "Verified", next: "Publish", if_task_revision: Number((await call("task_show", scope)).revision) });
    assert.equal(finish.task_revision, (await call("task_show", scope)).revision);
    await run("flow_pass_assert_idle", scope);
    await run("flow_pause", { ...write, checkpoint: "x".repeat(24000) });
    const flow = await run("flow_status", scope);
    assert.equal(flow.checkpoint.length, 4096);
    assert.equal(flow.continuations[0].field, "/checkpoint");
    const paused = await run("task_context", scope);
    const rest = await call("task_read", {...scope, cursor: paused.flow.continuations[0].cursor, limit: 65536});
    assert(rest.eof);
    assert.equal(paused.flow.checkpoint + rest.text, "x".repeat(24000));
    await run("flow_resume", write);
    await run("flow_await", { ...write, reason: "reason", wait_key: "waiting" });
    const [waitingFlow] = (await run("flow_list", { all: true, state: "active" })).items;
    assert.equal(waitingFlow.task_blocked, false);
    assert.deepEqual((await run("flow_list", { all: true, attention: "waiting" })).items, [waitingFlow]);
    const scopedWaiting = await run("flow_list", { project, attention: "waiting" });
    assert.deepEqual(scopedWaiting.unavailable, []);
    assert.equal(scopedWaiting.items[0].task_id, waitingFlow.task_id);
    await run("flow_resume", { ...write, answer: "ok", wait_key: "waiting" });
    await run("flow_await", { ...write, reason: "second reply", wait_key: "again" });
    await run("flow_resume", { ...write, answer: "approved", wait_key: "again" });
    await run("flow_close", { ...write, outcome: "finished" });
    const transitions = ["flow_start", "flow_pass_reserve", "flow_pass_finish", "flow_pause",
      "flow_resume", "flow_await", "flow_resume", "flow_await", "flow_resume", "flow_close"];
    const events = [];
    const cursors = new Set();
    let cursor = null;
    do {
      const page = await run("timeline", { ...scope, event: [...new Set(transitions)], limit: 3,
        ...(cursor ? { cursor } : {}) });
      events.push(...page.items);
      cursor = page.next_cursor;
      assert(events.length <= transitions.length);
      assert(!cursor || (page.items.length && !cursors.has(cursor)));
      cursors.add(cursor);
    } while (cursor);
    assert.deepEqual(events.map(event => event.type).reverse(), transitions);
    const pause = events.find(event => event.type === "flow_pause");
    assert(pause.truncated);
    const detail = await call("task_read", { ...scope, cursor: pause.cursor, limit: 65536 });
    assert.equal(JSON.parse(detail.text).checkpoint, "x".repeat(24000));
    const content = Buffer.from("File text");
    const sha256 = createHash("sha256").update(content).digest("hex");
    const bytes_base64 = content.toString("base64");
    const file = { ...scope, name: "a.txt" };
    const added = await run("artifact_add", { ...file, author: owner, bytes_base64 });
    await run("artifact_read", { ...file, revision: Number(added.revision), offset: 2, length: 3 });
    const replaced = await run("artifact_add", { ...file, author: owner, bytes_base64, if_revision: Number(added.revision) });
    const versions = { ...file, versions: true, limit: 1 };
    const newest = await run("artifact_show", versions);
    assert(newest.next_cursor && newest.more);
    const oldest = await run("artifact_show", { ...versions, cursor: newest.next_cursor });
    assert.deepEqual([newest, oldest].map(page => Number(page.versions[0].revision)), [replaced, added].map(row => Number(row.revision)));
    await run("artifact_remove", { ...file, if_revision: Number(replaced.revision), author: agent });
    await run("artifact_link", { ...write, name: "link", location: "https://example.org/file" });
    const { upload } = await run("artifact_upload_begin", { ...scope, name: "b.txt" });
    await run("artifact_upload_chunk", { project, upload, offset: 0, bytes_base64, sha256 });
    await run("artifact_upload_status", { project, upload });
    await run("artifact_upload_finish", { project, upload, size: content.length, sha256, author: owner });
    await run("artifact_list", scope);
    assert.equal((await run("task_show", scope)).next, "Publish");
    await run("timeline", { project });
    assert.deepEqual((await run("timeline", {project, groups:[]})).items,[]);
    await run("timeline", {project, groups:["flows","decisions"]});
    await run("task_note", { ...write, text: "UniqueNeedle" + "x".repeat(24000) });
    const history = await run("task_history", scope);
    assert(history.events[0].continuations.length);
    const edits = history.events.filter((event) => event.type === "updated");
    assert.equal(edits[0].patch.next, "Publish");
    assert.equal(edits[1].patch.next, null);
    assert.equal(edits[2].patch.next, "read");
    const timeline = await run("timeline", { project, limit: 1 });
    assert(timeline.items[0].truncated);
    await run("task_read", { ...scope, cursor: timeline.items[0].cursor, limit: 65536 });
    await run("recap", { project, limit: 5 });
    await run("project_status", { all: true });
    const query = { project, mode: "exact", text: "UniqueNeedle" };
    await poll(async () => {
      const page = await call("search_query", query);
      return !page.partial && page.items.length === 1 && page.items[0].task === task;
    }, "UniqueNeedle note");
    const found = await run("search_query", query);
    const detailed = await run("search_query", { ...query, verbose: true });
    assert(Array.isArray(detailed.items[0].ancestors));
    assert.equal(detailed.items[0].task_archived, false);
    await run("search_read", { project, hit: found.items[0].hit, limit: 4 });
    const blocked = { project, author: owner, status: "blocked" };
    const defect = await run("task_add", { ...blocked, type: "defect", title: "Urgent", severity: "critical" });
    const regular = await run("task_add", { ...blocked, type: "task", title: "Dependency" });
    for (const rows of [
      (await run("project_status", { project })).blocked,
      (await run("task_list", { project })).items,
      (await call("task_list", { all: true, root: true })).items,
      (await run("task_list", { all: true, status: "blocked" })).items,
    ]) {
      assert.equal(rows.find(row => row.id === defect.id).severity, "critical");
      assert.equal(rows.find(row => row.id === regular.id).severity, null);
    }
    const tagged = await run("task_add", { project, type: "task", title: "Tag check", author: owner, tags: ["Red", "blue"] });
    const taggedScope = { project, task: tagged.id };
    const taggedWrite = { ...taggedScope, author: owner };
    const many = Array.from({length: 17}, (_, i) => String(i));
    for (const [operation, args] of [
      ["task_update", { ...taggedWrite, tags: many }],
      ["task_update", { ...taggedWrite, add_tags: [" RED "], remove_tags: ["red"] }],
      ["task_list", { project, tag: ["bad!"] }],
      ["task_tags", { project, view: "all", archived: false }],
    ]) {
      await assert.rejects(call(operation, args), error => {
        const refusal = peer ? error.failure : JSON.parse(error.message);
        assert.equal(refusal.code, "invalid_argument");
        return true;
      });
    }
    assert.deepEqual((await call("task_list", {project, tag: many})).items, []);
    await call("task_update", {...taggedWrite, remove_tags: many});
    assert.deepEqual((await run("task_show", taggedScope)).tags, ["blue", "red"]);
    await run("task_update", { ...taggedWrite, add_tags: ["green"], remove_tags: ["red"] });
    await run("task_update", { ...taggedWrite, status: "in-progress", tags: ["green", "navy"] });
    const changesByTag = await run("timeline", taggedScope);
    assert.equal(changesByTag.items[0].type, "status");
    assert.deepEqual(changesByTag.items[0].tags_added, ["navy"]);
    assert.deepEqual(changesByTag.items[1].tags_removed, ["red"]);
    assert.deepEqual(changesByTag.items[2].tags, ["blue", "red"]);
    await run("task_history", taggedScope);
    const roots = await run("task_list", { project, root: true, attention: "in_progress_roots" });
    assert(roots.items.some(row => row.id === tagged.id));
    const question = await run("task_add", { project, type: "decision", title: "Tagged?", author: owner, tags: ["green"] });
    assert.deepEqual((await run("task_decisions", { project })).items.find(row => row.id === question.id).tags, ["green"]);
    const taggedPage = await run("task_list", { project, tag: ["green", "navy"] });
    assert.deepEqual(taggedPage.items.map(row => row.tags), [["green", "navy"]]);
    const tagCounts = await run("task_tags", { project, view: "all" });
    assert.equal(tagCounts.items[0].tag, "green");
    assert.equal(Number(tagCounts.items[0].count), 2);
    await run("task_tags", { all: true, active_only: true, archived: false, exclude_decisions: true });
    const tagQuery = { project, mode: "exact", tag: ["navy"], field: ["tag"], text: "green", verbose: true };
    await poll(async () => !(await call("search_query", tagQuery)).partial, "tag index");
    assert.equal((await run("search_query", tagQuery)).items[0].source_label, "Tags");
    await run("task_update", { ...taggedWrite, tags: [] });
    assert.deepEqual((await run("task_show", taggedScope)).tags, []);
    await writeFile(project + "/proof.txt", "Proof");
    assert.equal((await run("artifact_add", { project, author: owner, file: project + "/proof.txt" })).name, "proof.txt");
    await run("task_update", { ...taggedWrite, lens: "tests", verdict: "fail", revision_reviewed: "a1" });
    await run("task_log", { ...taggedWrite, text: "Review findings", lens: "tests", verdict: "fail" });
    await run("project_status", { project });
    await run("task_update", { ...taggedWrite, verdict: null });
    await run("task_history", taggedScope);
    await run("task_update", { ...taggedWrite, status: "closed", disposition: "rejected" });
    const rejected = { project, mode: "exact", text: "Tag check", field: ["title"], status: ["closed"], verbose: true };
    await poll(async () => {
      const page = await call("search_query", rejected);
      return !page.partial && page.items.length === 1;
    }, "rejected task indexed");
    const [hit] = (await run("search_query", rejected)).items;
    assert.equal(hit.task_id, tagged.id);
    assert.equal(hit.task_status, "closed");
    assert.equal(hit.task_disposition, "rejected");
    await run("task_update", { ...taggedWrite, status: "planned" });
    const historyByStatus = await run("task_history", { ...taggedScope, status: ["planned", "closed"] });
    assert.equal(historyByStatus.events[0].previous_disposition, "rejected");
    assert.equal(historyByStatus.events[1].patch.disposition, "rejected");
    await passTransitions(run, call, project, peer, format);
    await guardedPasses(run, call, project, peer, format);
    await cleanup(run, project, peer, format);
    assert.equal((await run("project_remove", { project: other })).removed, true);
    assert.deepEqual(checked, new Set(mcp.catalog));
    if (checkAuthors) assert.equal(authored.size, 28);
    if (peer) assert.equal(index, baseline.length);
    console.log(protocol || "MCP", format, checked.size, "operations", index, "calls");
  } finally {
    if (peer) peer.close();
  }
}

async function checkBinaryFrames(connection) {
  const socket = globalThis.WebSocket;
  let response;
  globalThis.WebSocket = class {
    static OPEN = 1;
    readyState = 1;
    send(request) {
      this.onmessage({data: response(request)});
    }
    close() {}
  };
  try {
    const peer = connection("http://127.0.0.1", "ws");
    const call = () => peer.ueba("Echo", "echo", Uint8Array.of(42));
    response = request => Uint8Array.of(1, ...request.subarray(1)).buffer;
    assert.deepEqual(await call(), Uint8Array.of(42));
    const message = JSON.stringify({code: "conflict", message: "Refused", fix: "Check"});
    const payload = new TextEncoder().encode(message);
    const failure = request => Uint8Array.of(2, ...request.subarray(1, 17), payload.length, ...payload);
    response = request => failure(request).buffer;
    await assert.rejects(call(), error => error.failure?.code === "conflict");
    response = request => Uint8Array.of(...failure(request), 0).buffer;
    await assert.rejects(call(), /Trailing bytes/);
    response = request => failure(request).slice(0, 17).buffer;
    await assert.rejects(call(), error => !error.failure);
    response = request => Uint8Array.of(9, ...request.subarray(1)).buffer;
    await assert.rejects(call(), /Unexpected reply/);
    peer.close();
  } finally {
    globalThis.WebSocket = socket;
  }
}

async function buildConsumers(folder) {
  const root = fileURLToPath(new URL("../", import.meta.url));
  const modules = resolve(folder, "node_modules/@ori");
  await mkdir(modules, { recursive: true });
  await symlink(resolve(root, "api"), resolve(modules, "api"), "dir");
  await writeFile(resolve(folder, "package.json"), JSON.stringify({ type: "module" }));
  for (const file of ["ledger.ts", "transport.ts"]) {
    await copyFile(resolve(root, "examples", file), resolve(folder, file));
  }
  execFileSync(process.env.TSC || "tsc", [
    "--strict", "--target", "ES2022", "--module", "ESNext", "--moduleResolution", "bundler", "ledger.ts",
  ], { cwd: folder, stdio: "inherit" });
  const { connection } = await import(pathToFileURL(resolve(folder, "transport.js")).href);
  const { edit } = await import(pathToFileURL(resolve(folder, "ledger.js")).href);
  const builds = execFileSync("cargo", [
    "build", "--offline", "--locked", "--example", "ledger", "--message-format=json",
  ], { cwd: root, encoding: "utf8", maxBuffer: 8 * 1024 * 1024 });
  const rust = builds.trim().split("\n").map(line => JSON.parse(line)).find(row => row.executable).executable;
  return { connection, edit, rust };
}

async function checkConsumers(dir, origin, protocol, format, examples) {
  const { call } = await control(origin);
  const project = dir + "/examples";
  await mkdir(project);
  await call("project_add", { project, key: "EX" });
  for (const language of ["typescript", "rust"]) {
    const { id: task } = await call("task_add", { project, type:"task", title:"Sample", author:owner });
    const { generation } = await call("project_status", { project });
    const args = [origin, protocol, format, project, task];
    if (language === "rust") execFileSync(examples.rust, args, { stdio: "inherit" });
    else await examples.edit(...args);
    assert.equal((await call("project_status", { project })).generation, generation + 1);
    const { events } = await call("task_history", { project, task });
    assert.equal(events.length, 2);
    assert.deepEqual(events[0].author, { kind: "agent", agent: language, session: "example" });
    assert.equal(events[0].patch.title, "Sample edited");
    console.log(language, protocol, format, "guarded write and stale conflict verified");
  }
}

const folder = await mkdtemp(resolve(tmpdir(), "ori-baboon-"));
try {
  const examples = await buildConsumers(folder);
  const { connection } = examples;
  await checkBinaryFrames(connection);
  const previous = process.argv.slice(3);
  if (previous.length) {
    assert.equal(previous.length, 2, "Supply both the previous daemon and its generated browser.mjs");
    await previousPasses(folder, connection, ...previous);
  }
  const baseline = [];
  await daemon(folder, "off", (dir, origin) => exercise(dir, origin, baseline, null, null, connection));
  for (const protocol of ["http", "ws"]) {
    for (const format of ["json", "ueba"]) {
      await daemon(folder, "off", async (dir, origin) => {
        await exercise(dir, origin, baseline, protocol, format, connection);
        await checkConsumers(dir, origin, protocol, format, examples);
      });
    }
  }
  await daemon(folder, "usearch", async (_, origin) => {
    const peer = await connection(origin, "http");
    assert.equal((await remote(peer, "json")("settings", {})).semantic_search, true);
  });
} finally {
  await rm(folder, { recursive: true, force: true });
}
