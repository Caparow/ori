import { realpathSync } from "node:fs";
import { resolve } from "node:path";
import { isDeepStrictEqual } from "node:util";
import type { ToolCallEvent, ToolExecutionEndEvent, ToolResultEvent } from "@earendil-works/pi-coding-agent";
import type { Binding, Delivery, Evidence } from "./delivery.js";

export const TOOL = "verify_review";
const STALE_NOTICE = "Run verify_review again before relying on this revision. Historical evidence is stale.";
const DIGEST = /^[0-9a-f]{64}$/;
const NOTE_LIMIT = 512;
const MAX_CASES = 16;
const WRITERS = new Set(["bash", "powershell", "edit", "write"]);

interface Plan {
  root: string;
  cases: string[];
  second: boolean;
}

interface FollowUp {
  id: string;
  association: string;
  plan: Plan;
  contract: string;
  primary: "initial" | "return" | "either";
}

interface Call {
  id: string;
  binding: Binding;
  plan: Plan;
  input: ToolCallEvent["input"];
  matched?: boolean;
  steered?: boolean;
  previous?: FollowUp;
  interrupted?: string;
}

interface Observation {
  id: string;
  revision: string;
  outcome: string;
  stale: boolean;
}

interface Check {
  id: string;
  passed: boolean;
  covers: string[];
}

interface Assessment {
  role: "initial" | "return" | "second";
  verdict: "approve" | "revise" | "blocked";
  note: string;
}

interface Receipt {
  revision: string;
  contract: string;
  checks: Check[];
  reviews: Assessment[];
  outcome: "passed" | "revise" | "blocked";
  followUp?: string;
}

function object(value: unknown): value is Record<string, unknown> {
  return typeof value === "object" && value !== null && !Array.isArray(value);
}

function text(value: unknown): value is string {
  return typeof value === "string" && value.trim().length > 0;
}

function sameProject(plan: Plan, binding: Binding): boolean {
  try {
    return realpathSync(plan.root) === binding.project;
  } catch (error) {
    if (!(error instanceof Error && "code" in error)) throw error;
    return false;
  }
}

function planFor(value: unknown, cwd: string): Plan | undefined {
  if (!object(value) || typeof value.second !== "boolean" || !text(value.suite) || !text(value.requirements) ||
      !Array.isArray(value.files) || !value.files.length || !value.files.every(text) ||
      !Array.isArray(value.cases) || !value.cases.length || value.cases.length > MAX_CASES ||
      (value.worktree !== undefined && !text(value.worktree))) return;
  const cases: string[] = [];
  for (const item of value.cases) {
    if (!object(item) || !text(item.command) || !text(item.id) || !/^[\w][\w.-]{0,63}$/.test(item.id) ||
        item.id === "suite" || cases.includes(item.id)) return;
    cases.push(item.id);
  }
  return { root: resolve(cwd, value.worktree ?? "."), cases, second: value.second };
}

// A failed check ends the round. Only the suite can cover cases other than itself.
function checksMatch(checks: unknown[], plan: Plan, reviewing: boolean): boolean {
  const remaining = ["suite", ...plan.cases];
  for (const check of checks) {
    if (!object(check) || !text(check.id) || check.id !== remaining.shift() || !Array.isArray(check.covers) ||
        typeof check.passed !== "boolean") return false;
    if (!check.passed) return !reviewing && check === checks.at(-1) && !check.covers.length;
    if (check.failure !== undefined) return false;
    if (check.id !== "suite") {
      if (check.covers.length !== 1 || check.covers[0] !== check.id) return false;
    } else {
      for (const id of check.covers) {
        const index = remaining.indexOf(id);
        if (index < 0) return false;
        remaining.splice(index, 1);
      }
    }
  }
  return !reviewing || remaining.length === 0;
}

function valid(value: unknown, call: Call, error: boolean): value is Receipt {
  const prior = call.previous;
  if (!object(value) || !text(value.revision) || !DIGEST.test(value.revision) || !text(value.contract) ||
      !DIGEST.test(value.contract) || (prior && prior.contract !== value.contract) ||
      (value.followUp !== undefined && (!text(value.followUp) || !/^[1-9]\d*$/.test(value.followUp) ||
        (prior && prior.id !== value.followUp))) ||
      (value.outcome !== "passed" && value.outcome !== "blocked" && value.outcome !== "revise") ||
      error !== (value.outcome !== "passed") || (error ? !text(value.reason) : value.reason !== undefined) ||
      !Array.isArray(value.reviews) || !Array.isArray(value.checks) ||
      !checksMatch(value.checks, call.plan, value.reviews.length > 0 || !error)) return false;
  const required = call.plan.second ? 2 : 1;
  if (value.reviews.length > required) return false;
  const primary = prior?.primary ?? "initial";
  for (const [index, review] of value.reviews.entries()) {
    if (!object(review) || !text(review.note) ||
        (review.verdict !== "approve" && review.verdict !== "revise" && review.verdict !== "blocked") ||
        (review.verdict !== "approve" && index !== value.reviews.length - 1)) return false;
    if (index === 0) {
      if (review.role !== "initial" && review.role !== "return") return false;
      if (primary !== "either" && review.role !== primary) return false;
    } else if (review.role !== "second") return false;
  }
  // Revalidation can block after any verdict, including a final approval.
  if (value.outcome === "blocked") return true;
  const last = value.reviews.at(-1);
  if (value.outcome === "revise") return last?.verdict === "revise";
  return value.reviews.length === required && last.verdict === "approve";
}

function receipt(call: Call, event: ToolExecutionEndEvent): Receipt | undefined {
  const result: unknown = event.result;
  if (!object(result) || !valid(result.details, call, event.isError) ||
      !Array.isArray(result.content) || result.content.length !== 1 ||
      (result.isError !== undefined && result.isError !== event.isError)) return;
  const [item] = result.content;
  if (!object(item) || item.type !== "text" || !text(item.text)) return;
  try {
    if (isDeepStrictEqual(JSON.parse(item.text), result.details)) return result.details;
  } catch (error) {
    if (!(error instanceof SyntaxError)) throw error;
  }
}

function evidence(call: Call, result: Receipt): Evidence {
  const { revision, contract, outcome } = result;
  const checks = result.checks.map(({ id, passed, covers }) => ({ id, passed, covers }));
  const reviews = result.reviews.map(({ role, verdict, note }) => ({
    role, verdict, note: Array.from(note.replace(/[\p{Cc}\p{Bidi_Control}]+/gu, " ")).slice(0, NOTE_LIMIT).join(""),
  }));
  return {
    key: TOOL + ":receipt:" + call.id,
    text: TOOL + " " + outcome + " · historical · " + (call.interrupted ? "interrupted · " : "") + revision,
    revisionReviewed: revision, lens: TOOL,
    verdict: outcome === "passed" ? "pass" : outcome === "revise" ? "changes_requested" : "blocked",
    evidence: JSON.stringify({ stale: call.interrupted ? true : undefined, call: call.id, contract, checks, reviews }),
  };
}

function marker(id: string, revision: string, reason: string): Evidence {
  return {
    key: TOOL + ":stale:" + id, text: TOOL + " stale · " + reason + " · " + revision,
    lens: TOOL, revisionReviewed: revision,
  };
}

export class Review {
  private readonly delivery: Delivery;
  private readonly cwd: string;
  private readonly warn: (message: string) => void;
  private readonly writing?: () => boolean;
  private readonly writers = new Set<string>();
  private pending?: Call;
  private previous?: FollowUp;
  private binding?: Binding;

  constructor(delivery: Delivery, cwd: string, warn: (message: string) => void, writing?: () => boolean) {
    this.delivery = delivery;
    this.cwd = cwd;
    this.warn = warn;
    this.writing = writing;
    delivery.db.exec("CREATE TABLE IF NOT EXISTS reviews (scope TEXT, association TEXT, id TEXT, " +
      "revision TEXT, outcome TEXT, stale INTEGER DEFAULT 0, PRIMARY KEY(scope,id)) STRICT");
  }

  reset() {
    this.pending = undefined;
    this.previous = undefined;
    this.writers.clear();
  }

  restore(binding: Binding) {
    this.reset();
    this.binding = binding;
    this.invalidate("interrupted observation");
  }

  latest(binding: Binding): Observation | undefined {
    const { db, scope } = this.delivery;
    const row = db.prepare("SELECT id, revision, outcome, stale FROM reviews WHERE scope=? AND association=? AND outcome IS NOT NULL ORDER BY rowid DESC LIMIT 1")
      .get(scope, binding.association);
    return row ? { id: String(row.id), revision: String(row.revision), outcome: String(row.outcome), stale: !!row.stale } : undefined;
  }

  status(): string {
    const last = this.binding && this.latest(this.binding);
    return last ? TOOL + " " + last.outcome + " · historical" + (last.stale ? " · stale" : "") : "";
  }

  pendingDeliveries() {
    return this.delivery.pending();
  }

  confirmed({ project, task, creation }: Binding) {
    const { db, scope } = this.delivery;
    return db.prepare(`SELECT id FROM deliveries WHERE scope=? AND project=? AND task=? AND creation=?
      AND event IS NULL ORDER BY id DESC LIMIT 1`).get(scope, project, task, creation)?.id;
  }

  private queuedRevision(binding: Binding, revision?: string): string | undefined {
    const { db, scope } = this.delivery;
    const { project, task, creation } = binding;
    const row = db.prepare(`SELECT json_extract(event,'$.revisionReviewed') AS revision FROM deliveries
      WHERE scope=? AND project=? AND task=? AND creation=? AND event IS NOT NULL
        AND json_extract(event,'$.lens')=? AND json_extract(event,'$.key') GLOB ?
      ORDER BY revision=? DESC, id DESC LIMIT 1`)
      .get(scope, project, task, creation, TOOL, TOOL + ":stale:?*", revision ?? null);
    if (row) return String(row.revision);
  }

  queued(binding: Binding, revision?: string) {
    const queued = this.queuedRevision(binding, revision);
    if (queued !== undefined) return { revision: queued, retry: this.delivery.requiresRetry(binding) };
  }

  held(binding: Binding, revision?: string): boolean {
    const queued = this.queuedRevision(binding, revision);
    return queued !== undefined && (revision === undefined || revision === queued);
  }

  stale(binding: Binding, revision: string): boolean {
    const { db, scope } = this.delivery;
    const row = db.prepare("SELECT stale FROM reviews WHERE scope=? AND association=? AND revision=? ORDER BY rowid DESC LIMIT 1")
      .get(scope, binding.association, revision);
    return row?.stale === 1;
  }

  // Read and mark in the same write transaction: another manager may already have invalidated this receipt.
  private markStale(binding: Binding, reason: string, replacement?: string): boolean {
    const last = this.latest(binding);
    if (!last || last.stale || last.revision === replacement) return false;
    this.delivery.enqueue(binding, marker(last.id, last.revision, reason));
    this.delivery.db.prepare("UPDATE reviews SET stale=1 WHERE scope=? AND id=?").run(this.delivery.scope, last.id);
    return true;
  }

  invalidate(reason: string, target?: Binding) {
    const binding = target ?? this.binding ?? this.pending?.binding;
    if (!binding) return;
    if (this.pending && binding.association === this.pending.binding.association) this.pending.interrupted = reason;
    const changed = this.delivery.transaction(() => {
      this.delivery.db.prepare("UPDATE reviews SET stale=1 WHERE scope=? AND association=? AND outcome IS NULL AND stale=0")
        .run(this.delivery.scope, binding.association);
      return this.markStale(binding, reason);
    });
    if (changed) this.warn(STALE_NOTICE);
  }

  call(binding: Binding, event: ToolCallEvent) {
    const { toolName, toolCallId: id, parentToolCallId, input } = event;
    if (WRITERS.has(toolName)) {
      if (toolName === "bash" && parentToolCallId && parentToolCallId === this.pending?.id) return;
      this.writers.add(id);
      this.invalidate(toolName, binding);
    }
    if (toolName !== TOOL || parentToolCallId !== undefined) return;
    const previous = this.previous;
    this.pending = undefined;
    const follow = previous && input.followUp === previous.id && previous.association === binding.association &&
      input.plan === undefined ? previous : undefined;
    // Native lookup rejects unknown follow-up IDs before replacing the active plan.
    if (input.plan !== undefined || follow) this.previous = undefined;
    const plan = input.followUp === undefined ? planFor(input.plan, this.cwd) : follow?.plan;
    if (!plan || !text(input.risk) || !text(id) || !sameProject(plan, binding)) {
      this.warn("Use a new verify_review plan in this project. Unmatched review.");
      return;
    }
    const { scope, db } = this.delivery;
    const inserted = db.prepare("INSERT INTO reviews(scope,association,id) VALUES(?,?,?) ON CONFLICT DO NOTHING").run(scope, binding.association, id);
    if (!inserted.changes) return;
    this.pending = { id, binding, plan, input: structuredClone(input), previous: follow,
      interrupted: this.writers.size || this.writing?.() ? "writer activity" : undefined };
  }

  // Only tool_result carries the arguments after later tool_call handlers have run.
  result(binding: Binding, event: ToolResultEvent, pendingInput?: boolean) {
    const call = this.pending;
    if (!call || event.toolName !== TOOL || event.parentToolCallId !== undefined || event.toolCallId !== call.id) return;
    call.matched = call.matched === undefined && isDeepStrictEqual(binding, call.binding) && isDeepStrictEqual(event.input, call.input);
    call.steered = call.matched && pendingInput && event.isError && isDeepStrictEqual(event.details, {});
  }

  end(binding: Binding, event: ToolExecutionEndEvent) {
    if (WRITERS.has(event.toolName)) this.writers.delete(event.toolCallId);
    const call = this.pending;
    if (!call || event.toolName !== TOOL || event.parentToolCallId !== undefined || event.toolCallId !== call.id) return;
    this.pending = undefined;
    if (!isDeepStrictEqual(binding, call.binding)) return;
    if (call.steered && call.previous && event.isError && object(event.result) &&
        isDeepStrictEqual(event.result.details, {}) && sameProject(call.plan, binding)) {
      // The native primary may have advanced before its final pending-input check.
      this.previous = call.previous.primary === "initial" ? { ...call.previous, primary: "either" } : call.previous;
      return;
    }
    const result = call.matched && receipt(call, event);
    if (!result || !sameProject(call.plan, binding)) {
      this.invalidate("unverified result");
      this.warn("Check verify_review in Pi. No matching receipt.");
      return;
    }
    const { revision, outcome, contract, followUp } = result;
    if (this.writing?.()) call.interrupted = "writer activity";
    const replaced = this.delivery.transaction(() => {
      const changed = this.markStale(call.binding, "different revision", revision);
      const row = this.delivery.db.prepare(
        "UPDATE reviews SET revision=?, outcome=?, stale=max(stale,?) WHERE scope=? AND association=? AND id=? AND outcome IS NULL RETURNING stale")
        .get(revision, outcome, Number(!!call.interrupted), this.delivery.scope, call.binding.association, call.id);
      if (!row) throw new Error("Missing pending verify_review call");
      if (row.stale) call.interrupted ??= "interrupted observation";
      this.delivery.enqueue(call.binding, evidence(call, result));
      if (call.interrupted) this.delivery.enqueue(call.binding, marker(call.id, revision, call.interrupted));
      return changed;
    });
    this.binding = call.binding;
    if (followUp) {
      const prior = call.previous?.primary ?? "initial";
      // A blocked first verdict can precede the coordinator recording primary history.
      const primary = !result.reviews.length ? prior :
        outcome === "blocked" && result.reviews.length === 1 && result.reviews[0].role === "initial" ? "either" : "return";
      this.previous = { id: followUp, association: binding.association, contract, plan: call.plan, primary };
    }
    if (call.interrupted || replaced) this.warn(STALE_NOTICE);
  }
}
