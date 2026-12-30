import { ActivityService, input, TaskService, Refusal, type Clients, type TaskDetail } from "ori-api";
import type { ToolResultEvent } from "@earendil-works/pi-coding-agent";
import { isAbsolute } from "node:path";
import { object, type Watch, type Delivery } from "./journal.js";

export const CREATE = "mcp__ori__task_add";

export function creation(session: string, event: ToolResultEvent): { directory: string; origin: Watch } {
  const { project, author } = event.input;
  const receipt = object(event.structuredContent) && event.structuredContent.structuredContent;
  if (
    event.isError ||
    event.toolName !== CREATE ||
    event.input.type !== "decision" ||
    typeof project !== "string" ||
    !isAbsolute(project) ||
    !object(author) ||
    author.kind !== "agent" ||
    author.session !== session ||
    typeof author.agent !== "string" ||
    !author.agent ||
    !object(receipt) ||
    typeof receipt.project !== "string" ||
    !isAbsolute(receipt.project) ||
    receipt.type !== "decision" ||
    typeof receipt.id !== "string" ||
    !receipt.id ||
    typeof receipt.revision !== "number" ||
    !Number.isSafeInteger(receipt.revision) ||
    receipt.revision < 1
  ) {
    throw new Error("Cannot verify Ori decision creation and session. No watch added.");
  }
  return { directory: project, origin: { project: receipt.project, id: receipt.id, session, agent: author.agent, revision: receipt.revision } };
}

export async function verify(client: Clients, origin: Watch, directory: string): Promise<TaskDetail> {
  const { task } = await client.tasks.taskShowJson(new TaskService.methods.taskshow.In(directory, origin.id));
  if (
    task.type_ !== "decision" ||
    task.id !== origin.id ||
    task.project !== origin.project ||
    task.revision < BigInt(origin.revision) ||
    task.author?.kind !== "agent" ||
    task.author.agent !== origin.agent ||
    task.author.session !== origin.session
  ) {
    throw new Error("Ori decision identity changed: " + origin.id);
  }
  return task;
}

function eligible(task: TaskDetail) {
  return (
    !task.archived &&
    task.ancestorHistorical === false &&
    task.resolution === "answered" &&
    task.answerer?.kind === "owner"
  );
}

export async function answer(
  client: Clients,
  origin: Watch,
  signal: AbortSignal,
): Promise<{ delivery: Delivery; recordedAt: string | undefined } | undefined> {
  const { project, id, session } = origin;
  try {
    signal.throwIfAborted();
    const current = await verify(client, origin, project);
    if (signal.aborted || !eligible(current)) return;
    let cursor: string | undefined;
    do {
      const page = await client.activity.timelineJson(
        input(ActivityService.methods.timeline.In, { project, task: id, cursor, event: ["task_answer"] }),
      );
      if (signal.aborted) return;
      const latest = page.items[0];
      if (latest) {
        if (
          latest.type_ !== "task_answer" ||
          latest.project !== project ||
          latest.taskId !== id ||
          latest.author?.kind !== "owner" ||
          !latest.eventId ||
          latest.originalOwner !== undefined ||
          latest.revision === undefined ||
          latest.revision <= BigInt(origin.revision) ||
          latest.revision > current.revision
        )
          return;
        const confirmed = await verify(client, origin, project);
        if (signal.aborted || !eligible(confirmed) || confirmed.revision !== current.revision) return;
        return { delivery: { project, id, session, eventId: latest.eventId }, recordedAt: latest.recordedAt };
      }
      cursor = page.nextCursor;
    } while (cursor !== undefined);
  } catch (error) {
    if (error instanceof Refusal && error.failure.code === "not_found") return;
    throw error;
  }
}
