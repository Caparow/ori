import assert from "node:assert/strict";
import test from "node:test";
import { visibleWidth } from "@earendil-works/pi-tui";
import { input, Answer_Choice, ArtifactService, Author, DecisionService, FlowService, TaskService, TextChange } from "ori-api";
import { initialRoute } from "../dist/ui/browse.js";
import { inspect } from "../dist/ui/inspect.js";
import { detailColumns, render } from "../dist/ui/render.js";
import { drawPreview, previewHeading, previewOf } from "../dist/ui/preview.js";
import { budgetDetail, budgetList } from "../dist/ui/vocabulary.js";
import { fixture, until } from "../../tests/fixture.mjs";
import { attentionProject, projectStatus, searchHit, servedPage, add, browse, back, clickCell, enter, fakeTheme, frame, owner, scrollPreview, startFlow, ui } from "./ui-support.mjs";

const AGENT = new Author("agent", "beacon-agent", "s1");
const UNREADABLE = { word: "Unreadable", glyph: "!", role: "error" };
const FOOTER = ["open", "move", "answer", "actions", "close-pi"].map(id => ({ id }));

// The long hint outlasts the record's own: two footer rows drop "answer", one row drops "open" as well.
const LONG_FOOTER = [{ id: "open" }, { id: "answer" }, { id: "bksp", label: "back ".repeat(15).trim() },
  { id: "keys" }, { id: "close-pi" }];

// The screen of a list with one record selected and its detail read.
async function selected(fx, view, wanted, overrides) {
  const route = { ...initialRoute(fx.project), view, decisions: "all", ...overrides };
  const list = await browse(fx.client, route);
  const index = list.rows.findIndex(typeof wanted === "function" ? wanted : row => row.id === wanted);
  assert(index >= 0, list.rows.map(row => row.id).join());
  return {
    presentation: "inline", projects: [undefined, fx.project], registered: [fx.project], attention: {}, decisions: {}, unreadable: new Set(),
    page: { route, list, index, reader: { scroll: 0 }, expanded: false }, detail: await inspect(fx.client, list.rows[index], false),
    online: true, busy: false, frame: undefined, message: "", footer: FOOTER, recordHints: [0, 2, 3],
  };
}

// The lines of the details beside the list, without the empty ones at the end.
function panel(screen, width = 100, height = 40) {
  const drawn = frame(screen, width, height);
  const list = width - 7 - detailColumns(width - 7);
  const footer = drawn.rows.findLastIndex(row => row.startsWith("│ ──"));
  const lines = drawn.rows.slice(4, footer).map(row => row.slice(list + 5, -2).trimEnd());
  while (lines.at(-1) === "") lines.pop();
  return { ...drawn, lines, list };
}

const fact = (label, value) => label.padEnd(12) + value;

test("a wide project name is whole only when its last cell fits", () => {
  const row = { target: { kind: "task" }, title: "Pier", chip: { word: "Open", role: "text" } };
  const preview = previewOf({ row, project: "港口", detail: undefined, loading: false, rows: 40, below: false });
  const width = visibleWidth(fact("project", "港口"));
  const draw = columns => drawPreview(fakeTheme("plain"), preview, columns, undefined);
  assert(draw(width).whole.has("project"));
  assert(!draw(width - 1).whole.has("project"));
});

test("a defect shows its facts in the order of the standalone preview, then what they leave out", async t => {
  const fx = await fixture(t);
  const { client, project } = fx;
  const root = await add(client, project, "Outer harbour");
  const pier = await add(client, project, "Pier", { parent: root.id });
  const defect = await add(client, project, "Beacon lamp fails after a power cut and stays dark until morning", {
    parent: pier.id, type: "defect", status: "blocked", severity: "high", blocking: true, tags: ["api", "lamp"],
    assignee: new TextChange("beacon-agent"), next: new TextChange("Replace the relay"), acceptance: "The lamp restarts",
    desc: "The lamp stays dark.\n\n  **The relay** clicks twice and then the voltage drops." });
  for (const [title, status] of [["Order parts", "closed"], ["Fit parts", "planned"]]) {
    await add(client, project, title, { parent: defect.id, status, ...(status === "closed" ? { disposition: "completed" } : {}) });
  }
  await add(client, project, "Which relay?", { parent: defect.id, type: "decision", options: ["a", "b"] });
  const { lines } = panel(await selected(fx, "Tasks", defect.id));
  const rule = lines.indexOf("─".repeat(38));
  assert.deepEqual(lines.slice(0, rule), [
    "── PREVIEW · " + defect.id + " ──",
    "Beacon lamp fails after a power cut",
    "and stays dark until morning",
    fact("status", "Blocked · Defect"),
    fact("project", "project"),
    fact("path", "Outer harbour / Pier"),
    fact("assignee", "beacon-agent"),
    fact("tags", "#api #lamp"),
    fact("needs input", "Yes"),
    fact("severity", "High"),
    fact("blocking", "Yes"),
    fact("description", "The lamp stays dark. **The"),
    fact("", "relay** clicks twice and"),
    fact("", "then the voltage drops."),
    fact("next", "Replace the relay"),
    fact("progress", "[1/2]"),
    fact("decisions", "1 open in this branch"),
  ]);
  const rest = lines.slice(rule + 1).join(" ").replace(/ +/g, " ");
  for (const text of ["Acceptance", "The lamp restarts", "Subtask", "Order parts", "Which relay?", "Parent"]) assert(rest.includes(text), text + "\n" + rest);
  assert(!/Description|Next step|Assignee|Severity|Blocking|Tags|Open decisions/.test(rest), rest);
});

test("a waiting flow shows its state with the rounds used, then the key it waits for", async t => {
  const fx = await fixture(t);
  const { client, project } = fx;
  const { task } = await startFlow(client, project, "Survey", "harbour-master");
  const lines = async () => panel(await selected(fx, "Tasks", task.id)).lines;
  const flow = all => all.slice(all.findIndex(line => line.startsWith("flow")));
  assert.deepEqual(flow(await lines()).slice(0, 2), [fact("flow", "◐ Waiting"), fact("wait", "await: harbour-master")]);
  const adopt = cap => client.flows.flowBudgetAdoptJson(input(FlowService.methods.flowbudgetadopt.In, { project, task: task.id, author: owner, cap, used: 3n, deadline: undefined }));
  await adopt(8n);
  assert.equal(flow(await lines())[0], fact("flow", "◐ Waiting 3/8r"));
  const screen = await selected(fx, "Tasks", task.id);
  screen.detail.flow = screen.detail.flow.with({ budget: screen.detail.flow.budget.with({ cap: undefined }) });
  assert.equal(flow(panel(screen).lines)[0], fact("flow", "◐ Waiting 3r"));
  const quiet = await add(client, project, "Quiet");
  assert(!panel(await selected(fx, "Tasks", quiet.id)).lines.some(line => /^(flow|wait|blocking|needs input|path|progress)/.test(line)));
});

test("tags take two lines at most and stay whole below", async t => {
  const fx = await fixture(t);
  const tags = Array.from({ length: 9 }, (_, i) => "harbour-tag-" + i);
  const task = await add(fx.client, fx.project, "Tagged", { tags });
  const { lines } = panel(await selected(fx, "Tasks", task.id));
  const first = lines.findIndex(line => line.startsWith("tags"));
  assert(lines[first + 1].endsWith("…"), lines.join("\n"));
  assert.match(lines[first + 2], /^─+$/);
  assert.deepEqual(lines.slice(first + 3).join(" ").match(/#harbour-tag-\d+/g), tags.map(tag => "#" + tag));
});

const OPTIONS = ["North pier", "South pier with a very long explanation of why", "East", "West", "Centre", "Both", "Neither"];

test("an open decision lists its first options, three in a short pane and five in a tall one", async t => {
  const fx = await fixture(t);
  const { client, project } = fx;
  const decision = await add(client, project, "Which pier?", { type: "decision", options: OPTIONS, author: AGENT, desc: "Weather decides. ".repeat(6).trim() });
  const screen = await selected(fx, "Decisions", decision.id);
  screen.now = new Date(screen.detail.record.task.createdAt);
  for (const [height, shown] of [[24, 3], [40, 5]]) {
    const { lines, hits, list } = panel(screen, 100, height);
    const options = [fact("[1]", "North pier  Recommended"), fact("[2]", "South pier with a very lo…"), fact("[3]", "East"), fact("[4]", "West"), fact("[5]", "Centre")];
    assert.deepEqual(lines.slice(0, 6 + shown), [
      "── PREVIEW · " + decision.id + " ──",
      "Which pier?",
      fact("status", "Open · Decision"),
      fact("project", "project"),
      fact("asked by", "beacon-agent · just now"),
      fact("description", "Weather decides. Weather …"),
      ...options.slice(0, shown),
    ], String(height));
    assert.equal(lines[6 + shown], OPTIONS.length - shown + " more options · Enter open");
    const choices = hits.filter(hit => hit.target.kind === "choice");
    assert.deepEqual(choices.map(hit => [hit.x, hit.y, hit.width, hit.height, hit.target.index]),
      Array.from({ length: shown }, (_, i) => [list + 5, 10 + i, 38, 1, i]));
  }
  const tall = panel(screen).lines.join("\n");
  assert.equal(tall.match(/Weather decides/g).length > 2, true, tall);
});

test("an answered decision shows the answer, who gave it and why, then the options with the chosen one", async t => {
  const fx = await fixture(t);
  const { client, project } = fx;
  const decision = await add(client, project, "Which pier?", { type: "decision", options: ["North", "South"] });
  await client.decisions.taskAnswerJson(input(DecisionService.methods.taskanswer.In,
    { project, task: decision.id, author: owner, answer: new Answer_Choice(2n), reason: "Less wind", ifRevision: undefined, requestKey: undefined }));
  const { lines } = panel(await selected(fx, "Decisions", decision.id));
  assert.deepEqual(lines.slice(2, 9), [fact("status", "Answered · Decision"), fact("project", "project"),
    fact("answer", "South"), fact("by", "You"), fact("reason", "Less wind"), fact("[1]", "North"), fact("[2]", "South  Chosen")]);
  assert(!lines.slice(9).some(line => /Answer #2|Reason/.test(line)), lines.join("\n"));
});

test("an archived branch says so directly after its status", async t => {
  const fx = await fixture(t);
  const { client, project } = fx;
  const root = await add(client, project, "Lagoon", { status: "in-progress" });
  await client.tasks.taskArchiveJson(input(TaskService.methods.taskarchive.In, { project, task: root.id, author: owner, archiveDisposition: "completed" }));
  const { lines } = panel(await selected(fx, "Tasks", root.id, { tasks: "archived" }));
  assert.deepEqual(lines.slice(2, 8), [fact("status", "Closed · Task"), fact("read only", "Historical branch"),
    fact("archived", "Archived as Completed by"), fact("", "You. It returns as In"), fact("", "progress."), fact("project", "project")]);
});

test("an event shows its sentence, project and category before its fields", async t => {
  const fx = await fixture(t);
  const task = await add(fx.client, fx.project, "Dredge the basin");
  const { lines } = panel(await selected(fx, "Timeline", task.id));
  assert.deepEqual(lines.slice(0, 5), ["── EVENT · " + task.id + " ──", "You created " + task.id, fact("project", "project"), fact("category", "Task created"), "─".repeat(38)]);
  assert.match(lines[5], /^When {8}\d{4}-/);
});

test("a path without its first ancestors starts with an ellipsis, also when it is too long", async t => {
  const fx = await fixture(t);
  let parent;
  for (let i = 0; i < 6; i++) parent = (await add(fx.client, fx.project, "Harbour level " + i, parent ? { parent } : {})).id;
  const leaf = await add(fx.client, fx.project, "Leaf", { parent });
  const screen = await selected(fx, "Tasks", leaf.id);
  const path = width => panel(screen, width).lines.find(line => line.startsWith("path"));
  assert.equal(path(100), fact("path", "… / Harbour level 5"));
  assert.equal(path(200), fact("path", "… / Harbour level 4 / Harbour level 5"));
  const short = panel({ ...screen, detail: { ...screen.detail, record: { ...screen.detail.record, task: screen.detail.record.task.with({ ancestors: screen.detail.record.task.ancestors.slice(-1), ancestorsOmitted: 5n }) } } });
  assert.equal(short.lines.find(line => line.startsWith("path")), fact("path", "… / Harbour level 5"));
});

test("a parent's title too long for the path keeps both its ends", async t => {
  const fx = await fixture(t);
  const parent = await add(fx.client, fx.project, "Harden beacon telemetry ingestion");
  const leaf = await add(fx.client, fx.project, "Leaf", { parent: parent.id });
  const path = panel(await selected(fx, "Tasks", leaf.id)).lines.find(line => line.startsWith("path"));
  assert.match(path, /^path {8}Harden \S+… ?\S+ ingestion$/);
});

test("before its detail is read a record shows what the list knows", async t => {
  const fx = await fixture(t);
  const task = await add(fx.client, fx.project, "Lamp", { type: "defect", severity: "low", desc: "Later" });
  const screen = { ...await selected(fx, "Tasks", task.id), detail: undefined, busy: true };
  assert.deepEqual(panel(screen).lines, ["── PREVIEW · " + task.id + " ──", "Lamp", fact("status", "Planned · Defect"), fact("project", "project"),
    fact("severity", "Low"), "Loading selected task…"]);
});

test("under the list the fact that matters most comes first", async t => {
  const fx = await fixture(t);
  const { client, project } = fx;
  const root = await add(client, project, "Harbour");
  const plain = await add(client, project, "Plain");
  const child = await add(client, project, "Child", { parent: root.id });
  const next = await add(client, project, "Next", { parent: root.id, next: new TextChange("Paint it") });
  const { task: waiting } = await startFlow(client, project, "Survey", "crew");
  const open = await add(client, project, "Which?", { type: "decision", options: ["North", "South"] });
  const leading = async (view, id) => {
    const { rows } = frame(await selected(fx, view, id), 80, 24);
    return rows[rows.findIndex(row => row.includes("── PREVIEW")) + 2].slice(2, -2).trimEnd();
  };
  assert.equal(await leading("Tasks", plain.id), fact("status", "Planned · Task"));
  assert.equal(await leading("Tasks", child.id), fact("path", "Harbour"));
  assert.equal(await leading("Tasks", next.id), fact("next", "Paint it"));
  assert.equal(await leading("Tasks", waiting.id), fact("wait", "await: crew"));
  assert.equal(await leading("Decisions", open.id), fact("[1]", "North  Recommended"));
});

test("the keys of the record stand in the details only where the footer leaves them out", async t => {
  const fx = await fixture(t);
  const decision = await add(fx.client, fx.project, "Which?", { type: "decision", options: ["North", "South"] });
  const screen = await selected(fx, "Decisions", decision.id);
  const inline = panel(screen, 100, 14);
  assert(!inline.lines.some(line => line.includes("w write answer")), inline.lines.join("\n"));
  // Hints too long for the footer lose their middle ones first; the record's own move to the last line of the details.
  const long = { ...screen, footer: LONG_FOOTER, recordHints: [0, 1] };
  const drawn = panel(long, 100, 24);
  assert(!drawn.rows.slice(-3).some(row => row.includes("w write answer")), drawn.rows.join("\n"));
  assert.equal(drawn.lines.at(-1), "w write answer");
  assert.deepEqual(drawn.at("w write answer"), { kind: "hint", index: 1 });
});

test("a click on the path opens the parent and a click on an option opens the decision", async t => {
  const fx = await fixture(t);
  const root = await add(fx.client, fx.project, "Harbour", { status: "in-progress" });
  await add(fx.client, fx.project, "Pier", { parent: root.id });
  await add(fx.client, fx.project, "Which way?", { type: "decision", options: ["north", "south"] });
  const view = ui(t, fx, { currentProject: () => fx.project });
  const click = text => {
    const lines = view.screen().split("\n");
    const y = lines.findIndex(line => line.includes(text));
    assert(y >= 0, text + "\n" + view.screen());
    clickCell(view.pane, { x: visibleWidth(lines[y].slice(0, lines[y].indexOf(text))), y, width: 106, height: lines.length, button: "left" });
  };
  await view.ready("Which way?");
  view.send("4");
  await view.ready("Pier");
  view.send("j");
  await view.ready("path        Harbour");
  click("path        Harbour");
  await view.ready(root.id + "  ·  ");
  assert(!view.screen().includes("PREVIEW"), view.screen());
  view.send(back, "2");
  await view.ready("[2]         south");
  click("[2]         south");
  await view.ready("1–9 choose");
  assert(!view.screen().includes("▸"), view.screen());
});

test("a title cut to two lines stands whole below the facts", async t => {
  const fx = await fixture(t);
  const title = "Pier ".repeat(60) + "ends-here?";
  const task = await add(fx.client, fx.project, title, { type: "decision", options: ["yes", "no"] });
  const view = ui(t, fx, { rows: 20 });
  await view.ready("PREVIEW");
  await view.ready("[1]");
  assert(!view.screen().includes("ends-here?"), view.screen());
  scrollPreview(view.pane, 16);
  assert(view.screen().includes("ends-here?"), view.screen());
  const full = panel(await selected(fx, "Decisions", task.id), 100, 64).lines;
  assert(full.join(" ").replace(/ +/g, " ").includes(title), full.join("\n"));
  view.send(enter);
  assert(!view.screen().includes("PREVIEW"));
});

test("the facts are coloured by their meaning and their labels muted", async t => {
  const fx = await fixture(t);
  const task = await add(fx.client, fx.project, "Lamp", { type: "defect", status: "blocked", severity: "high", blocking: true, tags: ["api"] });
  const theme = fakeTheme("truecolor");
  const text = render(await selected(fx, "Tasks", task.id), theme, 100, 40).lines.join("\n");
  const paint = (role, value) => theme.fg(role, value);
  for (const part of [theme.fg("accent", theme.bold("── PREVIEW · " + task.id + " ──")), paint("muted", "status".padEnd(12)) + paint("error", "Blocked") + paint("muted", " · Defect"),
    paint("muted", "#") + paint("text", "api"), theme.fg("error", theme.bold("High")), paint("error", "Yes")]) assert(text.includes(part), JSON.stringify(part));
});

test("the line that counts the other options opens the decision, and the wheel over it scrolls the details", async t => {
  const fx = await fixture(t);
  await add(fx.client, fx.project, "Which pier?", { type: "decision", options: OPTIONS, desc: "Weather decides. ".repeat(30) });
  const view = ui(t, fx, { rows: 22 });
  await view.ready("more options");
  const more = () => {
    const lines = view.screen().split("\n");
    return { x: 70, y: lines.findIndex(line => line.includes("4 more options · Enter open")), width: 106, height: lines.length, button: "left" };
  };
  const before = more();
  view.pane.handleMouse({ ...before, type: "wheel", wheelDelta: 1 });
  assert.equal(more().y, before.y - 1);
  clickCell(view.pane, more());
  await view.ready("1–9 choose");
});

const RULE = /^─+$/;
// The heading, title and facts of the details, up to the rule.
function facts(screen, width = 200) {
  const { lines } = panel(screen, width);
  const rule = lines.findIndex(line => RULE.test(line));
  return rule < 0 ? lines : lines.slice(0, rule);
}

for (const [key, shown, body] of [
  [undefined, "Reply", "Reply"],
  ["crew", "await: crew — Reply", "await: crew  Reply"],
]) test("Flow preview and reader show the wait reason " + (key ? "with a key" : "without a key"), async () => {
  const project = "/one";
  const flow = { project, taskId: "A", title: "Survey", state: "waiting", revision: 1n, wait: { key, reason: "Reply" },
    openPasses: [], with(fields) { return { ...this, ...fields }; } };
  const client = {
    projects: { projectStatusJson: async () => projectStatus({ projects: [], counts: { attention: 1n } }) },
    flows: { flowListJson: async () => servedPage([flow]), flowStatusJson: async () => ({ flow }) },
    activity: { timelineJson: async () => servedPage([]) },
  };
  const screen = await selected({ project, client }, "Flows", "A");
  const preview = input => facts(input).find(line => line.startsWith("wait "));
  const reader = screen.detail.sections.find(section => section.label === "Waiting for");
  assert.deepEqual([preview({ ...screen, detail: undefined, busy: true }), preview(screen), reader.body],
    [fact("wait", shown), fact("wait", shown), body]);
});

test("a flow opens with its own heading, then state, budget, deadline, passes, wait, checkpoint and project", async t => {
  const fx = await fixture(t);
  const { client, project } = fx;
  const { task } = await startFlow(client, project, "Survey the pier", "harbour-master");
  const adopt = (cap, deadline) => client.flows.flowBudgetAdoptJson(input(FlowService.methods.flowbudgetadopt.In, { project, task: task.id, author: owner, cap, used: 3n, deadline: new TextChange(deadline) }));
  await adopt(8n, new Date(2027, 0, 7, 12).toISOString().slice(0, 19) + "Z");
  for (const view of ["Flows", "Needs you"]) {
    const screen = await selected(fx, view, task.id);
    const { flow } = await client.flows.flowStatusJson(input(FlowService.methods.flowstatus.In, { project, task: task.id }));
    assert.deepEqual(facts(screen), ["── FLOW · " + task.id + " ──", "Survey the pier",
      fact("state", "◐ Waiting (r" + flow.revision + ")"), fact("budget", "[███░░░░░░░] 3/8r"), fact("deadline", "Thu 7 Jan"), fact("passes", "0 open"),
      fact("wait", "await: harbour-master — Need harbour-master"), fact("checkpoint", "x"), fact("project", "project")]);
    assert(!panel(screen, 200).lines.some(line => /^(Flow(?! timeline)|Waiting for|Checkpoint)/.test(line)), panel(screen, 200).lines.join("\n"));
    // The hour of the deadline stands below the facts.
    const body = panel(screen, 200).lines.join(" ");
    assert.match(body, /3 of 8 rounds used\s+2027-01-07 12:00/, body);
    const loading = { ...screen, detail: undefined, busy: true };
    assert(facts(loading).includes(fact("passes", "Loading…")), facts(loading).join("\n"));
    assert(facts(loading).includes(fact("wait", "await: harbour-master — Need harbour-master")), facts(loading).join("\n"));
  }
  const theme = fakeTheme("truecolor");
  const text = render(await selected(fx, "Flows", task.id), theme, 200, 40).lines.join("\n");
  for (const [role, value] of [["success", "███"], ["dim", "░░░░░░░"], ["accent", "await: harbour-master — Need harbour-master"], ["muted", "Thu 7 Jan"]]) assert(text.includes(theme.fg(role, value)), role + " " + value);
  const shown = await selected(fx, "Flows", task.id);
  const { flow: read } = shown.detail;
  const flow = Object.create(read, { budget: { value: Object.create(read.budget, { open: { value: 1n } }) } });
  assert(facts({ ...shown, detail: { ...shown.detail, flow } }).includes(fact("budget", "[██▒░░░░░░░] 3/8r")));
  const over = Object.create(read, { budget: { value: Object.create(read.budget, { used: { value: 12n } }) } });
  assert(facts({ ...shown, detail: { ...shown.detail, flow: over } }).includes(fact("budget", "[██████████] 12/8r")));
});

test("a flow that shares a budget names the task that holds it until its rounds are read, and one without a cap shows no meter", async t => {
  const fx = await fixture(t);
  const { client, project } = fx;
  const { task } = await startFlow(client, project, "Survey");
  const child = await add(client, project, "Sound the channel", { parent: task.id, status: "in-progress" });
  await client.flows.flowStartJson(input(FlowService.methods.flowstart.In, { project, task: child.id, author: owner }));
  assert(!facts(await selected(fx, "Flows", child.id)).some(line => line.startsWith("budget")));
  await client.flows.flowBudgetAdoptJson(input(FlowService.methods.flowbudgetadopt.In, { project, task: task.id, author: owner, cap: undefined, used: 3n, deadline: undefined }));
  assert(facts(await selected(fx, "Flows", task.id)).includes(fact("budget", "3r")));
  const shared = await selected(fx, "Flows", child.id);
  assert(facts({ ...shared, detail: undefined }).includes(fact("budget", "shared with " + task.id)));
  assert(facts(shared).includes(fact("budget", "3r")));
});

test("a file opens with its own heading, then storage, revision, versions, size, task and the address of a linked one", async t => {
  const fx = await fixture(t);
  const { client, project } = fx;
  const task = await add(client, project, "Pearl");
  const store = text => client.artifacts.artifactAddJson(input(ArtifactService.methods.artifactadd.In, { project, task: task.id, author: owner, name: "notes.txt", filename: "notes.txt", bytesBase64: Buffer.from(text).toString("base64"), ifRevision: undefined }));
  const { artifact } = await store("twelve bytes");
  const { artifact: map } = await client.artifacts.artifactLinkJson(input(ArtifactService.methods.artifactlink.In, { project, author: owner, name: "map.pdf", location: "https://example.org/map.pdf" }));
  const named = name => row => row.title === name;
  assert.deepEqual(facts(await selected(fx, "Files", named("notes.txt"))), ["── FILE · notes.txt ──", "notes.txt", fact("storage", "stored"), fact("revision", "r" + artifact.revision),
    fact("versions", "1 revision"), fact("size", "12 B"), fact("task", task.id + " Pearl")]);
  const linked = facts(await selected(fx, "Files", named("map.pdf")));
  assert.deepEqual(linked, ["── FILE · map.pdf ──", "map.pdf", fact("storage", "linked"), fact("revision", "r" + map.revision), fact("versions", "1 revision"), fact("size", "—"),
    fact("task", "Project"), fact("source", "https://example.org/map.pdf")]);
});

test("a project opens with its own heading, then its counts and path, or why it cannot be read", async t => {
  const fx = await attentionProject(t);
  const { client, project } = fx;
  await startFlow(client, project, "Survey");
  const row = item => item.target.kind === "project";
  const screen = await selected(fx, "Projects", row, { project: undefined });
  const { key } = screen.page.list.rows[screen.page.index].target;
  const counts = [fact("open roots", "2"), fact("decisions", "1"), fact("blocked", "1"), fact("flows", "1")];
  const shown = () => { const all = facts(screen); const path = all.findIndex(line => line.startsWith("path")); return [...all.slice(0, path), all.slice(path).map(line => line.slice(12)).join("")]; };
  assert.deepEqual(shown(), ["── PROJECT · project ──", "[" + key + "] project", ...counts, project]);
  const item = screen.page.list.rows[screen.page.index];
  item.chip = UNREADABLE;
  item.target = { kind: "project", failure: { cause: "The folder is missing", fix: "Restore the folder" } };
  screen.detail = await inspect(client, item, false);
  assert.deepEqual(shown().slice(0, 4), ["── PROJECT · project ──", "project", fact("error", "The folder is missing"), fact("retry", "Restore the folder")]);
  assert(!panel(screen, 200).lines.some(line => /^(Cause|Fix)/.test(line)));
  screen.page.index = screen.page.list.rows.length - 1;
  screen.detail = { sections: [] };
  assert.deepEqual(facts(screen), ["── PREVIEW ──", "Register project…"]);
});

test("a search hit opens with the heading of its record, then its status and project, then the match", async t => {
  const fx = await fixture(t);
  const { client, project } = fx;
  const task = await add(client, project, "Pearl");
  await client.artifacts.artifactAddJson(input(ArtifactService.methods.artifactadd.In, { project, task: task.id, author: owner, name: "notes.txt", filename: "notes.txt", bytesBase64: Buffer.from("a Pearl").toString("base64"), ifRevision: undefined }));
  // Both sources are indexed after the write.
  await until(async () => (await browse(client, { ...initialRoute(project), view: "Search", query: "Pearl" })).rows.length === 2, "both hits");
  const hit = await selected(fx, "Search", row => row.target.kind === "hit" && row.target.hit.source === undefined, { query: "Pearl" });
  assert.deepEqual(facts(hit), ["── PREVIEW · " + task.id + " ──", "Pearl", fact("status", "Planned · Task"), fact("project", "project")]);
  assert.equal(panel(hit, 200).lines.at(-1), "Match  Pearl");
  const file = await selected(fx, "Search", row => row.target.kind === "hit" && row.target.hit.source !== undefined, { query: "Pearl" });
  assert.deepEqual(facts(file), ["── FILE · notes.txt ──", "notes.txt", fact("task", task.id), fact("project", "project")]);
  assert.equal(panel(file, 200).lines.at(-1), "Match  a Pearl");
  file.page.list.rows[file.page.index].target.hit = searchHit({ artifact: "plan.md", source: "stored", field: "name", text: "plan.md", hit: "plan" });
  assert(facts(file).includes(fact("task", "Project")), facts(file).join("\n"));
});

test("under the list a flow leads with what it waits for or its budget, a file with its versions and a failing project with the way out", async t => {
  const fx = await fixture(t);
  const { client, project } = fx;
  const { task: waiting } = await startFlow(client, project, "Survey", "crew");
  const { task: running } = await startFlow(client, project, "Dredge");
  const { artifact: map } = await client.artifacts.artifactLinkJson(input(ArtifactService.methods.artifactlink.In, { project, author: owner, name: "map.pdf", location: "https://example.org/map.pdf" }));
  const leading = screen => {
    const { rows } = frame(screen, 80, 24);
    return rows[rows.findIndex(row => row.startsWith("│ ── ")) + 2].slice(2, -2).trimEnd();
  };
  assert.equal(leading(await selected(fx, "Flows", waiting.id)), fact("wait", "await: crew — Need crew"));
  assert.equal(leading(await selected(fx, "Flows", running.id)), fact("passes", "0 open"));
  await client.flows.flowBudgetAdoptJson(input(FlowService.methods.flowbudgetadopt.In, { project, task: running.id, author: owner, cap: 8n, used: 3n }));
  assert.equal(leading(await selected(fx, "Flows", running.id)), fact("budget", "[███░░░░░░░] 3/8r"));
  assert.equal(leading(await selected(fx, "Files", row => row.title === "map.pdf")), fact("versions", "1 revision"));
  const failing = await selected(fx, "Projects", row => row.target.kind === "project", { project: undefined });
  failing.page.list.rows[failing.page.index].chip = UNREADABLE;
  failing.page.list.rows[failing.page.index].target = { kind: "project", failure: { cause: "Gone", fix: "Restore the folder" } };
  assert.equal(leading(failing), fact("retry", "Restore the folder"));
});

test("only a decision says who asked", async t => {
  const fx = await fixture(t);
  const task = await add(fx.client, fx.project, "Lamp", { author: AGENT });
  assert(!panel(await selected(fx, "Tasks", task.id)).lines.some(line => line.startsWith("asked by")));
});

test("a title takes two lines, and an open decision five options only in a pane of more than 36 rows", async t => {
  const fx = await fixture(t);
  const decision = await add(fx.client, fx.project, "Which pier takes the northern relay while the southern one is dredged and the lamp is out of service?", { type: "decision", options: OPTIONS });
  const screen = await selected(fx, "Decisions", decision.id);
  const shown = height => panel(screen, 100, height).lines;
  assert.match(shown(40)[2], /…$/);
  assert(shown(40)[3].startsWith("status"), shown(40).join("\n"));
  const options = height => shown(height).filter(line => /^\[\d\]/.test(line)).length;
  assert.deepEqual([36, 37].map(options), [3, 5]);
});

test("a click on the path opens the parent, also when the record has other references", async t => {
  const fx = await fixture(t);
  const parent = await add(fx.client, fx.project, "Harbour");
  const task = await add(fx.client, fx.project, "Pier", { parent: parent.id });
  await add(fx.client, fx.project, "Deck", { parent: task.id });
  await add(fx.client, fx.project, "Which way?", { parent: task.id, type: "decision", options: ["north", "south"] });
  const screen = await selected(fx, "Tasks", task.id);
  const target = panel(screen).at("path        Harbour");
  assert.equal(target.kind, "link");
  assert.equal(screen.detail.sections.filter(section => section.open)[target.index].open.id, parent.id);
});

test("the wait key of a task has the colour of what needs a reply", async t => {
  const fx = await fixture(t);
  const { task } = await startFlow(fx.client, fx.project, "Survey", "crew");
  const theme = fakeTheme("truecolor");
  assert(render(await selected(fx, "Tasks", task.id), theme, 100, 40).lines.join("\n").includes(theme.fg("muted", "wait".padEnd(12)) + theme.fg("accent", "await: crew")));
});

test("details of fewer than five lines give none of them to the keys of the record", async t => {
  const fx = await fixture(t);
  const decision = await add(fx.client, fx.project, "Which?", { type: "decision", options: ["North", "South"] });
  const screen = { ...await selected(fx, "Decisions", decision.id), footer: LONG_FOOTER, recordHints: [0, 1] };
  const lines = height => { const { rows, list } = panel(screen, 100, height); return rows.filter(row => row.slice(list + 2, list + 5) === " │ ").map(row => row.slice(list + 5, -2).trimEnd()); };
  const seen = new Set();
  for (let height = 8; height <= 24; height++) {
    const detail = lines(height);
    seen.add(detail.length);
    assert.equal(detail.some(line => line.includes("w write answer")), detail.length >= 5, String(height));
  }
  assert(seen.has(4) && seen.has(5));
});

test("a cap of no rounds is a cap: the row, the preview and the text show it, without a meter", async t => {
  const fx = await fixture(t);
  const { client, project } = fx;
  const { task } = await startFlow(client, project, "Survey");
  await client.flows.flowBudgetAdoptJson(input(FlowService.methods.flowbudgetadopt.In, { project, task: task.id, author: owner, cap: 0n, used: 2n, deadline: undefined }));
  const screen = await selected(fx, "Flows", task.id);
  assert.match(frame(screen, 80, 40).row(screen.page.index), /● Running 2\/0r *$/);
  assert(facts(screen).includes(fact("budget", "2/0r")), facts(screen).join("\n"));
  assert(facts(await selected(fx, "Tasks", task.id)).includes(fact("flow", "● Running 2/0r")));
  assert.equal(budgetList(2n, 0n), "2/0r");
  assert.equal(budgetList(2n, undefined), "2r");
  assert.equal(budgetDetail(0n, 0n, 0n), "0 of 0 rounds used");
});

test("a heading short of room keeps its form and cuts the name of the file or project, never an ID", () => {
  const heading = (kind, id, width) => previewHeading({ kind, id, title: "", titleLines: 1, facts: [] }, width);
  assert.equal(heading("FILE", "design-book-row-forms.md", 24), "── FILE · design-boo… ──");
  assert.equal(heading("PROJECT", "harbour-operations-and-tidal-survey", 40), "── PROJECT · harbour-operations-and-… ──");
  assert.equal(heading("FILE", "map.pdf", 40), "── FILE · map.pdf ──");
  for (const [width, text] of [[21, "── FLOW · T-1234 ──"], [16, "FLOW · T-1234"], [10, "T-1234"]]) assert.equal(heading("FLOW", "T-1234", width), text);
});
