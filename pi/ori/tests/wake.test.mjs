import test from "node:test";
import assert from "node:assert/strict";
import { setImmediate as settle } from "node:timers/promises";
import { Journal } from "../dist/journal.js";
import { answer, creation, verify } from "../dist/watches.js";
import { Wake } from "../dist/wake.js";

const timeline = items => ({ items, unavailable: [] });
const session = "fixture";
const decision = id => ({
  project: "/fixture",
  id,
  type_: "decision",
  revision: 2n,
  historical: true,
  archived: false,
  ancestorHistorical: false,
  resolution: "answered",
  answerer: { kind: "owner" },
  author: { kind: "agent", agent: "pi", session },
});

test("a watch requests only answer events for its project and decision", async t => {
  const requests = [];
  await answer({
    tasks: { taskShowJson: async () => ({ task: decision("A") }) },
    activity: { timelineJson: async request => { requests.push(request); return timeline([]); } },
  }, { project: "/fixture", id: "A", session, agent: "pi", revision: 1 }, t.signal);
  assert.deepEqual(requests.map(r => [r.project, r.task, r.event, r.groups]), [["/fixture", "A", ["task_answer"], undefined]]);
});

function watcher(t, idle, read) {
  const journal = ["A", "B"].map(id => ({
    type: "custom",
    customType: "ori-watch-v1",
    data: { session, id, project: "/fixture", agent: "pi", revision: 1 },
  }));
  const sent = [];
  const warnings = [];
  const pi = {
    appendEntry: (customType, data) => journal.push({ type: "custom", customType, data }),
    sendMessage: message => sent.push(message),
  };
  const ctx = {
    sessionManager: { getSessionId: () => session, getEntries: () => journal },
    isIdle: () => idle,
    ui: { notify: message => warnings.push(message) },
  };
  const client = {
    tasks: { taskShowJson: async ({ task }) => ({ task: await read(task) }) },
    activity: { timelineJson: async ({ task }) => timeline([
      {
        type_: "task_answer",
        project: "/fixture",
        taskId: task,
        eventId: "answer-" + task,
        revision: 2n,
        author: { kind: "owner" },
      },
    ]) },
  };
  const lifetime = new AbortController();
  t.after(() => lifetime.abort());
  const connection = { online: true };
  const wake = new Wake(pi, ctx, signal => {
    connection.signal = signal;
    return client;
  }, lifetime.signal, () => connection.online);
  return { wake, sent, warnings, journal, ctx, lifetime, pi, connection, client };
}

const boundary = { outcome: "completed", entries: [] };

const metadata = { type: "custom", customType: "state", data: { pending: true } };
const message = { type: "custom_message", customType: "inquiry", content: "Checkpoint", display: false };
const claimed = { ...boundary, continue: true, entries: [metadata, message] };

for (const type of ["turn_end", "agent_before_settle"]) {
  test(type + " leaves a custom continuation intact and checks eligibility at the next boundary", async t => {
    let reopened = false;
    const { wake, journal, warnings } = watcher(t, false, id =>
      reopened && id === "A" ? { ...decision(id), resolution: "open" } : decision(id),
    );
    wake.changed();
    assert.equal(await wake.boundary({ type, ...claimed }), undefined);
    assert.equal(journal.length, 2);
    reopened = true;
    const result = await wake.boundary({ ...boundary, type: "turn_end", continue: true, entries: [metadata] });
    assert(result.continue);
    assert.deepEqual(result.entries[0], metadata);
    assert.deepEqual(result.entries[1].details.map(d => d.id), ["B"]);
    journal.push(...result.entries);
    wake.changed();
    assert.equal(await wake.boundary(boundary), undefined);
    assert.deepEqual(warnings, []);
  });
}

test("a custom message without a continuation may accompany an answer", async t => {
  const { wake } = watcher(t, false, decision);
  wake.changed();
  const result = await wake.boundary({ ...claimed, continue: false });
  assert.deepEqual(result.entries.slice(0, -1), [metadata, message]);
  assert.equal(result.entries.at(-1).customType, "ori-answer-v1");
  assert(result.continue);
});

for (const mode of ["off", "abort"]) {
  test(mode + " cancels a deferred notice without reserving it", async t => {
    const { wake, journal, sent } = watcher(t, false, decision);
    wake.changed();
    await wake.boundary(claimed);
    if (mode === "off") wake.toggle(false);
    else wake.settled(true);
    assert.equal(await wake.boundary(boundary), undefined);
    assert.equal(journal.some(entry => entry.customType === "ori-attempt-v1"), false);
    assert.deepEqual(sent, []);
  });
}

test("idle delivery transfers one retained notice when the host supports it", async t => {
  const { wake, journal, sent, pi } = watcher(t, true, decision);
  pi.enqueueMessage = t.mock.fn(message => journal.push(message));
  wake.changed();
  await settle();
  wake.changed();
  await settle();
  assert.equal(pi.enqueueMessage.mock.callCount(), 1);
  const [notice, options] = pi.enqueueMessage.mock.calls[0].arguments;
  assert.equal(notice.customType, "ori-answer-v1");
  assert.deepEqual(options, { triggerTurn: true, deliverAs: "steer" });
  assert.deepEqual(sent, []);
  assert.deepEqual(wake.uncertain, []);
});

test("a rejected enqueue never falls back to sending or retries without permission", async t => {
  const { wake, sent, warnings, pi } = watcher(t, true, decision);
  pi.enqueueMessage = t.mock.fn(() => { throw new Error("admission refused"); });
  wake.changed();
  await settle();
  wake.changed();
  await settle();
  assert.equal(pi.enqueueMessage.mock.callCount(), 1);
  assert.deepEqual(sent, []);
  assert.match(warnings[0], /admission refused/);
  assert.equal(wake.uncertain.length, 2);
});

for (const idle of [true, false]) {
  test("reopening A while B is read cancels stale " + (idle ? "idle" : "busy") + " wake", async t => {
    const held = Promise.withResolvers();
    t.after(() => held.resolve(decision("B")));
    const reads = [];
    let reopened = false;
    const { wake, sent, journal } = watcher(t, idle, id => {
      reads.push(id);
      if (reopened) return { ...decision(id), resolution: "open" };
      return id === "B" ? held.promise : decision(id);
    });
    wake.changed();
    const pending = idle ? undefined : wake.boundary(boundary);
    await settle();
    assert.deepEqual(reads, ["A", "B", "A"]);
    reopened = true;
    wake.changed();
    held.resolve({ ...decision("B"), resolution: "open" });
    assert.equal(await pending, undefined);
    if (!idle) assert.equal(await wake.boundary(boundary), undefined);
    await settle();
    assert.deepEqual(reads.slice(3), ["A", "B"]);
    assert.deepEqual(sent, []);
    assert.equal(journal.length, 2);
  });
}

test("unavailable A does not block a valid answer for B", async t => {
  const { wake, warnings } = watcher(t, false, id => {
    if (id === "A") throw new Error("unavailable project");
    return decision(id);
  });
  wake.changed();
  const result = await wake.boundary(boundary);
  assert.deepEqual(
    result?.entries[0].details.map(item => item.id),
    ["B"],
  );
  assert.equal(warnings.length, 1);
});

test("an event during the last busy check is reconsidered once the run settles", async t => {
  let changed = false;
  const { wake, sent, ctx } = watcher(t, false, id => {
    if (!changed && id === "B") {
      changed = true;
      wake.changed();
    }
    return decision(id);
  });
  wake.changed();
  assert.equal(await wake.boundary(boundary), undefined);
  ctx.isIdle = () => true;
  wake.settled(false);
  await new Promise(resolve => setImmediate(resolve));
  assert.equal(sent.length, 1);
});

test("a changed session identity invalidates a pending boundary", async t => {
  const { wake, ctx, journal } = watcher(t, false, id => {
    ctx.sessionManager.getSessionId = () => "another";
    return decision(id);
  });
  wake.changed();
  assert.equal(await wake.boundary(boundary), undefined);
  assert.equal(journal.length, 2);
});

test("forks ignore inherited bindings, receipts and switch settings", t => {
  const { journal } = watcher(t, false, decision);
  journal.push({ type: "custom", customType: "ori-switch-v1", data: { session, enabled: false } });
  journal.push({
    type: "custom_message",
    customType: "ori-answer-v1",
    details: [{ session, id: "A", project: "/fixture", eventId: "answer-A" }],
  });
  const fork = new Journal("different", {});
  fork.read(journal);
  assert.equal(fork.enabled, true);
  assert.equal(fork.watches.size, 0);
  assert.equal(fork.delivered.size, 0);
  assert.throws(() => fork.read([{ type: "custom_message", customType: "ori-answer-v1", details: [{}] }]), /Malformed/);
});

test("malformed and cross-session MCP creation receipts cannot bind", async () => {
  const event = {
    toolName: "mcp__ori__task_add",
    input: { type: "decision", project: "/", author: { kind: "agent", agent: "pi", session } },
    structuredContent: { structuredContent: { project: "/", type: "decision", id: "A", revision: 1 } },
  };
  const { origin, directory } = creation(session, event);
  assert.throws(
    () => creation(session, { ...event, structuredContent: event.structuredContent.structuredContent }),
    /Cannot verify/,
  );
  assert.throws(() => creation("different", event), /Cannot verify/);
  for (const author of [
    { kind: "agent", agent: "pi", session: "other" },
    { kind: "agent", agent: "other", session },
  ]) {
    await assert.rejects(
      verify({ tasks: { taskShowJson: async () => ({ task: { ...decision("A"), project: "/", author } }) } }, origin, directory),
      /identity/,
    );
  }
});

test("archived, moved and historical-parent decisions and staged notices stay silent", async t => {
  for (const patch of [
    { archived: true },
    { ancestorHistorical: true },
    { project: "/other" },
    { resolution: "open" },
  ]) {
    const { wake, journal } = watcher(t, false, id => ({ ...decision(id), ...patch }));
    wake.changed();
    assert.equal(await wake.boundary(boundary), undefined);
    assert.equal(journal.length, 2);
  }
  const { wake, journal } = watcher(t, false, decision);
  const details = ["A", "B"].map(id => ({ session, id, project: "/fixture", eventId: "answer-" + id }));
  wake.changed();
  assert.equal(
    await wake.boundary({ ...boundary, entries: [{ type: "custom_message", customType: "ori-answer-v1", details }] }),
    undefined,
  );
  assert.equal(journal.length, 2);
});

test("a missing journal receipt surfaces once even without any further events", async t => {
  t.mock.timers.enable({ apis: ["setTimeout"] });
  const { wake, sent, warnings } = watcher(t, true, decision);
  wake.changed();
  await settle();
  t.mock.timers.tick(999);
  assert.equal(warnings.length, 0);
  t.mock.timers.tick(1);
  assert.equal(sent.length, 1);
  assert.equal(warnings.length, 1);
  wake.settled(false);
  assert.equal(warnings.length, 1);
});
for (const aborted of [true, false])
  test("settle reconciles missing receipts on " + (aborted ? "abort" : "success"), async t => {
    const { wake, warnings } = watcher(t, false, decision);
    wake.changed();
    const result = await wake.boundary(boundary);
    assert(result.continue);
    wake.settled(aborted);
    assert.equal(warnings.length, 1);
  });

test("a later successful notice does not repeat a previous warning", async t => {
  let second = false;
  const { wake, warnings, journal } = watcher(t, false, id =>
    id === "B" && !second ? { ...decision(id), resolution: "open" } : decision(id),
  );
  wake.changed();
  await wake.boundary(boundary);
  wake.settled(false);
  assert.equal(warnings.length, 1);
  second = true;
  wake.changed();
  const later = await wake.boundary(boundary);
  journal.push(...later.entries);
  wake.settled(false);
  assert.equal(warnings.length, 1);
});

for (const mode of ["off", "abort", "shutdown"]) {
  test(mode + " cancels pending read backoff", async t => {
    t.mock.timers.enable({ apis: ["setTimeout"] });
    const reads = [];
    const { wake, lifetime } = watcher(t, true, id => {
      reads.push(id);
      throw new DOMException("slow", "TimeoutError");
    });
    wake.changed();
    await settle();
    t.mock.timers.tick(499);
    assert.deepEqual(reads, ["A", "B"]);
    if (mode === "off") wake.toggle(false);
    else if (mode === "abort") wake.settled(true);
    else lifetime.abort();
    t.mock.timers.tick(1);
    await settle();
    assert.deepEqual(reads, ["A", "B"]);
  });
}

function attempt(id) {
  return {
    type: "custom",
    customType: "ori-attempt-v1",
    data: [{ session, id, project: "/fixture", eventId: "answer-" + id }],
  };
}

for (const reset of ["interruption", "explicit retry", "successful read"]) {
  test(reset + " restores the watch warning and initial retry delay", async t => {
    t.mock.timers.enable({ apis: ["setTimeout"] });
    let fail = true;
    let reads = 0;
    const { wake, journal, warnings } = watcher(t, false, id => {
      if (id === "A") {
        reads++;
        if (fail) throw new DOMException("slow", "TimeoutError");
      }
      return { ...decision(id), resolution: "open" };
    });
    wake.changed();
    await wake.boundary(boundary);
    assert.match(warnings[0], /^Ori watch unavailable/);

    if (reset === "explicit retry") {
      journal.push(attempt("A"));
      wake.retryUncertain(wake.uncertain);
    } else {
      if (reset === "interruption") wake.interrupted();
      else {
        fail = false;
        t.mock.timers.tick(500);
        await wake.boundary(boundary);
        assert.equal(reads, 2);
        fail = true;
      }
      wake.changed();
    }
    await wake.boundary(boundary);
    assert.match(warnings[1], /^Ori watch unavailable/);
    const before = reads;
    t.mock.timers.tick(500);
    await wake.boundary(boundary);
    assert.equal(reads, before + 1);
    assert.equal(warnings.length, 2);
  });
}

for (const stage of ["taskShow", "timeline"]) {
  test("disconnect during " + stage + " stops answer verification even across a new snapshot", async t => {
    const { wake, journal, connection, client } = watcher(t, false, decision);
    const held = Promise.withResolvers();
    const show = client.tasks.taskShowJson;
    const page = client.activity.timelineJson;
    const reads = [];
    client.tasks.taskShowJson = async request => {
      reads.push("taskShow");
      if (stage === "taskShow") await held.promise;
      return show(request);
    };
    client.activity.timelineJson = async request => {
      reads.push("timeline");
      if (stage === "timeline") await held.promise;
      return page(request);
    };
    wake.changed();
    const pending = wake.boundary(boundary);
    await settle();
    assert.equal(reads.at(-1), stage);
    const before = reads.length;
    connection.online = false;
    wake.invalidate();
    connection.online = true;
    wake.changed();
    held.resolve();
    assert.equal(await pending, undefined);
    assert.equal(reads.length, before);
    assert(connection.signal.aborted);
    assert.equal(journal.length, 2);
    const result = await wake.boundary(boundary);
    assert.deepEqual(result.entries[0].details.map(item => item.id), ["A", "B"]);
  });
}

test("offline idle checks defer an approved retry until the next snapshot", async t => {
  const reads = [];
  const { wake, journal, connection, sent } = watcher(t, true, id => {
    reads.push(id);
    return id === "A" ? decision(id) : { ...decision(id), resolution: "open" };
  });
  journal.push(attempt("A"));
  connection.online = false;
  wake.retryUncertain(wake.uncertain);
  await settle();
  assert.deepEqual(reads, []);
  assert.deepEqual(sent, []);
  connection.online = true;
  wake.changed();
  await settle();
  assert.deepEqual(sent.flatMap(message => message.details.map(item => item.id)), ["A"]);
});

test("permission is limited to uncertain keys known before confirmation and consumed once", async t => {
  const { wake, journal } = watcher(t, false, decision);
  journal.push(attempt("A"));
  const approved = wake.uncertain;
  journal.push(attempt("B"));
  wake.retryUncertain(approved);
  const draft = await wake.boundary(boundary);
  assert.deepEqual(
    draft.entries[0].details.map(d => d.id),
    ["A"],
  );
  wake.changed();
  assert.equal(await wake.boundary(boundary), undefined);
});

test("an explicit retry overrides the interrupted run cutoff only for the approved event", async t => {
  const { wake, journal } = watcher(t, false, decision);
  journal.push(attempt("A"));
  wake.settled(true);
  wake.retryUncertain(wake.uncertain);
  const draft = await wake.boundary(boundary);
  assert.deepEqual(
    draft.entries[0].details.map(d => d.id),
    ["A"],
  );
});

test("retry permission expires on read exhaustion, interruption, off or shutdown", async t => {
  t.mock.timers.enable({ apis: ["setTimeout"] });
  for (const mode of ["exhaustion", "abort", "off", "shutdown"]) {
    let fail = true;
    let reads = 0;
    const { wake, journal, lifetime } = watcher(t, false, id => {
      if (id === "B") return { ...decision(id), resolution: "open" };
      reads++;
      if (fail) throw new DOMException("slow", "TimeoutError");
      return decision(id);
    });
    journal.push(attempt("A"));
    wake.retryUncertain(wake.uncertain);
    assert.equal(await wake.boundary(boundary), undefined);
    if (mode === "exhaustion") {
      for (const ms of [500, 1000, 2000, 5000]) {
        t.mock.timers.tick(ms);
        assert.equal(await wake.boundary(boundary), undefined);
      }
      assert.equal(reads, 5);
    } else if (mode === "shutdown") {
      assert.equal(wake.authorized.size, 1);
      lifetime.abort();
      assert.equal(wake.authorized.size, 0);
      assert.equal(wake.active, false);
    }
    else if (mode === "abort") wake.settled(true);
    else wake.toggle(false);
    fail = false;
    if (mode === "off" || mode === "abort") wake.toggle(true);
    wake.changed();
    assert.equal(await wake.boundary(boundary), undefined);
  }
});
