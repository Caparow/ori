import assert from "node:assert/strict";
import { mkdirSync, mkdtempSync, realpathSync, rmSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { setImmediate } from "node:timers/promises";
import test from "node:test";
import { createEventBus } from "@earendil-works/pi-coding-agent";
import { Delivery, readTask } from "../dist/delivery.js";
import { host } from "../dist/index.js";

function fixture(t) {
  const dir = realpathSync(mkdtempSync(join(tmpdir(), "ori-campaign-host-")));
  const project = join(dir, "project");
  mkdirSync(project);
  const events = createEventBus();
  const notices = [];
  const levels = [];
  const branch = [];
  const pi = {
    events,
    appendEntry: (customType, data) => branch.push({ type: "custom", customType, data }),
    getActiveTools: () => ["tool_search"],
  };
  const task = "EX-T-2";
  const row = { project, id: task, root: { id: task }, type_: "task", ancestors: [], ancestorsOmitted: 0n, revision: 1n,
    archived: false, historical: false, status: "in-progress", createdAt: "2026-12-01T00:00:00Z" };
  const client = {
    projects: { projectResolveJson: async () => ({ registered: true, root: project }) },
    tasks: { taskShowJson: async () => ({ task: row }) },
    flows: { flowStatusJson: async () => ({ flow: { project, taskId: task, state: "waiting", revision: 5n,
      checkpoint: "package built", next: "inspect receipt", wait: { key: "owner" }, openPasses: [{ key: "p3" }] } }) },
    activity: { timelineJson: async () => ({ items: [{ project, taskId: task, eventId: "event-8", revisionReviewed: "abc123" }] }) },
  };
  const daemon = { client: () => client };
  let active;
  function open(session, independentBranch) {
    const ctx = { mode: "tui", cwd: project, ui: { notify: (text, level) => { notices.push(text); levels.push(level); } },
      sessionManager: { getSessionId: () => session, getSessionFile: () => undefined, getBranch: () => independentBranch ?? branch } };
    const delivery = new Delivery(dir, session, undefined, daemon);
    const manager = independentBranch ? { ...pi,
      appendEntry: (customType, data) => independentBranch.push({ type: "custom", customType, data }),
    } : pi;
    active = host(manager, ctx, daemon, delivery);
    return { active, delivery };
  }
  t.after(async () => {
    await active?.stop("session shutdown");
    rmSync(dir, { force: true, recursive: true });
  });
  return { open, task, project, events, notices, levels, branch, client, row, pi };
}

test("a shared writer still active after a page does not cause a refresh loop", async t => {
  const f = fixture(t);
  let probes = 0;
  f.events.on("ponygirls-subagents:runs-v1", request => request.respond({
    watermark: () => 0, subscribe: () => () => {},
    read: () => ({ events: [], nextSeq: 0, eof: true }),
    writing: () => { probes++; return true; },
  }));
  const { active } = f.open("session");
  await active.command(f.task);
  await setImmediate();
  await setImmediate();
  assert.ok(probes > 0);
  const settled = probes;
  for (let n = 0; n < 8; n++) await setImmediate();
  assert.equal(probes, settled);
});

test("a recreated task cannot receive prior evidence even after explicit retry", async t => {
  const f = fixture(t);
  const { active, delivery } = f.open("session");
  await active.command(f.task);
  const dest = await readTask(f.client, f.project, f.task);
  delivery.enqueue({ ...dest, association: "prior" }, { key: "e1", text: "held" });
  f.row.createdAt = "2026-12-02T00:00:00Z";
  await active.command("");
  assert.match(f.notices.at(-1), /0 retryable, 1 held/);
  await active.command("retry");
  assert.equal(delivery.pending()[0].count, 1);
});

test("restoration requires a live branch marker, same session and durable selection", async t => {
  const f = fixture(t);
  let session = f.open("original");
  await session.active.command(f.task);
  const marker = f.branch[0];
  await session.active.stop("session navigation");
  session = f.open("fork");
  await session.active.restore();
  const prompt = { sections: { ori: "retained" } };
  await session.active.before({ systemPromptOptions: prompt });
  assert.equal(prompt.sections.ori, "retained");
  assert(!prompt.sections["ori-pony-campaign"].includes(f.task));
  await session.active.stop("session navigation");
  session = f.open("original");
  await session.active.restore();
  const forced = { forceSystemPrompt: "keep me" };
  await session.active.before({ systemPromptOptions: forced });
  assert(forced.forceSystemPrompt.startsWith("keep me\n"));
  for (const ref of [f.task, "event-8", "abc123", "package built", "inspect receipt", "owner", "p3"])
    assert(forced.forceSystemPrompt.includes(ref), ref);
  await session.active.command("off");
  await session.active.stop("session navigation");
  f.branch.splice(0, f.branch.length, marker);
  session = f.open("original");
  await session.active.restore();
  await session.active.before({ systemPromptOptions: prompt });
  assert(!prompt.sections["ori-pony-campaign"].includes(f.task));
});

test("off interrupts a pending selection and never enables a late lookup", async t => {
  const f = fixture(t);
  const { active } = f.open("original");
  const started = Promise.withResolvers();
  const lookup = Promise.withResolvers();
  f.client.tasks.taskShowJson = () => { started.resolve(); return lookup.promise; };
  const selecting = active.command(f.task);
  await started.promise;
  const stopping = active.command("off");
  lookup.resolve({ task: f.row });
  await Promise.all([selecting, stopping]);
  assert.equal(f.branch.length, 1);
  assert.equal(f.branch[0].data.association, null);
  assert(!f.notices.some(text => text.includes(f.task)));
});

test("a conflicting live goal keeps its original assignment until explicit off", async t => {
  const f = fixture(t);
  const { active, delivery } = f.open("session");
  const other = "EX-T-3";
  f.client.tasks.taskShowJson = async ({ task }) => ({ task: { ...f.row, root: { id: task }, id: task } });
  f.events.on("ponygirls-codex-goals:state-v1", request => request.respond({
    subscribe: () => () => {},
    read: () => ({ kind: "committed", revision: 1, goalId: "goal", status: "active", sessionId: "session", objective: "private" }),
  }));
  await active.command(f.task);
  await active.command(other);
  assert.equal(f.branch.length, 1);
  assert.match(f.notices.at(-1), /EX-T-2.*\/ori-campaign off/);
  assert(!f.notices.some(text => text.includes("private")));
  assert.deepEqual(delivery.pending().map(row => row.task), [f.task]);
  await active.command("off");
  await active.command(other);
  assert.deepEqual(delivery.pending().map(row => row.task), [f.task, other]);
});

test("a new session follows log pages to the prior goal and review without leaking private text", async t => {
  const f = fixture(t);
  const { active } = f.open("another-session");
  const prior = { taskId: f.task, project: f.project, author: { agent: "ori-pony-campaign", session: "original" } };
  f.client.activity.timelineJson = async ({ cursor }) => cursor ? {
    items: [
      { ...prior, eventId: "event-4", verdict: "pass", revisionReviewed: "abc123" },
      { ...prior, eventId: "event-2", evidence: "Pi goal g12 active r6", payload: { text: "private objective" } },
    ],
  } : { items: [{ ...prior, eventId: "event-8" }], nextCursor: "earlier" };
  await active.command(f.task);
  const prompt = { sections: {} };
  await active.before({ systemPromptOptions: prompt });
  const text = prompt.sections["ori-pony-campaign"];
  for (const ref of ["event-4", "event-2", "g12", "abc123"]) assert(text.includes(ref), ref);
  assert(!text.includes("private objective"));
});

test("rejected task identifies the attempt, preserves selection and distinguishes an outage", async t => {
  const f = fixture(t);
  const { active } = f.open("session");
  await active.command(f.task);
  await active.command("EX-S-3");
  assert.match(f.notices.at(-1), /EX-S-3.*EX-T-2/);
  assert.equal(f.branch.length, 1);
  const resolve = f.client.projects.projectResolveJson;
  f.client.projects.projectResolveJson = async () => { throw new TypeError("fetch failed", { cause: new Error("private error details") }); };
  await active.command("");
  assert.match(f.notices.at(-1), /Offline.*EX-T-2/);
  assert(!f.notices.at(-1).includes("private error details"));
  assert.match(f.notices.at(-1), /\/ori-campaign.*\n0 pending/);
  f.client.projects.projectResolveJson = resolve;
  await active.command("");
  assert.match(f.notices.at(-1), /Linked project EX-T-2.*0 pending.*verify_review absent/s);
  f.pi.getActiveTools = () => ["verify_review"];
  await active.command("");
  assert(f.notices.at(-1).includes("verify_review active (no receipt)"));
});

test("offline guidance distinguishes status from recovery of pending writes", async t => {
  const f = fixture(t);
  const { active, delivery } = f.open("session");
  await active.command(f.task);
  f.client.projects.projectResolveJson = async () => { throw new TypeError("fetch failed", { cause: new Error() }); };
  await active.command("");
  assert(!f.notices.at(-1).includes("/ori-campaign retry"));
  active.capture(target => delivery.enqueue(target, { key: "lost", text: "pending" }));
  await active.command("");
  assert.match(f.notices.at(-1), /^Offline .*1 retryable, 0 held.*\/ori-campaign retry/s);
  assert.equal(f.notices.at(-1).split(f.project).length, 2);
  assert.equal(f.notices.at(-1).split(/\/ori-campaign(?=\s|$)/).length, 2);
});

test("mixed recovery separates retries from held destinations and lists each project once", async t => {
  const f = fixture(t);
  const { active, delivery } = f.open("session");
  await active.command(f.task);
  active.capture(target => {
    delivery.enqueue(target, { key: "current", text: "pending" });
    delivery.enqueue({ ...target, project: "/other/project", task: "EX-T-3" }, { key: "old", text: "older" });
  });
  await active.command("");
  const message = f.notices.at(-1);
  assert.match(message, /^Linked project EX-T-2 · 1 retryable, 1 held/);
  assert.match(message, /EX-T-3 · 0 retryable, 1 held\n\/other\/project/);
  assert.match(message, /EX-T-2 · 1 retryable, 0 held/);
  assert.equal(message.split(f.project).length, 2);
});

test("registration guidance precedes the paths of held updates", async t => {
  const f = fixture(t);
  const { active, delivery } = f.open("session");
  f.client.projects.projectResolveJson = async () => ({ registered: false });
  delivery.enqueue({ project: "/other/project", task: f.task, association: "previous", creation: "c" }, { key: "e", text: "held" });
  await active.command("");
  assert.match(f.notices.at(-1), /ori project add.*\n\/other\/project$/s);
});

test("a confirmed project change revokes capture even after returning to the original directory", async t => {
  const f = fixture(t);
  const { active } = f.open("session");
  let root = f.project;
  f.client.projects.projectResolveJson = async () => ({ registered: true, root });
  await active.command(f.task);
  root = join(f.project, "nested");
  await active.before({ systemPromptOptions: { sections: {} } });
  let captures = 0;
  active.capture(() => captures++);
  root = f.project;
  await active.before({ systemPromptOptions: { sections: {} } });
  active.capture(() => captures++);
  assert.equal(captures, 0);
  await active.command(f.task);
  active.capture(() => captures++);
  assert.equal(captures, 1);
});

function goals(f) {
  let state = { kind: "cleared", revision: 0, sessionId: "session" };
  let wake;
  f.events.on("ponygirls-codex-goals:state-v1", request => request.respond({
    subscribe: cb => { wake = cb; return () => { wake = undefined; }; }, read: () => state,
  }));
  return () => {
    state = { kind: "committed", revision: 1, goalId: "G", sessionId: "session", objective: "private", status: "active" };
    wake?.();
  };
}

test("a goal observed during a delayed switch stays with the prior task", async t => {
  const f = fixture(t);
  const change = goals(f);
  const { active, delivery } = f.open("session");
  await active.command(f.task);
  const started = Promise.withResolvers();
  const release = Promise.withResolvers();
  f.client.tasks.taskShowJson = async ({ task }) => {
    if (task !== f.task) { started.resolve(); await release.promise; }
    return { task: { ...f.row, id: task, root: { id: task } } };
  };
  const switching = active.command("EX-T-3");
  await started.promise;
  change();
  release.resolve();
  await switching;
  assert.equal(f.branch.length, 1);
  assert.deepEqual(delivery.pending().map(row => row.task), [f.task]);
});

test("a goal created on an unlinked branch is not adopted on tree restoration", async t => {
  const f = fixture(t);
  const change = goals(f);
  let session = f.open("session");
  await session.active.command(f.task);
  await session.active.stop("session navigation");
  const marker = f.branch.pop();
  session = f.open("session");
  await session.active.restore();
  change();
  await session.active.stop("session navigation");
  f.branch.push(marker);
  session = f.open("session");
  await session.active.restore();
  assert.deepEqual(session.delivery.pending(), []);
  assert(f.notices.at(-1).includes(f.task));
});

test("off identifies interrupted coverage and separates held tasks with identical short paths", async t => {
  const f = fixture(t);
  const { active, delivery } = f.open("session");
  let end = 0;
  f.events.on("ponygirls-subagents:runs-v1", request => request.respond({
    watermark: () => end, read: () => ({ events: [], nextSeq: end ? 1 : 0, eof: !end }),
    writing: () => false, subscribe: () => () => {},
  }));
  await active.command(f.task);
  const other = "/other/project";
  end = 2;
  for (const project of [f.project, other])
    delivery.enqueue({ project, task: f.task, association: project, creation: "c" }, { key: "e1", text: "held" });
  await active.command("off");
  assert(f.notices.some(message => message.startsWith("Coverage project EX-T-2")));
  assert(f.notices.at(-1).startsWith("Off project EX-T-2"));
  for (const path of [f.project, other]) assert(f.notices.at(-1).includes(path));
  assert.equal(f.levels.at(-1), "warning");
  assert.match(f.notices.at(-1), /^Off project EX-T-2 · 0 retryable, 2 held/);
  assert(f.notices.at(-1).indexOf("Select") < f.notices.at(-1).indexOf(f.project));
});

test("failed delivery advises retry on the linked task without asking to reselect it", async t => {
  const f = fixture(t);
  const { active, delivery } = f.open("session");
  await active.command(f.task);
  f.client.tasks.taskLogJson = async () => { throw new TypeError("response lost"); };
  active.capture(target => delivery.enqueue(target, { key: "lost", text: "pending" }));
  await active.command("retry");
  const notice = f.notices.at(-1);
  assert.match(notice, /^Unconfirmed project EX-T-2/);
  assert.match(notice, /1 retryable, 0 held.*\/ori-campaign retry/s);
  assert(!/select|identit/i.test(notice));
  assert(notice.indexOf("/ori-campaign retry") < notice.indexOf(f.project));
  assert(notice.split("\n").some(line => line.startsWith(f.project)));
});

function recordReview(active, project, toolCallId) {
  const revision = "a".repeat(64);
  const request = { type: "tool_call", toolName: "verify_review", toolCallId: toolCallId ?? "q1", input: {
    risk: "ordering", plan: { worktree: project, requirements: "stable", files: ["src"], suite: "suite",
      cases: [{ id: "x", command: "check" }], second: false },
  } };
  const details = { outcome: "passed", revision, contract: "b".repeat(64), followUp: "1",
    checks: [{ id: "suite", passed: true, covers: ["x"] }], reviews: [{ role: "initial", verdict: "approve", note: "ok" }] };
  const result = { details, content: [{ type: "text", text: JSON.stringify(details) }] };
  active.capture((binding, _, review) => {
    review.call(binding, request);
    review.result(binding, { ...request, type: "tool_result", ...result, isError: false });
    review.end(binding, { ...request, type: "tool_execution_end", result, isError: false });
  });
  return revision;
}

test("off during restoration holds a peer receipt and one stale marker", async t => {
  const f = fixture(t);
  const first = f.open("session");
  await first.active.command(f.task);
  const second = f.open("session", f.branch.slice());
  const started = Promise.withResolvers();
  const release = Promise.withResolvers();
  try {
    f.client.tasks.taskShowJson = async () => { started.resolve(); await release.promise; return { task: f.row }; };
    const restoring = second.active.restore();
    await started.promise;
    recordReview(first.active, f.project);
    assert.equal(first.delivery.pending()[0].count, 1);
    await second.active.command("off");
    release.resolve();
    await restoring;
    assert.equal(first.delivery.pending()[0].count, 2);
    assert.match(f.notices.at(-1), /^Off project EX-T-2 · 0 retryable, 2 held/);
  } finally {
    release.resolve();
    await first.active.stop("session shutdown");
  }
});

test("the prompt qualifies a historical pass while a stale receipt awaits explicit delivery", async t => {
  const f = fixture(t);
  const { active } = f.open("session");
  await active.command(f.task);
  const revision = recordReview(active, f.project);
  await active.stop("session shutdown");
  f.client.activity.timelineJson = async () => ({ items: [{ taskId: f.task, project: f.project, eventId: "event-9",
    lens: "verify_review", revisionReviewed: revision, verdict: "pass" }] });
  const reopened = f.open("session");
  await reopened.active.restore();
  assert.equal(reopened.delivery.pending()[0].count, 2);
  const prompt = { sections: {} };
  await reopened.active.before({ systemPromptOptions: prompt });
  const text = prompt.sections["ori-pony-campaign"];
  assert(text.includes(revision));
  assert.match(text, /stale/);
  assert.equal(reopened.delivery.pending()[0].count, 2);
});

test("a stale warning recorded during the flow read suppresses the pass in the same prompt", async t => {
  const f = fixture(t);
  const { active } = f.open("session");
  await active.command(f.task);
  const revision = recordReview(active, f.project);
  const flow = await f.client.flows.flowStatusJson();
  const gate = Promise.withResolvers();
  f.client.flows.flowStatusJson = () => gate.promise;
  f.client.activity.timelineJson = async () => ({ items: [{ taskId: f.task, project: f.project, eventId: "event-9",
    lens: "verify_review", revisionReviewed: revision, verdict: "pass" }] });
  const options = { sections: {} };
  const pending = active.before({ systemPromptOptions: options });
  await setImmediate();
  active.capture((_, _sources, review) => review.invalidate("user shell"));
  gate.resolve(flow);
  await pending;
  const text = options.sections["ori-pony-campaign"];
  assert.match(text, /warning queued locally/);
  assert.doesNotMatch(text, /"verdict":"pass"/);
});

for (const route of ["another session", "prompt", "status", "new pass during prompt",
  "prompt acknowledgement", "status acknowledgement"]) {
  test("a confirmed stale warning and a later pass stay ordered across " + route, async t => {
    const f = fixture(t);
    const first = f.open("session");
    const logs = [];
    const duringAcknowledgement = route.endsWith("acknowledgement");
    const writing = Promise.withResolvers();
    const acknowledge = Promise.withResolvers();
    f.client.tasks.taskLogJson = ({ project, task, author, lens, revisionReviewed, verdict }) => {
      const item = { project, taskId: task, author, lens, revisionReviewed, verdict, eventId: "event-" + logs.length };
      logs.push(item);
      if (!verdict && duringAcknowledgement) {
        writing.resolve(item);
        return acknowledge.promise;
      }
      return Promise.resolve(item);
    };
    f.client.activity.timelineJson = async () => ({ items: logs.toReversed() });
    const prompt = async () => {
      const options = { sections: {} };
      await first.active.before({ systemPromptOptions: options });
      const text = options.sections["ori-pony-campaign"];
      if (route !== "prompt acknowledgement") assert.doesNotMatch(text, /warning queued locally/);
      return JSON.parse(text.split("\n").at(-1)).logs.review;
    };
    const release = Promise.withResolvers();
    await first.active.command(f.task);
    const revision = recordReview(first.active, f.project);
    await setImmediate();
    const branch = [];
    const peer = f.open(route === "another session" ? "other" : "session", branch);
    try {
      if (route === "another session") {
        first.active.capture((_, _sources, review) => review.invalidate("user shell"));
        await setImmediate();
        await peer.active.command(f.task);
        recordReview(peer.active, f.project, "q2");
        await setImmediate();
        await first.active.command("");
        assert.match(f.notices.at(-1), /stale/);
        assert.deepEqual(await prompt(), { eventId: "event-2", revisionReviewed: revision, verdict: "pass", state: "historical" });
        return;
      }
      await first.active.command("off");
      await first.active.command(f.task);
      branch.push(...f.branch);
      await peer.active.restore();
      if (route === "new pass during prompt") recordReview(first.active, f.project, "q2");
      const flow = await f.client.flows.flowStatusJson();
      f.client.flows.flowStatusJson = async () => { await release.promise; return flow; };
      const status = route.startsWith("status");
      const reading = status ? first.active.command("") : prompt();
      await setImmediate();
      const retry = peer.active.command("retry");
      if (duringAcknowledgement) {
        const marker = await writing.promise;
        release.resolve();
        // Let flowStatusJson, flowFor and Promise.all resume before confirming the warning.
        await Promise.resolve();
        await Promise.resolve();
        await Promise.resolve();
        acknowledge.resolve(marker);
      }
      await retry;
      if (!duringAcknowledgement) release.resolve();
      const review = await reading;
      assert.deepEqual(first.delivery.pending(), []);
      if (route === "status") assert.match(f.notices.at(-1), /stale \(verify again\)/);
      else if (route === "status acknowledgement") {
        const summary = f.notices.findLast(notice => notice.startsWith("Linked"));
        assert.match(summary, /stale/);
        if (summary.includes("queued locally")) assert.match(summary, /1 retryable, 0 held/);
        else assert.match(summary, /0 pending/);
      } else if (route === "prompt acknowledgement") assert.equal(review.state, "stale");
      else if (route === "new pass during prompt") {
        assert.deepEqual(review, { eventId: "event-2", revisionReviewed: revision, verdict: "pass", state: "historical" });
      } else {
        assert.deepEqual(review, { eventId: "event-1", revisionReviewed: revision, state: "stale" });
      }
    } finally {
      release.resolve();
      acknowledge.resolve();
      await first.active.stop("session shutdown");
    }
  });
}

test("a fresh local receipt queued behind a run takes precedence over an older remote stale warning in status", async t => {
  const f = fixture(t);
  const { active, delivery } = f.open("session");
  await active.command(f.task);
  active.capture(binding => delivery.enqueue(binding, { key: "run", text: "Run started" }));
  await active.command("off");
  await active.command(f.task);
  f.client.activity.timelineJson = async () => ({ items: [{ taskId: f.task, project: f.project, eventId: "older",
    author: { agent: "ori-pony-campaign" }, lens: "verify_review", revisionReviewed: "b".repeat(64) }] });
  recordReview(active, f.project);
  await active.command("");
  assert.equal(delivery.pending()[0].count, 2);
  assert.match(f.notices.at(-1), /verify_review passed · historical/);
  assert.doesNotMatch(f.notices.at(-1), /stale/);
});

test("a queued stale warning names its revision alongside a newer remote pass", async t => {
  const f = fixture(t);
  const { active } = f.open("session");
  await active.command(f.task);
  f.client.tasks.taskLogJson = async () => ({ project: f.project, taskId: f.task, eventId: "original" });
  const revision = recordReview(active, f.project);
  await setImmediate();
  await active.command("off");
  await active.command(f.task);
  const different = "b".repeat(64);
  f.client.activity.timelineJson = async () => ({ items: [{ taskId: f.task, project: f.project, eventId: "newer",
    author: { agent: "ori-pony-campaign" }, lens: "verify_review", revisionReviewed: different, verdict: "pass" }] });
  await active.command("");
  assert(f.notices.at(-1).includes(revision.slice(0, 12)), f.notices.at(-1));
  const options = { sections: {} };
  await active.before({ systemPromptOptions: options });
  const text = options.sections["ori-pony-campaign"];
  assert(text.includes("receipt for " + revision + " is stale"));
  assert.deepEqual(JSON.parse(text.split("\n").at(-1)).logs.review,
    { eventId: "newer", revisionReviewed: different, verdict: "pass", state: "historical" });
});

for (const route of ["off", "switch", "restore", "recreated", "verify again"]) {
  test("a pending stale warning follows the exact task through " + route, async t => {
    const f = fixture(t);
    const logs = [];
    f.pi.getActiveTools = () => ["verify_review"];
    f.client.tasks.taskShowJson = async ({ task }) => ({ task: { ...f.row, id: task, root: { id: task } } });
    f.client.flows.flowStatusJson = async ({ task }) => ({
      flow: { project: f.project, taskId: task, state: "waiting", revision: 5n, openPasses: [] },
    });
    f.client.tasks.taskLogJson = async input => {
      assert.equal(input.task, f.task);
      assert.equal(input.ifRevision, f.row.revision);
      f.row.revision++;
      const { project, author, revisionReviewed, lens, verdict, evidence } = input;
      const item = { project, author, revisionReviewed, lens, verdict, evidence, taskId: input.task, eventId: "event-" + logs.length };
      logs.push(item);
      return item;
    };
    f.client.activity.timelineJson = async ({ task }) => ({ items: [{ ...logs.at(-1), taskId: task }] });
    let manager = f.open("session");
    async function command(action) {
      await manager.active.command(action);
      await setImmediate();
      return f.notices.at(-1);
    }
    async function prompt() {
      const options = { sections: {} };
      await manager.active.before({ systemPromptOptions: options });
      const text = options.sections["ori-pony-campaign"];
      return { text, review: JSON.parse(text.split("\n").at(-1)).logs.review };
    }
    await command(f.task);
    const revision = recordReview(manager.active, f.project);
    await setImmediate();
    const historical = { eventId: "event-0", revisionReviewed: revision, verdict: "pass", state: "historical" };
    assert.deepEqual((await prompt()).review, historical);
    if (route === "restore") {
      await manager.active.stop("session shutdown");
      manager = f.open("session");
      await manager.active.restore();
    } else {
      await command(route === "switch" ? "EX-T-3" : "off");
      if (route === "switch") {
        assert.deepEqual((await prompt()).review, historical);
        assert.doesNotMatch(await command(""), /stale/);
      }
      if (route === "recreated") f.row.createdAt = "2026-12-02T00:00:00Z";
      const notices = f.notices.length;
      await command(f.task);
      assert.deepEqual(f.levels.slice(notices), ["info"]);
    }
    if (route === "recreated") {
      assert.deepEqual((await prompt()).review, historical);
      assert.doesNotMatch(await command(""), /stale/);
      await command("retry");
      assert.equal(logs.length, 1);
      assert.equal(manager.delivery.pending()[0].count, 1);
      return;
    }
    if (route === "verify again") recordReview(manager.active, f.project, "q2");
    const before = await prompt();
    assert.deepEqual(before.review, { eventId: "event-0", revisionReviewed: revision, state: "stale" });
    assert(before.text.includes("verify_review receipt for " + revision +
      " is stale (warning queued locally; run /ori-campaign retry and verify again before relying on the current checkout)."));
    const activity = f.client.activity;
    f.client.activity = { timelineJson: async () => { throw new Error("timeline unavailable"); } };
    const held = await command("");
    f.client.activity = activity;
    assert(held.includes("verify_review: stale (queued locally; run /ori-campaign retry)"), held);
    assert.doesNotMatch(held, /verify_review passed/);
    assert.equal(logs.length, 1);
    await command("retry");
    await command("retry");
    assert.deepEqual(manager.delivery.pending(), []);
    const after = await prompt();
    assert.doesNotMatch(after.text, /warning (held|queued) locally/);
    const status = await command("");
    assert.doesNotMatch(status, /warning held|held; run|queued locally/);
    if (route === "verify again") {
      assert.deepEqual(logs.map(item => item.verdict), ["pass", undefined, "pass"]);
      assert.deepEqual(after.review, { ...historical, eventId: "event-2" });
      assert.match(status, /verify_review passed · historical/);
      assert.doesNotMatch(status, /stale/);
    } else {
      assert.deepEqual(logs.map(item => item.verdict), ["pass", undefined]);
      assert.deepEqual(after.review, { eventId: "event-1", revisionReviewed: revision, state: "stale" });
      assert(status.includes("verify_review: stale (verify again)"), status);
    }
  });
}

test("a selection queued directly after off survives retirement of its predecessor", async t => {
  const f = fixture(t);
  const { active } = f.open("session");
  await active.command(f.task);
  await Promise.all([active.command("off"), active.command(f.task)]);
  assert(f.notices.at(-1).startsWith("Linked project EX-T-2"));
  assert.equal(f.branch.length, 3);
});

for (const reason of ["session shutdown", "session navigation"]) {
  test("off survives immediate " + reason + " while delivery is pending", async t => {
    const f = fixture(t);
    const first = f.open("session");
    const began = Promise.withResolvers();
    const finish = Promise.withResolvers();
    f.client.tasks.taskLogJson = async () => {
      began.resolve();
      await finish.promise;
      throw new TypeError("response lost");
    };
    await first.active.command(f.task);
    first.active.capture(target => first.delivery.enqueue(target, { key: "e1", text: "pending" }));
    await began.promise;
    const off = first.active.command("off");
    const stop = first.active.stop(reason);
    finish.resolve();
    await Promise.all([off, stop]);
    const reopened = f.open("session");
    await reopened.active.restore();
    await reopened.active.command("");
    assert.match(f.notices.at(-1), /^Off .*0 retryable, 1 held/);
  });
}

test("a second manager's off revokes delivery before send and leaves an actionable status", async t => {
  const f = fixture(t);
  const first = f.open("session");
  await first.active.command(f.task);
  const second = f.open("session");
  await second.active.restore();
  const began = Promise.withResolvers();
  const finish = Promise.withResolvers();
  f.client.tasks.taskShowJson = async () => {
    began.resolve();
    await finish.promise;
    return { task: f.row };
  };
  const writes = [];
  f.client.tasks.taskLogJson = async payload => {
    writes.push(payload.task);
    return { taskId: payload.task, project: payload.project, eventId: "e1" };
  };
  try {
    first.active.capture(target => first.delivery.enqueue(target, { key: "e1", text: "pending" }));
    await began.promise;
    await second.active.command("off");
    finish.resolve();
    f.notices.length = 0;
    await first.active.command("");
    assert.deepEqual(writes, []);
    assert.match(f.notices.at(-1), /^Off .*0 retryable, 1 held/);
    assert(!f.notices.at(-1).includes("Runs available"));
  } finally {
    finish.resolve();
    await first.active.stop("session shutdown");
  }
});

test("another manager turning off clears feed status on the first status request", async t => {
  const f = fixture(t);
  f.events.on("ponygirls-subagents:runs-v1", request => request.respond({
    watermark: () => 0, subscribe: () => () => {}, writing: () => false,
    read: () => ({ events: [], nextSeq: 0, eof: true }),
  }));
  const first = f.open("session");
  await first.active.command(f.task);
  const second = f.open("session");
  try {
    await second.active.restore();
    await second.active.command("off");
    f.notices.length = 0;
    await first.active.command("");
    assert.match(f.notices.at(-1), /^Off .*0 pending/);
    assert(!f.notices.at(-1).includes("Runs available"));
  } finally {
    await first.active.stop("session shutdown");
  }
});

for (const marker of ["interrupted", "invalidated"]) test("an " + marker + " receipt in another session is stale", async t => {
  const f = fixture(t);
  const { active } = f.open("new");
  await active.command(f.task);
  f.client.activity.timelineJson = async () => ({ items: [{ taskId: f.task, project: f.project, eventId: "event-9",
    lens: "verify_review", author: { agent: "ori-pony-campaign" }, revisionReviewed: "e".repeat(64),
    ...(marker === "interrupted" ? { evidence: '{"stale":true,"call":"old"}', verdict: "pass" } : {}) }] });
  const prompt = { sections: {} };
  await active.before({ systemPromptOptions: prompt });
  const text = prompt.sections["ori-pony-campaign"];
  assert.match(text, /stale/);
  assert(!text.includes('"verdict":"pass"'));
});

for (const phase of ["call", "end"]) {
  test("a shared writer at verification " + phase + " is recorded before the next wake", async t => {
    const f = fixture(t);
    let writing = false;
    f.events.on("ponygirls-subagents:runs-v1", request => request.respond({
      watermark: () => 0, subscribe: () => () => {},
      read: () => ({ events: [], nextSeq: 0, eof: true }), writing: () => writing,
    }));
    const { active } = f.open("session");
    await active.command(f.task);
    const prompt = { sections: {} };
    await active.before({ systemPromptOptions: prompt });
    const request = { type: "tool_call", toolName: "verify_review", toolCallId: "q1", input: {
      risk: "ordering", plan: { worktree: f.project, requirements: "stable", files: ["src"], suite: "suite",
        cases: [{ id: "x", command: "check" }], second: false },
    } };
    const details = { outcome: "passed", revision: "a".repeat(64), contract: "b".repeat(64), followUp: "1",
      checks: [{ id: "suite", passed: true, covers: ["x"] }], reviews: [{ role: "initial", verdict: "approve", note: "ok" }] };
    const result = { details, content: [{ type: "text", text: JSON.stringify(details) }] };
    writing = phase === "call";
    active.capture((binding, _, review) => review.call(binding, request));
    writing = phase === "end";
    active.capture((binding, _, review) => review.result(binding, { ...request, type: "tool_result", ...result, isError: false }));
    active.capture((binding, _, review) => review.end(binding, { ...request, type: "tool_execution_end", result, isError: false }));
    writing = false;
    await active.command("");
    assert.match(f.notices.at(-1), /historical.*stale/);
  });
}

for (const phase of ["restoring", "relinking"]) test("external off during " + phase + " cannot attach a later goal to the retired task", async t => {
  const f = fixture(t);
  const change = goals(f);
  const first = f.open("session");
  await first.active.command(f.task);
  await setImmediate();
  const second = f.open("session");
  try {
    if (phase === "restoring") {
      const began = Promise.withResolvers();
      const finish = Promise.withResolvers();
      f.client.tasks.taskShowJson = async () => { began.resolve(); await finish.promise; return { task: f.row }; };
      const restoring = second.active.restore();
      await began.promise;
      await first.active.command("off");
      change();
      finish.resolve();
      await restoring;
    } else {
      await second.active.restore();
      await first.active.command("off");
      change();
      f.client.tasks.taskShowJson = async ({ task }) => ({ task: { ...f.row, id: task, root: { id: task } } });
      await second.active.command("EX-T-3");
    }
    assert(!second.delivery.pending().some(item => item.task === f.task));
  } finally {
    await first.active.stop("session shutdown");
  }
});

test("off from a stale manager cannot retire the other manager's replacement selection", async t => {
  const f = fixture(t);
  const first = f.open("session");
  await first.active.command(f.task);
  const second = f.open("session");
  try {
    await second.active.restore();
    await second.active.command("off");
    await second.active.command(f.task);
    await first.active.command("off");
    let captured;
    second.active.capture(target => { captured = target.task; });
    assert.equal(captured, f.task);
    assert.match(f.notices.at(-1), /^Conflict .*linked branch.*session/i);
    assert.equal(f.levels.at(-1), "warning");
  } finally {
    await first.active.stop("session shutdown");
  }
});

test("an unlinked branch directs goal reassociation to the branch with the live link", async t => {
  const f = fixture(t);
  goals(f)();
  f.client.tasks.taskShowJson = async ({ task }) => ({ task: { ...f.row, id: task, root: { id: task } } });
  const first = f.open("session");
  await first.active.command(f.task);
  const branch = [];
  const second = f.open("session", branch);
  try {
    await second.active.restore();
    for (const action of ["EX-T-3", "off"]) {
      await second.active.command(action);
      assert.match(f.notices.at(-1), /^Conflict project EX-T-2 .*linked branch.*session/i);
      assert(f.notices.at(-1).includes("/ori-campaign off"));
      assert.equal(f.levels.at(-1), "warning");
      assert.equal(branch.length, 0);
    }
    await first.active.command("off");
    await second.active.command("EX-T-3");
    assert.match(f.notices.at(-1), /^Linked project EX-T-3/);
  } finally {
    await first.active.stop("session shutdown");
  }
});

for (const phase of ["project", "task", "invalid", "revoke", "project failure", "task failure"])
test("a peer change during " + phase + " lookup reports the interrupted choice", async t => {
  const f = fixture(t);
  const first = f.open("session");
  await first.active.command(f.task);
  const second = f.open("session", f.branch.slice());
  const started = Promise.withResolvers();
  const release = Promise.withResolvers();
  try {
    await second.active.restore();
    const lookup = async ({ task }) => ({ task: { ...f.row, id: task, root: { id: task } } });
    f.client.tasks.taskShowJson = lookup;
    const [client, key] = phase.startsWith("project") ? [f.client.projects, "projectResolveJson"] : [f.client.tasks, "taskShowJson"];
    const original = client[key];
    client[key] = async request => {
      started.resolve();
      await release.promise;
      if (phase === "invalid") return { task: { ...f.row, status: "closed" } };
      if (phase.endsWith("failure")) throw new TypeError("fetch failed", { cause: new Error() });
      return original(request);
    };
    const pending = first.active.command("EX-T-3");
    await started.promise;
    client[key] = original;
    await second.active.command(phase === "revoke" ? "off" : "EX-T-4");
    f.notices.length = 0;
    release.resolve();
    await pending;
    assert.match(f.notices.at(-1) ?? "", /^Changed project EX-T-3/);
    assert.equal(f.levels.at(-1), "warning");
    assert.equal(f.branch.length, 1);
    await first.active.command("EX-T-3");
    assert.match(f.notices.at(-1), /^Linked project EX-T-3/);
  } finally {
    release.resolve();
    await first.active.stop("session shutdown");
  }
});

for (const peer of ["link", "link then off", "off again"]) test("a delayed selection respects independent peer " + peer, async t => {
  const f = fixture(t);
  const first = f.open("session");
  await first.active.command(f.task);
  const branch = f.branch.slice();
  const second = f.open("session", branch);
  const started = Promise.withResolvers();
  const finish = Promise.withResolvers();
  try {
    await second.active.restore();
    await first.active.command("off");
    f.client.tasks.taskShowJson = async ({ task }) => {
      if (task === "EX-T-3") { started.resolve(); await finish.promise; }
      return { task: { ...f.row, id: task, root: { id: task } } };
    };
    const pending = second.active.command("EX-T-3");
    await started.promise;
    if (peer !== "off again") await first.active.command("EX-T-4");
    if (peer !== "link") await first.active.command("off");
    finish.resolve();
    await pending;
    if (peer === "link") {
      let retained;
      first.active.capture(target => { retained = target.task; });
      assert.equal(retained, "EX-T-4");
    } else {
      const submitted = [];
      f.client.tasks.taskLogJson = async payload => {
        submitted.push(payload.task);
        return { project: f.project, taskId: payload.task, eventId: "e1" };
      };
      second.active.capture(target => second.delivery.enqueue(target, { key: "disabled", text: "after off" }));
      await setImmediate();
      await setImmediate();
      assert.deepEqual(submitted, []);
      assert.deepEqual(second.delivery.pending(), []);
    }
    assert.equal(branch.length, 1);
    assert.match(f.notices.at(-1), /changed/i);
    await second.active.restore();
    let restored;
    second.active.capture(target => { restored = target; });
    assert.equal(restored, undefined);
    assert.equal(branch.length, 1);
    await second.active.command("EX-T-3");
    assert.match(f.notices.at(-1), /^Linked project EX-T-3/);
  } finally {
    finish.resolve();
    await first.active.stop("session shutdown");
  }
});

for (const action of ["", "--revision head --authors 3"]) {
  test("a user shell during the reviewer lookup supersedes a passing receipt in " + (action || "plain status"), async t => {
    const f = fixture(t);
    const { active, delivery } = f.open("session");
    f.pi.getActiveTools = () => ["verify_review"];
    f.client.tasks.taskLogJson = async ({ project, task }) => ({ project, taskId: task, eventId: "original" });
    f.client.activity.timelineJson = async () => ({ items: [], unavailable: [] });
    await active.command(f.task);
    const revision = recordReview(active, f.project);
    await setImmediate();
    assert.deepEqual(delivery.pending(), []);
    const began = Promise.withResolvers(), resume = Promise.withResolvers();
    let initial = true;
    f.client.tasks.taskContextJson = async ({ project, task }) => {
      // Exercise both ends of the reviewer history read.
      if (!action || !initial) {
        began.resolve();
        await resume.promise;
      }
      initial = false;
      return { project, task: { id: task, rootId: task }, historyCursor: "snapshot" };
    };
    const reading = active.command(action);
    await began.promise;
    active.capture((_, _sources, review) => review.invalidate("user shell"));
    assert.equal(delivery.pending()[0].count, 1);
    resume.resolve();
    await reading;
    const summary = f.notices.at(-1);
    assert(summary.includes(revision.slice(0, 12)) && summary.includes("1 retryable"), summary);
    assert.doesNotMatch(summary, /verify_review passed/);
  });
}

for (const action of ["retry", "", "--revision head --authors 3"]) {
  test("a queued " + (action || "status") + " cannot inherit a pending change of selection", async t => {
    const f = fixture(t);
    const { active, delivery } = f.open("session");
    const other = "EX-T-3";
    const writes = [];
    f.client.tasks.taskLogJson = async ({ project, task, text }) => {
      writes.push({ task, text });
      return { project, taskId: task, eventId: "confirmed" };
    };
    const show = async ({ task }) => ({ task: { ...f.row, root: { id: task }, id: task } });
    f.client.tasks.taskShowJson = show;
    const target = await readTask(f.client, f.project, other);
    delivery.enqueue({ ...target, association: "retired" }, { key: "held", text: "other evidence" });
    await active.command(f.task);
    const began = Promise.withResolvers(), resume = Promise.withResolvers();
    f.client.tasks.taskShowJson = async request => {
      if (request.task === other) { began.resolve(); await resume.promise; }
      return show(request);
    };
    const switching = active.command(other);
    await began.promise;
    const queued = active.command(action);
    resume.resolve();
    await Promise.all([switching, queued]);
    assert.deepEqual(writes, []);
    assert.equal(delivery.pending()[0].task, other);
    assert.equal(f.levels.at(-1), "warning");
    assert.match(f.notices.at(-1), /^Changed /);
    await active.command("retry");
    assert.deepEqual(writes, [{ task: other, text: "other evidence" }]);
  });
}

test("a missing task with --passes requests link help rather than reviewer options", async t => {
  const f = fixture(t);
  const { active } = f.open("session");
  await active.command(f.task);
  const help = async action => { await active.command(action); return f.notices.at(-1); };
  const missing = await help("--passes");
  assert.equal(missing, await help(f.task + " --other"));
  assert.notEqual(missing, await help("--revision incomplete"));
  assert.equal(f.branch.length, 1);
});

test("a reviewer status lookup cannot publish after a peer retires the link during the history read", async t => {
  const f = fixture(t);
  const first = f.open("session");
  await first.active.command(f.task);
  const peer = f.open("session", f.branch.slice());
  try {
    await peer.active.restore();
    let noticesAtRetirement;
    f.client.tasks.taskContextJson = async ({ project, task }) => {
      if (noticesAtRetirement === undefined) {
        await peer.active.command("off");
        noticesAtRetirement = f.notices.length;
      }
      return { project, task: { id: task, rootId: task }, historyCursor: "snapshot" };
    };
    f.client.activity.timelineJson = async () => ({ items: [], unavailable: [] });
    await first.active.command("--revision candidate --authors 3,4");
    assert.equal(f.notices.length, noticesAtRetirement);
  } finally {
    await first.active.stop("session shutdown");
  }
});

test("off while preparing a prompt suppresses the previous task and unlinked status omits host states", async t => {
  const f = fixture(t);
  const first = f.open("session");
  await first.active.command(f.task);
  const second = f.open("session");
  try {
    await second.active.restore();
    const began = Promise.withResolvers();
    const finish = Promise.withResolvers();
    f.client.activity.timelineJson = async () => { began.resolve(); await finish.promise; return { items: [] }; };
    const prompt = { sections: {} };
    const preparing = second.active.before({ systemPromptOptions: prompt });
    await began.promise;
    await first.active.command("off");
    finish.resolve();
    await preparing;
    assert(!JSON.stringify(prompt).includes(f.task));
    await second.active.command("");
    assert(!/Runs off|Goal off/.test(f.notices.at(-1)));
    assert.match(f.notices.at(-1), /\/ori-campaign TASK/);
  } finally {
    await first.active.stop("session shutdown");
  }
});
