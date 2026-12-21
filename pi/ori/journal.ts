import type { ExtensionAPI, SessionBoundaryDraft, SessionEntry } from "@earendil-works/pi-coding-agent";
import { isAbsolute } from "node:path";

const WATCH = "ori-watch-v1";
const SWITCH = "ori-switch-v1";
const SUPPRESSED = "ori-suppressed-v1";
const ATTEMPT = "ori-attempt-v1";
const NOTICE = "ori-answer-v1";

export interface Watch {
  session: string;
  project: string;
  id: string;
  revision: number;
  agent: string;
}

export interface Delivery {
  session: string;
  project: string;
  id: string;
  eventId: string;
}

export function object(value: unknown): value is Record<string, unknown> {
  return typeof value === "object" && value !== null && !Array.isArray(value);
}

export function key(d: Delivery) {
  return JSON.stringify([d.session, d.project, d.id, d.eventId]);
}

function address(data: Record<string, unknown>) {
  return (
    typeof data.project === "string" && isAbsolute(data.project) && typeof data.id === "string" && data.id.length > 0
  );
}

function isWatch(data: Record<string, unknown>): data is Watch & Record<string, unknown> {
  return (
    address(data) &&
    typeof data.agent === "string" &&
    !!data.agent &&
    typeof data.revision === "number" &&
    Number.isSafeInteger(data.revision) &&
    data.revision > 0
  );
}

function deliveries(data: unknown, session: string): Delivery[] {
  if (
    !Array.isArray(data) ||
    data.length === 0 ||
    !data.every(
      d => object(d) && typeof d.session === "string" && address(d) && typeof d.eventId === "string" && !!d.eventId,
    )
  )
    throw new Error("Malformed Ori notice receipt");
  return data.filter(d => d.session === session);
}

export function notice(batch: Delivery[]): Extract<SessionBoundaryDraft, { type: "custom_message" }> {
  const items = batch.map(({ project, id }) => JSON.stringify({ project, id }));
  return {
    type: "custom_message",
    customType: NOTICE,
    display: true,
    details: batch,
    content: "Ori recorded owner answers. Read the current decisions before acting.\n" + items.join("\n"),
  };
}

export class Journal {
  readonly watches = new Map<string, Watch>();
  readonly attempts = new Set<string>();
  readonly delivered = new Set<string>();
  enabled = true;
  suppressedThrough?: number;

  constructor(
    readonly session: string,
    private readonly pi: ExtensionAPI,
  ) {}

  read(entries: readonly (SessionEntry | SessionBoundaryDraft)[]) {
    for (const entry of entries) {
      if (entry.type === "custom_message" && entry.customType === NOTICE) {
        for (const d of deliveries(entry.details, this.session)) this.delivered.add(key(d));
      }
      if (entry.type !== "custom") continue;
      if (entry.customType === ATTEMPT) {
        for (const d of deliveries(entry.data, this.session)) this.attempts.add(key(d));
      }
      if (entry.customType !== WATCH && entry.customType !== SWITCH && entry.customType !== SUPPRESSED) continue;
      const data = entry.data;
      if (!object(data) || data.session !== this.session) continue;
      if (entry.customType === WATCH) {
        if (!isWatch(data)) throw new Error("Malformed Ori decision watch");
        this.watches.set(JSON.stringify([data.project, data.id]), data);
      } else if (entry.customType === SUPPRESSED) {
        if (typeof data.through !== "number" || !Number.isSafeInteger(data.through))
          throw new Error("Malformed Ori wake cutoff");
        this.suppressedThrough = data.through;
      } else {
        if (typeof data.enabled !== "boolean") throw new Error("Malformed Ori wake setting");
        this.enabled = data.enabled;
        if (data.enabled) this.suppressedThrough = undefined;
      }
    }
  }

  staged(entries: readonly SessionBoundaryDraft[]) {
    const keys = new Set<string>();
    for (const entry of entries) {
      if (entry.type === "custom_message" && entry.customType === NOTICE) {
        for (const d of deliveries(entry.details, this.session)) keys.add(key(d));
      }
    }
    return keys;
  }

  watch(data: Watch) {
    const id = JSON.stringify([data.project, data.id]);
    if (this.watches.has(id)) return;
    this.pi.appendEntry(WATCH, data);
    this.watches.set(id, data);
  }

  toggle(enabled: boolean) {
    this.pi.appendEntry(SWITCH, { session: this.session, enabled });
    this.enabled = enabled;
    if (enabled) this.suppressedThrough = undefined;
  }

  suppress() {
    const through = Date.now();
    this.pi.appendEntry(SUPPRESSED, { session: this.session, through });
    this.suppressedThrough = through;
  }

  reserve(batch: Delivery[]) {
    this.pi.appendEntry(ATTEMPT, batch);
    for (const d of batch) this.attempts.add(key(d));
  }

  get uncertain() {
    return [...this.attempts].filter(k => !this.delivered.has(k));
  }
}
