import { StatusService } from "../contract/index.js";
import { setTimeout as delay } from "node:timers/promises";
import type { Daemon } from "./client.js";

const RETRY_MS = [1000, 2000, 5000, 10000];
const INACTIVITY_MS = 45_000; // Ori sends a keepalive every 15 seconds.
const REFRESH_MS = 50;
const REMOVED_GENERATION = 0;

interface Stamp {
  project: string;
  generation?: number;
  error?: unknown;
}

async function* messages(body: ReadableStream<Uint8Array>) {
  const decoder = new TextDecoder("utf-8", { fatal: true });
  let pending = "";
  let event = "";
  let data = "";
  for await (const part of body) {
    pending += decoder.decode(part, { stream: true });
    const lines = pending.split(/\r?\n/);
    pending = lines.pop()!;
    for (const line of lines) {
      if (line.startsWith("event:")) event = line.slice(6).trim();
      if (line.startsWith("data:")) data += line.slice(5) + "\n";
      if (line === "" && event) {
        yield { event, data };
        data = event = "";
      }
    }
    yield undefined; // Keepalives and partial frames count as activity after the snapshot.
  }
  throw new Error("Ori event stream closed");
}

export interface Observer {
  online(connected: boolean, error?: string): void;
  invalidate(): void;
  changed(): void;
}

export class Changes {
  private running?: AbortController;
  private refresh?: NodeJS.Timeout;
  private connected = false;
  private readonly known = new Map<string, number | undefined>();

  constructor(
    private readonly daemon: Daemon,
    private readonly observer: Observer,
  ) {}

  get online(): boolean {
    return this.connected;
  }

  get projects(): readonly string[] {
    return this.connected ? [...this.known.keys()] : [];
  }

  setActive(active: boolean): void {
    if (!active) {
      this.running?.abort();
      this.running = undefined;
      this.connected = false;
      clearTimeout(this.refresh);
      this.refresh = undefined;
    } else if (!this.running) {
      this.running = new AbortController();
      void this.follow(this.running.signal);
    }
  }

  private schedule() {
    this.observer.invalidate();
    this.refresh ??= setTimeout(() => {
      this.refresh = undefined;
      if (this.connected) this.observer.changed();
    }, REFRESH_MS);
  }

  private async follow(signal: AbortSignal) {
    let failures = 0;
    while (!signal.aborted) {
      const connection = new AbortController();
      const timeout = setTimeout(() => connection.abort(), INACTIVITY_MS);
      try {
        const active = AbortSignal.any([signal, connection.signal]);
        const { events } = await this.daemon.client(active).status.streamsJson(new StatusService.methods.streams.In());
        const body = await this.daemon.events(events, active);
        const known = this.known;
        for await (const message of messages(body)) {
          active.throwIfAborted();
          if (this.connected || message) timeout.refresh();
          if (!message) continue;
          const { event, data } = message;
          if (event !== "snapshot" && (event !== "change" || !this.connected)) {
            throw new Error("Unexpected Ori event: " + event);
          }
          const stamps: Stamp[] = event === "snapshot" ? JSON.parse(data).projects : [JSON.parse(data)];
          if (!Array.isArray(stamps)) throw new Error("Invalid Ori snapshot");
          if (event === "snapshot") known.clear();
          let refresh = event === "snapshot";
          for (const { project, generation, error } of stamps) {
            if (typeof project !== "string" || (!error && !Number.isSafeInteger(generation))) {
              throw new Error("Invalid Ori project generation");
            }
            refresh ||= !known.has(project) || known.get(project) !== generation;
            if (generation === REMOVED_GENERATION) known.delete(project);
            else known.set(project, generation);
          }
          if (!this.connected) {
            failures = 0;
            this.connected = true;
            this.observer.online(true);
          } else if (refresh) this.schedule();
        }
      } catch (error) {
        if (signal.aborted) return;
        const failure = !connection.signal.aborted ? String(error) :
          this.connected ? undefined : "Timed out waiting for the Ori snapshot. Check that the daemon is running.";
        this.connected = false;
        this.observer.online(false, failure);
      } finally {
        connection.abort();
        clearTimeout(timeout);
      }
      try {
        await delay(RETRY_MS[Math.min(failures++, RETRY_MS.length - 1)], undefined, { signal });
      } catch (error) {
        if (!signal.aborted) throw error;
      }
    }
  }
}
