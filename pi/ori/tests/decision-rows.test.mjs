import assert from "node:assert/strict";
import test from "node:test";
import { visibleWidth } from "@earendil-works/pi-tui";
import { initialRoute } from "../dist/ui/browse.js";
import { render } from "../dist/ui/render.js";
import { recordSummary, browsedScreen, LIST_WIDTH, fakeTheme, frame } from "./ui-support.mjs";

const HARBOUR = "/workspace/harbour";
const BEACON = "/workspace/beacon";
const LONG = "Which retry strategy should the beacon use when the relay in the outer harbour does not answer for more than an hour, and who is told about it?";

const decision = (id, title, extra) => recordSummary({ project: HARBOUR, id, title, type_: "decision", status: "planned", ...extra });
const answered = { status: "closed", resolution: "answered" };
const QUESTIONS = [
  decision("BCN-Q-9", "Which port?"),
  decision("BCN-Q-12", LONG),
  decision("BCN-Q-11", "Which storage engine?", answered),
];
const route = (project, decisions) => ({ ...initialRoute(project), view: "Decisions", decisions });
const line = (width, left, right) => left.padEnd(width - right.length) + right;

test("decision rows take one line with the state glyph, the padded ID, the question and the state word", async () => {
  const screen = await browsedScreen(route(HARBOUR, "all"), QUESTIONS, [HARBOUR]);
  for (const [width, list] of Object.entries(LIST_WIDTH).map(([width, list]) => [Number(width), list])) {
    const drawn = frame(screen, width, 24);
    const rows = QUESTIONS.map((_, i) => drawn.row(i).slice(0, list));
    const cut = LONG.length > list - 23 ? LONG.slice(0, list - 24) + "…" : LONG;
    assert.deepEqual(rows, [
      line(list, "▌ ? BCN-Q-9  Which port?", "Open    "),
      line(list, "  ? BCN-Q-12 " + cut, "Open    "),
      line(list, "  ✓ BCN-Q-11 Which storage engine?", "Answered"),
    ], String(width));
    for (const hit of drawn.hits.filter(hit => hit.target.kind === "row")) assert.equal(hit.height, 1);
  }
});

test("a list under fifty columns drops the state word and shortens the ID last", async () => {
  const id = "FIRETETHER-Q-1234567890";
  const screen = await browsedScreen(route(HARBOUR, "all"), [...QUESTIONS, decision(id, LONG)], [HARBOUR]);
  const at = (width, index) => frame(screen, width, 24).row(index).trimEnd();
  for (const width of [24, 40, 52]) for (let i = 0; i < 4; i++) {
    assert(!/Open|Answered|\[[?✓]\]/.test(at(width, i).slice(0, width - 4)), at(width, i));
  }
  assert.match(at(48, 3), /^ {2}\? FIRETETHER-Q-1234567890 Which retry st?.*…$/);
  assert.match(at(40, 3), /^ {2}\? FIRETETHER-Q-12345… Which retry…$/);
  assert.match(at(24, 0), /^▌ \? BCN… Which port\?$/);
});

test("questions start in one column, also when the widest ID is outside the window", async () => {
  const many = Array.from({ length: 60 }, (_, i) => decision("BCN-Q-" + (i + 1), "Question " + i));
  const questions = [...many, decision("BCN-Q-12345", "Question last")];
  const screen = await browsedScreen(route(HARBOUR, "open"), questions, [HARBOUR]);
  for (const [index, start] of [[0, 0], [30, 22], [60, 45]]) {
    screen.page.index = index;
    const { rows } = frame(screen, 100, 24);
    const visible = rows.filter(row => row.includes("? BCN-Q-"));
    assert.deepEqual(visible.map(row => row.match(/BCN-Q-\d+ +Question \w+/)?.[0].replace(/ +/g, " ")),
      questions.slice(start, start + 16).map(item => item.id + " " + item.title));
    const columns = new Set(visible.map(row => visibleWidth(row.slice(0, row.indexOf("Question")))));
    assert.deepEqual([...columns], ["│   ? BCN-Q-12345 ".length], rows.join("\n"));
  }
});

test("decisions stand under a heading with their number in every scope, the projects in registered order", async () => {
  const items = [decision("B-1", "One?", { project: BEACON }), ...QUESTIONS, decision("B-2", "Two?", { project: BEACON })];
  const headings = async (project, segment, list = items) => {
    const { rows } = frame(await browsedScreen(route(project, segment), list, [HARBOUR, BEACON]), 80, 30);
    return rows.map(row => row.slice(2, -2).trimEnd()).filter(row => /^ {2}── \w+ · \d+ /.test(row));
  };
  assert.deepEqual(await headings(undefined, "open"), ["  ── harbour · 2 open ──", "  ── beacon · 2 open ──"]);
  assert.deepEqual(await headings(undefined, "answered"), ["  ── harbour · 1 answered ──"]);
  assert.deepEqual(await headings(undefined, "all"), ["  ── harbour · 3 decisions ──", "  ── beacon · 2 decisions ──"]);
  assert.deepEqual(await headings(HARBOUR, "open", QUESTIONS), ["  ── harbour · 2 open ──"]);
  assert.deepEqual(await headings(HARBOUR, "all", QUESTIONS.slice(0, 1)), ["  ── harbour · 1 decision ──"]);
});

test("the state colours the glyph, the ID, the question and the word of a decision", async () => {
  const theme = fakeTheme("truecolor");
  const screen = await browsedScreen(route(HARBOUR, "all"), [decision("Q-0", "Selected?"), decision("Q-1", "Which port?"), QUESTIONS[2]], [HARBOUR]);
  const text = render(screen, theme, 80, 24).lines.join("\n");
  for (const [role, value] of [["accent", "?"], ["accent", "Q-1"], ["accent", "Which port?"], ["accent", "Open"],
    ["success", "✓"], ["success", "BCN-Q-11"], ["success", "Which storage engine?"], ["success", "Answered"]]) {
    assert(text.includes(theme.getFgAnsi(role) + value), role + " " + value);
  }
});
