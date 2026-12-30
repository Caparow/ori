import assert from "node:assert/strict";
import test from "node:test";
import { compareEvidence, decodeEvidence, encodeEvidence } from "ori-api";

const kinds = ["source", "test", "config", "dependency", "toolchain"];
const claim = (id, inputIds, prerequisiteIds = [], kind = "check") => ({
  id, kind, definitionDigest: "cmd/v1", scopeDigest: "scope/v1", coverageComplete: true, inputIds, prerequisiteIds,
});

function sample() {
  const inputs = kinds.map(kind => ({ kind, name: `used/${kind}`, digest: `${kind}/before` }));
  const leaves = inputs.map(({ kind, name }) => claim(kind, [{ kind, name }]));
  const assignment = {
    rootSessionId: "coordinator-session", agentId: "7", taskRunId: "12", lens: "behavior", revisionReviewed: "candidate-a",
    findings: [{ id: "ORI-B-4", disposition: "reported" }],
  };
  const manifest = {
    version: 1, project: "/quay", root: "ORI-T-2", subject: "ORI-T-7", revision: "candidate-a", inputs,
    claims: [...leaves, claim("audit", [], kinds), claim("review", [], ["audit"], "verdict"), claim("isolated", [])]
      .map(definition => ({ ...definition, outcome: "passed", ...(definition.id === "review" ? { assignment } : {}) })),
  };
  const { version, claims, ...identityAndInputs } = structuredClone(manifest);
  const current = {
    ...identityAndInputs, revision: "candidate-b", complete: true,
    claims: claims.map(({ outcome, assignment, ...definition }) => definition),
  };
  return { manifest, current };
}

function capture(manifest) {
  const encodedEvidence = encodeEvidence(manifest);
  const provenance = {
    project: manifest.project, taskId: manifest.root, eventId: "native-timeline-event", revision: 71n,
    recordedAt: "2026-01-01T09:00:00.000Z", author: { kind: "owner" }, encodedEvidence,
  };
  return { manifest: decodeEvidence(encodedEvidence), provenance };
}

function compare(manifest, current, anchor = capture(manifest).provenance) {
  return Object.fromEntries(compareEvidence(capture(manifest), current, anchor).map(result => [result.claimId, result]));
}

test("reorders by identity, preserves assignments, and ignores unrelated edits across revisions", () => {
  const { manifest, current } = sample();
  assert.deepEqual(decodeEvidence(encodeEvidence(manifest)), manifest);
  current.inputs.reverse().push({ kind: "source", name: "unrelated", digest: "other" });
  current.claims.reverse().find(item => item.id === "audit").prerequisiteIds.reverse();
  assert(Object.values(compare(manifest, current)).every(item => item.status === "reusable"));
});

for (const kind of kinds) {
  test(`a changed ${kind} invalidates only its dependents and names the root cause`, () => {
    const { manifest, current } = sample();
    current.inputs.find(input => input.kind === kind).digest = "edited";
    const results = compare(manifest, current);
    assert.equal(results[kind].status, "invalid");
    assert.equal(results.review.reason, "input_changed");
    assert.deepEqual(results.review.path, ["review", "audit", kind]);
    assert.deepEqual(results.review.input, { kind, name: `used/${kind}` });
    assert.deepEqual(results.review.recheck, { project: current.project, root: current.root, subject: current.subject, claimId: kind });
    assert.equal(results.isolated.status, "reusable");
    for (const other of kinds.filter(input => input !== kind)) assert.equal(results[other].status, "reusable");
  });
}

test("explicit additions, removals, and changes to current definitions are invalid, not reusable", () => {
  const { manifest, current } = sample();
  const defs = Object.fromEntries(current.claims.map(item => [item.id, item]));
  current.inputs = current.inputs.filter(input => input.kind !== "test");
  const extra = { kind: "source", name: "other", digest: "new" };
  current.inputs.push(extra);
  defs.source.inputIds.push({ kind: extra.kind, name: extra.name });
  defs.config.definitionDigest = "cmd/v2";
  defs.dependency.scopeDigest = "scope/v2";
  defs.toolchain.prerequisiteIds.push("isolated");
  const result = compare(manifest, current);
  assert.equal(result.test.reason, "input_removed");
  assert.equal(result.source.reason, "input_added");
  assert.equal(result.config.reason, "definition_changed");
  assert.equal(result.dependency.reason, "definition_changed");
  assert.equal(result.toolchain.reason, "prerequisites_changed");
  assert.equal(result.review.status, "invalid");
});

test("missing observations, failed dependencies, and incomplete inventories cannot pass", () => {
  const { manifest, current } = sample();
  manifest.claims.find(item => item.id === "source").outcome = "failed";
  manifest.claims.find(item => item.id === "test").outcome = "unknown";
  manifest.claims.find(item => item.id === "config").coverageComplete = false;
  current.claims.find(item => item.id === "dependency").coverageComplete = false;
  manifest.inputs = manifest.inputs.filter(input => input.kind !== "toolchain");
  current.claims.push(claim("unobserved", []));
  current.claims = current.claims.filter(item => item.id !== "isolated");
  const result = compare(manifest, current);
  assert.equal(result.review.status, "invalid");
  assert.deepEqual(result.review.path, ["review", "audit", "source"]);
  assert.equal(result.review.reason, "observation_failed");
  for (const id of ["test", "config", "dependency", "toolchain", "unobserved", "isolated"]) assert.equal(result[id].status, "unknown");
  current.complete = false;
  assert(Object.values(compare(manifest, current)).every(item => item.status === "unknown"));
});

test("trust pins native event identity and full evidence independently of text or revision equality", () => {
  const { manifest, current } = sample();
  const record = capture(manifest);
  for (const substitute of [
    { eventId: "new-id-after-restore" }, { revision: 72n }, { taskId: "ORI-T-9" }, { project: "/other" },
    { author: { kind: "agent", agent: "other", session: "different-session" } }, { recordedAt: "2026-02-01T09:00:00.000Z" },
    { encodedEvidence: encodeEvidence({ ...manifest, revision: "same-event-different-bytes",
      claims: manifest.claims.map(({ assignment, ...item }) => item) }) },
  ]) {
    assert(Object.values(compare(manifest, current, { ...record.provenance, ...substitute }))
      .every(item => item.status === "unknown" && item.reason === "untrusted_provenance"));
  }
  const altered = structuredClone(record);
  altered.manifest.claims[0].definitionDigest = "forged";
  assert.throws(() => compareEvidence(altered, current, record.provenance));
  assert(Object.values(compare(manifest, { ...current, subject: "ORI-T-8" })).every(item => item.status === "unknown"));
});

test("comparison evaluates the trusted observations, not live claims that serialize as those observations", () => {
  const { manifest, current } = sample();
  manifest.claims.find(item => item.id === "source").outcome = "failed";
  const record = capture(manifest);
  const anchor = structuredClone(record.provenance);
  const originalClaims = structuredClone(record.manifest.claims);
  record.manifest.claims.find(item => item.id === "source").outcome = "passed";
  record.manifest.claims.toJSON = () => originalClaims;
  const result = compareEvidence(record, current, anchor).find(item => item.claimId === "review");
  assert.equal(result.status, "invalid");
  assert.equal(result.reason, "observation_failed");
  assert.deepEqual(result.path, ["review", "audit", "source"]);
});

test("accepts a bounded invalidation chain and rejects oversized historical and current graphs", () => {
  const { manifest, current } = sample();
  const chain = Array.from({ length: 129 }, (_, i) => claim(`check-${i}`, [], i ? [`check-${i - 1}`] : []));
  current.claims = chain.slice(0, 128);
  manifest.claims = current.claims.map((definition, i) => ({ ...definition, outcome: i ? "passed" : "failed" }));
  const result = compare(manifest, current)["check-127"];
  assert.equal(result.status, "invalid");
  assert.deepEqual(result.path, current.claims.map(item => item.id).reverse());
  const tooMany = { ...manifest, claims: [...manifest.claims, { ...chain.at(-1), outcome: "passed" }] };
  assert.throws(() => encodeEvidence(tooMany));
  const tag = encodeEvidence(manifest).split("{", 1)[0];
  assert.throws(() => decodeEvidence(tag + JSON.stringify(tooMany)));
  assert.throws(() => compare(manifest, { ...current, claims: chain }));
  const wide = { ...manifest, claims: [{ ...manifest.claims[0], prerequisiteIds: chain.map(item => `external-${item.id}`) }] };
  assert.throws(() => encodeEvidence(wide));
});

test("malformed, ambiguous or cyclic manifests and current inventories are rejected", () => {
  const { manifest, current } = sample();
  const encoded = encodeEvidence(manifest);
  assert.throws(() => decodeEvidence(encoded.slice(0, -1)));
  assert.throws(() => decodeEvidence(encoded.replace('"version":1', '"version":2')));
  assert.throws(() => decodeEvidence(encoded.replace('"version":1', '"version":2,"version":1')));
  assert.throws(() => decodeEvidence(JSON.stringify(manifest)));
  for (const change of [
    value => { value.inputs.push(value.inputs[0]); },
    value => { value.claims.push(value.claims[0]); },
    value => { value.claims[0].inputIds.push(value.claims[0].inputIds[0]); },
    value => { value.claims[0].prerequisiteIds.push("review"); },
    value => { value.claims[0].coverageComplete = "true"; },
    value => { value.claims[0].outcome = true; },
    value => { value.claims[0].unexpected = true; },
    value => { delete value.claims[0].inputIds; },
    value => { value.claims[0].assignment = value.claims.find(item => item.id === "review").assignment; },
    value => { value.claims.find(item => item.id === "review").assignment.agentId = "58583837-1696-4a4e-887f-abfaf7a81d94"; },
    value => { value.claims.find(item => item.id === "review").assignment.revisionReviewed = "other"; },
    value => { value.claims.find(item => item.id === "review").assignment.findings.push({ id: "ORI-B-4", disposition: "closed" }); },
  ]) {
    const changed = structuredClone(manifest);
    change(changed);
    assert.throws(() => encodeEvidence(changed));
  }
  assert.throws(() => compare(manifest, { ...current, complete: undefined }));
  current.claims.find(item => item.id === "source").prerequisiteIds.push("review");
  assert.throws(() => compare(manifest, current));
});
