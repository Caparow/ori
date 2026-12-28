import { ActivityService, complete, EventData_Log, EventData_Note, input, remainder, TaskService, Refusal, type Clients, type Event } from "ori-api";
import type { RecordDetail } from "./page.js";
import { PageReader, READER_LIMIT, scopedPage } from "./paging.js";

export function describe(error: unknown): string {
  if (error instanceof Refusal) return [error.message, error.failure.fix].filter(Boolean).join(" · ");
  return error instanceof Error ? error.message : String(error);
}

export async function entryText(client: Clients, project: string, task: string, event: Event): Promise<string> {
  if (event.truncated && event.cursor) {
    const { text } = JSON.parse(await remainder(client, project, task, event.cursor));
    if (typeof text !== "string") throw new Error("Missing entry text");
    return text;
  }
  if (event.payload instanceof EventData_Note || event.payload instanceof EventData_Log) return event.payload.text;
  throw new Error("Expected a note or log");
}

export async function readTask(client: Clients, project: string, id: string, reader = new PageReader({}, false)): Promise<RecordDetail> {
  const { task } = await client.tasks.taskShowJson(input(TaskService.methods.taskshow.In, { project, task: id }));
  if (task.project !== project || task.id !== id) throw new Error("Task identity changed");
  const field = (key: string, initial?: string) => complete(client, project, id, task.continuations, key, initial);
  const optionsText = await field("options");
  const options: unknown = optionsText === undefined ? task.options ?? [] : JSON.parse(optionsText);
  if (!Array.isArray(options) || options.some(option => typeof option !== "string")) throw new Error("Invalid decision options");
  const scope = { project, task: id, limit: READER_LIMIT };
  for (const section of ["children", "links", "notes", "logs"] as const) {
    if (task.counts[section] === 0n) delete reader.pages[section];
  }
  const [children, links, notes] = await Promise.all([
    task.counts.children > 0n ? reader.read("children", cursor => client.tasks.taskListJson(input(TaskService.methods.tasklist.In, {
      project, parent: id, limit: READER_LIMIT, cursor, excludeDecisions: true, view: task.archived || task.ancestorHistorical ? "archived" : "all",
    }))) : [],
    task.counts.links > 0n ? reader.read("links", cursor => client.tasks.taskLinksJson(input(TaskService.methods.tasklinks.In, { ...scope, cursor })).then(scopedPage)) : [],
    task.counts.notes > 0n ? reader.read("notes", cursor => client.activity.timelineJson(input(ActivityService.methods.timeline.In,
      { ...scope, event: ["note"], cursor }))) : [],
  ]);
  return {
    task: task.with({
      title: await field("title", task.title), desc: await field("desc", task.desc),
      answer: await field("answer", task.answer), reason: await field("reason", task.reason),
      next: await field("next", task.next), acceptance: await field("acceptance", task.acceptance),
      evidence: await field("evidence", task.evidence), assignee: await field("assignee", task.assignee),
      position: await field("position", task.position), prUrl: await field("pr_url", task.prUrl),
      workingRevision: await field("working_revision", task.workingRevision),
    }),
    options, notes: await Promise.all(notes.map(event => entryText(client, project, id, event))), children, links,
  };
}
