import { createHash } from "node:crypto";
import { closeSync, constants, fchmodSync, fstatSync, openSync } from "node:fs";
import { DatabaseSync } from "node:sqlite";
import type { AskInput, Question } from "./inbox.js";

export const BRIDGE = "ori-pony-inbox";

export function digest(...values: unknown[]) {
  return createHash("sha256").update(JSON.stringify(values)).digest("hex");
}

export function source(q: AskInput) {
  return digest(q.sessionId, q.toolCallId, q.question, q.context, q.options, q.recommended, q.recommendation);
}

export interface Binding {
  task: string;
  creation: string;
  revision: string;
  content: string;
}

interface Entry {
  key: string;
  question: string | null;
  fingerprint: string;
  opening: number;
  obsolete: number;
  settled: number | null;
  event: string | null;
}

export type Link = Entry & Binding;

function open(path: string) {
  const fd = openSync(path, constants.O_CREAT | constants.O_RDWR | constants.O_NOFOLLOW, 0o600);
  try {
    if (!fstatSync(fd).isFile()) throw new Error("Expected a regular Inbox bridge file");
    fchmodSync(fd, 0o600);
  } finally {
    closeSync(fd);
  }
  return new DatabaseSync(path);
}

export class Links {
  private readonly db: DatabaseSync;

  constructor(path: string, readonly scope: string) {
    this.db = open(path);
    try {
      this.db.exec(`
        PRAGMA busy_timeout = 1000;
        CREATE TABLE IF NOT EXISTS scopes (scope TEXT PRIMARY KEY, cutoff INTEGER NOT NULL) STRICT;
        CREATE TABLE IF NOT EXISTS links (
          scope TEXT NOT NULL, key TEXT NOT NULL, question TEXT, fingerprint TEXT NOT NULL, opening INTEGER NOT NULL,
          task TEXT, creation TEXT, revision TEXT, content TEXT, obsolete INTEGER NOT NULL DEFAULT 0, settled INTEGER, event TEXT,
          PRIMARY KEY (scope, key), UNIQUE (scope, question)
        ) STRICT;
        CREATE UNIQUE INDEX IF NOT EXISTS active_decision ON links (scope, task) WHERE obsolete = 0;
        CREATE TABLE IF NOT EXISTS conflicts (fingerprint TEXT PRIMARY KEY) STRICT;
      `);
    } catch (error) {
      this.db.close();
      throw error;
    }
  }

  close() {
    this.db.close();
  }

  // Reserve every eligible origin in the same transaction as the first-use cutoff.
  capture(questions: Question[]) {
    this.db.exec("BEGIN IMMEDIATE");
    try {
      const existing = this.db.prepare("SELECT cutoff FROM scopes WHERE scope = ?").get(this.scope);
      const cutoff = existing ? Number(existing.cutoff) : questions.reduce((n, q) => Math.max(n, q.number), 0);
      if (!existing) this.db.prepare("INSERT INTO scopes VALUES (?, ?)").run(this.scope, cutoff);
      const reserve = this.db.prepare(`INSERT INTO links (scope, key, question, fingerprint, opening)
        VALUES (?, ?, ?, ?, ?) ON CONFLICT (scope, key) DO NOTHING`);
      for (const q of questions) {
        if (q.sessionId === BRIDGE) continue;
        if (q.number > cutoff || (!existing && (q.status === "pending" || q.status === "blocked"))) {
          reserve.run(this.scope, q.id, q.id, digest(q.createdAt, source(q)), q.revision);
        }
      }
      this.db.exec("COMMIT");
    } catch (error) {
      this.db.exec("ROLLBACK");
      throw error;
    }
  }

  // Racers may see different revisions around a note. Replay the winning ask until its receipt is bound.
  project(ask: AskInput, binding: Binding) {
    this.db.prepare(`UPDATE links SET obsolete = 1 WHERE scope = ? AND task = ? AND obsolete = 0
      AND question IS NULL AND CAST(revision AS INTEGER) < ? AND (creation <> ? OR content <> ?)`)
      .run(this.scope, binding.task, BigInt(binding.revision), binding.creation, binding.content);
    this.db.prepare(`INSERT INTO links (scope, key, fingerprint, opening, task, creation, revision, content)
      VALUES (?, ?, ?, 1, ?, ?, ?, ?) ON CONFLICT DO NOTHING`)
      .run(this.scope, ask.toolCallId, source(ask), binding.task, binding.creation, binding.revision, binding.content);
    const active = this.db.prepare(`SELECT key, revision, fingerprint FROM links WHERE scope = ? AND task = ? AND obsolete = 0
      AND question IS NULL AND creation = ? AND content = ?`).get(this.scope, binding.task, binding.creation, binding.content);
    if (typeof active?.key === "string" && typeof active.revision === "string" && typeof active.fingerprint === "string") {
      return { key: active.key, revision: BigInt(active.revision), fingerprint: active.fingerprint };
    }
  }

  previousNative(binding: Binding) {
    const previous = this.db.prepare(`SELECT key, question FROM links
      WHERE scope = ? AND task = ? AND creation = ? AND obsolete = 1 AND question IS NOT NULL
      ORDER BY CAST(revision AS INTEGER) DESC, rowid DESC LIMIT 1`).get(this.scope, binding.task, binding.creation);
    if (typeof previous?.key === "string" && previous.key === previous.question) return previous.key;
  }

  release(key: string) {
    this.db.prepare("UPDATE links SET obsolete = 1 WHERE scope = ? AND key = ? AND question IS NULL").run(this.scope, key);
  }

  find(q: Question): (Entry & (Binding | { task: null })) | undefined {
    const projected = q.sessionId === BRIDGE;
    const key = projected ? q.toolCallId : q.id;
    const row = this.db.prepare("SELECT * FROM links WHERE scope = ? AND key = ?").get(this.scope, key);
    if (!row) return;
    if (row.fingerprint !== (projected ? source(q) : digest(q.createdAt, source(q))) ||
        (row.question !== null && row.question !== q.id)) throw new Error("Inbox question identity changed: " + q.id);
    if (row.question === null) this.db.prepare("UPDATE links SET question = ? WHERE scope = ? AND key = ? AND question IS NULL")
      .run(q.id, this.scope, key);
    return row as unknown as Entry & (Binding | { task: null });
  }

  bind(key: string, binding: Binding) {
    this.db.prepare("UPDATE links SET task = ?, creation = ?, revision = ?, content = ? WHERE scope = ? AND key = ? AND task IS NULL")
      .run(binding.task, binding.creation, binding.revision, binding.content, this.scope, key);
  }

  retire(link: Link) {
    this.db.prepare("UPDATE links SET obsolete = 1 WHERE scope = ? AND key = ?").run(this.scope, link.key);
  }

  settle(link: Link, revision: number, event: string) {
    this.db.prepare("UPDATE links SET settled = ?, event = ? WHERE scope = ? AND key = ?")
      .run(revision, event, this.scope, link.key);
  }

  first(...values: unknown[]) {
    return this.db.prepare("INSERT OR IGNORE INTO conflicts VALUES (?)").run(digest(this.scope, ...values)).changes === 1;
  }
}
