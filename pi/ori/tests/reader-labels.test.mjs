import assert from "node:assert/strict";
import test from "node:test";
import { join } from "node:path";
import { input, ArtifactService, Coverage, FlowService, TaskService, TextChange } from "ori-api";
import { inspect } from "../dist/ui/inspect.js";
import * as vocabulary from "../dist/ui/vocabulary.js";
const { budgetDetail, chipText, dateTimeLabel } = vocabulary;
const dayHeading = (...args) => vocabulary.dayHeading(...args);
import { activeTask, add, browse, enter, freezeAtLatestEvent, listing, listPane, moveLedger, owner, registerProject, startFlow, ui } from "./ui-support.mjs";
import { fixture } from "../../tests/fixture.mjs";


test("tag inputs normalize ASCII, reject invalid labels and limit distinct tags after deduplication", () => {
  const { parseTags, formatTagList } = vocabulary;
  assert.deepEqual(parseTags("  "), []);
  assert.deepEqual(parseTags(" #V2 , Api.1, #a_B-c, API.1 "), ["a_b-c", "api.1", "v2"]);
  assert.equal(formatTagList(["api", "v2"]), "#api #v2");
  assert.equal(formatTagList([]), "");
  for (const text of ["#", "##api", "_a", "a b", "a,,b", "K", "a".repeat(49)]) {
    assert.throws(() => parseTags(text), /Use lowercase letters, digits/, text);
  }
  const tags = Array.from({ length: 16 }, (_, i) => "tag" + i);
  assert.equal(parseTags([...tags, "#Tag0"].join(",")).length, 16);
  assert.throws(() => parseTags([...tags, "extra"].join(",")), /16/);
});

// A rejected task reads as Rejected, not Closed.
test("a rejection reads as Rejected in the timeline", async t => {
  const fx = await fixture(t);
  const task = await add(fx.client, fx.project, "Doomed", {});
  await fx.client.tasks.taskUpdateJson(input(TaskService.methods.taskupdate.In, {
    project: fx.project, task: task.id, author: owner, status: "closed", reason: "not needed", disposition: "rejected",
  }));
  const rows = (await browse(fx.client, { ...listing, view: "Timeline", project: fx.project })).rows;
  const sentence = rows.map(row => row.title).find(title => title.includes("changed status"));
  assert(sentence, rows.map(row => row.title).join("\n"));
  assert(sentence.includes("changed status from Planned to Rejected on"), sentence);
});

test("a rejected task reopened through the daemon reads as from Rejected to Planned", async t => {
  const fx = await fixture(t);
  const task = await add(fx.client, fx.project, "Doomed", {});
  const update = status => fx.client.tasks.taskUpdateJson(input(TaskService.methods.taskupdate.In, {
    project: fx.project, task: task.id, author: owner, status, reason: "decided", disposition: status === "closed" ? "rejected" : undefined,
  }));
  await update("closed");
  await update("planned");
  const rows = (await browse(fx.client, { ...listing, view: "Timeline", project: fx.project })).rows;
  const sentences = rows.map(row => row.title).filter(title => title.includes("changed status"));
  assert(sentences.some(title => title.includes("changed status from Rejected to Planned on")), sentences.join("\n"));
});

// The detail counts finished rounds; the server's `used` includes the ones in progress.
test("budget detail subtracts the rounds in progress and omits an empty second part", () => {
  assert.equal(budgetDetail(4n, 8n, 1n), "3 of 8 rounds used, 1 in progress");
  assert.equal(budgetDetail(3n, 8n, 0n), "3 of 8 rounds used");
  assert.equal(budgetDetail(4n, undefined, 1n), "3 rounds used, 1 in progress");
  assert.equal(budgetDetail(1n, undefined, 0n), "1 round used");
});

test("flow reader shows finished rounds and the deadline as a date-time", async t => {
  const fx = await fixture(t);
  const { task } = await startFlow(fx.client, fx.project, "Survey run");
  const year = new Date().getFullYear() + 1;
  const deadline = new Date(year, 6, 15, 9, 5, 7).toISOString().slice(0, 19) + "Z";
  const expected = year + "-07-15 09:05";
  await fx.client.flows.flowBudgetAdoptJson(input(FlowService.methods.flowbudgetadopt.In, {
    project: fx.project, task: task.id, author: owner, cap: 8n, used: 3n, deadline: new TextChange(deadline),
  }));
  await fx.client.flows.flowPassReserveJson(input(FlowService.methods.flowpassreserve.In, {
    project: fx.project, task: task.id, author: owner, key: "a", assignment: "Look",
  }));
  const { flow } = await fx.client.flows.flowStatusJson(input(FlowService.methods.flowstatus.In, { project: fx.project, task: task.id }));
  assert.equal(flow.budget.used - flow.budget.open, 3n, "precondition: server used includes the open round");
  const rows = (await browse(fx.client, { ...listing, view: "Flows", project: fx.project })).rows;
  const detail = await inspect(fx.client, rows[0], false);
  const budget = detail.sections.find(section => section.label === "Budget").body;
  assert(budget.includes("3 of 8 rounds used, 1 in progress"), budget);
  assert.equal(dateTimeLabel(deadline), expected);
  assert(budget.includes(dateTimeLabel(deadline)), budget);
  assert(budget.endsWith(expected), budget);
  assert(!budget.includes(deadline), budget);
  assert(!budget.includes(deadline.slice(10)), budget);
});

// A label never shrinks to what another project in scope also matches.
test("narrow rows keep the unambiguous project label", async t => {
  const fx = await fixture(t);
  for (const [parent, key] of [["p", "ATL"], ["x", "XAT"]]) {
    const path = await registerProject(fx, join(fx.dir, parent, "ATL"), key);
    await startFlow(fx.client, path, "Survey run");
    await startFlow(fx.client, path, "Second run", "access-code");
  }
  const view = ui(t, fx, { currentProject: () => undefined });
  await view.ready("Survey run");
  view.send("5");
  await view.ready("Survey run");
  const lines = listPane(view, 106).filter(line => /T-\d/.test(line));
  for (const [prefix, label] of [["ATL-T-", "p/ATL"], ["XAT-T-", "x/ATL"]]) {
    const project = lines.filter(line => line.includes(prefix));
    assert.equal(project.length, 2, lines.join("\n"));
    assert(project.every(line => line.includes(label)), lines.join("\n"));
  }
  assert(!lines.some(line => / ATL(\s|$)/.test(line)), lines.join("\n"));
});

// A linked file has no size; the row keeps revision and age.
test("a linked file row has no size cell and keeps revision and age", async t => {
  const fx = await fixture(t);
  await fx.client.artifacts.artifactLinkJson(input(ArtifactService.methods.artifactlink.In,
    { project: fx.project, author: owner, name: "outside-spec", location: "https://example.invalid/spec.pdf" }));
  const { items: [file] } = await fx.client.artifacts.artifactListJson(input(ArtifactService.methods.artifactlist.In, { project: fx.project }));
  t.mock.timers.enable({ apis: ["Date"], now: Date.parse(file.recordedAt) });
  const rows = (await browse(fx.client, { ...listing, view: "Files", project: fx.project })).rows;
  const { chip } = rows.find(row => row.title === "outside-spec");
  assert(!chipText(chip).includes("Unknown"), chipText(chip));
  assert.match(chip.detail, /^linked {2}r\d+ {2}just now {2}—$/);
});

// Only a project that could not be searched is named; unread sources are counted.
test("a partial search names unreadable projects and counts unavailable sources", async t => {
  const { fx } = await activeTask(t, "Pearl");
  const lost = await registerProject(fx, join(fx.dir, "lost"), "LOST");
  await moveLedger(lost);
  const list = await browse(fx.client, { ...listing, view: "Search", query: "Pearl" });
  const warning = list.warnings.find(item => item.startsWith("Partial search"));
  assert(warning, list.warnings.join("\n"));
  assert(warning.includes(" · lost"), warning);
  assert(!warning.includes("lost unavailable"), warning);
  assert.match(warning, /^Partial search(?: · Unavailable sources: \d+)? · lost(?: · Indexing incomplete)?$/);
});

test("a partial search states the unavailable source count before the project names", async t => {
  const { fx } = await activeTask(t, "Pearl");
  const lost = await registerProject(fx, join(fx.dir, "lost"), "LOST");
  await moveLedger(lost);
  const search = { searchQueryJson: async request => (await fx.client.search.searchQueryJson(request)).with({ partial: true, unavailableCount: 4n }) };
  const client = new Proxy(fx.client, { get: (target, name) => name === "search" ? search : target[name] });
  const list = await browse(client, { ...listing, view: "Search", query: "Pearl" });
  const warning = list.warnings.find(item => item.startsWith("Partial search"));
  assert(warning.startsWith("Partial search · Unavailable sources: 4 · lost"), warning);
});

test("a project with unread sources is counted, not named", async t => {
  const { fx } = await activeTask(t, "Pearl");
  const stub = { search: { searchQueryJson: async request => {
    const page = await fx.client.search.searchQueryJson(request);
    const coverage = Coverage.fromPlain({
      project: fx.project, state: "ready", partial: false, unavailableCount: 2n, pendingFiles: 0n, error: undefined, semanticPending: undefined,
      semanticReady: undefined, semanticError: undefined, generation: undefined, indexedGeneration: undefined, seq: undefined, target: undefined,
      states: undefined, unavailableSources: undefined,
    });
    return page.with({ partial: true, unavailableCount: 2n, coverage: [coverage], nextCursor: undefined });
  } } };
  const client = new Proxy(fx.client, { get: (target, name) => name === "search" ? stub.search : target[name] });
  const list = await browse(client, { ...listing, view: "Search", query: "Pearl" });
  const warning = list.warnings.find(item => item.startsWith("Partial search"));
  assert.equal(warning, "Partial search · Unavailable sources: 2");
});

// Day headings read Today, Yesterday, then a weekday date.
test("day headings read Today, Yesterday and a weekday date", () => {
  const now = new Date(2026, 11, 24, 15, 0);
  const at = (day, hour) => new Date(2026, 11, day, hour, 0).toISOString();
  assert.equal(dayHeading(at(24, 9), now), "Today");
  assert.equal(dayHeading(at(23, 23), now), "Yesterday");
  assert.equal(dayHeading(at(15, 12), now), "Tuesday 15 December");
});

test("the timeline lists today's events under Today", async t => {
  const fx = await fixture(t);
  await add(fx.client, fx.project, "Pearl", {});
  await freezeAtLatestEvent(t, fx);
  const rows = (await browse(fx.client, { ...listing, view: "Timeline", project: fx.project })).rows;
  assert.equal(rows[0].section, "Today");
});

// The first option of an open decision is marked Recommended, as in the web and the TUI.
test("the first option of an open decision is marked Recommended", async t => {
  const fx = await fixture(t);
  await add(fx.client, fx.project, "Which way?", { type: "decision", options: ["north", "south"] });
  const view = ui(t, fx);
  await view.ready("Which way?");
  view.send(enter);
  await view.ready("south");
  const lines = view.screen().split("\n");
  assert(lines.find(line => line.includes("1  north")).includes("Recommended"), view.screen());
  assert(!lines.find(line => line.includes("2  south")).includes("Recommended"), view.screen());
});
