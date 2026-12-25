import test from "node:test";
import assert from "node:assert/strict";
import { setTimeout as pause } from "node:timers/promises";
import { Journal } from "../dist/journal.js";
import { creation, verify } from "../dist/watches.js";
import { Wake } from "../dist/wake.js";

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

function watcher(idle, read) {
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
    tasks: { taskShowJson: async ({ task }) => ({ task: read(task) }) },
    activity: { timelineJson: async ({ task }) => ({
      items: [
        {
          type_: "task_answer",
          project: "/fixture",
          taskId: task,
          eventId: "answer-" + task,
          revision: 2n,
          author: { kind: "owner" },
        },
      ],
    }) },
  };
  const lifetime = new AbortController();
  const wake = new Wake(pi, ctx, () => client, lifetime.signal);
  return { wake, sent, warnings, journal, ctx, lifetime };
}

const boundary = { outcome: "completed", entries: [] };

for (const idle of [true, false]) {
  test("reopening A while B is read cancels stale " + (idle ? "idle" : "busy") + " wake", async () => {
    let reopened = false;
    const { wake, sent } = watcher(idle, id => {
      if (id === "B" && !reopened) {
        reopened = true;
        wake.changed();
      }
      return reopened ? { ...decision(id), resolution: "open" } : decision(id);
    });
    wake.changed();
    if (idle) await new Promise(resolve => setImmediate(resolve));
    else assert.equal(await wake.boundary(boundary), undefined);
    assert(reopened);
    assert.deepEqual(sent, []);
  });
}

test("unavailable A does not block a valid answer for B", async () => {
  const { wake, warnings } = watcher(false, id => {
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

test("an event during the last busy check is reconsidered once the run settles", async () => {
  let changed = false;
  const { wake, sent, ctx } = watcher(false, id => {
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

test("a changed session identity invalidates a pending boundary", async () => {
  const { wake, ctx, journal } = watcher(false, id => {
    ctx.sessionManager.getSessionId = () => "another";
    return decision(id);
  });
  wake.changed();
  assert.equal(await wake.boundary(boundary), undefined);
  assert.equal(journal.length, 2);
});

test("forks ignore inherited bindings, receipts and switch settings", () => {
  const { journal } = watcher(false, decision);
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
  const origin = creation(session, event);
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
      verify({ tasks: { taskShowJson: async () => ({ task: { ...decision("A"), project: "/", author } }) } }, origin),
      /identity/,
    );
  }
});

test("archived, moved and historical-parent decisions and staged notices stay silent", async () => {
  for (const patch of [
    { archived: true },
    { ancestorHistorical: true },
    { project: "/other" },
    { resolution: "open" },
  ]) {
    const { wake, journal } = watcher(false, id => ({ ...decision(id), ...patch }));
    wake.changed();
    assert.equal(await wake.boundary(boundary), undefined);
    assert.equal(journal.length, 2);
  }
  const { wake, journal } = watcher(false, decision);
  const details = ["A", "B"].map(id => ({ session, id, project: "/fixture", eventId: "answer-" + id }));
  wake.changed();
  assert.equal(
    await wake.boundary({ ...boundary, entries: [{ type: "custom_message", customType: "ori-answer-v1", details }] }),
    undefined,
  );
  assert.equal(journal.length, 2);
});

test("a missing journal receipt surfaces once even without any further events", async () => {
  const { wake, sent, warnings } = watcher(true, decision);
  wake.changed();
  await pause(1400);
  assert.equal(sent.length, 1);
  assert.equal(warnings.length, 1);
  wake.settled(false);
  assert.equal(warnings.length, 1);
});
for (const aborted of [true, false])
  test("settle reconciles missing receipts on " + (aborted ? "abort" : "success"), async () => {
    const { wake, warnings } = watcher(false, decision);
    wake.changed();
    const result = await wake.boundary(boundary);
    assert(result.continue);
    wake.settled(aborted);
    assert.equal(warnings.length, 1);
  });

test("a later successful notice does not repeat a previous warning", async () => {
  let second = false;
  const { wake, warnings, journal } = watcher(false, id =>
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

test("off, abort and shutdown each cancel pending read backoff", async () => {
  let reads = 0;
  for (const mode of ["off", "abort", "shutdown"]) {
    const { wake, lifetime } = watcher(true, () => {
      reads++;
      throw new DOMException("slow", "TimeoutError");
    });
    wake.changed();
    await new Promise(resolve => setImmediate(resolve));
    if (mode === "off") wake.toggle(false);
    else if (mode === "abort") wake.settled(true);
    else lifetime.abort();
  }
  await pause(650);
  assert.equal(reads, 6);
});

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
    const { wake, journal, warnings, lifetime } = watcher(false, id => {
      if (id === "A") {
        reads++;
        if (fail) throw new DOMException("slow", "TimeoutError");
      }
      return { ...decision(id), resolution: "open" };
    });
    t.after(() => lifetime.abort());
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

test("permission is limited to uncertain keys known before confirmation and consumed once", async () => {
  const { wake, journal } = watcher(false, decision);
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

test("an explicit retry overrides the interrupted run cutoff only for the approved event", async () => {
  const { wake, journal } = watcher(false, decision);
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
    const { wake, journal, lifetime } = watcher(false, id => {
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
    } else if (mode === "shutdown") lifetime.abort();
    else if (mode === "abort") wake.settled(true);
    else wake.toggle(false);
    fail = false;
    if (mode === "off" || mode === "abort") wake.toggle(true);
    wake.changed();
    assert.equal(await wake.boundary(boundary), undefined);
  }
});
