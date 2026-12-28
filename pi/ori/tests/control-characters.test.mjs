import assert from "node:assert/strict";
import test from "node:test";
import { CURSOR_MARKER } from "@earendil-works/pi-tui";
import { Author, Daemon, input, ActivityService, ArtifactService, FlowService, TaskService, TextChange } from "ori-api";
import { readTask } from "../dist/ui/ledger.js";
import { fixture } from "../../tests/fixture.mjs";
import { add, down, enter, isSelected, owner, startFlow, ui } from "./ui-support.mjs";

// The daemon refuses control characters in titles, artifact names and project paths. The other ledger text can hold
// them (decision options, link locations, wait keys and reasons, next steps, assignees, agent names), and every line a view
// returns must still be plain text.
const POISON = "a\x1b[2Jb\tc\nd";
const FOLDED = "ab c d";
const WIDTHS = [60, 106, 140];
const CONTROL = /[\x00-\x1f\x7f-\x9f]/;

function assertPlain(view, context) {
  for (const width of WIDTHS) {
    const lines = view.pane.render(width);
    for (const line of lines) assert(!CONTROL.test(line.replaceAll(CURSOR_MARKER, "")), context + " at " + width + ": " + JSON.stringify(line));
  }
}

const LONG_TITLE = "A title long enough to be cut by every list width ".repeat(3).trim();

// A field the daemon dropped would pass every rendering check, so each seeded field is read back first.
async function assertSeeded({ client, project }, { assigned, long, agent, decision, flow }) {
  const read = async task => (await readTask(client, project, task.id)).task;
  const stored = await read(assigned);
  for (const key of ["assignee", "next", "acceptance", "desc"]) assert.equal(stored[key], POISON, key);
  assert.equal((await read(long)).assignee, POISON, "assignee of the long title");
  assert.deepEqual((await readTask(client, project, decision.id)).options, [POISON, "second"]);
  const { flow: waiting } = await client.flows.flowStatusJson(input(FlowService.methods.flowstatus.In, { project, task: flow.task.id }));
  assert.equal(waiting.wait.key, POISON);
  assert.equal(waiting.wait.reason, "Need " + POISON);
  const { items } = await client.activity.timelineJson(input(ActivityService.methods.timeline.In, { project, limit: 50n }));
  assert(items.some(event => event.taskId === agent.id && event.author?.agent === POISON && event.author?.session === POISON), "agent author");
}

async function world(t) {
  const fx = await fixture(t);
  const { client, project } = fx;
  const decision = await add(client, project, "Which?", { type: "decision", options: [POISON, "second"] });
  const assigned = await add(client, project, "Assigned", { status: "in-progress", assignee: new TextChange(POISON), next: new TextChange(POISON), acceptance: POISON, desc: POISON });
  const long = await add(client, project, LONG_TITLE, { status: "in-progress", assignee: new TextChange(POISON) });
  await client.artifacts.artifactLinkJson(input(ArtifactService.methods.artifactlink.In,
    { project, author: owner, name: "Report", location: "https://example.org/" + POISON }));
  const flow = await startFlow(client, project, "Flowing", POISON);
  const agent = (await client.tasks.taskAddJson(input(TaskService.methods.taskadd.In, { project, title: "By agent", type: "task", author: new Author("agent", POISON, POISON) }))).task;
  await assertSeeded(fx, { assigned, long, agent, decision, flow });
  return fx;
}

const CASES = [
  ["Needs you list", [], "await: " + FOLDED],
  ["Decisions reader", ["2", enter], "second"],
  ["Decision options", ["2", enter, "1"], "[1]         " + FOLDED],
  ["Tasks list", ["4"], "Assigned"],
  ["Task reader", [async view => {
    view.send("4");
    await view.ready("Assigned");
    for (let i = 0; i < 4 && !isSelected(view.screen(), "Assigned"); i++) view.send(down);
    view.send(enter);
  }], "Assignee  " + FOLDED],
  ["Timeline list", ["3"], "By agent"],
  ["Timeline reader title", ["3", enter], FOLDED + " created ORI-T-5"],
  ["Timeline reader", ["3", enter], "By          " + FOLDED],
  ["Flows list", ["5"], FOLDED],
  ["Flow reader", ["5", async view => {
    await view.ready("Flowing");
    view.send(enter);
  }], "Need " + FOLDED],
  ["Files list", ["6"], "Report"],
  ["Files reader", ["6", async view => {
    await view.ready("Report");
    view.send(enter);
  }], "Location"],
  ["Palette", [":"], "Assigned"],
  ["Keys", ["4", enter, "?"], "Open"],
  ["Actions menu", ["4", enter, "a"], "Actions  ·"],
];

test("ledger text with control characters renders as plain text in every view", async t => {
  const fx = await world(t);
  for (const [name, keys, expected] of CASES) {
    await t.test(name, async st => {
      const view = ui(st, fx);
      await view.ready("Which?");
      for (const key of keys) {
        if (typeof key === "function") await key(view);
        else view.send(key);
      }
      await view.ready(expected);
      assertPlain(view, name);
    });
  }
});

test("a load failure message with control characters renders as plain text in the list and the notice", async t => {
  const fx = await fixture(t);
  await add(fx.client, fx.project, "Anything", { status: "in-progress" });
  let unavailable = true;
  const daemon = new Daemon(fx.port, async (url, init) => {
    if (url.endsWith("/taskList") && unavailable) throw new Error("refused " + POISON);
    return fetch(url, init);
  });
  const view = ui(t, fx, { client: signal => daemon.client(signal) });
  await view.ready("could not be loaded");
  await view.ready("refused");
  assertPlain(view, "load failure");
  unavailable = false;
  view.send("r");
  await view.ready("Anything");
  unavailable = true;
  view.send("r");
  await view.ready("refused");
  assert(view.screen().includes("Anything"), view.screen());
  assertPlain(view, "refresh failure");
});
