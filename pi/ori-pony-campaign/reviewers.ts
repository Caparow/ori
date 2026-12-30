import type { ToolCallEvent, ToolResultEvent } from "@earendil-works/pi-coding-agent";
import {
  ActivityService, input, readEvidence, Refusal, TaskService,
  type Clients, type Event, type EvidenceProvenance, type ReviewAssignment, type TaskDetail,
} from "ori-api";
import { InvalidTask, sameTarget, taskRevision, UnverifiedFlow, type Binding, type Delivery } from "./delivery.js";
import { clean } from "./selection.js";
import { ReviewerObservations, shortId, type Availability, type GateHistory } from "./reviewer-observations.js";
import type { RunFeed } from "./runs.js";

const LOG_LIMIT = 50n;
const LOG_PAGES = 8;
const READ_LIMIT = 64 * 1024;
const PIN_BYTES = BigInt(LOG_PAGES * READ_LIMIT);
const PREVIEW_ITEMS = 3;
const PREVIEW_CHARS = 48;

export interface ReviewCheck {
  revision: string;
  authors: ReadonlySet<string>;
}

export function reviewCheck(action: string): ReviewCheck | undefined {
  if (!action.trim()) return;
  const [revisionFlag, revision, authorsFlag, list, extra] = action.trim().split(/\s+/);
  const authors = list?.split(",");
  if (revisionFlag !== "--revision" || !revision || revision.startsWith("--") || clean(revision) !== revision ||
      authorsFlag !== "--authors" || !authors?.every(shortId) || new Set(authors).size !== authors.length || extra) {
    throw new Error("Use /ori-campaign --revision REV --authors ID,... with all current author IDs");
  }
  return { revision, authors: new Set(authors) };
}

interface Assignment extends Pick<EvidenceProvenance, "eventId" | "author" | "recordedAt" | "revision"> {
  assignment: ReviewAssignment;
  claimId: string;
}

interface Group {
  subject: string;
  history: Assignment[];
}

interface Finding {
  id: string;
  status: "open" | "closed" | "unknown";
}

interface Review extends Group {
  findings: Finding[];
  availability: Availability;
  currentRevision?: string;
  otherSession?: boolean;
  recommend?: string;
}

export interface ReviewReport {
  history: "complete" | "incomplete" | "unavailable";
  reviews: Review[];
  pendingRuns?: boolean;
  scopeChanged?: boolean;
  oversized?: boolean;
  gate?: GateHistory;
}

async function historyCursor(client: Clients, { project, task }: Binding) {
  const result = await client.tasks.taskContextJson(input(TaskService.methods.taskcontext.In, { project, task, limit: 1n }));
  if (result.project !== project || result.task.id !== task || result.task.rootId !== task || !result.historyCursor) {
    throw new Error("Review scope unavailable");
  }
  return result.historyCursor;
}

class Exhausted extends Error {}
class Oversized extends Error {}

// Timeline, detail pins, findings and working revisions spend one shared budget between the two scope checks.
class Reads {
  remaining = LOG_PAGES;
  readonly tasks: Pick<Clients["tasks"], "taskReadJson">;

  constructor(readonly client: Clients) {
    this.tasks = { taskReadJson: async request => {
      this.take();
      const part = await client.tasks.taskReadJson(request.with({ limit: BigInt(READ_LIMIT) }));
      if (Buffer.byteLength(part.text) > READ_LIMIT || (part.total !== undefined && part.total > PIN_BYTES)) throw new Oversized();
      return part;
    } };
  }

  take() {
    if (!this.remaining) throw new Exhausted();
    this.remaining--;
  }
}

function active(task: TaskDetail, root: string) {
  return task.root.id === root && !task.historical && !task.archived && !task.ancestorHistorical && task.status !== "closed";
}

function findingStatus(finding: TaskDetail, target: TaskDetail, subject: TaskDetail): Finding["status"] {
  if (!(finding.type_ === "defect" && finding.findingKind === "defect" ||
      finding.type_ === "backlog_item" && ["proposal", "improvement"].includes(finding.findingKind ?? "")) ||
      !active(target, subject.root.id) || (subject.id !== target.id && subject.id !== target.root.id &&
      !target.ancestors.some(ancestor => ancestor.id === subject.id))) return "unknown";
  if (finding.status === "closed") return finding.findingStatus === undefined || finding.findingStatus === "Closed" ? "closed" : "unknown";
  if (finding.historical || finding.archived || finding.ancestorHistorical) return "unknown";
  if (finding.findingStatus === "Closed") return "closed";
  return finding.findingStatus === "Open" || finding.findingStatus === undefined ? "open" : "unknown";
}

class History {
  readonly groups = new Map<string, Group>();
  private readonly cursors = new Set<string>();
  private readonly events = new Set<string>();
  private readonly details = new Map<string, TaskDetail | undefined>();
  private readonly revisions = new Map<string, string | undefined>();
  private cursor?: string;
  private anchor?: string;
  private items?: Event[];
  private invalid = false;
  private oversized = false;
  complete = false;
  private pending = false;

  constructor(readonly binding: Binding, readonly commit: string) {}

  get reusable() {
    return this.anchor !== undefined && !this.invalid && ![...this.details.values()].includes(undefined);
  }

  async page(reads: Reads) {
    const { project, task } = this.binding;
    if (this.complete && (!this.anchor || this.pending)) return;
    if (!this.items) {
      reads.take();
      const cursor = this.complete ? this.anchor : this.cursor;
      const logs = await reads.client.activity.timelineJson(input(ActivityService.methods.timeline.In,
        { project, task, event: ["log"], limit: LOG_LIMIT, cursor }));
      if (logs.unavailable.length) throw new Error("Incomplete review log");
      if (this.complete) return;
      this.items = [...logs.items];
      this.cursor = logs.nextCursor;
      this.anchor ??= this.cursor;
      if (this.cursor !== undefined) {
        if (!this.cursor || this.cursors.has(this.cursor)) throw new Error("Repeated review cursor");
        this.cursors.add(this.cursor);
      }
    }
    while (this.items.length) {
      const event = this.items[0];
      if (!event.eventId || this.events.has(event.eventId)) throw new Error("Invalid review log identity");
      const before = reads.remaining;
      try {
        const record = await readEvidence(reads, project, task, event);
        if (record) {
          const { manifest, provenance } = record;
          const { eventId, author, revision, recordedAt } = provenance;
          const subject = manifest.subject;
          for (const { id: claimId, assignment } of manifest.claims) {
            if (!assignment) continue;
            const key = JSON.stringify([subject, assignment.lens]);
            const group = this.groups.get(key) ?? { subject, history: [] as Assignment[] };
            group.history.push({ eventId, author, revision, recordedAt, claimId, assignment });
            this.groups.set(key, group);
          }
        }
      } catch (error) {
        if (error instanceof Refusal && error.failure.code === "cursor_stale") throw error;
        // Retry this pin with a full budget next time; never parse a partial detail or cache raw log bodies.
        if (error instanceof Exhausted && before < LOG_PAGES) return;
        if (error instanceof Oversized || error instanceof Exhausted) this.oversized = true;
        else this.invalid = true;
      }
      this.events.add(event.eventId);
      this.items.shift();
    }
    this.items = undefined;
    this.complete = this.cursor === undefined;
  }

  private async detail(reads: Reads, task: string) {
    const project = this.binding.project;
    if (!this.details.has(task)) {
      if (!reads.remaining) {
        this.pending = true;
        return;
      }
      reads.take();
      try {
        const result = await reads.client.tasks.taskShowJson(input(TaskService.methods.taskshow.In, { project, task }));
        if (result.task.id === task && result.task.project === project) this.details.set(task, result.task);
        else this.details.set(task, undefined);
      } catch {
        this.details.set(task, undefined);
      }
    }
    return this.details.get(task);
  }

  private async revision(reads: Reads, subject: TaskDetail) {
    const part = subject.continuations?.find(item => item.field === "/working_revision");
    if (!part) return subject.workingRevision;
    const { project, id: task } = subject;
    if (this.revisions.has(task)) return this.revisions.get(task);
    const before = reads.remaining;
    try {
      if (part.total > PIN_BYTES) throw new Oversized();
      let text = subject.workingRevision ?? "";
      let cursor: string | undefined = part.cursor;
      while (cursor !== undefined) {
        const page = await reads.tasks.taskReadJson(input(TaskService.methods.taskread.In, { project, task, cursor }));
        if (!page.text || page.eof !== (page.nextCursor === undefined)) throw new Error("Incomplete working revision");
        text += page.text;
        cursor = page.nextCursor;
      }
      if (BigInt(Buffer.byteLength(text)) !== part.total) throw new Error("Incorrect working revision length");
      this.revisions.set(task, text);
      return text;
    } catch (error) {
      if (error instanceof Exhausted && before < LOG_PAGES) this.pending = true;
      else if (error instanceof Oversized || error instanceof Exhausted) {
        this.oversized = true;
        this.revisions.set(task, undefined);
      } else throw error;
    }
  }

  async report(reads: Reads, check: ReviewCheck | undefined): Promise<ReviewReport> {
    this.pending = false;
    const reviews: Review[] = [];
    for (const group of this.groups.values()) {
      const subject = await this.detail(reads, group.subject);
      const scoped = subject && active(subject, this.binding.task) && subject.type_ !== "decision";
      const ids = new Set(group.history.flatMap(({ assignment }) => assignment.findings.map(finding => finding.id)));
      const findings: Finding[] = [];
      for (const id of ids) {
        const finding = await this.detail(reads, id);
        const affected = finding?.affected ?? finding?.parent;
        const target = affected ? await this.detail(reads, affected) : undefined;
        const status = scoped && finding && target ? findingStatus(finding, target, subject) : "unknown";
        findings.push({ id, status });
      }
      const currentRevision = scoped && check ? await this.revision(reads, subject) : undefined;
      reviews.push({ subject: group.subject, history: [...group.history], findings, currentRevision, availability: "unknown" });
    }
    const history = !this.complete || this.pending || this.oversized ? "incomplete" : this.invalid ? "unavailable" : "complete";
    return { history, reviews, oversized: this.oversized };
  }
}

export class Reviewers {
  private readonly observations: ReviewerObservations;
  private readonly session: string;
  private history?: History;
  private scanning = false;

  constructor(delivery: Pick<Delivery, "db" | "scope" | "session" | "transaction">,
      source: () => Pick<RunFeed, "read" | "watermark" | "writing"> | undefined) {
    this.session = delivery.session;
    this.observations = new ReviewerObservations(delivery, source);
  }

  reset() {
    this.observations.reset(true);
    this.history = undefined;
  }

  call(binding: Binding, event: ToolCallEvent) {
    try {
      this.observations.call(binding, event);
    } catch {
      this.observations.reset(false);
    }
  }

  result(binding: Binding, event: ToolResultEvent) {
    try {
      this.observations.result(binding, event);
    } catch {
      this.observations.reset(false);
    }
  }

  private async readHistory(client: Clients, binding: Binding, check: ReviewCheck | undefined) {
    try {
      const start = await historyCursor(client, binding);
      const reads = new Reads(client);
      let scan = this.history;
      if (!scan || !sameTarget(scan.binding, binding) || scan.binding.association !== binding.association || scan.commit !== start) {
        scan = new History(binding, start);
      }
      this.history = scan;
      while (reads.remaining) {
        try {
          await scan.page(reads);
          if (scan.complete) break;
        } catch (error) {
          if (!(error instanceof Refusal && error.failure.code === "cursor_stale")) throw error;
          scan = this.history = new History(binding, start);
        }
      }
      return { scan, start, report: await scan.report(reads, check) };
    } catch {
      this.history = undefined;
    }
  }

  async status(client: Clients, binding: Binding, check: ReviewCheck | undefined,
      refresh?: () => Promise<void>): Promise<ReviewReport> {
    if (this.scanning) return { history: "unavailable", reviews: [] };
    this.scanning = true;
    try {
      const read = await this.readHistory(client, binding, check);
      // Keep the host's last ledger reads within the scope checks, before live observations.
      await refresh?.();
      if (!read) return { history: "unavailable", reviews: [] };
      const { scan, start, report } = read;
      try {
        await taskRevision(client, binding);
        if (await historyCursor(client, binding) !== start || this.history !== scan) {
          this.history = undefined;
          return { history: "unavailable", reviews: [], scopeChanged: true };
        }
        report.gate = this.observations.gate(binding);
      } catch (error) {
        this.history = undefined;
        if (error instanceof UnverifiedFlow) throw error;
        return { history: "unavailable", reviews: [], scopeChanged: error instanceof InvalidTask };
      }
      if (report.history !== "incomplete" && !scan.reusable) this.history = undefined;
      if (report.history !== "complete" || !report.reviews.length) return report;
      const assignments = report.reviews.map(review => review.history[0].assignment);
      for (const [index, review] of report.reviews.entries()) review.otherSession = assignments[index].rootSessionId !== this.session;
      let snapshot;
      try {
        snapshot = this.observations.snapshot(binding, assignments);
      } catch {
        this.observations.reset(false);
        return report;
      }
      report.pendingRuns = snapshot.pending;
      if (snapshot.pending) return report;
      for (const [index, review] of report.reviews.entries()) {
        const { agentId, rootSessionId } = assignments[index];
        const current = check && check.revision === review.currentRevision && rootSessionId === this.session;
        if (current && check.authors.has(agentId)) review.availability = "author";
        else if (snapshot.available[index] !== "available") review.availability = snapshot.available[index];
        else if (current && review.findings.every(finding => finding.status !== "unknown")) {
          review.availability = "available";
          review.recommend = agentId;
        }
      }
      return report;
    } finally {
      this.scanning = false;
    }
  }
}

function preview(value: string) {
  const text = clean(value);
  return text.length > PREVIEW_CHARS ? text.slice(0, PREVIEW_CHARS) + "…" : text;
}

export function reviewerLines(report: ReviewReport): string[] {
  const lines: string[] = [];
  if (report.oversized) lines.push("Review history incomplete · inspect oversized details in the task log");
  else if (report.history !== "complete") lines.push(report.history === "incomplete" ?
    "Review history incomplete · /ori-campaign to continue" : "Review history unavailable · check the task log");
  else if (!report.reviews.length && !report.gate) lines.push("No explicit reviewer assignment found · check gate history in the task log");
  if (report.gate) {
    const { kind, run, reviewers, candidate, findings } = report.gate;
    const scope = kind === "gate.decision" ? "latest reviewer decision only" : "latest observed event only";
    const refs = (ids: string[]) => ids.map(preview).join(", ");
    lines.push([`Native gate · ${scope} · historical run ${preview(run)}`, reviewers.length && `reviewer ${refs(reviewers)}`,
      candidate && `candidate ${preview(candidate)}`, findings.length && `findings ${refs(findings)}`,
      "check task log for gate history"].filter(Boolean).join(" · "));
  }
  if (report.pendingRuns) lines.push("Run history incomplete · /ori-campaign to continue");
  for (const review of report.reviews.slice(0, PREVIEW_ITEMS)) {
    const { assignment, eventId } = review.history[0];
    const { agentId, taskRunId, lens, revisionReviewed } = assignment;
    lines.push(`Review ${preview(review.subject)} · ${preview(lens)} · ${preview(agentId)} ${review.availability} · ${preview(revisionReviewed)}`);
    const history = review.history.length > 1 ? ` · ${review.history.length} assignments` : "";
    const session = review.otherSession ? " · other session" : "";
    lines.push(`Run ${preview(taskRunId)}${session} · log ${preview(eventId)}${history}`);
    const entries = review.findings.slice(0, PREVIEW_ITEMS).map(finding => {
      const previous = review.history.find(entry => entry.assignment.findings.some(item => item.id === finding.id));
      const recorded = previous?.assignment.findings.find(item => item.id === finding.id);
      const then = previous && recorded ? ` (${JSON.stringify(preview(recorded.disposition))} at ${preview(previous.eventId)})` : "";
      return `${preview(finding.id)} ${finding.status}${then}`;
    });
    if (entries.length < review.findings.length) entries.push(`+${review.findings.length - entries.length} more`);
    const advice = review.recommend ? `Consider ${preview(review.recommend)}` : "Handoff to an independent reader";
    lines.push([advice, ...entries].join(" · "));
  }
  if (report.reviews.length > PREVIEW_ITEMS) lines.push(`+${report.reviews.length - PREVIEW_ITEMS} reviews · see task log`);
  return lines;
}
