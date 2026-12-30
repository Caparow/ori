import { TaskService, type Event } from "../contract/index.js";
import type { Clients } from "./client.js";
import { decodeEvidence, taggedEvidence, validateProvenance, type EvidenceProvenance, type EvidenceRecord } from "./evidence.js";
import { input } from "./ledger.js";

type LogReader = { tasks: Pick<Clients["tasks"], "taskReadJson"> };

async function detail(client: LogReader, project: string, task: string, token: string): Promise<Record<string, unknown>> {
  const encoder = new TextEncoder();
  const chunks: string[] = [];
  let cursor: string | undefined = token;
  let offset = 0n;
  let total: bigint | undefined;
  while (cursor !== undefined) {
    const page = await client.tasks.taskReadJson(input(TaskService.methods.taskread.In, { project, task, cursor }));
    const end = offset + BigInt(encoder.encode(page.text).length);
    if (page.offset !== offset || page.total === undefined || (total !== undefined && page.total !== total)
      || end <= offset || end > page.total || page.eof !== (end === page.total)
      || page.eof !== (page.nextCursor === undefined) || page.nextCursor === cursor) {
      throw new Error("Incomplete evidence log continuation");
    }
    chunks.push(page.text);
    offset = end;
    total = page.total;
    cursor = page.nextCursor;
  }
  // A detail pin contains native JSON, not the Baboon event encoding.
  const value: unknown = JSON.parse(chunks.join(""), (key, field: unknown, context?: { source?: string }) =>
    key === "revision" && typeof field === "number" && context?.source && /^[0-9]+$/.test(context.source)
      ? BigInt(context.source) : field);
  if (value === null || typeof value !== "object" || Array.isArray(value)) throw new Error("Invalid evidence log detail");
  return value as Record<string, unknown>;
}

export async function readEvidence(client: LogReader, project: string, root: string, event: Event): Promise<EvidenceRecord | undefined> {
  if (event.type_ !== "log" || event.project !== project || event.taskId !== root) throw new Error("Wrong evidence log scope");
  if (!taggedEvidence(event.evidence)) return undefined;
  const preview = event.evidence;
  let encodedEvidence = preview;
  let workingRevision: unknown = event.workingRevision;
  let recordedAt: unknown = event.recordedAt;
  let author: unknown = event.author && { kind: event.author.kind, agent: event.author.agent, session: event.author.session };
  if (event.truncated) {
    if (!event.cursor) throw new Error("Missing evidence log continuation");
    const pinned = await detail(client, project, root, event.cursor);
    if (pinned.type !== "log" || pinned.project !== project || pinned.task_id !== root || pinned.event_id !== event.eventId
      || pinned.revision !== event.revision || typeof pinned.evidence !== "string" || !pinned.evidence.startsWith(preview)) {
      throw new Error("Wrong evidence log detail");
    }
    encodedEvidence = pinned.evidence;
    workingRevision = pinned.working_revision;
    recordedAt = pinned.recorded_at;
    author = pinned.author;
  } else if (event.cursor !== undefined) {
    throw new Error("Unexpected evidence log continuation");
  }
  const manifest = decodeEvidence(encodedEvidence);
  const provenance = { project, taskId: root, eventId: event.eventId, revision: event.revision, recordedAt,
    author, encodedEvidence } as EvidenceProvenance;
  validateProvenance(provenance);
  if (manifest.project !== project || manifest.root !== root || (workingRevision !== undefined && workingRevision !== manifest.revision)) {
    throw new Error("Wrong evidence manifest scope or revision");
  }
  return { manifest, provenance };
}
