import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import test from "node:test";
import { input, ActivityService, TaskService } from "ori-api";
import { browse, eventSentence } from "../dist/ui/browse.js";
import { add, listing, owner } from "./ui-support.mjs";
import { fixture as daemon } from "../../tests/fixture.mjs";

const fixture = JSON.parse(await readFile(new URL("../../../tests/fixtures/rejected-task.json", import.meta.url), "utf8"));

test("a task rejected and reopened on the daemon reads as the shared fixture expects", async t => {
  const { client, project } = await daemon(t);
  const created = await add(client, project, fixture.task.title, { status: "in-progress" });
  const update = (revision, patch) => client.tasks.taskUpdateJson(input(TaskService.methods.taskupdate.In,
    { project, task: created.id, author: owner, ifRevision: revision, ...patch }));
  const rejected = await update(created.revision, { status: "closed", disposition: "rejected", reason: "not needed" });
  const { rows } = await browse(client, { ...listing, project, view: "Tasks", tasks: "all" });
  assert.equal(rows.find(row => row.id === created.id).chip.word, fixture.expected.task);
  await update(rejected.task.revision, { status: "planned" });
  const events = (await client.activity.timelineJson(input(ActivityService.methods.timeline.In, { project, limit: 10n }))).items
    .filter(event => event.type_ === "status");
  assert.equal(events.length, 2);
  const [reopen, status] = events;
  assert(eventSentence(status).includes(fixture.expected.status_event + " " + created.id), eventSentence(status));
  assert(eventSentence(reopen).includes(fixture.expected.reopen_event + " " + created.id), eventSentence(reopen));
});
