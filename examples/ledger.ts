import { BaboonCodecContext, TaskService } from "@ori/api";
import { connection, Refusal } from "./transport.js";

export async function edit(origin: string, protocol: "http" | "ws", format: "json" | "ueba",
                           project: string, task: string) {
  const peer = connection(origin, protocol);
  const client = new TaskService.TaskServiceClient(peer.ueba, peer.json);
  const read = () => {
    const request = new TaskService.methods.taskshow.In(project, task);
    return format === "json" ? client.taskShowJson(request) : client.taskShow(request);
  };
  try {
    const { revision, title } = (await read()).task;
    const update = (title: string) => {
      const request = TaskService.methods.taskupdate.In.jsonCodec().decode(BaboonCodecContext.Default, {
        project, task, title, requestKey: crypto.randomUUID(), ifRevision: revision.toString(),
        author: { kind: "agent", agent: "typescript", session: "example" },
      });
      return format === "json" ? client.taskUpdateJson(request) : client.taskUpdate(request);
    };
    const updated = (await update(title + " edited")).task;
    if (updated.title !== title + " edited" || updated.revision <= revision) throw new Error("Update failed");
    try {
      await update("Stale edit");
      throw new Error("Stale revision accepted");
    } catch (error) {
      if (!(error instanceof Refusal)) throw error;
      const { code, detail } = error.failure;
      if (code !== "conflict" || !detail || detail.currentRevision !== updated.revision ||
          !detail.changedFields || detail.changedFields.length !== 1 || detail.changedFields[0] !== "title") throw error;
    }
    const current = (await read()).task;
    if (current.title !== updated.title || current.revision !== updated.revision) throw new Error("Unexpected mutation");
  } finally {
    peer.close();
  }
}
