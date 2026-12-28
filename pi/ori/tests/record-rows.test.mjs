import assert from "node:assert/strict";
import test from "node:test";
import { stripTerminalSequences, visibleWidth } from "@earendil-works/pi-tui";
import { initialRoute } from "../dist/ui/browse.js";
import { detailColumns, render } from "../dist/ui/render.js";
import { statusChip } from "../dist/ui/vocabulary.js";
import { projectStatus, searchHit, servedPage, recordSummary, browsedScreen, fakeTheme, frame, timelineEvent } from "./ui-support.mjs";

const HARBOUR = "/workspace/harbour";
const BEACON = "/workspace/beacon";
const theme = fakeTheme("truecolor");
const fg = (role, text) => theme.fg(role, text);

const summary = (project, extra) => ({ project, openTasks: 2n, openDecisions: 1n, blocked: 0n, attention: 0n, ...extra });
const flow = (taskId, state, extra) => ({ project: HARBOUR, taskId, state, title: "Flow " + taskId, revision: 1n, since: "2026-01-01T00:00:00Z", ...extra });

function served({ status = {}, flows = [], roots = [], hits = [], nextCursor, files = [], tasks = [], decisions = [], events = [], projects = [HARBOUR] }) {
  return {
    activity: { timelineJson: async () => servedPage(events) },
    decisions: { taskDecisionsJson: async () => servedPage(status.decisionsOpen ?? decisions) },
    projects: {
      projectListJson: async () => ({ projects }),
      projectStatusJson: async () => projectStatus({ counts: { attention: 0n, openDecisions: BigInt(status.decisionsOpen?.length ?? decisions.length),
        blocked: BigInt(status.blocked?.length ?? 0), waitingFlows: BigInt(flows.length) }, projects: projects.map(path => summary(path)), ...status }),
    },
    flows: { flowListJson: async ({ state, attention }) => servedPage(flows.filter(item => attention ? item.state === attention : state === undefined || item.state === state || (state === "active" && item.state !== "closed"))) },
    tasks: { taskListJson: async ({ attention }) => servedPage(attention === "blocked" ? status.blocked ?? [] : tasks.length ? tasks : roots) },
    artifacts: { artifactListJson: async () => ({ items: files }) },
    search: { searchQueryJson: async () => ({ items: hits, nextCursor, partial: false, unavailableCount: 0n }) },
  };
}

const task = (id, extra) => recordSummary({ project: HARBOUR, id, title: "Task " + id, status: "in-progress", type_: "task", ...extra });
const hoursAgo = hours => new Date(Date.now() - hours * 3_600_000).toISOString();
const needs = {
  status: { decisionsOpen: [task("Q-1", { createdAt: hoursAgo(2) }), task("Q-2", { createdAt: hoursAgo(50) })],
    blocked: [task("T-3", { status: "blocked", severity: "high" }), task("T-4", { status: "blocked" })] },
  flows: [flow("T-14", "waiting", { wait: { key: "crew-reply" }, budget: { used: 3n, cap: undefined, open: 0n } }), flow("T-15", "waiting", { wait: { key: "tide" }, budgetRoot: "T-1" })],
  roots: [task("T-6", { assignee: "beacon-agent" })],
};
const hit = (taskId, taskType, taskStatus) => searchHit({ project: HARBOUR, taskId, taskTitle: "Task " + taskId, taskStatus, taskType, field: "title", text: "Task", hit: taskId });
const fileHit = (artifact, taskId) => searchHit({ project: HARBOUR, taskId, artifact, source: "stored", taskStatus: taskId && "planned", field: "name", text: "Task", hit: artifact });
const artifact = (name, extra) => ({ project: HARBOUR, name, revision: 1n, source: "stored", location: "https://example.org/" + name, size: 12n, sha256: "0123456789abcdef",
  author: { kind: "owner" }, recordedAt: hoursAgo(2), ...extra });
const listWidth = width => width < 100 ? width - 4 : width - 7 - detailColumns(width - 7);
const screenOf = (view, data, project = HARBOUR) =>
  browsedScreen({ ...initialRoute(project ?? undefined), view, query: "Task" }, [], data.projects ?? [HARBOUR], served(data));
const drawn = (screen, width) => render(screen, theme, width, 40).lines.join("\n");

test("the ID and the title of a Needs you row take the role of its section", async () => {
  const screen = await screenOf("Needs you", needs);
  screen.page.index = 1;
  for (const width of [80, 140]) {
    const text = drawn(screen, width);
    for (const [role, ...values] of [["accent", "Q-1", "Task Q-1"], ["error", "T-3", "Task T-3"], ["accent", "T-14", "Flow T-14"], ["text", "T-6", "Task T-6"], ["muted", "beacon-agent"], ["error", "High"], ["error", "Blocked"], ["accent", "await: crew-reply"]]) {
      for (const value of values) assert(text.includes(fg(role, value)), width + " " + role + " " + value);
    }
  }
});

test("a Needs you row is one line with its glyph or flow mark, its title in one column and its own fact at the right", async () => {
  const rows = [/^▌ \? Q-1 {2}Task Q-1 +2 h ago$/, /^ {2}\? Q-2 {2}Task Q-2 +2 d ago$/, /^ {2}T-3 {2}◌ Task T-3 +High$/, /^ {2}T-4 {2}◌ Task T-4 +Blocked$/,
    /^ {2}◐ T-14 Flow T-14 +◐ Waiting · await: crew-reply · 3r$/, /^ {2}◐ T-15 Flow T-15 +◐ Waiting · await: tide$/, /^ {2}T-6 {2}◌ Task T-6 +beacon-agent$/];
  for (const width of [80, 120, 160]) {
    const drawn = frame(await screenOf("Needs you", needs), width, 40);
    const list = listWidth(width);
    rows.forEach((expected, i) => assert.match(drawn.row(i).slice(0, list).trimEnd(), expected, String(width)));
  }
  const all = frame(await screenOf("Needs you", needs, null), 120, 40);
  for (const [index, right] of [[0, " harbour"], [2, " High · harbour"], [4, " ◐ Waiting · await: crew-reply · 3r · harbour"], [6, " beacon-agent · harbour"]]) {
    const text = all.row(index).slice(0, listWidth(120)).trimEnd();
    assert(text.endsWith(right), text);
    assert(!text.slice(0, 20).includes("harbour"), text);
  }
});

const LONG = "Publish the signed release manifest to every relay in the northern harbour";

test("a waiting row shortens its title before its wait key, and in Flows before its budget", async () => {
  const flows = [flow("T-1", "waiting", { title: LONG, wait: { key: "registry-access" }, budget: { used: 3n, cap: 8n, open: 0n } }), flow("T-2", "running", { title: LONG, budgetRoot: "T-1" })];
  for (const project of [HARBOUR, null]) {
    const list = await screenOf("Flows", { flows }, project);
    for (const width of [60, 80, 100, 140]) {
      const drawn = frame(list, width, 40);
      const [waiting, running] = [0, 1].map(index => drawn.row(index).slice(0, listWidth(width)).trimEnd());
      assert.match(waiting, /^▌ ◐ T-1 Publish.*…  (await: )?regis\S* .*3\/8r$/, width + "\n" + waiting);
      assert.match(running, width === 60 || width === 100 ? /^ {2}● T-2 Publish.*… .*→T-1$/ : /^ {2}● T-2 Publish.*… .*● Running →T-1$/, width + "\n" + running);
      assert.equal(waiting.includes("harbour "), project === null, waiting);
    }
    // The word of the state goes before the key is cut, and the project stays.
    assert.match(frame(list, 100, 40).row(0), project === null ? /await: registry-ac\S*… +harbour 3\/8r$/ : /await: registry-ac\S*… +3\/8r$/);
    const needed = await screenOf("Needs you", { flows }, project);
    assert.match(frame(needed, 80, 40).row(0), /^▌ ◐ T-1 Publish the signed rele.*… +(◐ Waiting · )?await: registry-access( · 3\/8r| · harbour) *$/);
    assert.match(frame(needed, 60, 40).row(0), /^▌ ◐ T-1 Publish the .*… +await: registry-ac\S*( · harbour)? *$/);
  }
});

test("the rows of Needs you, Flows, Search and Projects take one line and those of Files two, at every width", async () => {
  const flows = [flow("T-1", "waiting", { title: LONG, wait: { key: "registry-access" } }), flow("T-2", "running")];
  const hits = [hit("T-1", "task", "planned"), { ...hit("T-2", "task", "closed"), taskArchived: true }, fileHit("report.md", "T-1"), fileHit("plan.md", undefined)];
  const files = [artifact("report.md", { taskId: "T-1" }), artifact("quarterly-harbour-report.md", { source: "linked", sha256: undefined, size: undefined })];
  for (const [view, height] of [["Needs you", 1], ["Flows", 1], ["Search", 1], ["Projects", 1], ["Files", 2]]) for (const project of view === "Files" ? [HARBOUR] : [HARBOUR, null]) {
    const screen = await screenOf(view, { ...needs, flows, hits, files }, project);
    const expected = { "Needs you": 6, Flows: flows.length, Search: hits.length, Projects: 2, Files: files.length };
    assert.equal(screen.page.list.rows.length, expected[view], view);
    for (let width = 24; width <= 200; width += 4) {
      const { hits: targets, lines } = render(screen, theme, width, 40);
      assert(lines.every(line => visibleWidth(line) === width), view + " " + width);
      const rows = targets.filter(({ target }) => target.kind === "row");
      assert.equal(rows.length, screen.page.list.rows.length, view + " " + width);
      for (const row of rows) assert.equal(row.height, height, view + " " + width);
    }
  }
});

test("a file row gives name, owner, kind, revision, age and size, then author and hash, and moves the facts down when short of room", async () => {
  const files = [artifact("report.md", { taskId: "T-1" }), artifact("map.pdf", { source: "linked", sha256: undefined, size: undefined })];
  const screen = await screenOf("Files", { files });
  const lines = width => {
    const { rows, hits: targets } = frame(screen, width, 40);
    const { y } = targets.find(({ target }) => target.kind === "row" && target.index === 0);
    return [0, 1, 2, 3].map(i => rows[y + i].slice(2, 2 + listWidth(width)).trimEnd());
  };
  const [first, second, third, fourth] = lines(80);
  assert.match(first, /^▌ report\.md +T-1 {2}stored {2}r1 {2}2 h ago {2}12 B$/);
  assert.match(second, /^▌ You · sha256:01234567$/);
  assert.match(third, /^ {2}map\.pdf +Project {2}linked {2}r1 {2}2 h ago {5}—$/);
  assert.equal(fourth, "  You · https://example.org/map.pdf");
  const narrow = lines(44);
  assert.match(narrow[0], /^▌ report\.md +T-1$/);
  assert.match(narrow[1], /^▌ stored {2}r1 {2}2 h ago {2}12 B · You/);
});

test("a flow row shows its own rounds, the task whose budget it shares, or a dash", async () => {
  const flows = [flow("T-5", "waiting", { wait: { key: "tide" } }), flow("T-1", "running", { budget: { used: 3n, cap: 8n, open: 0n } }),
    flow("T-2", "running", { budget: { used: 3n, cap: undefined, open: 0n } }), flow("T-3", "running", { budgetRoot: "T-1" }), flow("T-4", "running")];
  const screen = await screenOf("Flows", { flows });
  const row = index => frame(screen, 80, 40).row(index).trimEnd();
  const ends = ["  await: tide", "● Running 3/8r", "● Running 3r", "● Running →T-1", "● Running —"];
  ends.forEach((end, i) => assert(i ? row(i).endsWith(end) : row(i).includes(end + " "), row(i)));
  assert(row(0).endsWith("◐ Waiting —"), row(0));
  assert.match(row(1), /^ {2}● T-1 Flow T-1 /);
  const text = drawn(screen, 80);
  const used = fg("text", theme.bold("3"));
  for (const part of [fg("success", " Running") + " " + used + fg("muted", "/8r"), used + fg("muted", "r"), fg("muted", "→T-1"), fg("muted", "—"),
    fg("muted", "T-1"), fg("text", "Flow T-1")]) assert(text.includes(part), JSON.stringify(part));
});

test("a search hit has a muted ID, its state as a word and its title in one column", async () => {
  const screen = await screenOf("Search", { hits: [hit("T-0", "task", "planned"), hit("M-1", "milestone", "in-progress"), hit("D-2", "defect", "planned"), hit("Q-3", "decision", "planned")] });
  const text = drawn(screen, 80);
  for (const id of ["M-1", "D-2", "Q-3"]) assert(text.includes(fg("muted", id)), id);
  assert(text.includes(fg("accent", "Open")), text);
  const row = index => frame(screen, 80, 40).row(index).trimEnd();
  assert.match(row(3), /^ {2}Q-3 {3}Task Q-3 +Open$/);
  assert.match(row(2), /^ {2}D-2 ◌ Task D-2 +Planned$/);
  const files = await screenOf("Search", { hits: [fileHit("report.md", "T-1"), fileHit("plan.md", undefined)] }, null);
  assert.match(frame(files, 80, 40).row(0), /^▌ T-1 · report\.md +harbour *$/);
  assert.match(frame(files, 80, 40).row(1), /^ {2}Project · plan\.md +harbour *$/);
  // Beside a task a file leaves the status column empty.
  const mixed = frame(await screenOf("Search", { hits: [hit("T-1", "task", "closed"), fileHit("report.md", "T-1")] }), 80, 40);
  assert.match(mixed.row(0), / Closed *$/);
  assert.match(mixed.row(1), /report\.md *$/);

  const project = "/workspace/projA";
  const hits = ["T-1", "T-2"].map(id => ({ ...hit(id, "task", "in-progress"), project, taskTitle: "Harbour ".repeat(12) }));
  const results = async nextCursor => frame(await screenOf("Search", { projects: [project], hits, nextCursor }, null), 110, 40);
  const complete = await results(undefined);
  const paged = await results("next");
  assert.match(complete.row(0), /projA +In progress/);
  for (const index of [0, 1]) assert.equal(paged.row(index), complete.row(index));
  assert.equal(paged.row(0).indexOf("In progress"), paged.row(1).indexOf("In progress"));
  assert.doesNotMatch(complete.rows.join("\n"), /Load more/);
  assert.match(paged.row(2), /Load more/);
});

test("a project row reads key, name, path and counts, and one that cannot be read is in the failure colour", async () => {
  const lost = "/workspace/lost";
  const projects = [HARBOUR, BEACON, lost];
  const status = { projects: [summary(HARBOUR, { key: "HRB", flowStates: { running: 1n, paused: 1n, closed: 1n } }),
    summary(BEACON, { key: "BCN", openTasks: 12n, openDecisions: 0n, flowStates: { waiting: 1n } }),
    { project: lost, error: { message: "gone", fix: "restore it" } }] };
  const screen = await screenOf("Projects", { status, projects }, null);
  const row = index => frame(screen, 140, 40).row(index).trimEnd();
  assert.match(row(0), /^▌ \[HRB\] harbour {1,2}\/workspace\/harbour +2 open · {2}1 dec · {2}2 flows$/);
  assert.match(row(1), /^ {2}\[BCN\] beacon {2,3}\/workspace\/beacon +12 open · {2}0 dec · {3}1 flow$/);
  assert.match(row(2), /! Unreadable$/);
  const text = drawn(screen, 140);
  for (const part of [fg("muted", "[BCN]"), fg("text", "beacon"), fg("muted", BEACON), fg("error", "lost"), fg("error", "!")]) assert(text.includes(part), JSON.stringify(part));
  for (let width = 24; width <= 200; width++) {
    const failing = frame(screen, width, 40).row(2).slice(0, listWidth(width)).trimEnd();
    assert.match(failing, /lost.* !( Unreadable)?$/, width + "\n" + failing);
    assert.equal(failing.endsWith("Unreadable"), width >= 32, width + "\n" + failing);
  }
  for (let width = 49; width <= 60; width++) assert.match(frame(screen, width, 40).row(0).trimEnd(), / 2 open · {2}1 dec · {2}2 flows$/, "the path goes before the counts at " + width);
  const keyed = await screenOf("Projects", { status: { projects: [{ project: lost, key: "FIRETETHER", error: { message: "gone", fix: "restore it" } }] }, projects: [lost] }, null);
  for (let width = 24; width <= 60; width++) assert.match(frame(keyed, width, 40).row(0).slice(0, listWidth(width)).trimEnd(), / !( Unreadable)?$/, String(width));
});

test("a project row keeps the widest counts in their columns even after scrolling", async () => {
  const counts = (path, openTasks, openDecisions, running) => summary(path, { openTasks, openDecisions, flowStates: { running } });
  const projects = [
    counts("/a", 101n, 2n, 0n), counts("/b", 1n, 13n, 1n), counts("/c", 1n, 123n, 2n), counts("/d", 1n, 2n, 123n),
    { project: "/missing", error: { message: "gone", fix: "restore it" } },
    ...Array.from({ length: 30 }, (_, i) => counts("/p" + i, 0n, 0n, 0n)),
  ];
  const screen = await screenOf("Projects", { status: { projects }, projects: projects.map(p => p.project) }, null);
  const columns = ["101 open ·   2 dec ·   0 flows", "  1 open ·  13 dec ·    1 flow",
    "  1 open · 123 dec ·   2 flows", "  1 open ·   2 dec · 123 flows"];
  for (const width of [80, 100, 120, 160]) {
    screen.page.index = 0;
    const list = frame(screen, width, 40);
    columns.forEach((expected, index) => {
      const line = list.row(index).trimEnd();
      assert(line.includes(projects[index].project + " ") && line.endsWith(" " + expected), width + " " + line);
      assert.equal(line.startsWith("▌"), index === 0, line);
    });
    assert.match(list.row(4).trimEnd(), /missing.*! Unreadable$/);
    screen.page.index = projects.length;
    const end = frame(screen, width, 24);
    assert.equal(end.row(3), undefined);
    assert.match(end.row(projects.length - 1).trimEnd(), /\/p29 +0 open ·   0 dec ·   0 flows$/);
    assert.match(end.row(projects.length).trimEnd(), /^▌ Register project…$/);
  }
});

test("a closed flow takes the role of work in progress and a rejected task that of planned work", async () => {
  const flows = [flow("T-0", "running"), flow("T-1", "closed")];
  const text = drawn(await browsedScreen({ ...initialRoute(HARBOUR), view: "Flows", flows: "all" }, [], [HARBOUR], served({ flows })), 80);
  assert(text.includes(fg("text", " Closed")), text);
  const hits = ["T-0", "T-1"].map(id => ({ ...hit(id, "task", "closed"), taskTitle: "Task" }));
  assert(drawn(await screenOf("Search", { hits }), 80).includes(fg("success", "Closed")));
  assert.equal(statusChip("rejected").role, statusChip("planned").role);
});

test("group headings stand between rules in the heading colour and lose the rules first when short of room", async () => {
  const heading = text => fg("accent", theme.bold(text));
  const needsYou = drawn(await screenOf("Needs you", needs), 80);
  for (const label of ["DECISIONS (2)", "BLOCKED (2)", "WAITING ON A REPLY (2)", "IN PROGRESS"]) assert(needsYou.includes(heading("── " + label + " ──")), label);
  const hits = [{ ...hit("T-0", "task", "planned"), taskTitle: "Task", hit: "h" }];
  assert(drawn(await screenOf("Search", { hits }), 80).includes(heading("── Tasks & decisions (1) ──")));
  const narrow = render(await screenOf("Needs you", needs), theme, 24, 40).lines.map(stripTerminalSequences);
  assert(narrow.some(line => line.includes(" WAITING ON A REPLY ")), narrow.join("\n"));
  assert(narrow.every(line => visibleWidth(line) === 24));
});

// Each form with what its row shows, the first to give way first. A part that shows needs every part after it to show too.
const OPERATIONS = "/workspace/harbour-operations-and-tidal-survey";
const LONG_TITLE = "Publish the signed release manifest to crews";
const LONG_FILE = "quarterly-report-of-the-northern-harbour.md";
const waitingFlow = flow("T-1", "waiting", { title: LONG_TITLE, wait: { key: "registry-access" }, budget: { used: 3n, cap: 8n, open: 0n } });
const PROJECT_PART = ["harb"];
const ORDERS = [
  { view: "Tasks", data: { tasks: [task("T-1", { title: LONG, status: "blocked", severity: "high", blocking: true, blocks: ["T-2"], childDone: 1n, childTotal: 2n })] },
    order: [[LONG], ["Blocks"], ["High"], ["[1/2]"], ["Blocked", "[■]"], ["Pub"]] },
  { view: "Decisions", data: { decisions: [task("Q-1", { title: LONG_TITLE, type_: "decision", status: "planned" })] }, order: [[LONG_TITLE], ["Open"], ["Pub"]] },
  { view: "Needs you", data: { flows: [waitingFlow] }, order: [[LONG_TITLE], ["3/8r"], ["◐ Waiting"], PROJECT_PART, ["reg"], ["Pub"]], scoped: ["harb"] },
  { view: "Needs you", data: { status: { decisionsOpen: [], blocked: [task("T-3", { title: LONG_TITLE, status: "blocked", severity: "high" })] } }, order: [[LONG_TITLE], PROJECT_PART, ["High"], ["Pub"]], scoped: ["harb"] },
  { view: "Needs you", data: { status: { decisionsOpen: [task("Q-1", { title: LONG_TITLE, createdAt: hoursAgo(2) })], blocked: [] } }, order: [[LONG_TITLE], ["2 h ago"], ["Pub"]], workspace: ["2 h ago"] },
  { view: "Flows", data: { flows: [waitingFlow] }, order: [[LONG_TITLE], ["◐ Waiting"], PROJECT_PART, ["3/8r"], ["Pub"]], scoped: ["harb"] },
  { view: "Search", data: { hits: [{ ...hit("T-1", "task", "planned"), taskTitle: LONG_TITLE }] }, order: [[LONG_TITLE], PROJECT_PART, ["Planned", "[○]"], ["Pub"]], scoped: ["harb"] },
  { view: "Files", data: { files: [artifact(LONG_FILE, { taskId: "T-1" })] }, order: [[LONG_FILE], ["r1"], ["T-1"], ["qua"]], only: HARBOUR },
  { view: "Projects", data: { projects: [HARBOUR], status: { projects: [summary(HARBOUR, { flowStates: { running: 2n } })] } }, order: [["/workspace/harbour"], ["/w"], ["2 flows"], ["1 dec"], ["2 open"], ["harbour"]], only: null },
  { view: "Projects", data: { projects: [OPERATIONS], status: { projects: [summary(OPERATIONS, { flowStates: { running: 2n } })] } }, order: [["/workspace/"], ["/w"], ["-tidal-survey"], ["2 flows"], ["1 dec"], ["2 open"], ["harb"]], only: null },
  { view: "Projects", data: { projects: [HARBOUR], status: { projects: [{ project: HARBOUR, key: "HRB", error: { message: "gone", fix: "restore it" } }] } }, order: [["/w"], ["Unreadable"], ["!"], ["h"]], only: null },
  { view: "Timeline", data: { events: [timelineEvent("note", { project: HARBOUR, taskId: "T-1", taskTitle: LONG_TITLE, recordedAt: hoursAgo(2) })] }, order: [["Publish"], ["T-1"], ["ad"]] },
];

for (const { view, data, order, scoped = [], workspace = [], only } of ORDERS) {
  for (const project of only === undefined ? [HARBOUR, null] : [only]) {
    test("a row of " + view + (project ? " in a project" : " in all projects") + " gives up its parts in one order: " + order.map(([part]) => part).join(", "), async () => {
      const absent = project ? scoped : workspace;
      const parts = order.filter(forms => !absent.includes(forms[0]));
      const screen = await screenOf(view, data, project);
      const went = new Set();
      for (let width = 24; width <= 200; width++) {
        const lines = frame(screen, width, 40).row(0).split("\n").map(line => line.slice(0, listWidth(width)));
        assert.equal(lines.length, view === "Files" ? 2 : 1, String(width));
        for (const part of absent) assert(!lines[0].includes(part), width + "\n" + lines[0]);
        const shown = parts.map(forms => forms.some(form => lines[0].includes(form)));
        shown.forEach((on, i) => {
          if (!on) went.add(parts[i][0]);
          if (on) parts.slice(i + 1).forEach((later, n) => assert(shown[i + 1 + n], parts[i][0] + " stands without " + later[0] + " at " + width + "\n" + lines[0]));
        });
        if (width === 200) assert(shown.every(Boolean), lines[0]);
      }
      assert(went.has(parts[0][0]), [...went].join());
      if (view === "Timeline") assert.deepEqual([...went], ["Publish"]);
      else if (parts.length >= 3) assert(went.has(parts[1][0]), [...went].join());
    });
  }
}

// The least cells of each match over all widths.
async function leastCells(view, data, project, patterns) {
  const screen = await screenOf(view, data, project);
  const least = patterns.map(() => Infinity);
  for (let width = 24; width <= 200; width++) {
    const line = frame(screen, width, 40).row(0).slice(0, listWidth(width)).trimEnd();
    patterns.forEach((pattern, i) => {
      const [, part] = pattern.exec(line) ?? [];
      if (part !== undefined) least[i] = Math.min(least[i], visibleWidth(part));
    });
  }
  return least;
}

test("a part that shortens keeps its least cells before the next one gives way", async () => {
  const flows = [waitingFlow];
  const title = /T-1 (Publish.*?) {2,}/;
  const beside = (pattern, state) => new RegExp(pattern.source + ".*" + state);
  assert.deepEqual(await leastCells("Projects", { projects: [HARBOUR] }, null, [/ (\/.*?) {2,}/]), [8]);
  assert.deepEqual(await leastCells("Needs you", { flows }, null, [beside(title, "◐ Waiting"), beside(title, "harbour"), /await: (.*?) · h/]), [24, 12, 5]);
  assert.deepEqual(await leastCells("Flows", { flows }, null, [beside(title, "◐ Waiting"), /(await: .*?) .*◐ Waiting/, /await: (\S*)/]), [12, 19, 5]);
});

test("projects whose labels end alike stay apart at every width that shows them", async () => {
  const projects = ["/w/north-pier/harbour", "/w/north-quay/harbour"];
  const screen = await screenOf("Flows", { flows: projects.map((project, i) => flow("T-" + i, "running", { project, title: LONG_TITLE })), projects }, null);
  let shown = 0;
  for (let width = 24; width <= 200; width++) {
    const drawn = frame(screen, width, 40);
    const [north, south] = [0, 1].map(index => / (\S*harbour) /.exec(drawn.row(index).slice(0, listWidth(width)))?.[1]);
    assert.equal(north === undefined, south === undefined, String(width));
    if (north === undefined) continue;
    shown++;
    assert.match(north, /^north-p(?:ier|i?e?…)\/harbour$/);
    assert.match(south, /^north-q(?:uay|u?a?…)\/harbour$/);
  }
  assert(shown > 100, String(shown));
});

test("a key stays whole beside a short name", async () => {
  const pier = "/w/p";
  const screen = await screenOf("Projects", { status: { projects: [summary(pier, { key: "BCN" })] }, projects: [pier] }, null);
  for (const width of [24, 80, 140]) assert.match(frame(screen, width, 40).row(0), /^▌ \[BCN\] p /, String(width));
});

test("a column that one flow has no room for goes in every row", async () => {
  const screen = await screenOf("Flows", { flows: [waitingFlow, flow("T-2", "running", { title: "Buoy" })] });
  const shown = new Set();
  for (let width = 40; width <= 200; width++) {
    const [long, short] = [0, 1].map(index => frame(screen, width, 40).row(index));
    assert.equal(long.includes("◐ Waiting"), short.includes("● Running"), width + "\n" + long + "\n" + short);
    shown.add(short.includes("● Running"));
  }
  assert.deepEqual(shown, new Set([true, false]));
});
