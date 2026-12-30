import {
  Answer_Literal, Author, DecisionService, input, pages, Refusal, TaskService, type Clients, type TaskDetail,
} from "ori-api";
import { binding, decision, history, ownerAnswer, ownerEdit } from "./decisions.js";
import type { AskInput, Question, Questions } from "./inbox.js";
import { BRIDGE, digest, Links, source, type Binding, type Link } from "./links.js";

interface Scope {
  project: string;
  path: string;
  store: Questions;
  warn: (message: string) => void;
}

const UPDATE_INBOX = "replacement held. Update ponygirls-inbox to a matching build and restart Pi";
const INBOX_CONTEXT_LIMIT = 12_000; // ponygirls-inbox INBOX_LIMITS.context, in UTF-16 code units.

function imported(q: Question) {
  const title = q.question.replace(/[\p{Cc}\u2028\u2029]+/gu, " ");
  const structured = q.recommended.length === 1 && q.recommended[0] === 1;
  const parts = [title !== q.question ? q.question : "", q.context];
  if (!structured && q.options.length) {
    parts.push(q.options.map((option, i) => `${i + 1}. ${option}`).join("\n"));
    parts.push("Recommended: " + (q.recommended.join(", ") || "none"));
  }
  if (q.recommendation) parts.push(q.recommendation);
  return { title, desc: parts.filter(Boolean).join("\n\n") || undefined, options: structured ? q.options : [] };
}

function canProject(task: TaskDetail) {
  return !task.archived && task.ancestorHistorical === false && task.resolution === "open";
}

function projected(scope: string, task: TaskDetail): AskInput {
  const options = task.options ?? [];
  return {
    sessionId: BRIDGE, toolCallId: BRIDGE + ":" + digest(scope, binding(task)),
    question: task.id + " " + task.title,
    context: [task.project + " · ori decision", task.desc].filter(Boolean).join("\n\n"),
    options, recommended: options.length ? [1] : [], recommendation: "",
  };
}

function isOpen(q: Question) {
  return q.status === "pending" || q.status === "blocked";
}

// Only discussion has an activity entry. A missing revision means a resolution, even if since withdrawn.
function unresolved(q: Question, opening: number) {
  let revision = opening;
  for (const entry of q.activity) {
    if (entry.revision > opening && entry.revision !== ++revision) return false;
  }
  return revision === q.revision;
}

function inboxError(error: unknown, code: "validation" | "conflict") {
  return error instanceof Error && "code" in error && error.code === code;
}

export class Sync {
  private readonly links: Links;
  private readonly verified = new Map<string, bigint>();

  constructor(private readonly scope: Scope) {
    this.links = new Links(scope.path, digest(scope.store.storageKey, scope.store.project, scope.project));
  }

  close() {
    this.links.close();
  }

  async run(client: Clients, signal: AbortSignal): Promise<boolean> {
    signal.throwIfAborted();
    const { project, store } = this.scope;
    const generation = store.generation();
    const questions = store.list();
    if (questions.some(q => q.kind !== "question" || q.project !== store.project)) throw new Error("Unexpected Inbox question or project");
    this.links.capture(questions);
    const linked = new Map<Question, Link>();
    for (const q of questions) {
      signal.throwIfAborted();
      const row = this.links.find(q);
      if (!row) continue;
      if (row.task !== null) linked.set(q, row);
      else {
        const link = await this.create(client, q, signal);
        if (link) linked.set(q, link);
      }
    }

    const results = await pages(cursor => client.decisions.taskDecisionsJson(
      input(DecisionService.methods.taskdecisions.In, { project, state: "open", cursor }),
    ));
    if (results.some(page => page.unavailable.length || page.project !== project)) throw new Error("Incomplete Ori decisions");
    // A competing import may already appear in Ori but be absent from our Inbox snapshot.
    if (generation !== store.generation()) return false;
    const open = new Map(results.flatMap(page => page.items.map(item => [item.id, item] as const)));
    const dismissed = new Set<string>();
    for (const [q, link] of linked) {
      signal.throwIfAborted();
      const current = open.get(link.task);
      if (link.obsolete) {
        this.superseded(q, link);
        continue;
      }
      if (!current && q.revision === link.settled) continue;
      if (current && current.revision === (this.verified.get(link.key) ?? BigInt(link.revision)) && q.status !== "answered") {
        open.delete(link.task);
        continue;
      }
      if (await this.reconcile(client, q, link, signal, dismissed)) open.delete(link.task);
    }

    // taskDecisions supplies open decisions oldest first, including nested ones.
    for (const item of open.values()) {
      signal.throwIfAborted();
      if (item.project !== project || item.type_ !== "decision") throw new Error("Unexpected Ori decision");
      const task = await decision(client, project, item.id);
      if (!task || !canProject(task) || task.revision !== item.revision) continue;
      signal.throwIfAborted();
      const target = binding(task);
      const original = projected(this.links.scope, task);
      const previous = this.links.previousNative(target);
      const retired = "Edited in Ori. Previous prompt retired.\n\n";
      const choices = task.desc && original.options.length
        ? "Ori shows the description as written. Current choices are in Options below.\n\n"
        : "";
      const edited = { ...original, context: retired + choices + original.context };
      let ask = original;
      if (previous && dismissed.has(previous)) {
        if (edited.context.length <= INBOX_CONTEXT_LIMIT) ask = edited;
        else if (retired.length + original.context.length <= INBOX_CONTEXT_LIMIT)
          ask = { ...original, context: retired + original.context };
      }
      let pending = this.links.project(ask, target);
      if (!pending) continue;
      if (pending.revision !== task.revision) {
        const changes = await history(client, task, pending.revision);
        signal.throwIfAborted();
        if (!changes) continue;
        if (changes.superseded) {
          this.links.release(pending.key);
          pending = this.links.project(ask, target);
          if (pending?.revision !== task.revision) continue;
        }
      }
      // Only a confirmed dismissal or an exact replay of its reservation carries the retirement notice.
      const replay = { ...edited, toolCallId: pending.key };
      if (pending.fingerprint !== source(replay)) {
        replay.context = retired + original.context;
        if (!choices || pending.fingerprint !== source(replay)) replay.context = original.context;
      }
      const prior = previous && this.native(previous, target, signal);
      if (prior && isOpen(prior.question)) {
        this.superseded(prior.question, prior.link);
        continue;
      }
      try {
        let q: Question;
        if (prior) {
          const { id, revision } = prior.question;
          if (typeof store.askIfUnchanged !== "function") {
            this.conflict(prior.question, task.id, task.revision, UPDATE_INBOX);
            continue;
          }
          q = store.askIfUnchanged(replay, { id, revision });
        } else q = store.ask(replay);
        if (!this.links.find(q)) throw new Error("Missing Inbox projection for " + task.id);
      } catch (error) {
        if (prior && inboxError(error, "conflict")) {
          const latest = this.native(prior.question.id, target, signal);
          this.superseded(latest.question, latest.link);
          continue;
        }
        if (!inboxError(error, "validation")) throw error;
        if (this.links.first(task.id, String(task.revision))) this.scope.warn(task.id + " exceeds Inbox limits. Answer in /ori.");
      }
    }
    return true;
  }

  private async write<T>(q: Question, task: string, revision: bigint | undefined, request: Promise<T>) {
    try {
      return await request;
    } catch (error) {
      if (!(error instanceof Refusal && ((error.status === 400 && error.failure.code === "invalid_argument") ||
          (error.status === 409 && error.failure.code === "conflict")))) throw error;
      this.conflict(q, task, revision, [error.message.replace(/\.$/, ""), error.failure.fix.replace(/\.$/, "")].join(". "));
    }
  }

  private async create(client: Clients, q: Question, signal: AbortSignal) {
    const { project } = this.scope;
    const fields = imported(q);
    const added = await this.write(q, "Ori", undefined, client.tasks.taskAddJson(input(TaskService.methods.taskadd.In, {
      project, type: "decision", author: new Author("agent", BRIDGE, q.sessionId), ...fields,
      requestKey: BRIDGE + ":" + digest(this.links.scope, q.id, q.createdAt, q.sessionId, q.toolCallId),
    })));
    if (!added) return;
    const receipt = added.task;
    if (receipt.project !== project || receipt.type_ !== "decision") throw new Error("Invalid Ori receipt for " + q.id);
    const task = await decision(client, project, receipt.id);
    signal.throwIfAborted();
    if (!task || task.author?.kind !== "agent" || task.author.agent !== BRIDGE || task.author.session !== q.sessionId ||
        task.revision < receipt.revision) {
      this.conflict(q, receipt.id, task?.revision, "creation could not be verified");
      return;
    }
    this.links.bind(q.id, {
      ...binding(task), revision: String(receipt.revision),
      content: digest(undefined, fields.title, fields.desc ?? "", fields.options),
    });
    const link = this.links.find(q);
    if (!link || link.task === null) throw new Error("Missing Ori decision for " + q.id);
    return link;
  }

  private conflict(q: Question, task: string, revision: bigint | undefined, cause: string) {
    if (this.links.first(q.id, q.revision, task, String(revision))) {
      this.scope.warn(`Inbox ${q.id} r${q.revision} and ${task}: ${cause}. Review in /inbox and /ori.`);
    }
  }

  private superseded(q: Question, link: Link) {
    if (q.sessionId === BRIDGE && isOpen(q) && unresolved(q, link.opening)) {
      this.scope.store.resolve(q.id, q.revision, { status: "dismissed", note: null });
    } else if (link.obsolete && q.sessionId !== BRIDGE && isOpen(q)) {
      this.conflict(q, link.task, BigInt(link.revision),
        "superseded. This reopened question cannot answer Ori. Dismiss it to release any held replacement");
    } else if (q.status === "answered" && q.revision !== link.settled) {
      this.conflict(q, link.task, BigInt(link.revision), "superseded");
    }
  }

  private native(key: string, target: Binding, signal: AbortSignal) {
    const { store } = this.scope;
    const question = store.get(key);
    signal.throwIfAborted();
    if (question.kind !== "question" || question.project !== store.project || question.id !== key || question.sessionId === BRIDGE)
      throw new Error("Inbox question identity changed: " + key);
    const link = this.links.find(question);
    if (!link || link.task !== target.task || link.creation !== target.creation)
      throw new Error("Inbox question link changed: " + key);
    return { question, link };
  }

  private async reconcile(client: Clients, q: Question, link: Link, signal: AbortSignal, dismissed: Set<string>) {
    const { project, store } = this.scope;
    const task = await decision(client, project, link.task);
    const conflict = (cause: string) => this.conflict(q, link.task, task?.revision, cause);
    const current = task && binding(task);
    const changes = task && await history(client, task, BigInt(link.revision));
    signal.throwIfAborted();
    if (task && (!changes || current?.creation !== link.creation)) {
      conflict("unverified decision history");
      return true;
    }
    if (!task || task.archived || changes?.superseded || current?.content !== link.content) {
      if (q.sessionId !== BRIDGE) {
        const dismiss = isOpen(q);
        const fields = imported(q);
        if (dismiss && (!task || !canProject(task) ||
            !changes?.edits || current?.content === link.content || link.event || link.settled !== null ||
            !unresolved(q, link.opening) || !await ownerEdit(client, task, changes.edits, { ...fields, desc: fields.desc ?? "" }))) {
          signal.throwIfAborted();
          conflict("superseded");
          return true;
        }
        signal.throwIfAborted();
        const { question, link: active } = this.native(link.key, link, signal);
        if (active.obsolete || active.event !== link.event || active.settled !== link.settled) return true;
        if (question.revision !== q.revision) {
          if (isOpen(question) && !unresolved(question, link.opening))
            this.conflict(question, link.task, task?.revision, "superseded");
          return true;
        }
        if (task && canProject(task) && typeof store.askIfUnchanged !== "function") {
          conflict(UPDATE_INBOX);
          return true;
        }
        if (dismiss) {
          store.resolve(q.id, q.revision, { status: "dismissed", note: null });
          dismissed.add(link.key);
        }
      }
      this.superseded(q, link);
      this.links.retire(link);
      this.verified.delete(link.key);
      return false;
    }
    if (task.ancestorHistorical !== false) {
      if (q.status === "answered" && q.answer !== task.answer) conflict("decision under a closed ancestor");
      return true;
    }
    if (task.resolution === "open") {
      if (q.status === "answered" && q.answer !== null) {
        if (link.event) conflict("previous answer withdrawn");
        else {
          const latest = store.get(q.id);
          if (latest.kind !== "question" || latest.revision !== q.revision || latest.answer !== q.answer) return true;
          await this.write(q, task.id, task.revision, client.decisions.taskAnswerJson(input(DecisionService.methods.taskanswer.In, {
            project, task: task.id, ifRevision: task.revision, author: new Author("owner", undefined, undefined),
            answer: new Answer_Literal(q.answer), reason: `Inbox ${q.id} revision ${q.revision}`,
            requestKey: BRIDGE + ":" + digest(this.links.scope, link.key, q.revision, task.id, String(task.revision)),
          })));
        }
      } else this.verified.set(link.key, task.revision);
      return true;
    }
    const reply = changes?.answer && await ownerAnswer(client, task, changes.answer);
    signal.throwIfAborted();
    if (!reply) conflict("no verified owner answer");
    else if (q.status === "answered" && q.answer === reply.answer) this.links.settle(link, q.revision, reply.eventId);
    else if (q.status === "pending" && !link.event && unresolved(q, link.opening)) {
      try {
        const saved = store.resolve(q.id, q.revision, { status: "answered", answer: reply.answer });
        if (saved.kind !== "question") throw new Error("Expected an Inbox question");
        this.links.settle(link, saved.revision, reply.eventId);
      } catch (error) {
        if (!inboxError(error, "validation")) throw error;
        conflict("answer exceeds Inbox limits");
      }
    } else if (link.event || (q.status !== "blocked" && q.status !== "dismissed")) {
      conflict("answers diverged or were withdrawn");
    }
    return true;
  }
}
