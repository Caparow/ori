import { randomUUID } from "node:crypto";
import {
  Answer_Choice,
  Answer_Literal,
  Author,
  input,
  DecisionService,
  TaskService,
  type Clients,
  type TaskDetail,
  type TaskReceipt,
} from "ori-api";

export type Action = "New task" | "New child" | "New decision" | "Edit task" | "Change status"
  | "Add note" | "Write answer" | "Reopen";

export interface Field {
  label: string;
  value: string;
  choices?: readonly string[];
}

export interface Draft {
  action: Action;
  editedOption?: number;
  project: string;
  task?: TaskDetail;
  fields: Field[];
  dirty: boolean;
}

export interface Submission {
  project: string;
  id?: string;
  review: string[];
  draft?: Draft;
  send(client: Clients): Promise<{ task: TaskReceipt }>;
}

export interface WorkbenchSession {
  projects: string[];
  drafts: Map<string, Draft>;
  uncertain?: Submission;
}

export function createWorkbenchSession(): WorkbenchSession {
  return { projects: [], drafts: new Map() };
}

export function draftKey(draft: Draft): string {
  return JSON.stringify([draft.project, draft.task?.id, draft.action, draft.editedOption, draft.task?.revision.toString()]);
}

export function canEdit(task: TaskDetail): boolean {
  return !task.archived && !task.ancestorHistorical && (task.type_ === "decision" || !task.historical);
}

export function startDraft(action: Action, project: string, task?: TaskDetail): Draft {
  const reason = { label: "Reason (optional)", value: "" };
  const title = { label: "Title", value: "" };
  const desc = { label: "Description", value: "" };
  const fields: Field[] = [];
  switch (action) {
    case "New task":
    case "New child":
      fields.push(title, desc);
      break;
    case "New decision":
      fields.push({ label: "Question", value: "" }, { label: "Options · one per line, blank for free text", value: "" }, desc);
      break;
    case "Edit task":
      fields.push({ ...title, value: task!.title }, { ...desc, value: task!.desc ?? "" });
      break;
    case "Change status":
      fields.push({ label: "Status", value: task!.status, choices: ["planned", "in-progress", "blocked", "paused", "closed"] },
        reason, { label: "Close as", value: "completed", choices: ["completed", "rejected"] });
      break;
    case "Add note":
      fields.push({ label: "Note", value: "" });
      break;
    case "Write answer":
      fields.push({ label: "Written answer", value: "" }, reason);
      break;
    case "Reopen":
      fields.push(reason);
  }
  return { project, task, action, fields, dirty: false };
}

export function activeFields(draft: Draft) {
  return draft.action === "Change status" && draft.fields[0].value !== "closed"
    ? draft.fields.slice(0, 2) : draft.fields;
}

export function stageChoice(task: TaskDetail, index: number, label: string): Submission {
  const { project, id, revision } = task;
  const request = input(DecisionService.methods.taskanswer.In, {
    project, task: id, ifRevision: revision, requestKey: randomUUID(),
    author: new Author("owner", undefined, undefined), answer: new Answer_Choice(BigInt(index + 1)),
  });
  return { project, id, review: ["Answer " + id, "Option " + (index + 1) + "  " + label],
    send: client => client.decisions.taskAnswerJson(request) };
}

export function review(draft: Draft): Submission {
  const { project, task, action } = draft;
  const fields = activeFields(draft);
  const [first, second, third] = fields.map(field => field.value);
  if (action !== "Reopen" && !first.trim()) throw new Error(fields[0].label + " is required");
  const summary = [action, ...fields.map(field => field.label + "  " + (field.value || "—"))];
  const base = { project, author: new Author("owner", undefined, undefined), requestKey: randomUUID() };
  const result = { project, id: task?.id, draft, review: summary };
  if (action === "New task" || action === "New child" || action === "New decision") {
    const question = action === "New decision";
    const options = question && second.trim() ? second.split("\n").map(line => line.trim()) : undefined;
    if (options?.some(option => !option)) throw new Error("Each option needs text");
    const request = input(TaskService.methods.taskadd.In, { ...base, title: first, desc: question ? third : second,
      type: question ? "decision" : "task", parent: task?.id, options });
    return { ...result, send: client => client.tasks.taskAddJson(request) };
  }
  if (!task) throw new Error("Missing task for " + action);
  const guarded = { ...base, task: task.id, ifRevision: task.revision };
  switch (action) {
    case "Add note":
      return { ...result, send: client => client.tasks.taskNoteJson(input(TaskService.methods.tasknote.In, { ...guarded, text: first })) };
    case "Reopen":
      return { ...result, send: client => client.tasks.taskReopenJson(input(TaskService.methods.taskreopen.In,
        { ...guarded, reason: first.trim() ? first : undefined })) };
    case "Write answer":
      return { ...result, send: client => client.decisions.taskAnswerJson(input(DecisionService.methods.taskanswer.In,
        { ...guarded, answer: new Answer_Literal(first), reason: second || undefined })) };
    case "Edit task": {
      const title = first !== task.title ? first : undefined;
      const desc = second !== (task.desc ?? "") ? second : undefined;
      if (title === undefined && desc === undefined) throw new Error("No edits to review");
      return { ...result, send: client => client.tasks.taskUpdateJson(input(TaskService.methods.taskupdate.In, { ...guarded, title, desc })) };
    }
    case "Change status":
      if (first === task.status) throw new Error("Choose a different status");
      return { ...result, send: client => client.tasks.taskUpdateJson(input(TaskService.methods.taskupdate.In,
        { ...guarded, status: first, reason: second.trim() ? second : undefined, disposition: third })) };
  }
}

export function previousDraft(session: WorkbenchSession, draft: Draft) {
  const same = session.drafts.get(draftKey(draft));
  if (same) return same;
  return [...session.drafts.values()].reverse().find(old =>
    old.editedOption === draft.editedOption && old.project === draft.project &&
    old.action === draft.action && old.task?.id === draft.task?.id);
}

export function adoptRevision(session: WorkbenchSession, draft: Draft, latest: TaskDetail) {
  const previous = draft.task;
  if (!previous || previous.project !== latest.project || previous.id !== latest.id) throw new Error("Different task");
  session.drafts.delete(draftKey(draft));
  if (draft.action === "Edit task") {
    const [title, desc] = draft.fields;
    if (title.value === previous.title) title.value = latest.title;
    if (desc.value === (previous.desc ?? "")) desc.value = latest.desc ?? "";
  }
  draft.task = latest;
  session.drafts.set(draftKey(draft), draft);
}
