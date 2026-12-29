import { createHash } from "node:crypto";
import { sameTarget, type Binding, type Delivery } from "./delivery.js";

interface Goal {
  kind: "committed";
  sessionId: string;
  revision: number;
  goalId: string;
  objective: string;
  status: "active" | "paused" | "blocked" | "usage_limited" | "budget_limited" | "complete";
}

type Cleared = { kind: "cleared"; sessionId: string; revision: number };

export interface GoalFeed {
  read(): Goal | Cleared | { kind: "unavailable"; sessionId: string };
  subscribe(wake: () => void): () => void;
}

export class GoalConflict extends Error {
  constructor() {
    super("Use /ori-campaign off before moving a linked goal.");
  }
}

export function goalSnapshot(feed: GoalFeed, session: string) {
  const state = feed.read();
  if (state.sessionId !== session) throw new Error("Wrong goal session");
  if (state.kind === "unavailable") return;
  if (!Number.isSafeInteger(state.revision) || state.revision < 0) throw new Error("Invalid goal revision");
  if (state.kind === "committed" && state.goalId && state.objective && state.status) return state;
  if (state.kind === "cleared") return state;
  throw new Error("Invalid goal snapshot");
}

export class Goals {
  private readonly delivery: Delivery;

  constructor(delivery: Delivery) {
    this.delivery = delivery;
    delivery.db.exec(`
      CREATE TABLE IF NOT EXISTS campaign_goals (
        scope TEXT PRIMARY KEY, revision INTEGER, goal TEXT, fingerprint TEXT, binding TEXT, unbound INTEGER NOT NULL
      ) STRICT;
      CREATE TABLE IF NOT EXISTS campaign_goal_evidence (
        scope TEXT NOT NULL, project TEXT NOT NULL, task TEXT NOT NULL, creation TEXT NOT NULL,
        goal TEXT NOT NULL, fingerprint TEXT NOT NULL, PRIMARY KEY(scope, project, task, creation)
      ) STRICT;
    `);
  }

  unbound() {
    this.delivery.db.prepare(`INSERT INTO campaign_goals (scope, unbound) VALUES (?, 1)
      ON CONFLICT(scope) DO UPDATE SET unbound=1 WHERE unbound=0`).run(this.delivery.scope);
  }

  capture(binding: Binding, state: Goal | Cleared | undefined, select: boolean) {
    const { db, scope, session } = this.delivery;
    const old = db.prepare("SELECT * FROM campaign_goals WHERE scope=?").get(scope);
    const prior: Binding | undefined = old?.binding ? JSON.parse(String(old.binding)) : undefined;
    const goal = state?.kind === "committed" ? state : undefined;
    if (prior && (!state || goal?.goalId === old?.goal) &&
        (!sameTarget(prior, binding) || (!select && prior.association !== binding.association))) {
      throw new GoalConflict();
    }
    if (!state) {
      if (select && old) db.prepare("UPDATE campaign_goals SET binding=?, unbound=0 WHERE scope=?")
        .run(prior ? JSON.stringify(binding) : null, scope);
      return;
    }
    const fingerprint = goal ? createHash("sha256").update(JSON.stringify([goal.objective, goal.status])).digest("hex") : null;
    const changed = old?.goal !== (goal?.goalId ?? null) || old?.fingerprint !== fingerprint;
    if (old && old.revision !== null && (state.revision < Number(old.revision) || (state.revision === old.revision && changed))) {
      throw new Error("Inconsistent goal revision");
    }
    if (prior && old?.goal !== goal?.goalId) {
      const action = goal ? "replaced" : "cleared";
      const evidence = `Pi goal ${old?.goal} ${action} r${state.revision}`;
      this.delivery.enqueue(prior, {
        key: "goal:end:" + state.revision, goal: true, evidence, text: evidence + " · session " + session,
      });
    }
    // Keep an unseen goal without a binding across refreshes until explicitly linked or replaced.
    const held = !!goal && !select && (goal.goalId === old?.goal ? !prior : old?.unbound === 1);
    if (goal && !held && (changed || !prior)) {
      // Off ends the live link. Keep the last state queued for each destination, even before confirmation.
      const recorded = db.prepare(`INSERT INTO campaign_goal_evidence VALUES (?, ?, ?, ?, ?, ?)
        ON CONFLICT(scope, project, task, creation) DO UPDATE SET goal=excluded.goal, fingerprint=excluded.fingerprint
        WHERE goal<>excluded.goal OR fingerprint<>excluded.fingerprint`)
        .run(scope, binding.project, binding.task, binding.creation, goal.goalId, fingerprint);
      if (recorded.changes) {
        const evidence = `Pi goal ${goal.goalId} ${goal.status} r${goal.revision}`;
        this.delivery.enqueue(binding, {
          key: "goal:" + goal.revision, goal: true, evidence,
          text: `${evidence} · session ${session}\n${JSON.stringify(goal.objective)}`,
        });
      }
    }
    if (changed || old?.unbound || old?.revision !== state.revision || (goal && !held && prior?.association !== binding.association)) {
      db.prepare("INSERT OR REPLACE INTO campaign_goals VALUES (?, ?, ?, ?, ?, 0)")
        .run(scope, state.revision, goal?.goalId ?? null, fingerprint, goal && !held ? JSON.stringify(binding) : null);
    }
    return held;
  }

  off() {
    this.delivery.db.prepare("DELETE FROM campaign_goals WHERE scope=?").run(this.delivery.scope);
  }
}
