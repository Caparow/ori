import type { ExtensionAPI } from "@earendil-works/pi-coding-agent";

const CHANNEL = "ori-pony-inbox:skipped:v1";

export function sanitize(message: string) {
  return message.replace(/[\p{Cc}\p{Cf}\u2028\u2029]/gu, " ");
}

interface Snapshot {
  paths: readonly string[];
  stale: boolean;
}

export class SkippedProjects {
  private snapshot?: Snapshot;
  private readonly listeners = new Set<{ root: string; changed(): void }>();
  private denied = new Set<string>();
  private root?: string;

  get watched() {
    return !!this.snapshot && [...this.listeners].some(listener => listener.root === this.root);
  }

  get paths() {
    return this.denied.values();
  }

  private publish(snapshot: Snapshot | undefined) {
    this.snapshot = snapshot;
    for (const listener of this.listeners) {
      if (listener.root !== this.root) continue;
      try { listener.changed(); } catch { this.listeners.delete(listener); }
    }
  }

  clear() {
    this.denied.clear();
    if (this.snapshot) this.publish(undefined);
    this.root = undefined;
  }

  stale() {
    if (this.snapshot && !this.snapshot.stale) this.publish({ ...this.snapshot, stale: true });
  }

  synced(root: string, denied: readonly string[]) {
    if (this.root !== root) this.clear();
    this.root = root;
    const added = denied.filter(path => !this.denied.has(path));
    if (added.length || this.denied.size !== denied.length || this.snapshot?.stale) {
      this.denied = new Set(denied);
      this.publish(denied.length ? { paths: Object.freeze(denied.map(sanitize)), stale: false } : undefined);
    }
    return added;
  }

  source(root: string, current: () => boolean, refresh: () => void) {
    return {
      read: () => current() && root === this.root && this.snapshot ? { ...this.snapshot } : undefined,
      subscribe: (changed: () => void) => {
        const listener = { root, changed };
        if (current()) this.listeners.add(listener);
        return () => { this.listeners.delete(listener); };
      },
      refresh: () => { if (current()) refresh(); },
    };
  }

  listen(events: ExtensionAPI["events"], cwd: string, sessionId: string, current: () => boolean, refresh: (root: string) => void) {
    const unsubscribe = events.on(CHANNEL, request => {
      if (request && typeof request === "object" && "cwd" in request && request.cwd === cwd &&
          "sessionId" in request && request.sessionId === sessionId && "root" in request && typeof request.root === "string" &&
          "accept" in request && typeof request.accept === "function" && current()) {
        const { root } = request;
        request.accept(this.source(root, current, () => refresh(root)));
      }
    });
    return () => {
      unsubscribe();
      this.clear();
      this.listeners.clear();
    };
  }
}
