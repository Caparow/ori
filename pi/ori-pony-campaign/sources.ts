import type { ExtensionAPI, ToolCallEvent } from "@earendil-works/pi-coding-agent";
import type { Binding, Delivery } from "./delivery.js";
import { Goals, goalSnapshot, type GoalFeed } from "./goals.js";
import { Runs, type RunActivity, type RunFeed } from "./runs.js";
import { PassError } from "./passes.js";

export { GoalConflict } from "./goals.js";

interface Observable {
  subscribe(wake: () => void): () => void;
}

function channel<T extends Observable>(pi: ExtensionAPI, name: string, rootSessionId: string, wake: () => void) {
  let active: T | undefined;
  let unsubscribe: (() => void) | undefined;
  function disconnect() {
    active = undefined;
    unsubscribe?.();
    unsubscribe = undefined;
  }
  const remove = pi.events.on(name + ":ready", data => {
    if (data && typeof data === "object" && "rootSessionId" in data && data.rootSessionId === rootSessionId) {
      disconnect();
      wake();
    }
  });
  function probe() {
    const replies: T[] = [];
    pi.events.emit(name, { rootSessionId, respond: (feed: T) => replies.push(feed) });
    if (replies.length === 1) return replies[0];
  }
  return {
    probe,
    connect() {
      if (!active) {
        const feed = probe();
        if (!feed) return;
        unsubscribe = feed.subscribe(() => { if (active === feed) wake(); });
        active = feed;
      }
      return active;
    },
    disconnect,
    close() { remove(); disconnect(); },
  };
}

export class Sources {
  private readonly runs: Runs;
  private readonly goals: Goals;
  private readonly runSource;
  private readonly goalSource;
  private readonly delivery: Delivery;
  private readonly wake: () => void;
  private readonly warn: (message: string) => void;
  private readonly writer: () => void;
  private runStatus = "Runs off";
  private goalStatus = "Goal off";

  constructor(pi: ExtensionAPI, delivery: Delivery, wake: () => void, warn: (message: string) => void,
      writer: () => void, private readonly current: () => Binding | undefined) {
    this.delivery = delivery;
    this.wake = wake;
    this.warn = warn;
    this.writer = writer;
    this.runs = new Runs(delivery);
    this.goals = new Goals(delivery);
    this.runSource = channel<RunFeed>(pi, "ponygirls-subagents:runs-v1", delivery.session, wake);
    this.goalSource = channel<GoalFeed>(pi, "ponygirls-codex-goals:state-v1", delivery.session, () => {
      const binding = current();
      if (binding) this.refreshGoal(binding);
      wake();
    });
  }

  private snapshot() {
    try {
      const feed = this.goalSource.connect();
      if (feed) return goalSnapshot(feed, this.delivery.session);
    } catch {
      this.goalSource.disconnect();
    }
  }

  private captureGoal(binding: Binding, select: boolean) {
    const state = this.snapshot();
    if (this.goals.capture(binding, state, select)) {
      if (this.goalStatus !== "Goal unlinked") this.warn("Use /ori-campaign TASK to link the current goal.");
      this.goalStatus = "Goal unlinked";
    } else if (state) this.goalStatus = state.kind === "committed" ? "Goal " + state.status + " " + state.goalId : "Goal cleared";
    else {
      if (!["Goal unavailable", "Goal off"].includes(this.goalStatus)) this.warn("Check /ori-campaign. Goal unavailable.");
      this.goalStatus = "Goal unavailable";
    }
  }

  private page(activity?: RunActivity) {
    const feed = this.runSource.connect();
    if (!feed) {
      if (!["Runs unavailable", "Runs off"].includes(this.runStatus)) this.warn("Check /ori-campaign. Runs unavailable.");
      this.runStatus = "Runs unavailable";
      return;
    }
    if (this.current()?.passes) this.watermark();
    const result = this.runs.page(feed, activity);
    this.runStatus = result.eof ? "Runs available" : "Runs pending";
    return result;
  }

  get passes() { return this.runs.passes; }

  // Probe again: cached access alone cannot establish a unique, live source.
  watermark() {
    const end = this.runSource.probe()?.watermark();
    if (end === undefined || !Number.isSafeInteger(end) || end < 0 || this.runSource.connect()?.watermark() !== end)
      throw new PassError("Check the native run feed in /ori-campaign");
    return end;
  }

  runFeed() {
    try {
      this.watermark();
      return this.runSource.connect();
    } catch {
      this.runSource.disconnect();
    }
  }

  synchronize(binding: Binding) {
    const end = this.watermark();
    do {
      const activity = { writing: false };
      try {
        this.delivery.transaction(() => {
          if (this.current() !== binding || this.watermark() !== end || !this.page(activity))
            throw new PassError("Run coverage changed");
        });
      } finally {
        if (activity.writing) this.writer();
      }
    } while (!this.runs.caughtUp(end));
    return end;
  }

  verify(end: number) {
    if (this.watermark() !== end || !this.runs.caughtUp(end)) throw new PassError("Run coverage changed");
  }

  // The host commits selection, goal association and initial journal cutoff together.
  select(binding: Binding) {
    if (binding.passes) this.watermark();
    this.captureGoal(binding, true);
    this.page();
  }

  restore(binding: Binding) {
    this.captureGoal(binding, false);
    this.page();
  }

  admit(binding: Binding, event: ToolCallEvent, after: number) {
    this.runs.call(binding, event, after);
  }

  call(binding: Binding, event: ToolCallEvent) {
    if (event.toolName !== "spawn_agent" && !(event.toolName === "send_message" && event.input.mode === "task")) return;
    const feed = this.runSource.connect();
    if (feed) this.delivery.transaction(() => this.runs.call(binding, event, feed.watermark()));
  }

  unbound() {
    this.goals.unbound();
  }

  writing() {
    try {
      return this.runSource.connect()?.writing() ?? false;
    } catch {
      this.runSource.disconnect();
      if (this.runStatus !== "Runs unavailable") this.warn("Check /ori-campaign. Writer activity unknown.");
      this.runStatus = "Runs unavailable";
      return true;
    }
  }

  private refreshGoal(binding: Binding) {
    try {
      this.delivery.transaction(() => this.captureGoal(binding, false));
    } catch {
      if (this.goalStatus !== "Goal pending") this.warn("Check /ori-campaign. Goal evidence pending.");
      this.goalStatus = "Goal pending";
    }
  }

  refresh(binding: Binding) {
    this.refreshGoal(binding);
    // A page rollback must not undo observation of a shared writer.
    const activity = { writing: false };
    let result;
    try {
      result = this.delivery.transaction(() => this.page(activity));
    } catch {
      if (this.runStatus !== "Runs interrupted") this.warn("Check /ori-campaign. Run evidence pending.");
      this.runStatus = "Runs interrupted";
    }
    if (activity.writing) this.writer();
    if (result && !result.eof) this.wake();
  }

  status(linked: boolean) {
    const parts = linked ? [this.runStatus, this.goalStatus] : [];
    if (this.runs.interrupted()) parts.push("Run coverage interrupted");
    return parts.join(" · ");
  }

  off() {
    const before = this.runs.interrupted();
    let caughtUp = false;
    const { db } = this.delivery;
    db.exec("SAVEPOINT final_page");
    try {
      caughtUp = this.page()?.eof === true;
    } catch {
      db.exec("ROLLBACK TO final_page");
    }
    db.exec("RELEASE final_page");
    this.runs.off(caughtUp);
    this.goals.off();
    this.pause();
    if (!before && this.runs.interrupted()) this.warn("Inspect runs in Pi. Run coverage interrupted.");
  }

  pause() {
    this.runSource.disconnect();
    this.goalSource.disconnect();
    this.runStatus = "Runs off";
    this.goalStatus = "Goal off";
  }

  close() {
    this.runSource.close();
    this.goalSource.close();
  }
}
