import { complete, Daemon, input, ProjectService, TaskService } from "ori-api";
export { Changes, Daemon, Refusal } from "ori-api";

export async function read(daemon: Daemon, cwd: string, task: string, signal: AbortSignal) {
  const client = daemon.client(signal);
  const { root: project, registered } = await client.projects.projectResolveJson(
    input(ProjectService.methods.projectresolve.In, { directory: cwd }));
  if (!registered || !project) throw new Error("No registered project");
  const { task: record } = await client.tasks.taskShowJson(input(TaskService.methods.taskshow.In, { project, task }));
  const revision: bigint = record.revision;
  const description = await complete(client, project, task, record.continuations, "desc", record.desc);
  return { revision, description };
}
