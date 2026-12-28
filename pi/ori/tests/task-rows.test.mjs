import assert from "node:assert/strict";
import test from "node:test";
import { stripTerminalSequences, visibleWidth } from "@earendil-works/pi-tui";
import { initialRoute } from "../dist/ui/browse.js";
import { render } from "../dist/ui/render.js";
import { listRows } from "../dist/ui/rows.js";
import { browsedScreen, LIST_WIDTH, fakeTheme, frame } from "./ui-support.mjs";

const HARBOUR = "/workspace/harbour";
const BEACON = "/workspace/beacon";
const WIDTHS = [80, 100, 140, 200];

const task = (id, title, extra) => ({ project: HARBOUR, id, title, type_: "task", status: "in-progress", childDone: 0n, childTotal: 0n, ...extra });

const TREE = [
  task("BCN-T-1", "Harden beacon telemetry ingestion", { childDone: 1n, childTotal: 4n }),
  task("BCN-T-2", "Validate frame checksums on ingest", { parent: "BCN-T-1", flowState: "running" }),
  task("BCN-D-4", "Guard token refresh against clock skew", { parent: "BCN-T-1", type_: "defect", status: "blocked", severity: "high", blocking: true, blocks: ["BCN-T-2"], blocksCount: 1n }),
  task("BCN-T-5", "Publish signed release manifest", { parent: "BCN-T-1", flowState: "waiting" }),
  task("BCN-T-6", "Document webhook retry headers", { parent: "BCN-T-5", status: "closed", flowState: "closed" }),
];
const route = project => ({ ...initialRoute(project), view: "Tasks" });
const treeScreen = () => browsedScreen(route(HARBOUR), TREE, [HARBOUR]);

function longTaskList() {
  const tasks = Array.from({ length: 21 }, (_, i) => task("T-" + i, "Task " + i));
  return browsedScreen(route(HARBOUR), tasks, [HARBOUR]);
}

test("an unfold fills the window above the held row when its later siblings disappear", async () => {
  const { page } = await longTaskList();
  Object.assign(page, { index: 20, top: 18, heldLine: 2 });
  const result = listRows(page, fakeTheme("plain"), new Map(), 76, 10, 0, undefined);
  assert.deepEqual(result.placed.map(row => row.index), [11, 12, 13, 14, 15, 16, 17, 18, 19, 20]);
  assert.deepEqual(result.placement, { top: 11, line: 9 });
});

test("listRows returns the placement without changing the page", async () => {
  const { page } = await treeScreen();
  Object.assign(page, { index: 3, top: 0, line: 3, heldLine: 1 });
  const before = structuredClone(page);
  const result = listRows(page, fakeTheme("plain"), new Map(), 76, 5, 0, undefined);
  assert.deepEqual(structuredClone(page), before);
  assert.deepEqual([page.top, page.line, page.heldLine], [0, 3, 1]);
  assert.deepEqual(result.placement, { top: 0, line: 3 });
});

test("two draws of a held selection in the stacked layout are equal", async () => {
  const screen = await longTaskList();
  Object.assign(screen.page, { index: 3, heldLine: 1 });
  const { rows, hits, placement } = frame(screen, 80, 20);
  const shown = hits.filter(hit => hit.target.kind === "row");
  assert.equal(shown.find(hit => hit.target.index === 3).y - shown[0].y, 1);
  assert.deepEqual(placement.list, { top: 2, line: 1 });
  assert.deepEqual([screen.page.top, screen.page.line, screen.page.heldLine], [undefined, undefined, 1]);
  assert.deepEqual(frame(screen, 80, 20).rows, rows);
});

const line = (width, left, right) => left.padEnd(width - right.length) + right;

test("task rows take one line and keep the column order of the terminal interface", async () => {
  const screen = await treeScreen();
  const expected = {
    76: [
      ["▌ ▾ BCN-T-1 ◌ Harden beacon telemetry ingestion", "[1/4] In progress"],
      ["  ├ · BCN-T-2 ● Validate frame checksums on ingest", "In progress"],
      ["  ├ · BCN-D-4 ◌ Guard token refresh against clock skew", "High ■ Blocked  "],
      ["  └ ▾ BCN-T-5 ◐ Publish signed release manifest", "In progress"],
      ["    └ · BCN-T-6 ✓ Document webhook retry headers", "Closed     "],
    ],
    55: [
      ["▌ ▾ BCN-T-1 ◌ Harden beacon telemet…", "[1/4] In progress"],
      ["  ├ · BCN-T-2 ● Validate frame checksums …", "In progress"],
      ["  ├ · BCN-D-4 ◌ Guard token refresh again…", "■ Blocked  "],
      ["  └ ▾ BCN-T-5 ◐ Publish signed release ma…", "In progress"],
      ["    └ · BCN-T-6 ✓ Document webhook retry …", "Closed     "],
    ],
  };
  for (const width of WIDTHS) {
    const drawn = frame(screen, width, 24);
    const list = LIST_WIDTH[width];
    const rows = TREE.map((_, i) => drawn.row(i).slice(0, list));
    for (const [i, row] of rows.entries()) {
      assert.equal(visibleWidth(row), list, width + " " + i);
      assert.equal(drawn.hits.find(hit => hit.target.kind === "row" && hit.target.index === i).height, 1);
      assert.match(row.slice(-11), /^(In progress|■ Blocked {2}|Closed {5})$/);
    }
    if (expected[list]) assert.deepEqual(rows, expected[list].map(([left, right]) => line(list, left, right)));
    assert.equal(rows[2].includes("High"), list >= 60, rows[2]);
    assert.equal(rows[2].includes("Blocks BCN-T-2 ■"), list >= 90, rows[2]);
    if (list >= 90) assert.match(rows[2], / High {2}Blocks BCN-T-2 ■ Blocked {2}$/);
  }
});

test("a narrow list shows the status as its glyph in brackets", async () => {
  const screen = await treeScreen();
  const drawn = frame(screen, 48, 24);
  const rows = TREE.map((_, i) => drawn.row(i).slice(0, 44));
  assert.deepEqual(rows.map(row => row.slice(-3)), ["[◐]", "[◐]", "[■]", "[◐]", "[✓]"]);
  assert.match(rows[0], /…  \[1\/4\] \[◐\]$/);
});

test("markers, then the depth, then the title and last the ID give way to a title of twelve cells", async () => {
  const id = "FIRETETHER-T-1234567890";
  const items = [task("T-0", "Root", {})];
  for (let depth = 1; depth <= 12; depth++) items.push(task("T-" + depth, "Twelve cells of a much longer title", { parent: "T-" + (depth - 1) }));
  items.push(task(id, "Twelve cells of a much longer title", { parent: "T-12", severity: "critical", blocking: true, blocksCount: 0n, childDone: 12n, childTotal: 345n }));
  const screen = await browsedScreen(route(HARBOUR), items, [HARBOUR]);
  screen.page.index = 13;
  const row = width => frame(screen, width, 24).row(13);
  assert.match(row(200), /^▌ (?: {2}){10}└13 · FIRETETHER-T-1234567890 ◌ Twelve cells of a much longer ti… {2}Critical {2}Blocks parent \[12\/345\] In progress *$/);
  assert.match(row(140), /└13 · FIRETETHER-T-1234567890 ◌ Twelve cell.*Critical \[12\/345\] In progress *$/);
  assert.match(row(100), /^▌ · FIRETETHER-T-1234567890 ◌ Twelve cell… {2}In progress *$/);
  assert.match(row(24), /^▌ · FIR… ◌ .*… {2}\[◐\] *$/);
});

test("Blocks names up to three tasks and counts the others, or the parent", async () => {
  const blocks = [["A-1", "A-2", "A-3"], [], []];
  const counts = [5n, 0n, 2n];
  const items = blocks.map((ids, i) => task("T-" + i, "Pier", { blocking: true, blocks: ids, blocksCount: counts[i] }));
  const screen = await browsedScreen(route(HARBOUR), [...items, task("T-3", "Quay", { blocking: false })], [HARBOUR]);
  const drawn = frame(screen, 200, 24);
  assert(drawn.row(0).includes(" Blocks A-1, A-2, A-3 +2 In progress"), drawn.row(0));
  assert(drawn.row(1).includes(" Blocks parent In progress"), drawn.row(1));
  assert(drawn.row(2).includes(" Blocks In progress"), drawn.row(2));
  assert(!drawn.row(3).includes("Blocks"), drawn.row(3));
});

test("All Projects groups task rows by project in registered order under a heading with the count of tasks", async () => {
  const at = (project, id, extra) => task(id, "Work " + id, { project, ...extra });
  const items = [at(BEACON, "B-1"), at(HARBOUR, "H-1"), at(BEACON, "B-2", { context: true }), at(HARBOUR, "H-2", { parent: "H-1" }), at(BEACON, "B-3", { parent: "B-2" })];
  const screen = await browsedScreen(route(undefined), items, [HARBOUR, BEACON]);
  assert.deepEqual(screen.page.list.rows.map(row => row.id), ["H-1", "H-2", "B-1", "B-2", "B-3"]);
  for (const width of WIDTHS) {
    const { rows, row } = frame(screen, width, 24);
    const list = rows.map(text => text.slice(2, 2 + LIST_WIDTH[width]).trimEnd());
    const headings = list.flatMap((text, y) => /^ {2}(harbour|beacon) · /.test(text) ? [[text, y]] : []);
    assert.deepEqual(headings, [["  harbour · 2 tasks · open", 4], ["  beacon · 2 tasks · open", 7]], rows.join("\n"));
    for (let i = 0; i < items.length; i++) assert(!/harbour|beacon/.test(row(i).slice(0, LIST_WIDTH[width])), row(i));
  }
  for (const [segment, word] of [["all", "all"], ["archived", "archived"]]) {
    screen.page.route.tasks = segment;
    assert(frame(screen, 100, 24).rows.some(row => row.includes("  beacon · 2 tasks · " + word)));
  }
  const single = await browsedScreen(route(HARBOUR), items.filter(item => item.project === HARBOUR), [HARBOUR]);
  assert(!frame(single, 100, 24).rows.some(row => row.includes("2 tasks")));
});

test("a project's heading repeats at the top of a scrolled list and every row keeps its target", async () => {
  const items = [BEACON, HARBOUR].flatMap(project => Array.from({ length: 20 }, (_, i) => task(project.slice(-3) + "-" + i, "Work " + i, { project })));
  const screen = await browsedScreen(route(undefined), items, [HARBOUR, BEACON]);
  screen.page.index = 36;
  for (const width of WIDTHS) {
    const { rows, hits } = frame(screen, width, 24);
    assert(rows[4].includes("  beacon · 20 tasks · open"), rows[4]);
    const targets = hits.filter(hit => hit.target.kind === "row");
    const visible = rows.flatMap((row, y) => / con-\d+ ◌ Work /.test(row.slice(0, LIST_WIDTH[width] + 2)) ? [y] : []);
    assert.deepEqual(targets.map(hit => hit.y), visible);
    assert(targets.length > 5 && targets.some(hit => hit.target.index === 36));
    for (const hit of targets) assert(rows[hit.y].includes(" " + screen.page.list.rows[hit.target.index].id + " "), rows[hit.y]);
  }
});

test("a row whose parent is not loaded stands at the root and a later sibling continues the guide", async () => {
  const items = [
    task("T-1", "Orphan", { parent: "T-99" }), task("T-2", "Child", { parent: "T-1" }), task("T-3", "Grandchild", { parent: "T-2" }),
    task("T-4", "Second child", { parent: "T-1" }), task("T-5", "Root"),
  ];
  const { row } = frame(await browsedScreen(route(HARBOUR), items, [HARBOUR]), 140, 24);
  assert.deepEqual([0, 1, 2, 3, 4].map(i => row(i).slice(2, row(i).indexOf(" ◌"))), ["▾ T-1", "├ ▾ T-2", "│ └ · T-3", "└ · T-4", "· T-5"]);
});

test("IDs, severity, progress and the status glyph take the colours of their kind", async () => {
  const theme = fakeTheme("truecolor");
  const items = [
    task("T-0", "Selected"), task("M-1", "Milestone", { type_: "milestone" }), task("D-1", "Defect", { type_: "defect", severity: "medium", status: "blocked" }),
    task("B-1", "Later", { type_: "backlog_item" }), task("T-1", "Parent", { childDone: 1n, childTotal: 2n }), task("T-2", "Complete", { childDone: 2n, childTotal: 2n, severity: "critical" }),
  ];
  const screen = await browsedScreen(route(HARBOUR), items, [HARBOUR]);
  const lines = frame => { screen.frame = frame; return render(screen, theme, 140, 24).lines; };
  const text = lines(undefined).join("\n");
  for (const [role, value] of [["error", "D-1"], ["dim", "B-1"], ["muted", "T-1"], ["warning", "Medium"], ["success", "[2/2]"], ["error", "■"], ["muted", "◌"]]) {
    assert(text.includes(theme.getFgAnsi(role) + value), role + " " + value);
  }
  for (const [role, value] of [["text", "M-1"], ["success", "1"], ["error", "Critical"]]) assert(text.includes(theme.fg(role, theme.bold(value))), role + " " + value);
  const blocked = frame => lines(frame).find(row => stripTerminalSequences(row).includes("■ Blocked"));
  const [dimmed, full] = [blocked(0), blocked(3)];
  assert.notEqual(dimmed, full);
  for (const row of [dimmed, full]) assert(row.includes(theme.getFgAnsi("error") + " Blocked"), JSON.stringify(row));
});

test("a page of tasks shows one task on each row of the list", async () => {
  const items = Array.from({ length: 40 }, (_, i) => task("T-" + i, "Work " + i));
  const { hits, rows } = frame(await browsedScreen(route(HARBOUR), items, [HARBOUR]), 100, 24);
  const visible = rows.flatMap((line, y) => line.includes(" Work ") ? [[y, Number(line.match(/Work (\d+)/)[1])]] : []);
  assert.deepEqual(hits.filter(hit => hit.target.kind === "row").map(hit => [hit.y, hit.target.index]), visible);
  assert.equal(hits.filter(hit => hit.target.kind === "row").length, hits.find(hit => hit.target.kind === "list").height);
});

test("a narrow project heading drops the segment, then the count, before it shortens the name", async () => {
  const project = "/workspace/beacon-relay";
  const items = Array.from({ length: 12 }, (_, i) => task("T-" + i, "Work " + i, { project }));
  const tasks = await browsedScreen(route(undefined), items, [project]);
  const decisions = await browsedScreen({ ...route(undefined), view: "Decisions" },
    items.map(({ id, title }) => ({ project, id, title, type_: "decision", status: "planned" })), [project]);
  const labels = new Map([[project, "beacon-relay"]]);
  const draw = (screen, width) => listRows(screen.page, fakeTheme("plain"), labels, width, 10, 10, undefined).lines;
  const forms = {
    tasks: ["beacon-relay · 12 tasks · open", "beacon-relay · 12 tasks", "beacon-relay"],
    decisions: ["── beacon-relay · 12 open ──", "beacon-relay · 12 open", "── beacon-relay ──", "beacon-relay"],
  };
  for (const [screen, expected] of [[tasks, forms.tasks], [decisions, forms.decisions]]) {
    for (let width = 8; width <= 60; width++) {
      const lines = draw(screen, width);
      const whole = expected.find(form => visibleWidth(form) <= width - 2);
      assert.equal(lines[0].trimEnd(), "  " + (whole ?? "beacon-relay".slice(0, width - 3) + "…"), String(width));
      if (width >= 18) for (const text of lines) assert(visibleWidth(text) <= width, width + " " + visibleWidth(text) + " " + text);
    }
  }
  assert(frame(tasks, 24, 14).rows.some(row => row.startsWith("│   beacon-relay ")));
});

test("the status word, the severity and what a task blocks each start at their own list width", async () => {
  const screen = await treeScreen();
  const rowAt = list => frame(screen, list + 4, 24).row(2).slice(0, list).trimEnd();
  assert.match(rowAt(49), / \[■\]$/);
  assert.match(rowAt(50), / ■ Blocked$/);
  assert(!rowAt(59).includes("High"), rowAt(59));
  assert.match(rowAt(60), / High ■ Blocked$/);
  assert(!rowAt(89).includes("Blocks"), rowAt(89));
  assert.match(rowAt(90), / High {2}Blocks BCN-T-2 ■ Blocked$/);
});

test("what a task blocks gives way first, then the severity, then the progress", async () => {
  const shown = [];
  for (let size = 1; size <= 70; size++) {
    const screen = await browsedScreen(route(HARBOUR), [task("T".repeat(size), "Guard the token refresh", {
      status: "blocked", severity: "high", blocking: true, blocks: ["BCN-T-2"], blocksCount: 1n, childDone: 1n, childTotal: 2n })], [HARBOUR]);
    const row = frame(screen, 94, 24).row(0);
    const columns = ["Blocks BCN-T-2", "High", "[1/2]"].filter(text => row.includes(text)).join(" ");
    if (shown.at(-1) !== columns) shown.push(columns);
  }
  assert.deepEqual(shown, ["Blocks BCN-T-2 High [1/2]", "High [1/2]", "[1/2]", ""]);
});

test("filtered trees and a list of roots alone offer no disclosure to click", async () => {
  const none = initialRoute(HARBOUR).filters;
  const toggles = async filters => frame(await browsedScreen({ ...route(HARBOUR), filters: { ...none, ...filters } }, TREE, [HARBOUR]), 100, 24).hits.filter(hit => hit.target.kind === "toggle").length;
  for (const filters of [{ type: "task" }, { status: "blocked" }, { flowState: "waiting" }, { tags: ["api"] }]) assert.equal(await toggles(filters), 0, JSON.stringify(filters));
  assert.equal(await toggles({}), 2);
  assert.equal(await toggles({ root: true }), 0);
});
