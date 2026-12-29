import {
  Answer_Literal, Author, DecisionService, input, pages, Refusal, TaskService, type Clients, type TaskDetail,
} from "ori-api";
import { binding, decision, history, ownerAnswer } from "./decisions.js";
import type { AskInput, Question, Questions } from "./inbox.js";
import { BRIDGE, digest, Links, type Link } from "./links.js";

interface Scope {
  project: string;
  path: string;
  store: Questions;
  warn: (message: string) => void;
}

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

function projected(scope: string, task: TaskDetail): AskInput {
  const options = task.options ?? [];
  return {
    sessionId: BRIDGE, toolCallId: BRIDGE + ":" + digest(scope, binding(task)),
    question: task.id + " " + task.title,
    context: [task.project + " · ori decision", task.desc].filter(Boolean).join("\n\n"),
    options, recommended: options.length ? [1] : [], recommendation: "",
  };
}

// Only discussion has an activity entry. A missing revision means a resolution, even if since withdrawn.
function unresolved(q: Question, opening: number) {
  let revision = opening;
  for (const entry of q.activity) {
    if (entry.revision > opening && entry.revision !== ++revision) return false;
  }
  return revision === q.revision;
}

function validation(error: unknown) {
  return error instanceof Error && "code" in error && error.code === "validation";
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

  async run(client: Clients, signal: AbortSignal) {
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
    if (generation !== store.generation()) return;
    const open = new Map(results.flatMap(page => page.items.map(item => [item.id, item] as const)));
    for (const [q, link] of linked) {
      signal.throwIfAborted();
      const current = open.get(link.task);
      if (link.obsolete) {
        this.superseded(q, link, current?.revision);
        continue;
      }
      if (!current && q.revision === link.settled) continue;
      if (current && current.revision === (this.verified.get(link.key) ?? BigInt(link.revision)) && q.status !== "answered") {
        open.delete(link.task);
        continue;
      }
      if (await this.reconcile(client, q, link, signal)) open.delete(link.task);
    }

    // taskDecisions supplies open decisions oldest first, including nested ones.
    for (const item of open.values()) {
      signal.throwIfAborted();
      if (item.project !== project || item.type_ !== "decision") throw new Error("Unexpected Ori decision");
      const task = await decision(client, project, item.id);
      if (!task || task.archived || task.ancestorHistorical !== false || task.resolution !== "open" ||
          task.revision !== item.revision) continue;
      signal.throwIfAborted();
      const ask = projected(this.links.scope, task);
      const target = binding(task);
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
      try {
        const q = store.ask({ ...ask, toolCallId: pending.key });
        if (!this.links.find(q)) throw new Error("Missing Inbox projection for " + task.id);
      } catch (error) {
        if (!validation(error)) throw error;
        if (this.links.first(task.id, String(task.revision))) this.scope.warn(task.id + " exceeds Inbox limits. Answer in /ori.");
      }
    }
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

  private superseded(q: Question, link: Link, revision: bigint | undefined) {
    if (q.sessionId === BRIDGE && (q.status === "pending" || q.status === "blocked") && unresolved(q, link.opening)) {
      this.scope.store.resolve(q.id, q.revision, { status: "dismissed", note: null });
    } else if (q.status === "answered" && q.revision !== link.settled) {
      this.conflict(q, link.task, revision, "superseded");
    }
  }

  private async reconcile(client: Clients, q: Question, link: Link, signal: AbortSignal) {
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
      this.superseded(q, link, task?.revision);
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
        if (!validation(error)) throw error;
        conflict("answer exceeds Inbox limits");
      }
    } else if (link.event || (q.status !== "blocked" && q.status !== "dismissed")) {
      conflict("answers diverged or were withdrawn");
    }
    return true;
  }
}
