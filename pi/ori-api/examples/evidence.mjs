import { readFile } from "node:fs/promises";
import { pathToFileURL } from "node:url";
import { ActivityService, Author, Daemon, Refusal, TaskService, encodeEvidence, input, readEvidence } from "ori-api";

const LOG_PAGE_BUDGET = 8;

/**
 * @param {import('ori-api').Clients} client
 * @param {import('ori-api').EvidenceManifest} manifest
 * @param {import('ori-api').Author} author
 * @param {bigint} ifRevision
 * @param {string} requestKey
 */
export async function recordAndRead(client, manifest, author, ifRevision, requestKey) {
  if (typeof ifRevision !== "bigint" || ifRevision < 0n || !requestKey?.trim()) throw new Error("A revision guard and request key are required");
  const { project, root: task, revision: workingRevision } = manifest;
  const receipt = await client.tasks.taskLogJson(input(TaskService.methods.tasklog.In, {
    project, task, author, ifRevision, requestKey, workingRevision,
    text: "Supplemental check and verdict evidence", evidence: encodeEvidence(manifest),
  }));
  let cursor;
  let restarted = false;
  for (let read = 0; read < LOG_PAGE_BUDGET; read++) {
    let page;
    try {
      page = await client.activity.timelineJson(input(ActivityService.methods.timeline.In, {
        project, task, event: ["log"], cursor,
      }));
    } catch (error) {
      if (restarted || cursor === undefined || !(error instanceof Refusal) || error.failure.code !== "cursor_stale") throw error;
      restarted = true;
      cursor = undefined;
      continue;
    }
    if (page.unavailable.length) throw new Error("Evidence history is unavailable");
    const event = page.items.find(event => event.eventId === receipt.eventId);
    if (event) {
      if (event.revision !== receipt.revision) throw new Error("The written evidence log revision does not match");
      const record = await readEvidence(client, project, task, event);
      if (!record) throw new Error("The written log did not contain evidence");
      return record;
    }
    cursor = page.nextCursor;
    if (cursor === undefined) throw new Error("The written evidence log was not found in this history");
  }
  throw new Error(`Evidence history search incomplete after ${LOG_PAGE_BUDGET} timeline requests; the write was acknowledged`);
}

if (process.argv[1] && pathToFileURL(process.argv[1]).href === import.meta.url) {
  const [file, guard, requestKey, ...extra] = process.argv.slice(2);
  if (!file || !guard || !/^[0-9]+$/.test(guard) || !requestKey?.trim() || extra.length) {
    throw new Error("Usage: node evidence.mjs MANIFEST.json IF_REVISION REQUEST_KEY");
  }
  const port = process.env.ORI_PORT;
  if (!port) throw new Error("Set ORI_PORT to the daemon you intend to write to");
  const manifest = JSON.parse(await readFile(file, "utf8"));
  const client = new Daemon(port, fetch).client(new AbortController().signal);
  const record = await recordAndRead(client, manifest, new Author("owner", undefined, undefined), BigInt(guard), requestKey);
  const { eventId, revision } = record.provenance;
  console.log(`${eventId} ${revision}`);
}
