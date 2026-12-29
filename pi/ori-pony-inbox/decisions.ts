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

interface History {
  superseded: boolean;
  answer?: Event;
}

export async function history(client: Clients, task: TaskDetail, opening: bigint): Promise<History | undefined> {
  if (task.revision < opening) return;
  if (task.revision === opening) return { superseded: false };
  const result = await pages(cursor => client.activity.timelineJson(input(ActivityService.methods.timeline.In, {
    project: task.project, task: task.id, cursor,
    event: ["task_answer", "task_reopen", "branch_archive", "branch_reopen", "updated"],
  })));
  const state: History = { superseded: false };
  for (const page of result) {
    if (page.unavailable.length) return;
    for (const event of page.items) {
      if (event.taskId !== task.id || event.project !== task.project || event.revision === undefined ||
          event.revision > task.revision || !event.eventId) return;
      if (event.revision <= opening) continue;
      if (event.originalOwner !== undefined) return;
      if (event.type_ === "task_reopen" || event.type_ === "branch_archive" || event.type_ === "branch_reopen") {
        state.superseded = true;
      } else if (event.type_ === "task_answer") {
        if (!state.answer) state.answer = event;
      } else if (event.type_ === "updated" && event.payload instanceof EventData_Update) {
        const { title, desc, options } = event.payload.patch;
        if (title !== undefined || desc !== undefined || options !== undefined) state.superseded = true;
      } else return;
    }
  }
  if (!state.superseded && (task.resolution === "answered") !== !!state.answer) return;
  return state;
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

  const confirmed = await decision(client, task.project, task.id);
  if (!confirmed || confirmed.archived || confirmed.ancestorHistorical !== false || confirmed.revision !== task.revision ||
      confirmed.resolution !== "answered" || confirmed.answerer?.kind !== "owner" || confirmed.answer !== task.answer ||
      binding(confirmed).creation !== binding(task).creation || binding(confirmed).content !== binding(task).content) return;
  return { answer: task.answer, eventId: event.eventId };
}
