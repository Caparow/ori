const TAG = "ori-evidence:";
const MAX_CLAIMS = 128;

export interface EvidenceInputId {
  readonly kind: "source" | "test" | "config" | "dependency" | "toolchain";
  readonly name: string;
}

export interface EvidenceInput extends EvidenceInputId {
  readonly digest: string;
}

export interface EvidenceClaimDefinition {
  readonly id: string;
  readonly kind: "check" | "verdict";
  readonly definitionDigest: string;
  readonly scopeDigest: string;
  readonly coverageComplete: boolean;
  readonly inputIds: readonly EvidenceInputId[];
  readonly prerequisiteIds: readonly string[];
}

export interface ReviewAssignment {
  readonly rootSessionId: string;
  readonly agentId: string;
  readonly taskRunId: string;
  readonly lens: string;
  readonly revisionReviewed: string;
  readonly findings: readonly { readonly id: string; readonly disposition: string }[];
}

export interface EvidenceClaim extends EvidenceClaimDefinition {
  readonly outcome: "passed" | "failed" | "unknown";
  readonly assignment?: ReviewAssignment;
}

interface Scope {
  readonly project: string;
  readonly root: string;
  readonly subject: string;
}

interface Inventory extends Scope {
  readonly revision: string;
  readonly inputs: readonly EvidenceInput[];
}

export interface EvidenceManifest extends Inventory {
  readonly version: 1;
  readonly claims: readonly EvidenceClaim[];
}

export interface CurrentEvidence extends Inventory {
  readonly complete: boolean;
  readonly claims: readonly EvidenceClaimDefinition[];
}

export interface EvidenceProvenance {
  readonly project: string;
  readonly taskId: string;
  readonly eventId: string;
  readonly revision: bigint;
  readonly recordedAt: string;
  readonly author: { readonly kind: string; readonly agent?: string; readonly session?: string };
  readonly encodedEvidence: string;
}

export interface EvidenceRecord {
  readonly manifest: EvidenceManifest;
  readonly provenance: EvidenceProvenance;
}

export type EvidenceReason = "unchanged" | "untrusted_provenance" | "scope_mismatch" | "incomplete_inventory"
  | "current_claim_missing" | "observation_missing" | "observation_failed" | "observation_unknown"
  | "incomplete_coverage" | "definition_changed" | "prerequisites_changed" | "prerequisite_missing"
  | "input_added" | "input_removed" | "input_changed" | "observation_input_missing";

export interface EvidenceComparison {
  readonly claimId: string;
  readonly status: "reusable" | "invalid" | "unknown";
  readonly reason: EvidenceReason;
  readonly path: readonly string[];
  readonly recheck?: Scope & { readonly claimId: string };
  readonly input?: EvidenceInputId;
}

type RecordValue = Record<string, unknown>;

function invalid(field: string): never {
  throw new TypeError(`Invalid evidence: ${field}`);
}

function object(value: unknown, field: string, keys: readonly string[]): RecordValue {
  if (typeof value !== "object" || value === null || Array.isArray(value)) invalid(field);
  const prototype: unknown = Object.getPrototypeOf(value);
  if ((prototype !== Object.prototype && prototype !== null) || Reflect.ownKeys(value).some(key =>
    typeof key !== "string" || !keys.includes(key))) invalid(field);
  return value as RecordValue;
}

function text(value: unknown, field: string): string {
  if (typeof value !== "string" || !value.trim()) invalid(field);
  return value;
}

function array(value: unknown, field: string, limit?: number): unknown[] {
  if (!Array.isArray(value)) invalid(field);
  if (limit !== undefined && value.length > limit) invalid(`${field} exceeds ${limit}`);
  return Array.from(value);
}

function unique<T>(items: readonly T[], key: (item: T) => string, field: string): Map<string, T> {
  const result = new Map<string, T>();
  for (const item of items) {
    const id = key(item);
    if (result.has(id)) invalid(`duplicate ${field}`);
    result.set(id, item);
  }
  return result;
}

function inputKey(input: EvidenceInputId): string {
  return JSON.stringify([input.kind, input.name]);
}

function validateInput(value: unknown, digest: boolean): EvidenceInputId {
  const item = object(value, "input", digest ? ["kind", "name", "digest"] : ["kind", "name"]);
  const { kind } = item;
  if (kind !== "source" && kind !== "test" && kind !== "config" && kind !== "dependency" && kind !== "toolchain") {
    invalid("input kind");
  }
  if (digest) text(item.digest, "input digest");
  return { kind, name: text(item.name, "input name") };
}

function validateAssignment(value: unknown, revision: string): void {
  const assignment = object(value, "review assignment", ["rootSessionId", "agentId", "taskRunId", "lens", "revisionReviewed", "findings"]);
  text(assignment.rootSessionId, "review assignment root session");
  for (const ref of [assignment.agentId, assignment.taskRunId]) {
    if (!/^[1-9][0-9]*$/.test(text(ref, "review assignment reference"))) invalid("review assignment short ID");
  }
  text(assignment.lens, "review assignment lens");
  if (assignment.revisionReviewed !== revision) invalid("review assignment revision");
  const ids = array(assignment.findings, "review findings").map(value => {
    const finding = object(value, "review finding", ["id", "disposition"]);
    text(finding.disposition, "finding disposition");
    return text(finding.id, "finding ID");
  });
  unique(ids, id => id, "finding ID");
}

function validateClaim(value: unknown, revision: string, historical: boolean): void {
  const fields = ["id", "kind", "definitionDigest", "scopeDigest", "coverageComplete", "inputIds", "prerequisiteIds"];
  if (historical) fields.push("outcome", "assignment");
  const claim = object(value, "claim", fields);
  text(claim.id, "claim ID");
  if (claim.kind !== "check" && claim.kind !== "verdict") invalid("claim kind");
  text(claim.definitionDigest, "claim definition digest");
  text(claim.scopeDigest, "claim scope digest");
  if (typeof claim.coverageComplete !== "boolean") invalid("claim coverage");
  unique(array(claim.inputIds, "input IDs").map(value => validateInput(value, false)), inputKey, "input ID");
  unique(array(claim.prerequisiteIds, "prerequisite IDs", MAX_CLAIMS).map(value => text(value, "prerequisite ID")), id => id, "prerequisite ID");
  if (historical && claim.outcome !== "passed" && claim.outcome !== "failed" && claim.outcome !== "unknown") invalid("claim outcome");
  if (claim.assignment !== undefined) {
    if (claim.kind !== "verdict") invalid("assignment on a check");
    validateAssignment(claim.assignment, revision);
  }
}

function orderedClaims<T extends EvidenceClaimDefinition>(claims: readonly T[]): T[] {
  const byId = unique(claims, claim => claim.id, "claim ID");
  const pending = new Map<string, number>();
  const dependent = new Map<string, T[]>();
  const ordered: T[] = [];
  for (const claim of claims) {
    let count = 0;
    for (const id of claim.prerequisiteIds) {
      if (!byId.has(id)) continue;
      const items = dependent.get(id) ?? [];
      items.push(claim);
      dependent.set(id, items);
      count++;
    }
    pending.set(claim.id, count);
    if (count === 0) ordered.push(claim);
  }
  for (const claim of ordered) {
    for (const next of dependent.get(claim.id) ?? []) {
      const count = pending.get(next.id)! - 1;
      pending.set(next.id, count);
      if (count === 0) ordered.push(next);
    }
  }
  if (ordered.length !== claims.length) invalid("cyclic claim prerequisites");
  return ordered;
}

function validateInventory(value: unknown, historical: boolean): void {
  const item = object(value, "inventory", ["project", "root", "subject", "revision", "inputs", "claims", historical ? "version" : "complete"]);
  for (const key of ["project", "root", "subject"]) text(item[key], key);
  const revision = text(item.revision, "revision");
  if (historical ? item.version !== 1 : typeof item.complete !== "boolean") invalid(historical ? "version" : "inventory completeness");
  unique(array(item.inputs, "inputs").map(value => validateInput(value, true)), inputKey, "input");
  for (const claim of array(item.claims, "claims", MAX_CLAIMS)) validateClaim(claim, revision, historical);
}

export function encodeEvidence(manifest: EvidenceManifest): string {
  validateInventory(manifest, true);
  orderedClaims(manifest.claims);
  return TAG + JSON.stringify(manifest);
}

export function taggedEvidence(value: unknown): value is string {
  return typeof value === "string" && value.startsWith(TAG);
}

export function decodeEvidence(value: string): EvidenceManifest {
  if (!taggedEvidence(value)) invalid("missing manifest tag");
  const payload = value.slice(TAG.length);
  const parsed: unknown = JSON.parse(payload);
  validateInventory(parsed, true);
  const manifest = parsed as EvidenceManifest;
  orderedClaims(manifest.claims);
  // The compact encoding rules out ambiguous JSON such as duplicate object members.
  if (JSON.stringify(manifest) !== payload) invalid("manifest encoding");
  return manifest;
}

export function validateProvenance(provenance: EvidenceProvenance): void {
  const item = object(provenance, "provenance", ["project", "taskId", "eventId", "revision", "recordedAt", "author", "encodedEvidence"]);
  for (const field of ["project", "taskId", "eventId", "recordedAt", "encodedEvidence"]) text(item[field], field);
  if (typeof item.revision !== "bigint" || item.revision < 0n) invalid("ledger revision");
  const author = object(item.author, "author", ["kind", "agent", "session"]);
  if (author.kind === "agent") {
    text(author.agent, "author agent");
    text(author.session, "author session");
  } else if (author.kind !== "owner" || author.agent !== undefined || author.session !== undefined) {
    invalid("author");
  }
}

function sameEvent(actual: EvidenceProvenance, trusted: EvidenceProvenance): boolean {
  return actual.project === trusted.project && actual.taskId === trusted.taskId && actual.eventId === trusted.eventId
    && actual.revision === trusted.revision && actual.recordedAt === trusted.recordedAt
    && actual.author.kind === trusted.author.kind && actual.author.agent === trusted.author.agent && actual.author.session === trusted.author.session;
}

function sameScope(left: Scope, right: Scope): boolean {
  return left.project === right.project && left.root === right.root && left.subject === right.subject;
}

type Problem = {
  status: "invalid" | "unknown";
  reason: Exclude<EvidenceReason, "unchanged">;
  input?: EvidenceInputId;
};

function inputsProblem(observed: EvidenceClaim, current: EvidenceClaimDefinition,
  priorInputs: Map<string, EvidenceInput>, currentInputs: Map<string, EvidenceInput>): Problem | undefined {
  const before = new Map(observed.inputIds.map(id => [inputKey(id), id]));
  const after = new Map(current.inputIds.map(id => [inputKey(id), id]));
  let unknown: Problem | undefined;
  for (const key of [...new Set([...before.keys(), ...after.keys()])].sort()) {
    const prior = priorInputs.get(key);
    const live = currentInputs.get(key);
    const input = after.get(key) ?? before.get(key)!;
    if (!before.has(key)) return { status: "invalid", reason: "input_added", input };
    if (!after.has(key) || (prior && !live)) return { status: "invalid", reason: "input_removed", input };
    if (!prior || !live) unknown ??= { status: "unknown", reason: "observation_input_missing", input };
    else if (prior.digest !== live.digest) return { status: "invalid", reason: "input_changed", input };
  }
  return unknown;
}

function claimProblem(observed: EvidenceClaim | undefined, live: EvidenceClaimDefinition,
  priorInputs: Map<string, EvidenceInput>, currentInputs: Map<string, EvidenceInput>): Problem | undefined {
  if (!observed) return { status: "unknown", reason: "observation_missing" };
  if (!observed.coverageComplete || !live.coverageComplete) return { status: "unknown", reason: "incomplete_coverage" };
  if (observed.kind !== live.kind || observed.definitionDigest !== live.definitionDigest || observed.scopeDigest !== live.scopeDigest) {
    return { status: "invalid", reason: "definition_changed" };
  }
  const then = new Set(observed.prerequisiteIds);
  if (then.size !== live.prerequisiteIds.length || live.prerequisiteIds.some(id => !then.has(id))) {
    return { status: "invalid", reason: "prerequisites_changed" };
  }
  if (observed.outcome === "failed") return { status: "invalid", reason: "observation_failed" };
  return inputsProblem(observed, live, priorInputs, currentInputs)
    ?? (observed.outcome === "unknown" ? { status: "unknown", reason: "observation_unknown" } : undefined);
}

export function compareEvidence(record: EvidenceRecord, current: CurrentEvidence, trusted: EvidenceProvenance): readonly EvidenceComparison[] {
  const { provenance } = record;
  validateProvenance(provenance);
  validateProvenance(trusted);
  const { encodedEvidence, project, taskId } = provenance;
  const verified = encodedEvidence === trusted.encodedEvidence && sameEvent(provenance, trusted);
  const manifest = decodeEvidence(encodedEvidence);
  if (project !== manifest.project || taskId !== manifest.root || encodeEvidence(record.manifest) !== encodedEvidence) {
    invalid("manifest does not match its provenance");
  }
  validateInventory(current, false);
  const ordered = orderedClaims(current.claims);
  const ids = [...new Set([...manifest.claims, ...current.claims].map(claim => claim.id))].sort();
  const problem = (claimId: string, issue: Problem): EvidenceComparison => ({
    claimId, ...issue, path: [claimId], recheck: { project: current.project, root: current.root, subject: current.subject, claimId },
  });
  const unavailable = !verified ? "untrusted_provenance"
    : !sameScope(manifest, current) ? "scope_mismatch" : !current.complete ? "incomplete_inventory" : undefined;
  if (unavailable) return ids.map(id => problem(id, { status: "unknown", reason: unavailable }));

  const oldClaims = new Map(manifest.claims.map(claim => [claim.id, claim]));
  const oldInputs = new Map(manifest.inputs.map(item => [inputKey(item), item]));
  const newInputs = new Map(current.inputs.map(item => [inputKey(item), item]));
  const newIds = new Set(current.claims.map(claim => claim.id));
  const results = new Map<string, EvidenceComparison>();
  for (const id of oldClaims.keys()) {
    if (!newIds.has(id)) results.set(id, problem(id, { status: "unknown", reason: "current_claim_missing" }));
  }
  for (const claim of ordered) {
    const { id } = claim;
    const issue = claimProblem(oldClaims.get(id), claim, oldInputs, newInputs);
    let result = issue && problem(id, issue);
    for (const dep of [...claim.prerequisiteIds].sort()) {
      if (result?.status === "invalid") break;
      const cause = results.get(dep) ?? problem(dep, { status: "unknown", reason: "prerequisite_missing" });
      if (cause.status === "invalid" || (cause.status === "unknown" && !result)) {
        result = { ...cause, claimId: id, path: [id, ...cause.path] };
      }
    }
    results.set(id, result ?? { claimId: id, status: "reusable", reason: "unchanged", path: [id] });
  }
  return ids.map(id => results.get(id)!);
}
