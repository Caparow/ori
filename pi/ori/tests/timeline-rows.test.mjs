import assert from "node:assert/strict";
import test from "node:test";
import { visibleWidth } from "@earendil-works/pi-tui";
import { EventData_Pass, EventData_Relation, TaskLink } from "ori-api";
import { eventParts, initialRoute } from "../dist/ui/browse.js";
import { FILTER_SHEETS } from "../dist/ui/filters.js";
import { render } from "../dist/ui/render.js";
import { browsedScreen, LIST_WIDTH, fakeTheme, frame, owner, timelineEvent } from "./ui-support.mjs";

const HARBOUR = "/workspace/harbour";
const BEACON = "/workspace/beacon";
const AGENT = { kind: "agent", agent: "beacon-agent", session: "s1" };

const at = (daysAgo, hour, minute) => {
  const now = new Date();
  return new Date(now.getFullYear(), now.getMonth(), now.getDate() - daysAgo, hour, minute).toISOString();
};
const event = (type, extra) => timelineEvent(type, { project: BEACON, taskId: "BCN-D-3", recordedAt: at(0, 14, 22), ...extra });
const TITLE = "Retry loop stalls on timeout";
const blocked = extra => event("status", { author: AGENT, taskTitle: TITLE, previousStatus: "in-progress", newStatus: "blocked", ...extra });
const file = (type, name, extra) => event(type, { artifact: { name }, ...extra });
const route = project => ({ ...initialRoute(project), view: "Timeline" });
const line = (width, left, right) => left.padEnd(width - visibleWidth(right)) + right;

test("turning off every Timeline group keeps the selection empty", () => {
  const page = route(BEACON);
  const sheet = FILTER_SHEETS.Timeline.open(page);
  for (const field of sheet.fields) if (field.value === "on") field.value = "off";
  FILTER_SHEETS.Timeline.apply(page, sheet);
  assert.deepEqual(page.timeline.groups, []);
  assert(!FILTER_SHEETS.Timeline.open(page).fields.some(field => field.value === "on"));
});

// The first row is selected, so the row under test stands second.
async function drawnRow(item, width, project) {
  const screen = await browsedScreen(route(project), [event("note", { eventId: "first" }), item], [HARBOUR, BEACON]);
  const row = frame(screen, width, 24).row(1);
  assert(!row.includes("\n"), row);
  return row.slice(0, LIST_WIDTH[width] ?? width - 4);
}

test("a status event shortens its words before the actor, the ID or the project label give way", async () => {
  const rows = scope => Promise.all([80, 100, 140, 200].map(width => drawnRow(blocked(), width, scope)));
  assert.deepEqual(await rows(undefined), [
    line(76, "  14:22  beacon-agent ◐ In progress → ■ Blocked BCN-D-3 Retry loop…", "beacon"),
    line(55, "  14:22  beacon-agent [◐] → [■] BCN-D-3 Retry l…", "beacon"),
    line(89, "  14:22  beacon-agent changed status from ◐ In progress to ■ Blocked on BCN-D-3", "beacon"),
    line(133, "  14:22  beacon-agent changed status from ◐ In progress to ■ Blocked on BCN-D-3 " + TITLE, "beacon"),
  ]);
  assert.deepEqual(await rows(BEACON), [
    line(76, "  14:22  beacon-agent ◐ In progress → ■ Blocked BCN-D-3", "Status changed"),
    line(55, "  14:22  beacon-agent ◐ In progress → ■ Blocked BCN-D-3", ""),
    line(89, "  14:22  beacon-agent ◐ In progress → ■ Blocked BCN-D-3 Retry loop stall…", "Status changed"),
    line(133, "  14:22  beacon-agent changed status from ◐ In progress to ■ Blocked on BCN-D-3 " + TITLE, "Status changed"),
  ]);
});

test("a status event names the closure, and the new status alone when the old one is unknown", async () => {
  const at200 = extra => drawnRow(blocked({ author: owner, ...extra }), 200, undefined);
  assert.match(await at200({ previousStatus: undefined }), /^ {2}14:22 {2}You changed status to ■ Blocked on BCN-D-3 Retry/);
  assert.match(await at200({ previousStatus: "closed", previousDisposition: "rejected", newStatus: "planned" }), /from ✕ Rejected to ○ Planned on BCN-D-3/);
  assert.match(await at200({ previousStatus: undefined, newStatus: undefined }), /You changed status of BCN-D-3 Retry/);
});

test("notes, logs, decisions, files, passes and links each name their record once on one line", async () => {
  const link = (relation, source, target) => event("task_link", { taskId: "BCN-T-9", taskTitle: "Not shown", payload: new EventData_Relation(new TaskLink(source, target, relation)) });
  const cases = [
    [event("note", { taskTitle: "Add jitter" }), "You added a note to BCN-D-3 Add jitter", "Note added"],
    [event("log", { author: AGENT, taskTitle: "Unify rows" }), "beacon-agent logged progress on BCN-D-3 Unify rows", "Log entry"],
    [event("task_answer", { taskId: "BCN-Q-2", taskType: "decision", taskTitle: "Which port?" }), "You answered BCN-Q-2 Which port?", "Decision answered"],
    [event("task_reopen", { taskId: "BCN-Q-2", taskType: "decision", taskTitle: "Which port?" }), "You reopened the decision BCN-Q-2 Which port?", "Decision reopened"],
    [event("created", { taskId: "BCN-Q-2", taskType: "decision", taskTitle: "Which port?" }), "You asked BCN-Q-2 Which port?", "Decision created"],
    [file("artifact_add", "report.md", { taskTitle: "Audit" }), "You stored report.md on BCN-D-3 Audit", "File added"],
    [file("artifact_remove", "report.md", { taskId: undefined }), "You removed report.md from Project", "File removed"],
    [event("flow_pass_reserve", { payload: new EventData_Pass("scan", 1n, "Look", undefined) }), "You started pass scan on BCN-D-3", "Pass reserved"],
    [link("block", "BCN-T-9", "BCN-T-2"), "You linked BCN-T-9 blocks BCN-T-2", "Tasks linked"],
    [link("block", "BCN-T-2", "BCN-T-9"), "You linked BCN-T-9 blocked by BCN-T-2", "Tasks linked"],
    [event("task_link", { taskId: "BCN-T-9" }), "You linked BCN-T-9 to another task", "Tasks linked"],
    [event("note", { author: undefined }), "Unknown actor added a note to BCN-D-3", "Note added"],
  ];
  for (const width of [80, 100, 140, 200]) for (const [item, sentence, label] of cases) {
    const list = LIST_WIDTH[width];
    // A title with less than eight cells left for it and its gap is left out.
    const shown = right => {
      const free = list - "  14:22  ".length - (right ? right.length + (list < 58 ? 1 : 2) : 0);
      const words = item.taskTitle && sentence.endsWith(item.taskTitle) ? sentence.slice(0, -item.taskTitle.length - 1) : sentence;
      return line(list, "  14:22  " + (free - words.length < 8 ? words : sentence), right);
    };
    assert.equal(await drawnRow(item, width, undefined), shown("beacon"), String(width));
    assert.equal(await drawnRow(item, width, BEACON), shown(list >= 62 ? label : ""), String(width));
  }
});

test("a narrow row shortens the file name, then the verb, the actor and the ID, and keeps the clock", async () => {
  const stored = file("artifact_add", "quarterly-harbour-report.md", { author: AGENT, taskTitle: TITLE });
  assert.equal(await drawnRow(stored, 100, undefined), line(55, "  14:22  beacon-agent stored quarter… on BCN-D-3", "beacon"));
  const long = event("note", { author: { ...AGENT, agent: "outer-harbour-relay-agent" }, taskId: "FIRETETHER-T-1234567890", taskTitle: TITLE });
  const narrow = width => drawnRow(long, width, undefined);
  assert.equal(await narrow(60), "  14:22  outer-harb… add… FIRETETHER-T-1234567890 beacon");
  assert.equal(await narrow(48), "  14:22  ou… add… FIRETETH…1234567890 beacon");
  for (const width of [24, 34, 40, 48, 60]) {
    const row = await narrow(width);
    assert.equal(visibleWidth(row), width - 4, row);
    assert.match(row, /^ {2}14:22 {2}\S/, row);
  }
});

test("a project label takes up to a quarter of the row before it is shortened", async () => {
  const project = "/workspace/harbour-operations";
  const screen = await browsedScreen(route(undefined), [event("note", { project }), event("note", { project, eventId: "second" })], [project, BEACON]);
  const row = width => frame(screen, width, 24).row(1).slice(0, LIST_WIDTH[width]);
  for (const width of [80, 140, 200]) assert(row(width).endsWith("  harbour-operations"), row(width));
  assert(row(100).endsWith("harbour-oper…"), row(100));
});

test("Timeline distinguishes projects sharing a task ID and folder name", async () => {
  const projects = ["/workspace/harbour-port-east/beacon", "/workspace/harbour-port-west/beacon"];
  const screen = await browsedScreen(route(undefined), projects.map(project => blocked({ project })), projects);
  for (const width of [62, 200]) {
    const { row } = frame(screen, width, 24);
    const rows = [row(0), row(1)];
    assert.match(rows[0], /BCN-D-3.*harbour-port-e\S*\/beacon/, rows.join("\n"));
    assert.match(rows[1], /BCN-D-3.*harbour-port-w\S*\/beacon/, rows.join("\n"));
  }
});

test("each event is one target under its day, with a blank line before every day but the first", async t => {
  t.mock.timers.enable({ apis: ["Date"], now: new Date(2026, 2, 9, 0, 1).getTime() });
  const day = (daysAgo, count) => Array.from({ length: count }, (_, i) => event("note", { taskId: "BCN-T-" + daysAgo + i, recordedAt: at(daysAgo, 10, i) }));
  const items = [...day(0, 4), ...day(1, 12), ...day(2, 6), event("note", { taskId: "BCN-T-99", recordedAt: undefined })];
  const screen = await browsedScreen(route(undefined), items, [BEACON]);
  const top = frame(screen, 100, 24);
  const first = top.rows.findIndex(row => row.startsWith("│   Today"));
  assert.match(top.rows[first - 1], /^│ ─/);
  const second = top.rows.findIndex(row => row.startsWith("│   Yesterday"));
  assert.match(top.rows[second - 1], /^│ {57}│/);
  for (const index of [0, 5, 14, 20, 22]) {
    screen.page.index = index;
    for (const width of [80, 100, 200]) {
      const drawn = frame(screen, width, 24);
      const hits = drawn.hits.filter(hit => hit.target.kind === "row");
      const visible = drawn.rows.flatMap((line, y) => /(?:\d\d:\d\d|—    )  You added a note to /.test(line.slice(0, LIST_WIDTH[width] + 2)) ? [y] : []);
      assert.deepEqual(hits.map(hit => hit.y), visible);
      assert.equal(new Set(hits.map(hit => hit.target.index)).size, hits.length);
      for (let n = 1; n < hits.length; n++) {
        const previous = hits[n - 1];
        const current = hits[n];
        const group = hit => screen.page.list.rows[hit.target.index].section;
        if (group(current) === group(previous)) continue;
        assert.equal(current.y - previous.y, 3);
        assert.equal(drawn.rows[current.y - 2].slice(2, LIST_WIDTH[width] + 2).trim(), "");
        assert(drawn.rows[current.y - 1].includes(group(current)), drawn.rows[current.y - 1]);
      }
      assert(hits.some(hit => hit.target.index === index), drawn.rows.join("\n"));
      for (const { target, height } of hits) {
        assert.equal(height, 1);
        const minute = items[target.index].recordedAt ? "10:" + String(new Date(items[target.index].recordedAt).getMinutes()).padStart(2, "0") : "—    ";
        assert(drawn.row(target.index).slice(2).startsWith(minute + "  You added a note to " + items[target.index].taskId + " "), drawn.row(target.index));
      }
    }
  }
  assert(frame(screen, 100, 24).rows.some(row => row.startsWith("│   Undated")));
});

test("the actor and the states of an event are coloured and still; a selected event takes the selection's colour", async () => {
  const theme = fakeTheme("truecolor");
  const drawn = async (index, frame) => {
    const screen = await browsedScreen(route(undefined), [blocked(), event("note", { taskTitle: "Jitter" })], [BEACON]);
    return render({ ...screen, page: { ...screen.page, index }, detailsVisible: false, frame }, theme, 200, 24).lines;
  };
  const text = (await drawn(1, 1)).find(row => row.includes("changed status"));
  assert.equal((await drawn(1, 2)).find(row => row.includes("changed status")), text);
  for (const [role, value] of [["muted", "14:22"], ["text", theme.bold("beacon-agent")], ["muted", "changed status from "], ["text", "◐ In progress"], ["error", "■ Blocked"], ["muted", "BCN-D-3"], ["text", TITLE], ["muted", "beacon"]]) {
    assert(text.includes(theme.getFgAnsi(role) + value), role + " " + value + "\n" + JSON.stringify(text));
  }
  const you = (await drawn(0, 1)).find(row => row.includes("added a note"));
  assert(you.includes(theme.getFgAnsi("accent") + theme.bold("You")), JSON.stringify(you));
  const selected = (await drawn(0, 1)).find(row => row.includes("changed status"));
  const fill = selected.slice(selected.indexOf(theme.getBgAnsi("selectedBg")), selected.indexOf("\x1b[49m"));
  assert.deepEqual([...new Set(fill.match(/\x1b\[38[\d;]*m/g))], [theme.getFgAnsi("text")]);
  assert(fill.includes(theme.bold("beacon-agent")) && fill.includes(theme.bold(TITLE)), JSON.stringify(fill));
});

test("the ID of an event's record is muted whatever its kind", async () => {
  const theme = fakeTheme("truecolor");
  const kinds = ["task", "sub_task", "defect", "backlog_item", "milestone", "decision", "pull_request"];
  const link = event("task_link", { taskId: "BCN-D-9", taskType: "defect", payload: new EventData_Relation(new TaskLink("BCN-D-9", "BCN-T-2", "block")) });
  const screen = await browsedScreen(route(BEACON), [event("note"), ...kinds.map((taskType, i) => event("note", { taskId: "BCN-X-" + i, taskType })), link], [BEACON]);
  const text = render(screen, theme, 200, 24).lines.join("\n");
  for (const id of [...kinds.map((_, i) => "BCN-X-" + i), "BCN-D-9 blocks BCN-T-2"]) assert(text.includes(theme.fg("muted", id)), id);
});

test("a link made on a record that moved since reads from that record", () => {
  const link = event("task_link", { taskId: "BCN-T-9", originalOwner: "BCN-T-5", payload: new EventData_Relation(new TaskLink("BCN-T-5", "BCN-T-2", "block")) });
  assert.equal(eventParts(link).target, "BCN-T-5 blocks BCN-T-2");
});

test("the right column starts at 60 cells in a project, takes a quarter of the row and stands two cells away from 56 on", async () => {
  const item = () => event("note", { taskTitle: "Retry loop stalls ".repeat(12).trim() });
  const draw = async (cells, project, shown) => {
    const screen = await browsedScreen(route(project), [event("note"), shown], [HARBOUR, BEACON]);
    return frame(screen, cells + 6, 24).row(1).slice(2, 2 + cells);
  };
  assert.match(await draw(60, BEACON, item()), /…  Note added$/);
  assert.match(await draw(59, BEACON, item()), /…$/);
  assert.match(await draw(56, undefined, item()), /…  beacon$/);
  assert.match(await draw(55, undefined, item()), /[^ ] beacon$/);
  assert.match(await draw(60, BEACON, event("task_reopen", { taskTitle: "Retry loop stalls ".repeat(12).trim() })), / {2}Decision reope…$/);
});
