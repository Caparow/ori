import assert from "node:assert/strict";
import { execFileSync } from "node:child_process";
import { writeFile } from "node:fs/promises";
import { join } from "node:path";
import test from "node:test";
import { fileURLToPath } from "node:url";
import { ActivityService, Author, Refusal, TaskService, encodeEvidence, input, pages, readEvidence } from "ori-api";
import { fixture } from "../../tests/fixture.mjs";
import { recordAndRead } from "../examples/evidence.mjs";

test("guarded keyed evidence logs round-trip inline and through scoped multi-part timeline detail pins", async t => {
  const { client, dir, port, project } = await fixture(t);
  const owner = new Author("owner", undefined, undefined);
  const reviewer = new Author("agent", "reviewer", "review-session");
  const { task } = await client.tasks.taskAddJson(input(TaskService.methods.taskadd.In, {
    project, type: "task", author: owner, title: "Review candidate",
  }));
  const { id: root, revision: before } = task;
  const check = { id: "lint", kind: "check", definitionDigest: "build/v2", scopeDigest: "quay/v1",
    coverageComplete: true, inputIds: [], prerequisiteIds: [], outcome: "passed" };
  const manifest = { version: 1, project, root, subject: root, revision: "reviewed-candidate", inputs: [], claims: [check] };
  const file = join(dir, "manifest.json");
  await writeFile(file, JSON.stringify(manifest));
  const example = fileURLToPath(new URL("../examples/evidence.mjs", import.meta.url));
  const written = execFileSync(process.execPath, [example, file, String(before), "record-check"], {
    cwd: dir, env: { HOME: dir, ORI_PORT: port }, encoding: "utf8",
  }).trim().split(" ");
  const inline = await recordAndRead(client, manifest, owner, before, "record-check");
  assert.deepEqual(written, [inline.provenance.eventId, String(inline.provenance.revision)]);
  assert.deepEqual(inline.manifest, manifest);
  assert.equal(inline.provenance.author.kind, "owner");
  assert(inline.provenance.revision > before);
  assert.deepEqual(await recordAndRead(client, manifest, owner, before, "record-check"), inline);
  await assert.rejects(recordAndRead(client, manifest, owner, before, "new-request"), error => error instanceof Refusal);

  const findings = Array.from({ length: 500 }, (_, i) => ({ id: `ORI-B-${i + 1}`, disposition: "報告：照会中" }));
  const verdict = { ...check, id: "review", kind: "verdict", prerequisiteIds: [check.id], assignment: {
    rootSessionId: "coordinator-root", agentId: "4", taskRunId: "9", lens: "usage", revisionReviewed: manifest.revision, findings,
  } };
  const long = { ...manifest, claims: [check, verdict] };
  const pinned = await recordAndRead(client, long, reviewer, inline.provenance.revision, "record-review");
  assert.deepEqual(pinned.manifest, long);
  assert.equal(pinned.provenance.encodedEvidence, encodeEvidence(long));
  assert.deepEqual(pinned.provenance.author, { kind: reviewer.kind, agent: reviewer.agent, session: reviewer.session });

  const ordinary = await client.tasks.taskLogJson(input(TaskService.methods.tasklog.In, {
    project, task: root, author: owner, ifRevision: pinned.provenance.revision, requestKey: "ordinary-log",
    text: "Human notes", evidence: "Not a structured manifest",
  }));
  const history = await pages(cursor => client.activity.timelineJson(input(ActivityService.methods.timeline.In, {
    project, task: root, limit: 1n, event: ["log"], cursor,
  })));
  const events = history.flatMap(page => page.items);
  assert(history.length >= 3);
  assert.deepEqual(events.map(event => event.eventId).sort(), [ordinary.eventId, pinned.provenance.eventId, inline.provenance.eventId].sort());
  const byId = new Map(events.map(event => [event.eventId, event]));
  const inlineEvent = byId.get(inline.provenance.eventId);
  assert(!inlineEvent.truncated);
  const longEvent = byId.get(pinned.provenance.eventId);
  assert(longEvent.truncated);
  assert.notEqual(longEvent.evidence, pinned.provenance.encodedEvidence);
  let reads = 0;
  const reader = { tasks: { taskReadJson: async request => {
    reads++;
    assert.equal(request.task, root);
    assert.equal(request.project, project);
    return client.tasks.taskReadJson(request);
  } } };
  assert.equal(await readEvidence(reader, project, root, byId.get(ordinary.eventId)), undefined);
  assert.deepEqual(await readEvidence(reader, project, root, inlineEvent), inline);
  assert.equal(reads, 0);
  assert.deepEqual(await readEvidence(reader, project, root, longEvent), pinned);
  assert(reads > 1);
  const missingTail = { tasks: { taskReadJson: async request => {
    const first = await client.tasks.taskReadJson(request);
    return first.with({ eof: true, nextCursor: undefined });
  } } };
  await assert.rejects(readEvidence(missingTail, project, root, longEvent));
  await assert.rejects(readEvidence(reader, project, root, longEvent.with({ eventId: ordinary.eventId })));
  await assert.rejects(readEvidence(reader, project, root, longEvent.with({ cursor: undefined })));
  await assert.rejects(readEvidence(reader, project, "ORI-T-999", longEvent));
  await assert.rejects(readEvidence(reader, project, root, inlineEvent.with({ workingRevision: "other" })));
  await assert.rejects(readEvidence(reader, project, root, inlineEvent.with({ evidence: inlineEvent.evidence.slice(0, -1) })));
});

test("example stops at the receipt page and refuses to claim success outside its replay scan budget", async t => {
  const { client, project } = await fixture(t);
  const author = new Author("owner", undefined, undefined);
  const { task } = await client.tasks.taskAddJson(input(TaskService.methods.taskadd.In, {
    project, type: "task", author, title: "Evidence replay",
  }));
  const manifest = { version: 1, project, root: task.id, subject: task.id, revision: "candidate", inputs: [], claims: [] };
  const original = await recordAndRead(client, manifest, author, task.revision, "old-evidence");
  let revision = original.provenance.revision;
  for (let i = 0; i < 9; i++) {
    const receipt = await client.tasks.taskLogJson(input(TaskService.methods.tasklog.In, {
      project, task: task.id, author, text: `Intervening log ${i}`, ifRevision: revision, requestKey: `intervening-${i}`,
    }));
    revision = receipt.revision;
  }
  let reads = 0;
  const paging = { ...client, activity: { timelineJson: request => {
    reads++;
    return client.activity.timelineJson(request.with({ limit: 1n }));
  } } };
  const newest = await recordAndRead(paging, manifest, author, revision, "new-evidence");
  assert.notEqual(newest.provenance.eventId, original.provenance.eventId);
  assert.equal(reads, 1);
  await client.tasks.taskLogJson(input(TaskService.methods.tasklog.In, {
    project, task: task.id, author, text: "Later log", ifRevision: newest.provenance.revision, requestKey: "later-log",
  }));
  reads = 0;
  assert.deepEqual(await recordAndRead(paging, manifest, author, revision, "new-evidence"), newest);
  assert.equal(reads, 2);
  reads = 0;
  await assert.rejects(recordAndRead(paging, manifest, author, task.revision, "old-evidence"), /search incomplete/);
  assert.equal(reads, 8);
});
