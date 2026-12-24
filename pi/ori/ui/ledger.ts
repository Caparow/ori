import { complete, input, pages, TaskService, Refusal, type Clients, type TaskDetail, type TaskLink } from "ori-api";

export function describe(error: unknown): string {
  if (error instanceof Refusal) return [error.message, error.failure.fix].filter(Boolean).join(" · ");
  return error instanceof Error ? error.message : String(error);
}

export interface RecordDetail {
  task: TaskDetail;
  options: string[];
  notes: string[];
  links: TaskLink[];
}

export async function readTask(client: Clients, project: string, id: string): Promise<RecordDetail> {
  const { task } = await client.tasks.taskShowJson(input(TaskService.methods.taskshow.In, { project, task: id }));
  if (task.project !== project || task.id !== id) throw new Error("Task identity changed");
  const field = (key: string, initial?: string) => complete(client, project, id, task.continuations, key, initial);
  const optionsText = await field("options");
  const options: unknown = optionsText === undefined ? task.options ?? [] : JSON.parse(optionsText);
  if (!Array.isArray(options) || options.some(option => typeof option !== "string")) throw new Error("Invalid decision options");
  const notesText = await field("notes");
  const notes: unknown = notesText === undefined ? task.notes ?? [] : JSON.parse(notesText);
  if (!Array.isArray(notes) || notes.some(note => typeof note?.text !== "string")) throw new Error("Invalid task notes");
  const links = task.counts.links > 0n
    ? (await pages(cursor => client.tasks.taskLinksJson(input(TaskService.methods.tasklinks.In, { project, task: id, cursor }))))
      .flatMap(page => page.items)
    : [];
  return {
    task: task.with({
      title: await field("title", task.title), desc: await field("desc", task.desc),
      answer: await field("answer", task.answer), reason: await field("reason", task.reason),
      next: await field("next", task.next), acceptance: await field("acceptance", task.acceptance),
      evidence: await field("evidence", task.evidence), assignee: await field("assignee", task.assignee),
      position: await field("position", task.position), prUrl: await field("pr_url", task.prUrl),
      workingRevision: await field("working_revision", task.workingRevision),
    }),
    options, notes: notes.map(note => note.text), links,
  };
}
