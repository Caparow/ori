import assert from "node:assert/strict";
import { createHash } from "node:crypto";
import test from "node:test";
import { ActivityService, Author, FlowService, TaskService, encodeEvidence, input, pages } from "ori-api";
import { fixture, until } from "./fixture.mjs";
import { call, profile, required, worker } from "./campaign-sdk.mjs";

const campaign = "/ori-campaign";
const goals = "ponygirls-codex-goals:state-v1";
const runs = "ponygirls-subagents:runs-v1";
const checkpoint = "Replay the parser cases";
const waitKey = "review-parser";

async function setup(t) {
  required("ORI_BIN");
  const fx = await fixture(t);
  const sdk = await profile(t, fx);
  const { client, project } = fx;
  const author = new Author("owner", undefined, undefined);
  const add = async title => (await client.tasks.taskAddJson(input(TaskService.methods.taskadd.In,
    { project, type: "task", status: "in-progress", author, title }))).task.id;
  const task = await add("Parser");
  const other = await add("Independent task");
  const { flow } = await client.flows.flowStartJson(input(FlowService.methods.flowstart.In, { project, task, author }));
  await client.flows.flowAwaitJson(input(FlowService.methods.flowawait.In, {
    project, task, author, ifRevision: flow.revision, checkpoint, waitKey, reason: "Review required",
  }));
  const status = async () => (await client.flows.flowStatusJson(input(FlowService.methods.flowstatus.In, { project, task }))).flow;
  const waiting = await status();

  async function logs(id) {
    const history = await pages(cursor => client.tasks.taskHistoryJson(input(TaskService.methods.taskhistory.In,
      { project, task: id, cursor, limit: 10n })));
    return history.flatMap(page => page.events).filter(event => event.type_ === "log").reverse();
  }
  async function checkState() {
    const current = await status();
    assert.equal(current.revision, waiting.revision);
    assert.equal(current.state, "waiting");
    assert.equal(current.checkpoint, checkpoint);
    const detail = await client.tasks.taskShowJson(input(TaskService.methods.taskshow.In, { project, task }));
    assert.equal(detail.task.status, "in-progress");
    assert.equal(detail.task.verdict, undefined);
    assert.equal(detail.task.assignee, undefined);
  }
  return { sdk, task, other, client, project, waiting, logs, checkState };
}

test("adapter first · goal before the first prompt, conflict, restart, fork and explicit resumption", async t => {
  const { sdk, task, other, client, project, logs, waiting, checkState } = await setup(t);
  const manager = sdk.fresh();
  const objective = "Handle the private parser case";
  const link = campaign + " " + task;
  let goalId;
  await sdk.run(manager, sdk.adapterFirst, undefined, async ({ command, prompt, prompts, inputs, feed }) => {
    assert.match(await command(link), new RegExp("^Linked project " + task + ".*memory"));
    await command("/goal " + objective);
    assert.deepEqual(inputs, [objective]);
    const source = feed(goals);
    const active = source.read();
    assert.equal(active.kind, "committed");
    assert.equal(active.sessionId, manager.getSessionId());
    assert.equal(active.status, "active");
    goalId = active.goalId;
    await until(async () => (await logs(task)).length === 1, "goal reached Ori before first prompt");
    const [first] = await logs(task);
    assert.equal(first.author.session, manager.getSessionId());
    assert(first.payload.text.includes("Pi goal " + goalId + " active"));
    assert(first.payload.text.includes("Ori flow " + task + " waiting r" + waiting.revision));
    assert(first.payload.text.includes(createHash("sha256").update(checkpoint).digest("hex")));
    const conflict = await command(campaign + " " + other);
    assert(conflict.startsWith("Conflict project " + task), conflict);
    assert(conflict.slice(0, 60).includes(campaign + " off"), conflict);
    const status = await command(campaign);
    assert(status.startsWith("Linked project " + task) && status.includes(goalId) && status.includes(project), status);
    assert.doesNotMatch(status, /private parser|\x1b/);
    await command("/goal pause");
    await until(async () => (await logs(task)).length === 2, "pause reached original task");
    assert.equal(source.read().status, "paused");
    assert.deepEqual(prompts, []);
    const guidance = await prompt("Inspect the task");
    assert(guidance.includes(task) && guidance.includes(checkpoint) && guidance.includes(waitKey));
    assert(!guidance.includes(objective), "private objective excluded from system instructions");
  });
  const file = manager.getSessionFile();
  const fork = sdk.fork(file);
  await sdk.run(fork, sdk.nativeFirst, { type: "session_start", reason: "fork", previousSessionFile: file },
    async ({ command, feed, prompt }) => {
      assert.notEqual(fork.getSessionId(), manager.getSessionId());
      assert.equal(feed(goals).read().goalId, goalId);
      assert.match(await command(campaign), /^Off project —/);
      const guidance = await prompt("Find work");
      assert(guidance.includes(campaign + " TASK") && !guidance.includes(checkpoint));
    });
  await sdk.run(sdk.open(file), sdk.adapterFirst, undefined, async ({ command, feed }) => {
    assert((await command(campaign)).startsWith("Linked project " + task));
    assert.equal(feed(goals).read().goalId, goalId);
    assert.match(await command(campaign + " retry"), /^Retried project /);
    assert.equal((await logs(task)).length, 2, "no replay of accounting changes or forked goal");
    assert((await command(campaign + " off")).startsWith("Off project " + task));
    await command("/goal clear");
    assert.equal(feed(goals).read().kind, "cleared");
  });
  await sdk.run(sdk.fresh(), sdk.nativeFirst, undefined, async ({ command, prompt, feed }) => {
    await command(link);
    const guidance = await prompt("Resume");
    const { items: [paused] } = await client.activity.timelineJson(input(ActivityService.methods.timeline.In,
      { project, task, event: ["log"], limit: 1n }));
    assert(paused.payload.text.includes("Pi goal " + goalId + " paused"));
    assert(paused.eventId && guidance.includes(paused.eventId));
    assert(guidance.includes(checkpoint) && guidance.includes(waitKey));
    assert.equal(feed(goals).read().kind, "cleared");
  });
  assert.equal((await logs(task)).length, 2);
  assert.deepEqual(await logs(other), []);
  await checkState();
});

test("saved pass link · native nested and mixed assignments, restart, cap veto and evidence-only mode", async t => {
  const { sdk, client, project, other: task, logs } = await setup(t);
  const fields = { project, task, author: new Author("owner", undefined, undefined) };
  const status = async () => (await client.flows.flowStatusJson(input(FlowService.methods.flowstatus.In, { project, task }))).flow;
  const link = campaign + " " + task;
  const manager = sdk.fresh();
  const assignment = name => ({ task_name: name, message: "private assignment", profile: "reader", notify: "none", model: worker });
  const wrapper = api => api.registerTool({
    name: "delegate", label: "Delegate", description: "Delegate a read", parameters: { type: "object", properties: {} },
    async execute(id, _args, _signal, _update, ctx) {
      const nested = await ctx.executeTool("spawn_agent", assignment(id));
      return { ...nested.result, isError: nested.isError };
    },
  });
  await sdk.run(manager, sdk.adapterFirst, undefined, async ({ command, prompt, session }) => {
    await prompt("Save session");
    await command(link + " --passes");
    assert.equal((await status()).state, "absent");
    await client.flows.flowStartJson(input(FlowService.methods.flowstart.In, fields));
    await command(link + " --passes");
    assert.equal((await status()).budget, undefined);
    await client.flows.flowBudgetAdoptJson(input(FlowService.methods.flowbudgetadopt.In, { ...fields, used: 0n, cap: 2n }));
    await command(link + " --passes");
    assert.equal((await status()).budget.used, 0n);
    await prompt("Nested only", call("first", "delegate", {}));
    const first = result(session, "first");
    await until(async () => {
      const flow = await status();
      return flow.budget.used === 1n && flow.openPasses.length === 0;
    }, "nested-only round finished");
    await prompt("Mixed calls", [call("more", "delegate", {}), call("next", "send_message", {
      target: first.agentId, mode: "task", message: "private follow-up", notify: "none",
    })]);
    result(session, "more");
    assert.notEqual(result(session, "next").taskRunId, first.taskRunId);
    await until(async () => {
      const flow = await status();
      return flow.budget.used === 2n && flow.openPasses.length === 0;
    }, "one mixed round finished");
    await until(async () => (await logs(task)).filter(e => e.payload.text.includes('"task.terminal"')).length === 3,
      "all three native outcomes reached the original ledger");
  }, wrapper);
  await sdk.run(sdk.open(manager.getSessionFile()), sdk.nativeFirst, undefined, async ({ command, prompt, feed, session }) => {
    const before = feed(runs).watermark();
    await prompt("Cap reached", call("denied", "spawn_agent", assignment("denied")));
    assert(session.messages.find(m => m.role === "toolResult" && m.toolCallId === "denied").isError);
    assert.equal(feed(runs).watermark(), before, "no native dispatch despite an otherwise valid assignment");
    await command(link);
    await prompt("Evidence only", call("allowed", "spawn_agent", assignment("allowed")));
    result(session, "allowed");
    await until(async () => (await logs(task)).some(e => e.payload.text.includes("tool:allowed")), "evidence still enabled");
    assert.equal((await status()).budget.used, 2n);
    const events = (await pages(cursor => client.tasks.taskHistoryJson(input(TaskService.methods.taskhistory.In,
      { project, task, cursor })))).flatMap(page => page.events);
    const passes = events.filter(e => e.type_.startsWith("flow_pass_"));
    assert.equal(passes.length, 4);
    assert.equal(new Set(passes.map(e => e.payload.key)).size, 2);
    assert.doesNotMatch(JSON.stringify(passes, (_, value) => typeof value === "bigint" ? String(value) : value), /private assignment|private follow-up/);
  });
});

function result(session, id) {
  const message = session.messages.find(m => m.role === "toolResult" && m.toolCallId === id);
  assert.ok(message, id);
  const text = message.content[0].text;
  assert(!message.isError, text);
  return JSON.parse(text);
}

function readRun(feed, requestId) {
  const events = [];
  let after = 0;
  for (;;) {
    const page = feed.read(after, 1);
    events.push(...page.events);
    if (page.eof) break;
    assert(page.nextSeq > after);
    after = page.nextSeq;
  }
  const start = events.find(e => e.origin?.requestId === requestId);
  assert.ok(start, requestId);
  return events.filter(e => e.taskRunId === start.taskRunId);
}

test("reviewer status joins native short references to explicit ledger assignments and fresh author exclusions", async t => {
  const { sdk, task, other, project, client, logs, checkState } = await setup(t);
  const manager = sdk.fresh();
  const link = campaign + " " + task;
  const author = new Author("owner", undefined, undefined);
  const current = "corrected-revision";
  const revision = async () => (await client.tasks.taskShowJson(input(TaskService.methods.taskshow.In, { project, task }))).task.revision;
  let reader, writer;
  const check = () => `${campaign} --revision ${current} --authors ${writer.agentId}`;
  const suggestion = () => `Consider ${reader.agentId}`;
  async function record(taskRunId, revisionReviewed) {
    const assignment = { rootSessionId: manager.getSessionId(), agentId: reader.agentId, taskRunId,
      lens: "independent-parser-review", revisionReviewed, findings: [] };
    const evidence = encodeEvidence({ version: 1, project, root: task, subject: task, revision: revisionReviewed,
      inputs: [], claims: [{ id: "parser-review", kind: "verdict", definitionDigest: "definition", scopeDigest: "scope",
        coverageComplete: true, inputIds: [], prerequisiteIds: [], outcome: "unknown", assignment }] });
    const receipt = await client.tasks.taskLogJson(input(TaskService.methods.tasklog.In, {
      project, task, author, evidence, text: "Independent review", ifRevision: await revision(), requestKey: "assignment-" + taskRunId,
    }));
    return receipt.eventId;
  }
  async function settled(feed, id) {
    await until(async () => {
      const events = readRun(feed, "tool:" + id);
      const terminal = events.find(event => event.kind === "task.terminal");
      if (!terminal || (id === "writer" && !events.some(event => event.kind === "task.facts"))) return false;
      assert.equal(terminal.outcome, "succeeded");
      return (await logs(task)).some(item => item.payload.text.startsWith("Pi run ") &&
        JSON.parse(item.payload.text.slice("Pi run ".length)).seq === events.at(-1).seq);
    }, "native outcome logged for " + id);
  }
  await sdk.run(manager, sdk.adapterFirst, undefined, async ({ command, prompt, feed, session }) => {
    await prompt("Start saved session");
    await command(link);
    const source = feed(runs);
    await prompt("Assign implementation and independent review", ["writer", "reader"].map(profile => call(profile, "spawn_agent", {
      task_name: profile, profile, isolation: "none", message: "Private fixture assignment", model: worker, notify: "none",
    })));
    writer = result(session, "writer");
    reader = result(session, "reader");
    assert.notEqual(reader.agentId, writer.agentId);
    await settled(source, "writer");
    await settled(source, "reader");
    assert.equal(source.writing(), false);
    await client.tasks.taskUpdateJson(input(TaskService.methods.taskupdate.In, {
      project, task, author, workingRevision: current, ifRevision: await revision(), requestKey: "after-review",
    }));
    const event = await record(reader.taskRunId, "before-correction");
    assert(!(await command(check())).includes(suggestion()), "no live observation yet");
    await prompt("Inspect the original reviewer", call("observe", "read_agent", { target: reader.agentId, view: "status" }));
    assert.equal(result(session, "observe").status.currentTaskRunId, reader.taskRunId);
    const before = source.watermark();
    const available = await command(check());
    assert(available.includes(suggestion()) && available.includes(event), available);
    assert(!(await command(campaign)).includes(suggestion()), "author exclusions do not persist");
    assert(!(await command(check() + "," + reader.agentId)).includes(suggestion()), "the reviewer authored a later correction");
    assert(!(await command(check().replace(current, "older"))).includes(suggestion()));
    assert(!(await command(check() + ",")).includes(suggestion()));
    assert((await command(check())).includes(suggestion()), "invalid flags did not change the association");
    assert.equal(source.watermark(), before, "status never dispatches");
    await command(campaign + " " + other);
    assert(!(await command(check())).includes(event));
    await command(link);
    assert(!(await command(check())).includes(suggestion()), "selection invalidates the observation");
    await prompt("Refresh the tree", call("tree", "list_agents", {}));
    assert((await command(check())).includes(suggestion()));
  });
  await sdk.run(sdk.open(manager.getSessionFile()), sdk.nativeFirst, undefined, async ({ command, prompt, feed, session }) => {
    assert(!(await command(check())).includes(suggestion()), "restored history is not live status");
    const observe = id => prompt("Refresh the reader", call(id, "read_agent", { target: reader.agentId, view: "status" }));
    await observe("resumed");
    const resumed = await command(check());
    assert(resumed.includes(suggestion()), resumed);
    await prompt("Request recheck", call("recheck", "send_message", {
      target: reader.agentId, message: "Private follow-up", mode: "task", notify: "none",
    }));
    const next = result(session, "recheck");
    assert.notEqual(next.taskRunId, reader.taskRunId);
    await settled(feed(runs), "recheck");
    await observe("after-recheck");
    assert(!(await command(check())).includes(suggestion()), "the prior assignment cannot authenticate a new run");
    const event = await record(next.taskRunId, current);
    const updated = await command(check());
    assert(updated.includes(suggestion()) && updated.includes(event), updated);
  });
  await checkState();
});

test("native first · review receipts, edit invalidation and a gated follow-up on a reused writer", async t => {
  const { sdk, task, other, project, logs, checkState } = await setup(t);
  const manager = sdk.fresh();
  await sdk.run(manager, sdk.nativeFirst, undefined, async ({ command, prompt, session, reviews, commands, feed }) => {
    assert.match(await command(campaign + " " + task), /^Linked project /);
    const plan = { worktree: project, files: ["source"], requirements: "Preserve empty inputs", suite: "test -s source",
      cases: [{ id: "empty", command: "test -f source" }], second: true };
    let initial;
    await prompt("Verify and repair", call("first", "verify_review", { risk: "Empty inputs", plan }), last => {
      initial = JSON.parse(last.content[0].text);
      assert.equal(initial.outcome, "revise");
      return call("repair", "write", { path: "source", content: "corrected\n" });
    }, callResult => {
      assert.equal(callResult.toolCallId, "repair");
      return call("again", "verify_review", { risk: "Check the correction", followUp: initial.followUp });
    });
    const approval = result(session, "again");
    assert.equal(approval.outcome, "passed");
    assert.notEqual(approval.revision, initial.revision);
    assert.equal(approval.contract, initial.contract);
    assert.deepEqual(reviews, ["initial", "return", "second"]);
    assert(commands.length > 4 && commands.every(e => ["first", "again"].includes(e.parentToolCallId)));
    await until(async () => (await logs(task)).some(event => event.verdict === "pass"), "review reached Ori");
    const history = await logs(task);
    const receipts = history.filter(event => event.lens === "verify_review" && event.verdict);
    assert.deepEqual(receipts.map(event => [event.revisionReviewed, event.verdict]), [
      [initial.revision, "changes_requested"], [approval.revision, "pass"],
    ]);
    const evidence = JSON.parse(receipts[1].evidence);
    assert.equal(evidence.contract, approval.contract);
    assert.deepEqual(evidence.checks, approval.checks);
    const stale = event => event.payload.text.startsWith("verify_review stale") && event.payload.text.includes(approval.revision);
    assert(!history.some(stale), "nested verification Bash did not invalidate the receipt");
    await prompt("Change candidate", call("edit", "write", { path: "source", content: "changed again\n" }));
    await until(async () => (await logs(task)).some(stale), "independent edit invalidated the receipt");

    const source = feed(runs);
    await prompt("Delegate", call("start", "spawn_agent", {
      task_name: "parser", message: "private assignment", profile: "writer", isolation: "none", notify: "none", model: worker,
    }));
    const child = result(session, "start");
    async function compare(id, destination, outcome) {
      const read = () => readRun(source, "tool:" + id);
      await until(() => read().some(event => event.kind === "task.terminal"), "worker terminal for " + id);
      const events = read();
      const terminal = events.find(event => event.kind === "task.terminal");
      assert.equal(terminal.outcome, outcome, JSON.stringify(events));
      assert(events.every(event => event.rootSessionId === manager.getSessionId()));
      const records = async () => (await logs(destination)).filter(event => event.payload.text.startsWith("Pi run "))
        .map(event => JSON.parse(event.payload.text.slice("Pi run ".length)));
      await until(async () => (await records()).some(event => event.seq === terminal.seq), "durable result for " + id);
      const logged = await records();
      assert.deepEqual(logged, read().filter(event => event.seq <= logged.at(-1).seq));
      assert.doesNotMatch(JSON.stringify(logged), /private assignment|private child output|test -s source/);
      return events;
    }
    const first = await compare("start", task, "succeeded");
    assert.match(await command(campaign + " " + other), /^Linked project /);
    await prompt("Request a gated follow-up", call("next", "send_message", {
      target: child.agentId, mode: "task", notify: "none", message: "private assignment",
      gate: { model: worker, thinkingLevel: "off", prompt: "Check source", maxRounds: 1,
        checks: [{ id: "source", command: "test -s source" }] },
    }));
    const next = result(session, "next");
    assert.notEqual(next.taskRunId, child.taskRunId);
    const second = await compare("next", other, "passed");
    assert.equal(first[0].agentId, second[0].agentId);
    assert.notEqual(first[0].taskRunId, second[0].taskRunId);
    assert.equal(second[0].kind, "gate.registered");
    assert(second.some(event => event.kind === "mailbox.accepted" && event.origin.requestId === "tool:next"));
    assert.deepEqual(second.find(event => event.kind === "gate.evidence").checks, [{ id: "source", exitCode: 0 }]);
    const candidate = second.find(event => event.kind === "gate.candidate");
    assert(second.some(event => event.kind === "gate.decision" && event.decision === "approve" &&
      event.candidateId === candidate.candidateId && second[0].reviewerIds.includes(event.reviewerId)));
    assert(!(await logs(task)).some(event => event.payload.text.includes(second[0].taskRunId)));
    const gate = await command(campaign);
    const decision = second.find(event => event.kind === "gate.decision");
    assert(gate.includes(decision.reviewerId) && gate.includes(decision.taskRunId), gate);
    assert(!gate.includes("Consider "));
    await command(campaign + " " + task);
    assert(!(await command(campaign)).includes(decision.reviewerId));
  });
  await checkState();
});
