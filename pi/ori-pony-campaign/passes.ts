import type { Flow } from "ori-api";
import { sameTarget, type Binding, type Delivery } from "./delivery.js";
import { label } from "./selection.js";

export interface Round extends Binding {
  key: string;
  owner: string;
  phase: "reserving" | "open" | "finishing" | "finished" | "refused" | "conflict" | "unmatched" | "incompatible" | "retry_refused";
  request: string | null;
  revision: string;
  round: string | null;
  sealed: number;
  gap: number;
}

export class PassError extends Error {}

export function mode(target: Binding, flow?: Flow) {
  if (!target.passes) return "Passes off · evidence only";
  const budget = flow?.budget;
  return "Passes on" + (budget ? ` · ${budget.used}/${budget.cap ?? "∞"}r · ${flow.openPasses.length} open` : "");
}

export function runningBudget(flow: Flow) {
  if (flow.state === "running" && flow.budget?.adopted !== undefined && flow.budgetRevision) return flow.budget;
}

export function retryable(row: Round, flow: Flow | undefined) {
  return !!row.flowStartEvent && row.phase !== "incompatible" && row.phase !== "retry_refused" && !row.gap && (!flow ||
    (row.flowStartEvent === flow.flowStartEvent && !!runningBudget(flow) && (!row.request || String(flow.revision) === row.revision)));
}

export class Passes {
  constructor(private readonly delivery: Delivery) {
    delivery.db.exec(`
      CREATE TABLE IF NOT EXISTS campaign_passes (
        scope TEXT NOT NULL, key TEXT PRIMARY KEY, owner TEXT NOT NULL, association TEXT NOT NULL,
        project TEXT NOT NULL, task TEXT NOT NULL, creation TEXT NOT NULL, revision TEXT NOT NULL,
        phase TEXT NOT NULL, request TEXT, round TEXT, sealed INTEGER NOT NULL DEFAULT 0, gap INTEGER NOT NULL DEFAULT 0
      ) STRICT;
      CREATE INDEX IF NOT EXISTS campaign_pass_pending ON campaign_passes(scope,phase);
      CREATE TABLE IF NOT EXISTS campaign_pass_pins (
        key TEXT PRIMARY KEY, flowStartEvent TEXT NOT NULL
      ) STRICT;
      CREATE TABLE IF NOT EXISTS campaign_pass_calls (
        scope TEXT NOT NULL, request TEXT NOT NULL, key TEXT NOT NULL, operation TEXT, afterSeq INTEGER,
        admitted INTEGER NOT NULL DEFAULT 0, PRIMARY KEY(scope,request)
      ) STRICT;
      CREATE INDEX IF NOT EXISTS campaign_calls_by_pass ON campaign_pass_calls(key);
      CREATE TABLE IF NOT EXISTS campaign_pass_runs (
        scope TEXT NOT NULL, run TEXT NOT NULL, key TEXT NOT NULL, request TEXT, accepted INTEGER NOT NULL,
        outcome TEXT, PRIMARY KEY(scope,run)
      ) STRICT;
      CREATE INDEX IF NOT EXISTS campaign_runs_by_pass ON campaign_pass_runs(key);
    `);
  }

  get(key: string) {
    const { db, scope } = this.delivery;
    return db.prepare(`SELECT * FROM campaign_passes LEFT JOIN campaign_pass_pins USING(key)
      WHERE scope=? AND key=?`).get(scope, key) as unknown as Round | undefined;
  }

  pending() {
    const { db, scope } = this.delivery;
    return db.prepare(`SELECT * FROM campaign_passes p LEFT JOIN campaign_pass_pins USING(key) WHERE scope=? AND
      (phase NOT IN ('finished','refused') OR gap=1) ORDER BY p.rowid`).all(scope) as unknown as Round[];
  }

  reserve(binding: Binding, key: string, owner: string, revision: bigint, request: string) {
    const { db, scope } = this.delivery;
    const { association, project, task, creation } = binding;
    const result = db.prepare(`INSERT INTO campaign_passes
      (scope,key,owner,association,project,task,creation,revision,phase,request)
      VALUES (?,?,?,?,?,?,?,?,'reserving',?) ON CONFLICT DO NOTHING`)
      .run(scope, key, owner, association, project, task, creation, String(revision), request);
    if (!result.changes) throw new PassError("Dispatch message already recorded");
    db.prepare("INSERT INTO campaign_pass_pins VALUES (?, ?)").run(key, binding.flowStartEvent ?? null);
  }

  claim(key: string, ids: Iterable<string>, request: string, operation: string, after: number) {
    const { db, scope } = this.delivery;
    const claim = db.prepare(`INSERT INTO campaign_pass_calls (scope,request,key) VALUES (?,?,?)
      ON CONFLICT(scope,request) DO UPDATE SET key=excluded.key WHERE key=excluded.key`);
    for (const id of ids) {
      if (!claim.run(scope, "tool:" + id, key).changes) throw new PassError("Tool ID already belongs to another pass");
    }
    if (db.prepare("SELECT 1 FROM campaign_intents WHERE scope=? AND request=?").get(scope, request) ||
        !db.prepare(`UPDATE campaign_pass_calls SET operation=?, afterSeq=?
          WHERE scope=? AND request=? AND key=? AND operation IS NULL`).run(operation, after, scope, request, key).changes)
      throw new PassError("Duplicate dispatch ID");
  }

  admit(key: string, request: string) {
    const { db, scope } = this.delivery;
    if (!db.prepare(`UPDATE campaign_pass_calls SET admitted=1 WHERE scope=? AND key=? AND request=? AND admitted=0`)
      .run(scope, key, request).changes) throw new PassError("Dispatch already recorded");
  }

  seal(key: string, owner: string) {
    this.delivery.db.prepare("UPDATE campaign_passes SET sealed=1 WHERE key=? AND owner=?").run(key, owner);
  }

  finish(key: string, revision: bigint, request: string) {
    return this.delivery.db.prepare(`UPDATE campaign_passes SET phase='finishing',revision=?,request=?
      WHERE key=? AND phase='open' AND gap=0 AND sealed=1`).run(String(revision), request, key).changes;
  }

  confirm(row: Round, phase: Round["phase"], round: bigint | undefined) {
    this.delivery.db.prepare(`UPDATE campaign_passes SET phase=?, round=coalesce(round,?), request=NULL
      WHERE key=? AND phase=? AND request=?`).run(phase, round === undefined ? null : String(round), row.key, row.phase, row.request);
  }

  hold(row: Round, phase: "incompatible" | "retry_refused") {
    this.delivery.db.prepare(`UPDATE campaign_passes SET phase=?
      WHERE key=? AND phase=? AND request=?`).run(phase, row.key, row.phase, row.request);
  }

  unmatched(key: string) {
    this.delivery.db.prepare("UPDATE campaign_passes SET phase='unmatched' WHERE key=? AND phase='open'").run(key);
  }

  interrupt(key: string) {
    this.delivery.db.prepare("UPDATE campaign_passes SET gap=1 WHERE key=?").run(key);
  }

  interruptAll() {
    const { db, scope } = this.delivery;
    db.prepare(`UPDATE campaign_passes SET gap=1 WHERE scope=? AND phase IN ('open','finishing')`).run(scope);
  }

  forCall(request: string) {
    const { db, scope } = this.delivery;
    const call = db.prepare(`SELECT key FROM campaign_pass_calls WHERE scope=? AND request=? AND admitted=1`).get(scope, request);
    if (call) return String(call.key);
  }

  forRun(run: string) {
    const { db, scope } = this.delivery;
    const member = db.prepare("SELECT key FROM campaign_pass_runs WHERE scope=? AND run=?").get(scope, run);
    if (member) return String(member.key);
  }

  member(key: string, run: string, request: string | null, accepted: boolean) {
    const { db, scope } = this.delivery;
    const member = db.prepare(`INSERT INTO campaign_pass_runs(scope,run,key,request,accepted) VALUES(?,?,?,?,?)
      ON CONFLICT(scope,run) DO NOTHING`).run(scope, run, key, request, Number(accepted));
    if (member.changes) {
      db.prepare(`UPDATE campaign_passes SET gap=1 WHERE key=? AND phase<>'open'`).run(key);
    } else if (accepted) {
      db.prepare("UPDATE campaign_pass_runs SET accepted=1 WHERE scope=? AND run=? AND key=?").run(scope, run, key);
    }
  }

  terminal(run: string, outcome: string) {
    const { db, scope } = this.delivery;
    const key = this.forRun(run);
    if (!key) return;
    if (typeof outcome !== "string" || !/^[a-z_]+$/.test(outcome) ||
        !db.prepare(`UPDATE campaign_pass_runs SET outcome=? WHERE scope=? AND run=? AND outcome IS NULL`)
          .run(outcome, scope, run).changes) this.interrupt(key);
  }

  progress(row: Round) {
    const { db } = this.delivery;
    const calls = db.prepare("SELECT count(*) AS n FROM campaign_pass_calls WHERE key=? AND admitted=1").get(row.key)!;
    const runs = db.prepare(`SELECT count(*) AS total, count(DISTINCT request) AS origins,
      count(outcome) AS terminal, count(*) FILTER(WHERE accepted=0) AS unconfirmed
      FROM campaign_pass_runs WHERE key=?`).get(row.key)!;
    const assignments = Number(runs.total) + Number(calls.n) - Number(runs.origins);
    const terminal = Number(runs.terminal);
    const complete = row.sealed && !row.gap && !runs.unconfirmed && assignments > 0 && assignments === terminal;
    return { assignments, terminal, complete, missing: Number(calls.n) !== Number(runs.origins) || !!runs.unconfirmed };
  }

  outcome(key: string) {
    const counts = this.delivery.db.prepare(`SELECT outcome,count(*) AS n FROM campaign_pass_runs
      WHERE key=? GROUP BY outcome ORDER BY outcome`).all(key);
    return "Pi terminal outcomes: " + counts.map(({ outcome, n }) => `${n} ${outcome}`).join(", ");
  }

  status(binding: Binding | undefined, flow?: Flow, withheld?: ReadonlySet<string>) {
    const lines = binding ? [mode(binding, flow)] : [];
    for (const row of this.pending()) {
      const selected = !!binding?.passes && sameTarget(binding, row);
      const retired = binding?.project === row.project && binding.task === row.task && !sameTarget(binding, row);
      const current = selected && binding.association === row.association;
      const { assignments, terminal, missing, complete } = this.progress(row);
      const state = row.phase === "reserving" ? "Reservation unconfirmed" : row.phase === "finishing" ? "Finish unconfirmed" :
        row.phase === "conflict" ? "Finish refused" : row.phase === "unmatched" ? "Open pass changed" :
        row.phase === "retry_refused" ? (row.round ? "Finish unconfirmed" : "Reservation unconfirmed") :
        row.phase === "incompatible" ? "Guard rejected" : row.phase === "finished" ? "finished" : "open";
      const held = current ? "" : label(row.project, row.task) + " · held · ";
      lines.push(`${held}Pass ${row.round ?? "—"} · ${state}`, `${assignments} assignments · ${terminal} terminal · ${assignments - terminal} pending`);
      if (row.gap) lines.push("Coverage interrupted · check the run history");
      if (retired) lines.push("Task identity changed · do not retry · reconcile in Ori");
      else if (row.phase === "retry_refused") lines.push("Held · retry refused · reconcile the original submission in Ori");
      else if (row.phase === "incompatible" || !row.flowStartEvent || (selected && row.flowStartEvent !== binding.flowStartEvent))
        lines.push("Held · reconcile in Ori; new work needs a verified --passes link");
      else if (selected && flow && row.phase === "open" && !flow.openPasses.some(pass => pass.key === row.key))
        lines.push("Pass missing from the current flow · reconcile in Ori");
      else if (row.request || (complete && !current && row.phase === "open")) {
        if (withheld?.has(row.key) || !retryable(row, selected ? flow : undefined))
          lines.push("Held · flow or coverage changed · reconcile in Ori");
        else if (selected) lines.push("/ori-campaign retry · writes only, never work");
        else lines.push("Select the original task with --passes before retry", row.project);
      } else if (row.phase === "conflict" || row.phase === "unmatched" || row.gap || !row.sealed || missing || !assignments) {
        const why = row.gap ? "Coverage gap" : !row.sealed ? "Turn not sealed" : missing ? "Acceptance missing" : "Check the pass";
        lines.push(why + " · reconcile in Ori");
      } else if (!current) lines.push("Select the original task with --passes", row.project);
      else if (flow && flow.state !== "running") lines.push("Flow not running · check the open pass in Ori");
      lines.push(row.key);
    }
    return lines;
  }
}
