import type {
  AgentBeforeSettleEvent,
  BoundaryResult,
  ExtensionAPI,
  ExtensionContext,
  ToolResultEvent,
  TurnEndEvent,
} from "@earendil-works/pi-coding-agent";
import { setTimeout as delay } from "node:timers/promises";
import { READ_RETRY_MS, transient, type Clients } from "ori-api";
import { Journal, key, notice, type Delivery } from "./journal.js";
import { answer, creation, verify } from "./watches.js";

const BATCH = 5;
const RECEIPT_MS = 1000;
const COMPACTION_MS = 50;
type Boundary = AgentBeforeSettleEvent | TurnEndEvent;
type WakeAPI = ExtensionAPI & {
  enqueueMessage?(message: ReturnType<typeof notice>, options: { triggerTurn: true; deliverAs: "steer" }): void;
};

export class Wake {
  private readonly journal: Journal;
  private queue = Promise.resolve();
  private pending = false;
  private idleScheduled = false;
  private checks = new AbortController();
  private readonly authorized = new Set<string>();
  private readonly warned = new Set<string>();
  private failed = false;
  private running = false;
  private receiptCheck?: NodeJS.Timeout;
  private compactionCheck?: NodeJS.Timeout;
  private readRetry?: NodeJS.Timeout;
  private failures = 0;

  constructor(
    private readonly pi: WakeAPI,
    private readonly ctx: ExtensionContext,
    private readonly connect: (signal: AbortSignal) => Clients,
    private readonly signal: AbortSignal,
    private readonly online: () => boolean,
  ) {
    this.journal = new Journal(ctx.sessionManager.getSessionId(), pi);
    this.checkReceipt();
    signal.addEventListener(
      "abort",
      () => {
        this.cancel();
        clearTimeout(this.receiptCheck);
      },
      { once: true },
    );
  }

  private receipts() {
    this.journal.read(this.ctx.sessionManager.getEntries());
  }

  private checkReceipt() {
    if (!this.current) return;
    clearTimeout(this.receiptCheck);
    this.receiptCheck = undefined;
    this.receipts();
    const unresolved = this.journal.uncertain;
    if (unresolved.some(id => !this.warned.has(id))) {
      for (const id of unresolved) this.warned.add(id);
      this.ctx.ui.notify("Unconfirmed Ori wake. Use /ori wake retry to review possible duplicate delivery.", "warning");
    }
  }

  private get current() {
    return !this.signal.aborted && this.ctx.sessionManager.getSessionId() === this.journal.session;
  }
  get active() {
    return this.current && this.journal.enabled && this.journal.watches.size > 0;
  }
  private get canCheckAnswers() {
    return this.active && this.online();
  }
  get enabled() {
    return this.journal.enabled;
  }

  async observe(event: ToolResultEvent) {
    const { origin, directory } = creation(this.journal.session, event);
    const signal = this.readSignal(this.ctx.signal);
    const client = this.connect(signal);
    for (let attempt = 0; ; attempt++) {
      signal.throwIfAborted();
      try {
        await verify(client, origin, directory);
        break;
      } catch (error) {
        if (!transient(error) || attempt >= READ_RETRY_MS.length) throw error;
        await delay(READ_RETRY_MS[attempt], undefined, { signal });
      }
    }
    if (this.current && !signal.aborted) this.journal.watch(origin);
  }

  toggle(enabled: boolean) {
    this.journal.toggle(enabled);
    this.cancel();
  }

  private readSignal(run: AbortSignal | undefined) {
    return run ? AbortSignal.any([this.signal, run]) : this.signal;
  }

  started() {
    this.running = true;
  }

  // Pi reports idle while earlier agent_settled handlers are still awaiting.
  private get idle() {
    return !this.running && this.ctx.isIdle();
  }

  settled(aborted: boolean) {
    this.running = false;
    if (!this.current) return;
    if (aborted || this.failed) this.interrupted();
    else if (this.pending) this.changed();
    this.failed = false;
    if (this.receiptCheck) this.checkReceipt();
  }

  interrupted() {
    this.cancel();
    if (this.active) this.journal.suppress();
  }

  compacted() {
    // Pi clears the manual compaction flag only after the last extension hook returns.
    if (!this.active) return;
    clearTimeout(this.compactionCheck);
    this.compactionCheck = setTimeout(() => {
      if (this.ctx.isIdle()) this.changed();
      else this.compacted();
    }, COMPACTION_MS);
  }

  invalidate() {
    this.checks.abort();
    this.checks = new AbortController();
  }

  private cancel() {
    this.invalidate();
    clearTimeout(this.compactionCheck);
    this.resetReadRetry();
    this.pending = false;
    this.authorized.clear();
  }

  private resetReadRetry() {
    clearTimeout(this.readRetry);
    this.readRetry = undefined;
    this.failures = 0;
  }

  private retryRead() {
    if (this.readRetry || this.failures >= READ_RETRY_MS.length) return;
    this.readRetry = setTimeout(() => {
      this.readRetry = undefined;
      this.changed();
    }, READ_RETRY_MS[this.failures++]);
  }

  changed() {
    if (!this.canCheckAnswers) return;
    this.invalidate();
    this.pending = true;
    if (!this.idle || this.idleScheduled) return;
    this.idleScheduled = true;
    void this.serialize(undefined).finally(() => {
      this.idleScheduled = false;
      if (this.pending && this.active && this.idle) this.changed();
    });
  }

  get uncertain() {
    this.receipts();
    return this.journal.uncertain;
  }

  retryUncertain(confirmed: readonly string[]) {
    if (!this.active) return;
    const unresolved = new Set(this.uncertain);
    for (const id of confirmed) if (unresolved.has(id)) this.authorized.add(id);
    if (!this.authorized.size) return;
    this.resetReadRetry();
    this.changed();
  }

  async boundary(event: Boundary): Promise<BoundaryResult | undefined> {
    if (event.outcome !== "completed" || this.ctx.signal?.aborted) {
      this.failed = true;
      this.cancel();
      return;
    }
    if (!this.canCheckAnswers || (!this.pending && !this.idleScheduled)) return;
    // A sibling's custom continuation can forbid the decision read. Keep the check pending.
    if (event.continue && event.entries.some(entry => entry.type === "custom_message")) return;
    return this.serialize(event);
  }

  private serialize(event: Boundary | undefined) {
    const signal = AbortSignal.any([this.checks.signal, this.readSignal(event ? this.ctx.signal : undefined)]);
    const stale = () => signal.aborted || !this.canCheckAnswers;
    const work = this.queue
      .then(async () => {
        if (stale() || !this.pending) return;
        const client = this.connect(signal);
        this.pending = false;
        let retryRead = false;
        const batch: Delivery[] = [];
        const watches = [...this.journal.watches.values()];
        for (let offset = 0; offset < watches.length; offset += BATCH) {
          const results = await Promise.allSettled(
            watches.slice(offset, offset + BATCH).map(watch => answer(client, watch, signal)),
          );
          if (stale()) return;
          for (const result of results) {
            if (result.status === "rejected") {
              retryRead ||= transient(result.reason);
              if (!this.failures) this.ctx.ui.notify("Ori watch unavailable: " + String(result.reason), "warning");
            } else if (result.value) {
              const { delivery, recordedAt } = result.value;
              const after = this.journal.suppressedThrough;
              if (
                this.authorized.has(key(delivery)) ||
                after === undefined ||
                (recordedAt && Date.parse(recordedAt) > after)
              ) {
                batch.push(delivery);
              }
            }
          }
        }
        if (stale()) return;
        if (retryRead) this.retryRead();
        else this.resetReadRetry();
        if (!event && !this.idle) {
          this.pending = true;
          return;
        }
        this.receipts();
        const staged = this.journal.staged(event ? event.entries : []);
        const fresh = batch.filter(item => {
          const id = key(item);
          return (
            !staged.has(id) &&
            !this.journal.delivered.has(id) &&
            (!this.journal.attempts.has(id) || this.authorized.has(id))
          );
        });
        if (!this.readRetry) {
          const remaining = new Set(fresh.map(key));
          for (const id of this.authorized) if (!remaining.has(id)) this.authorized.delete(id);
        }
        if (!fresh.length) return;
        const selected = fresh.slice(0, BATCH);
        this.journal.reserve(selected);
        for (const item of selected) {
          this.authorized.delete(key(item));
          this.warned.delete(key(item));
        }
        this.receiptCheck ??= setTimeout(() => this.checkReceipt(), RECEIPT_MS);
        this.pending ||= fresh.length > BATCH;
        const message = notice(selected);
        if (event) return { entries: [...event.entries, message], continue: true };
        if (typeof this.pi.enqueueMessage === "function") this.pi.enqueueMessage(message, { triggerTurn: true, deliverAs: "steer" });
        else this.pi.sendMessage(message, { triggerTurn: true });
      })
      .catch(error => {
        if (this.current) this.ctx.ui.notify("Ori wake check failed: " + String(error), "error");
        return undefined;
      });
    this.queue = work.then(() => {});
    return work;
  }
}
