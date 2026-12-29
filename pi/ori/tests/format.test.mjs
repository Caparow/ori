import assert from "node:assert/strict";
import test from "node:test";
import {
  actorLabel, ageLabel, budgetDetail, budgetList, clockLabel, displayStatus, flowChip, hashLabel, revisionLabel,
  sizeLabel, statusChip,
} from "../dist/ui/vocabulary.js";

test("displayStatus maps a record to its status key", () => {
  assert.equal(displayStatus({ type: "decision", status: "closed" }), "answered");
  assert.equal(displayStatus({ type: "decision", status: "planned" }), "open");
  assert.equal(displayStatus({ type: "decision", resolution: "answered", status: "planned" }), "answered");
  assert.equal(displayStatus({ status: "closed", disposition: "rejected" }), "rejected");
  assert.equal(displayStatus({ status: "closed", disposition: "completed" }), "closed");
});

test("an unknown status or flow state is refused", () => {
  assert.throws(() => statusChip("bogus"), /Unknown status bogus/);
  assert.throws(() => flowChip("bogus"), /Unknown flow state bogus/);
});

test("actors read You for the owner and the agent name otherwise", () => {
  assert.equal(actorLabel({ kind: "owner" }), "You");
  assert.equal(actorLabel({ kind: "agent", agent: "codex" }), "codex");
});

test("clock is local 24-hour HH:MM", () => {
  const instant = new Date(2026, 11, 3, 7, 5).toISOString();
  assert.equal(clockLabel(instant), "07:05");
  assert.equal(clockLabel(new Date(2026, 11, 3, 23, 59).toISOString()), "23:59");
});

test("age reads just now, minutes, hours and days", () => {
  const now = new Date("2026-12-23T12:00:00Z");
  const ago = seconds => new Date(now.getTime() - seconds * 1000).toISOString();
  assert.equal(ageLabel(ago(30), now), "just now");
  assert.equal(ageLabel(ago(5 * 60), now), "5 min ago");
  assert.equal(ageLabel(ago(3 * 3600), now), "3 h ago");
  assert.equal(ageLabel(ago(2 * 86400), now), "2 d ago");
  assert.equal(ageLabel(ago(59), now, "compact"), "now");
  assert.equal(ageLabel(ago(60), now, "compact"), "1m");
  assert.equal(ageLabel(ago(3600), now, "compact"), "1h");
  assert.equal(ageLabel(ago(86400), now, "compact"), "1d");
});

test("sizes use decimal steps with at most one decimal", () => {
  assert.equal(sizeLabel(999n), "999 B");
  assert.equal(sizeLabel(1000n), "1 KB");
  assert.equal(sizeLabel(1500n), "1.5 KB");
  assert.deepEqual([999_949n, 999_950n, 999_999n, 1_000_000n].map(sizeLabel),
    ["999.9 KB", "1 MB", "1 MB", "1 MB"]);
  assert.equal(sizeLabel(2300000n), "2.3 MB");
  assert.equal(sizeLabel(undefined), "—");
});

test("revision and hash labels", () => {
  assert.equal(revisionLabel(12n), "r12");
  assert.equal(hashLabel("0123456789abcdef0123456789abcdef", false), "sha256:01234567");
  assert.equal(hashLabel("0123456789abcdef0123456789abcdef", true), "sha256:0123456789abcdef0123456789abcdef");
});

test("budget reads consumption in lists and in detail", () => {
  assert.equal(budgetList(3n, 8n), "3/8r");
  assert.equal(budgetList(3n, undefined), "3r");
  assert.equal(budgetDetail(3n, 8n, 1n), "2 of 8 rounds used, 1 in progress");
  assert.equal(budgetDetail(3n, undefined, 0n), "3 rounds used");
});
