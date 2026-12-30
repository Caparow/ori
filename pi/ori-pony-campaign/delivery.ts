import { createHash, randomUUID } from "node:crypto";
import { closeSync, constants, fchmodSync, fstatSync, lstatSync, mkdirSync, openSync } from "node:fs";
import { join } from "node:path";
import { DatabaseSync } from "node:sqlite";
import {
  Author, BaboonCodecContext, complete, FlowService, input, ProjectService, Refusal, TaskService,
  type Clients, type Daemon, type TaskDetail,
} from "ori-api";

export const ADAPTER = "ori-pony-campaign";
const DEFAULT_PORT = 7319;
const BATCH = 32;

export interface Destination {
  project: string;
  task: string;
  creation: string;
}

export interface Binding extends Destination {
  association: string;
  passes?: boolean;
  flowStartEvent?: string;
}

export class InvalidTask extends Error {}

export class UnverifiedFlow extends Error {}

export function requireStart(expected: string | undefined, observed: string | undefined) {
  if (typeof expected !== "string" || !expected.trim() || expected !== observed)
    throw new UnverifiedFlow("Flow start missing or changed · check Ori and link again with --passes");
  return expected;
}

export interface Evidence {
  key: string;
  text: string;
  lens?: string;
  revisionReviewed?: string;
  workingRevision?: string;
  evidence?: string;
  verdict?: "pass" | "changes_requested" | "fail" | "blocked";
  goal?: boolean;
}

export function sameTarget(a: Destination, b: Destination) {
  return a.project === b.project && a.task === b.task && a.creation === b.creation;
}

export function digest(...values: unknown[]) {
  return createHash("sha256").update(JSON.stringify(values)).digest("hex");
}

export async function resolveProject(client: Clients, cwd: string): Promise<string | undefined> {
  const { registered, root } = await client.projects.projectResolveJson(
    input(ProjectService.methods.projectresolve.In, { directory: cwd }));
  return registered ? root : undefined;
}

function destination(row: TaskDetail, project: string, task: string): Destination {
  if (row.project !== project || row.id !== task || row.type_ === "decision" || row.root.id !== task ||
      row.parent !== undefined || row.ancestors.length || row.ancestorsOmitted !== 0n || row.archived ||
      row.historical || row.ancestorHistorical || row.status === "closed" || !row.createdAt) {
    throw new InvalidTask("Select an active top-level task in /ori");
  }
  const creation = digest(project, task, row.origin, row.createdAt, row.author?.kind, row.author?.agent, row.author?.session);
  return { project, task, creation };
}

async function show(client: Clients, project: string, task: string) {
  try {
    const result = await client.tasks.taskShowJson(input(TaskService.methods.taskshow.In, { project, task }));
    return result.task;
  } catch (error) {
    if (error instanceof Refusal && error.failure.code === "not_found")
      throw new InvalidTask("Campaign task not found", { cause: error });
    throw error;
  }
}

export async function taskSnapshot(client: Clients, project: string, task: string) {
  const row = await show(client, project, task);
  return { target: destination(row, project, task), revision: row.revision, flowStartEvent: row.flowStartEvent };
}

export async function readTask(client: Clients, project: string, task: string): Promise<Destination> {
  return (await taskSnapshot(client, project, task)).target;
}

export async function taskRevision(client: Clients, target: Destination & Pick<Binding, "passes" | "flowStartEvent">) {
  const snapshot = await taskSnapshot(client, target.project, target.task);
  if (!sameTarget(target, snapshot.target)) throw new InvalidTask("Campaign task identity changed");
  if (target.passes) requireStart(target.flowStartEvent, snapshot.flowStartEvent);
  return snapshot.revision;
}

async function flowReference(client: Clients, { project, task }: Destination) {
  const { flow } = await client.flows.flowStatusJson(input(FlowService.methods.flowstatus.In, { project, task }));
  if (flow.project !== project || flow.taskId !== task) throw new Error("Unexpected Ori flow identity");
  const checkpoint = await complete(client, project, task, flow.continuations, "checkpoint", flow.checkpoint);
  return "\nOri flow " + task + " " + flow.state + " r" + flow.revision +
    (checkpoint === undefined ? "" : " checkpoint sha256 " + createHash("sha256").update(checkpoint).digest("hex"));
}

function database(agentDir: string) {
  const dir = join(agentDir, ADAPTER);
  mkdirSync(dir, { recursive: true, mode: 0o700 });
  const info = lstatSync(dir);
  if (!info.isDirectory() || info.uid !== process.getuid!() || (info.mode & 0o077))
    throw new Error("Expected a private campaign directory owned by the current user");
  const path = join(dir, "delivery.sqlite");
  const fd = openSync(path, constants.O_CREAT | constants.O_RDWR | constants.O_NOFOLLOW, 0o600);
  try {
    const file = fstatSync(fd);
    if (!file.isFile() || file.uid !== info.uid || file.nlink !== 1) throw new Error("Expected a private campaign file");
    fchmodSync(fd, 0o600);
  } finally {
    closeSync(fd);
  }
  return new DatabaseSync(path);
}

interface Pending {
  id: number;
  association: string;
  instance: string | null;
  origin: string;
  event: string;
  request: string | null;
}

export class Delivery {
  readonly db: DatabaseSync;
  readonly scope: string;
  readonly session: string;
  private readonly daemon: Daemon;
  private readonly instance = randomUUID();

  constructor(agentDir: string, session: string, port: string | undefined, daemon: Daemon) {
    this.session = session;
    this.daemon = daemon;
    this.scope = digest(session, port === undefined ? DEFAULT_PORT : Number(port));
    this.db = database(agentDir);
    try {
      this.db.exec(`
        PRAGMA busy_timeout = 1000;
        CREATE TABLE IF NOT EXISTS deliveries (
          id INTEGER PRIMARY KEY, scope TEXT NOT NULL, association TEXT NOT NULL,
          project TEXT NOT NULL, task TEXT NOT NULL, creation TEXT NOT NULL,
          origin TEXT UNIQUE NOT NULL, fingerprint TEXT NOT NULL, event TEXT, request TEXT, instance TEXT
        ) STRICT;
        CREATE INDEX IF NOT EXISTS deliveries_pending ON deliveries(scope, project, task, creation)
          WHERE event IS NOT NULL;
      `);
    } catch (error) {
      this.db.close();
      throw error;
    }
  }

  close() {
    this.db.close();
  }

  transaction<T>(action: () => T): T {
    if (this.db.isTransaction) return action();
    this.db.exec("BEGIN IMMEDIATE");
    try {
      const result = action();
      this.db.exec("COMMIT");
      return result;
    } catch (error) {
      this.db.exec("ROLLBACK");
      throw error;
    }
  }

  enqueue(binding: Binding, event: Evidence) {
    const { project, task, creation, association } = binding;
    const origin = digest(this.scope, association, event.key);
    const fingerprint = digest(project, task, creation, event);
    const inserted = this.db.prepare(`INSERT INTO deliveries
      (scope, association, project, task, creation, origin, fingerprint, event, instance)
      VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?) ON CONFLICT(origin) DO NOTHING`)
      .run(this.scope, association, project, task, creation, origin, fingerprint, JSON.stringify(event), this.instance);
    if (!inserted.changes && this.db.prepare("SELECT fingerprint FROM deliveries WHERE origin=?").get(origin)?.fingerprint !== fingerprint)
      throw new Error("Campaign evidence changed for a recorded event");
  }

  pending(): Array<Destination & { count: number }> {
    return this.db.prepare(`SELECT project, task, creation, count(*) AS count FROM deliveries
      WHERE scope=? AND event IS NOT NULL GROUP BY project, task, creation ORDER BY min(id)`)
      .all(this.scope).map(row => ({ project: String(row.project), task: String(row.task),
        creation: String(row.creation), count: Number(row.count) }));
  }

  requiresRetry({ project, task, creation, association }: Binding): boolean {
    const first = this.db.prepare(`SELECT association, instance FROM deliveries
      WHERE scope=? AND project=? AND task=? AND creation=? AND event IS NOT NULL ORDER BY id LIMIT 1`)
      .get(this.scope, project, task, creation);
    return !!first && (first.association !== association || first.instance !== this.instance);
  }

  async drain(binding: Binding, retry: boolean, signal: AbortSignal, authorized: () => boolean): Promise<boolean> {
    signal.throwIfAborted();
    const { project, task, creation, association } = binding;
    const rows = this.db.prepare(`SELECT id, association, instance, origin, event, request FROM deliveries
      WHERE scope=? AND project=? AND task=? AND creation=? AND event IS NOT NULL
      ORDER BY id LIMIT ?`)
      .all(this.scope, project, task, creation, BATCH + 1) as unknown as Pending[];
    const client = this.daemon.client(signal);
    for (const [index, row] of rows.entries()) {
      signal.throwIfAborted();
      // A held event blocks later evidence for this destination, including invalidations.
      if (!retry && (row.association !== association || row.instance !== this.instance)) return false;
      if (index === BATCH) return true;
      // After interruption or a lost response only explicit retry may submit this row.
      this.db.prepare("UPDATE deliveries SET instance=NULL WHERE id=?").run(row.id);
      await this.deliver(client, binding, row, signal, authorized);
    }
    return false;
  }

  private async deliver(client: Clients, binding: Binding, row: Pending, signal: AbortSignal, authorized: () => boolean) {
    const { project, task } = binding;
    const event: Evidence = JSON.parse(row.event);
    const type = TaskService.methods.tasklog.In;
    const codec = type.jsonCodec();
    const context = BaboonCodecContext.Default;
    let request = row.request;
    let text = event.text;
    for (let attempt = 0; ; attempt++) {
      if (await resolveProject(client, project) !== project) throw new Error("Campaign project changed");
      signal.throwIfAborted();
      const revision = await taskRevision(client, binding);
      signal.throwIfAborted();
      if (!request || attempt) {
        if (!request && event.goal) text += await flowReference(client, binding);
        signal.throwIfAborted();
        const next = input(type, {
          project, task, text, author: new Author("agent", ADAPTER, this.session),
          ifRevision: revision, requestKey: ADAPTER + ":" + digest(row.origin, String(revision)),
          lens: event.lens, verdict: event.verdict, revisionReviewed: event.revisionReviewed,
          workingRevision: event.workingRevision, evidence: event.evidence,
        });
        const encoded = JSON.stringify(codec.encode(context, next));
        const updated = this.db.prepare("UPDATE deliveries SET request=? WHERE id=? AND request IS ? AND event IS NOT NULL")
          .run(encoded, row.id, request);
        if (!updated.changes) throw new Error("Campaign delivery changed concurrently");
        request = encoded;
      }
      const payload = codec.decode(context, JSON.parse(request));
      if (payload.project !== project || payload.task !== task || payload.author.session !== this.session)
        throw new Error("Unexpected campaign request identity");
      text = payload.text;
      try {
        // Another manager can retire this selection without aborting the local signal.
        if (!authorized()) throw new DOMException("Campaign selection revoked", "AbortError");
        const result = await client.tasks.taskLogJson(payload);
        signal.throwIfAborted();
        if (result.project !== project || result.taskId !== task || !result.eventId) throw new Error("Unexpected Ori log receipt");
        this.db.prepare("UPDATE deliveries SET event=NULL, request=NULL WHERE id=? AND request=?").run(row.id, request);
        return;
      } catch (error) {
        signal.throwIfAborted();
        if (attempt || !(error instanceof Refusal && error.failure.code === "conflict" &&
            error.failure.detail?.currentRevision !== undefined)) throw error;
      }
    }
  }
}
