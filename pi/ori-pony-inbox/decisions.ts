import { isDeepStrictEqual } from "node:util";
import {
  ActivityService, complete, EventData_Decision, EventData_Update, input, pages, Refusal, remainder, TaskService,
  type Clients, type Event, type TaskDetail,
} from "ori-api";
import { digest, type Binding } from "./links.js";

export async function decision(client: Clients, project: string, id: string) {
  let task: TaskDetail;
  try {
    ({ task } = await client.tasks.taskShowJson(input(TaskService.methods.taskshow.In, { project, task: id })));
  } catch (error) {
    if (error instanceof Refusal && error.failure.code === "not_found") return;
    throw error;
  }
  if (task.project !== project || task.id !== id || task.type_ !== "decision") {
    throw new Error("Ori decision identity changed: " + id);
  }
  const field = (name: string, start?: string) => complete(client, project, id, task.continuations, name, start);
  const encoded = await field("options");
  const options: unknown = encoded === undefined ? task.options ?? [] : JSON.parse(encoded);
  if (!Array.isArray(options) || options.some(option => typeof option !== "string") || BigInt(options.length) !== task.optionsTotal) {
    throw new Error("Incomplete Ori decision options: " + id);
  }
  return task.with({
    title: await field("title", task.title), desc: await field("desc", task.desc),
    answer: await field("answer", task.answer), options,
  });
}

export function binding(task: TaskDetail): Binding {
  return {
    task: task.id,
    creation: digest(task.project, task.id, task.origin, task.createdAt, task.author?.kind, task.author?.agent, task.author?.session),
    revision: String(task.revision),
    content: digest(task.parent, task.title, task.desc, task.options),
  };
}

const WORDING_FIELDS = ["title", "desc", "options"] as const;
type Field = typeof WORDING_FIELDS[number];
type Edits = Partial<Record<Field, Event>>;

interface History {
  superseded: boolean;
  edits?: Edits;
  answer?: Event;
}

export async function history(client: Clients, task: TaskDetail, opening: bigint): Promise<History | undefined> {
  if (task.revision < opening) return;
  const state: History = { superseded: false };
  if (task.revision === opening) return state;
  const result = await pages(cursor => client.activity.timelineJson(input(ActivityService.methods.timeline.In, {
    project: task.project, task: task.id, cursor,
    event: ["task_answer", "task_reopen", "branch_archive", "branch_reopen", "updated"],
  })));
  const edits: Edits = {};
  let reopened = false;
  for (const page of result) {
    if (page.unavailable.length) return;
    for (const event of page.items) {
      if (event.taskId !== task.id || event.project !== task.project || event.revision === undefined ||
          event.revision > task.revision || !event.eventId) return;
      if (event.revision <= opening) continue;
      if (event.originalOwner !== undefined) return;
      if (event.type_ === "task_reopen" || event.type_ === "branch_archive" || event.type_ === "branch_reopen") {
        reopened = true;
      } else if (event.type_ === "task_answer") {
        if (!state.answer) state.answer = event;
      } else if (event.type_ === "updated" && event.payload instanceof EventData_Update) {
        for (const field of WORDING_FIELDS) {
          if (event.payload.patch[field] !== undefined && event.revision > (edits[field]?.revision ?? opening))
            edits[field] = event;
        }
      } else return;
    }
  }
  state.superseded = reopened || Object.keys(edits).length > 0;
  if (!reopened && !state.answer && state.superseded) state.edits = edits;
  if (!state.superseded && (task.resolution === "answered") !== !!state.answer) return;
  return state;
}

async function unchanged(client: Clients, task: TaskDetail) {
  const confirmed = await decision(client, task.project, task.id);
  if (!confirmed || confirmed.archived || confirmed.ancestorHistorical !== false ||
      confirmed.revision !== task.revision || confirmed.resolution !== task.resolution) return;
  const before = binding(task);
  const after = binding(confirmed);
  if (before.creation === after.creation && before.content === after.content) return confirmed;
}

export async function ownerEdit(client: Clients, task: TaskDetail, edits: Edits, original: Pick<TaskDetail, Field>) {
  const changed = WORDING_FIELDS.filter(field => !isDeepStrictEqual(task[field], original[field]));
  if (!changed.length) return;
  for (const event of new Set(changed.map(field => edits[field]))) {
    if (event?.author?.kind !== "owner" || !(event.payload instanceof EventData_Update)) return;
    let patch: Partial<Record<Field, unknown>> = event.payload.patch;
    if (event.truncated) {
      if (!event.cursor) return;
      const full: unknown = JSON.parse(await remainder(client, task.project, task.id, event.cursor));
      if (!full || typeof full !== "object" || !("patch" in full) || !full.patch || typeof full.patch !== "object") return;
      patch = full.patch;
    }
    if (changed.some(field => edits[field] === event && !isDeepStrictEqual(patch[field], task[field]))) return;
  }
  return unchanged(client, task);
}

export async function ownerAnswer(client: Clients, task: TaskDetail, event: Event) {
  if (task.answerer?.kind !== "owner" || event.author?.kind !== "owner" || task.answeredAt !== event.recordedAt ||
      !task.answer || !event.eventId || !(event.payload instanceof EventData_Decision)) return;
  if (event.truncated) {
    if (!event.cursor) return;
    const full: unknown = JSON.parse(await remainder(client, task.project, task.id, event.cursor));
    if (!full || typeof full !== "object" || !("answer" in full) || full.answer !== task.answer ||
        !("question" in full) || full.question !== task.title) return;
  } else if (event.payload.answer !== task.answer || event.payload.question !== task.title) return;

  const confirmed = await unchanged(client, task);
  if (!confirmed || confirmed.resolution !== "answered" || confirmed.answerer?.kind !== "owner" || confirmed.answer !== task.answer) return;
  return { answer: task.answer, eventId: event.eventId };
}
