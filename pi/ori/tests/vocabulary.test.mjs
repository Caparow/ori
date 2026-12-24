import assert from "node:assert/strict";
import test from "node:test";
import { readFile } from "node:fs/promises";
import {
  ARCHIVE_DISPOSITIONS, CLOSE_DISPOSITIONS, CLOSURE_LABELS, CREATED_GROUPS, DECISION_EVENT_VERBS, DECISION_LABELS, STATUS_GLYPHS, displayStatus, EVENT_VERBS, FLOW_STATE_LABELS, KIND_LABELS, LINK_TYPES,
  OWNER_EVENT_VERBS, RELATION_LABELS, STATUS_LABELS, TIMELINE_GROUPS, FLOW_GLYPHS, NO_FLOW, SPIN_FRAMES, flowMark,
} from "../dist/ui/vocabulary.js";
import { fixture } from "../../tests/fixture.mjs";

test("Pi vocabulary equals the daemon's shared vocabulary in values", async t => {
  const fx = await fixture(t);
  const source = await (await fetch(fx.origin + "/admin/vocabulary.js")).text();
  const shared = await import("data:text/javascript," + encodeURIComponent(source));
  assert.deepEqual(STATUS_LABELS, shared.status);
  assert.deepEqual(KIND_LABELS, shared.kinds);
  assert.deepEqual(RELATION_LABELS, shared.relations);
  assert.deepEqual(ARCHIVE_DISPOSITIONS, shared.archiveDispositions);
  assert.deepEqual(CLOSE_DISPOSITIONS, shared.closeDispositions);
  assert.deepEqual([...new Set(TIMELINE_GROUPS.flatMap(group => group.events))].sort(), [...shared.timelineTypes].sort());
});

test("Pi timeline words and flow state labels equal the served ones", async t => {
  const fx = await fixture(t);
  const source = await (await fetch(fx.origin + "/admin/vocabulary.js")).text();
  const shared = await import("data:text/javascript," + encodeURIComponent(source));
  assert.deepEqual(EVENT_VERBS, shared.eventVerbs);
  assert.deepEqual(DECISION_EVENT_VERBS, shared.decisionEventVerbs);
  assert.deepEqual(OWNER_EVENT_VERBS, shared.ownerEventVerbs);
  assert.deepEqual(CREATED_GROUPS, shared.createdGroups);
  assert.deepEqual(TIMELINE_GROUPS, shared.timelineGroups);
  assert.deepEqual(FLOW_STATE_LABELS, shared.flows);
});

test("Pi status glyphs, decision and closure labels and display status equal the served ones", async t => {
  const fx = await fixture(t);
  const source = await (await fetch(fx.origin + "/admin/vocabulary.js")).text();
  const shared = await import("data:text/javascript," + encodeURIComponent(source));
  const outgoing = Object.fromEntries(LINK_TYPES.filter(type => !type.incoming).map(type => [type.relation, type.label]));
  assert.deepEqual(outgoing, shared.relations);
  assert.deepEqual(STATUS_GLYPHS, shared.statusGlyphs);
  assert.deepEqual(FLOW_GLYPHS, shared.flowGlyphs);
  assert.equal(NO_FLOW, "absent");
  assert.equal(flowMark(NO_FLOW), shared.flowGlyphs.absent);
  assert.deepEqual(SPIN_FRAMES, shared.spinFrames);
  assert.deepEqual(DECISION_LABELS, shared.decisions);
  assert.deepEqual(CLOSURE_LABELS, shared.closures);
  const task = JSON.parse(await readFile(new URL("../../../tests/fixtures/rejected-task.json", import.meta.url), "utf8")).task;
  const rows = [
    task,
    { type: "task", status: "closed", disposition: "completed" },
    { type: "task", status: "closed", disposition: "rejected" },
    { type: "task", status: "in-progress" },
    { type: "task", status: "blocked", disposition: "rejected" },
    { type: "decision", status: "planned" },
    { type: "decision", status: "closed" },
    { type: "decision", status: "planned", resolution: "answered" },
    { type: "decision", status: "closed", resolution: "answered" },
    { type: "decision", status: "planned", resolution: "open" },
  ];
  for (const row of rows) assert.equal(displayStatus(row), shared.displayStatus(row), JSON.stringify(row));
});
