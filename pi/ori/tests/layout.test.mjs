import assert from "node:assert/strict";
import test from "node:test";
import { stripTerminalSequences, visibleWidth } from "@earendil-works/pi-tui";
import { render } from "../dist/ui/render.js";
import { FILTER_SHEETS } from "../dist/ui/filters.js";
import { FilterForm } from "../dist/ui/form.js";
import { fakeTheme, SELECTION } from "./ui-support.mjs";
import { initialRoute } from "../dist/ui/browse.js";
import { FLOW_GLYPHS, FLOW_ROLES, STATUS_GLYPHS, STATUS_ROLES, flowChip, statusChip } from "../dist/ui/vocabulary.js";

const sdk = import.meta.resolve("@earendil-works/pi-coding-agent");
const { getThemeByName } = await import(new URL("./modes/interactive/theme/theme.js", sdk));

function tasks() {
  const rows = ["Ship the release", "Inspect the harbour", "Review the manifest"].map((title, i) => ({
    id: "FIRETETHER-T-" + (123 + i), project: "/workspace/harbour", title,
    state: "in-progress", chip: { glyph: "◐", word: "In progress", role: "text", wordOnly: true }, depth: i, target: { kind: "task" },
  }));
  return {
    presentation: "inline", projects: [undefined], registered: [], attention: {}, unreadable: new Set(),
    page: { route: { ...initialRoute(undefined), view: "Tasks" }, list: { rows, warnings: [] }, index: 0, scroll: 0, expanded: false },
    online: true, busy: false, frame: undefined, message: "", footer: ["↵ detail", "? actions", "⎋ close"],
  };
}

function taskFilters(screen) {
  return new FilterForm(fakeTheme("plain"), FILTER_SHEETS.Tasks.open(screen.page.route));
}

function frame(screen, width, height) {
  const { lines, hits } = render(screen, getThemeByName("dark"), width, height);
  assert.equal(lines.length, height);
  const rows = lines.map(stripTerminalSequences);
  assert(rows.every(row => visibleWidth(row) === width));
  for (const hit of hits) {
    assert(hit.x >= 0 && hit.y >= 0 && hit.width > 0 && hit.height > 0);
    assert(hit.x + hit.width <= width && hit.y + hit.height <= height);
  }
  const at = text => {
    const y = rows.findIndex(row => row.includes(text));
    assert(y >= 0, text + "\n" + rows.join("\n"));
    const x = visibleWidth(rows[y].slice(0, rows[y].indexOf(text)));
    return hits.find(h => h.x <= x && x < h.x + h.width && h.y <= y && y < h.y + h.height)?.target;
  };
  return { rows, hits, at };
}

test("project targets distinguish duplicate names and retain the active tab at narrow widths", () => {
  const screen = tasks();
  screen.projects = [undefined, "/working/harbour", "/other/harbour"];
  screen.registered = screen.projects.slice(1);
  screen.page.route.project = screen.projects[2];
  const wide = frame(screen, 120, 16);
  assert.deepEqual(wide.at("All Projects"), { kind: "scope", index: 0 });
  assert.deepEqual(wide.at("working/harbour"), { kind: "scope", index: 1 });
  assert.deepEqual(wide.at("⇥ project"), { kind: "scope", index: 0 });
  const narrow = frame(screen, 38, 14);
  assert(narrow.rows[1].includes("[other/harbour]"), narrow.rows[1]);
  assert.deepEqual(narrow.at("All"), { kind: "scope", index: 0 });
  assert.deepEqual(narrow.at("+1"), { kind: "projects" });
  assert(!frame(screen, 30, 14).hits.some(hit => hit.target.kind === "scope"));
});

test("inline and maximized hits match visible cells after resize and selection", () => {
  const screen = tasks();
  screen.page.index = 2;
  screen.detail = { sections: [{ label: "Note", body: "Read here" }] };
  const wide = frame(screen, 110, 12);
  assert.deepEqual(wide.at("[F4 Maximize]"), { kind: "maximize" });
  assert.deepEqual(wide.at("Timeline"), { kind: "tab", index: 2 });
  assert.deepEqual(wide.at("FIRETETHER-T-124"), { kind: "row", index: 1 });
  assert.deepEqual(wide.at("Inspect the harbour"), { kind: "row", index: 1 });
  assert.deepEqual(wide.at("Read here"), { kind: "reader" });
  screen.page.list.rows.push(...[126, 127].map(n => ({ ...screen.page.list.rows[0], id: "FIRETETHER-T-" + n })));
  screen.page.index = 4;
  screen.presentation = "maximized";
  const small = frame(screen, 48, 12);
  assert.deepEqual(small.at("[F4 Restore]"), { kind: "maximize" });
  assert.deepEqual(small.at("3  [4"), { kind: "tab", index: 2 });
  assert.deepEqual(small.at("5  6"), { kind: "tab", index: 4 });
  const collapsed = frame(screen, 34, 12);
  for (const [label, index] of [["‹", 2], ["4 Tasks", 4], ["›", 4]]) {
    assert.deepEqual(collapsed.at(label), { kind: "tab", index });
  }
  assert.deepEqual(small.at("FIRETETHER-T-127"), { kind: "row", index: 4 });
  assert(!small.hits.some(hit => hit.target.kind === "row" && hit.target.index === 0));
});

test("wrapped shortcuts keep original action indices and leave room for content", () => {
  const screen = tasks();
  screen.footer = ["↵ detail", "↑ up", "↓ down", "e edit", "N new", "c note", "p project", "/ search", "r refresh", "? actions", "⎋ close"];
  const { at, hits } = frame(screen, 66, 16);
  assert(hits.filter(hit => hit.target.kind === "hint").every(hit => hit.width >= 4));
  screen.footer.forEach((label, index) => assert.deepEqual(at(label), { kind: "hint", index }));
  screen.message = "Unavailable";
  screen.page.newActivity = true;
  for (const width of [24, 32, 58, 96, 140]) {
    for (const height of [8, 9, 10, 12, 16, 35]) {
      const panel = frame(screen, width, height);
      assert.equal(panel.at("? actions").index, 9);
      assert.equal(panel.at("⎋ close").index, 10);
      assert(["row", "reader"].includes(panel.at("FIRETETHER").kind));
      panel.at("Unavailable");
      panel.at("New activity");
    }
  }
});

test("browse shortcuts keep their cells while detail actions load", () => {
  const screen = tasks();
  const navigation = ["↵ detail", "↑ up", "↓ down"];
  const common = ["p project", "/ search", "⇞ page up", "⇟ page down", "N new", "v files", "r refresh", "? actions", "⎋ close"];
  const positions = (width, edits) => {
    screen.footer = [...navigation, ...edits, ...common];
    const panel = frame(screen, width, 16);
    return navigation.map((label, i) => {
      assert.deepEqual(panel.at(label), { kind: "hint", index: i });
      const y = panel.rows.findIndex(line => line.includes(label));
      return [panel.rows[y].indexOf(label), y];
    });
  };
  for (const width of [57, 60, 96, 110, 120, 130, 140, 160]) {
    assert.deepEqual(positions(width, []), positions(width, ["e edit", "s status", "c note"]), String(width));
  }
  screen.footer = [...navigation, "1–9 choose", "w answer", ...common];
  const compact = frame(screen, 60, 14);
  for (const label of ["1–9 choose", "w answer", "? actions", "⎋ close"]) compact.at(label);
});

test("a stale form keeps its field and controls when no reader rows remain", () => {
  const screen = tasks();
  screen.message = "Changed elsewhere";
  screen.form = { stale: true, render: () => ["Note", "Draft text"] };
  screen.footer = ["⌃R adopt latest", "F2 back", "⎋ close"];
  const panel = frame(screen, 24, 8);
  assert(panel.rows.some(line => line.includes("Draft text")));
  assert.equal(panel.at("⌃R adopt").index, 0);
  assert(!panel.hits.some(hit => hit.target.kind === "reader"));
});

test("scrolling a menu or wrapped options targets only visible items", () => {
  const screen = tasks();
  screen.menu = { items: Array.from({ length: 12 }, (_, i) => ({ key: "x", label: "Run " + i, group: "Task" })), index: 11 };
  const menu = frame(screen, 48, 10);
  assert.deepEqual(menu.at("Run 11"), { kind: "menu", index: 11 });
  assert(!menu.hits.some(hit => hit.target.kind === "tab"));
  const tall = frame(screen, 110, 32);
  assert.deepEqual(tall.at("⎋ close"), { kind: "hint", index: 2 });
  delete screen.menu;
  screen.choice = 2;
  screen.page.scroll = -1;
  screen.detail = { sections: [], record: { task: { type_: "task", status: "planned" }, options: ["One", "Two", "港 ".repeat(15) + "Final pier"] } };
  const choice = frame(screen, 38, 14);
  assert.deepEqual(choice.at("▸ 3"), { kind: "choice", index: 2 });
  assert.deepEqual(choice.at("Final pier"), { kind: "choice", index: 2 });
});

test("long task IDs stay readable without leaking terminal controls", () => {
  const screen = tasks();
  screen.page.list.rows[1].title = "\x1b[31mPier 🛟\x1b[0m";
  for (const name of ["dark", "light"]) {
    const theme = getThemeByName(name);
    for (const width of [24, 32, 58, 96, 110, 136, 160]) {
      const lines = render(screen, theme, width, 24).lines;
      assert(lines.every(line => visibleWidth(line) === width));
      const text = stripTerminalSequences(lines.join("\n"));
      assert.doesNotMatch(text, /\[0m|\[31m/);
      assert.match(text, /FIRETETHER-T-123/);
      assert.match(text, /⎋ close/);
      assert.match(text, /\? actions/);
    }
  }
});

test("a long event state is shortened before the project label is dropped", () => {
  const screen = tasks();
  screen.page.route.view = "Timeline";
  screen.page.list.rows[0].chip = { word: "flow_pass_reserve", role: "muted" };
  for (const width of [96, 97, 120, 160]) {
    const lines = render(screen, getThemeByName("dark"), width, 24).lines.map(stripTerminalSequences);
    const metadata = lines.find(line => line.includes("▌ FIRETETHER-T-123")).split(" │ ")[0];
    if (width <= 97) assert.match(metadata, /FIRETETHER-T-123  +harbour  +flo\w*…$/);
    else assert.match(metadata, /  flow_pass_reserve$/);
  }
});

test("wide layout keeps task rows fixed and wraps the reader independently", () => {
  const screen = tasks();
  const theme = getThemeByName("light");
  const read = () => render(screen, theme, 110, 30).lines.map(stripTerminalSequences);
  screen.detail = { sections: [{ label: "Description", markdown: true, body: [
    "Line one",
    "Line two",
    "",
    "- Verify the **terminal** shows each item and that longer bullet text aligns.",
    "- [Check the release](https://example.org/release)",
  ].join("\n") }] };
  const lines = read();
  const text = lines.join("\n");
  assert.equal(text.split("Ship the release").length, 2);
  assert.match(text, /Inspect the harbour.*│.*Line one/);
  assert.match(text, /Line one *│\n.*Line two/);
  assert.match(text, /│ - Verify the terminal.*\n.*│   \w/);
  assert.match(text, /Check the release/);
  assert(!render(screen, theme, 110, 30).lines.join("").includes("\x1b]"));
  const list = frame => frame.filter(line => line.includes(" │ ")).map(line => line.split(" │ ")[0].replace("▌", " "));
  screen.page.index = 1;
  assert.deepEqual(list(read()), list(lines));
});

test("compact footer keeps the active write and exit visible", () => {
  const screen = tasks();
  for (const action of ["⌃S review", "⌃S confirm", "⌃S save"]) {
    screen.footer = [action, "F2 back", "⎋ close"];
    for (const width of [24, 32, 60]) {
      const frame = render(screen, getThemeByName("dark"), width, 14).lines;
      const footer = stripTerminalSequences(frame.slice(-3, -1).join("\n"));
      assert.match(footer, /⌃S (review|confirm|save)/);
      assert.match(footer, /⎋ close/);
    }
  }
});

test("selected task metadata and actions use the text colour on the light highlight", () => {
  const theme = getThemeByName("light");
  const screen = tasks();
  const check = (width, text) => {
    const row = render(screen, theme, width, 24).lines.find(line => line.includes("▌") && line.includes(text));
    assert(row, text);
    const selection = row.slice(row.indexOf(theme.getBgAnsi("selectedBg"))).split("\x1b[49m")[0];
    assert(selection.includes(theme.getFgAnsi("text")), selection);
    assert(!selection.includes(theme.getFgAnsi("muted")), selection);
    assert(!selection.includes(theme.getFgAnsi("accent")), selection);
  };
  for (const width of [60, 110]) check(width, "FIRETETHER-T-123");
  screen.menu = { items: [{ key: "e", label: "Edit task", group: "Task" }], index: 0 };
  check(60, "Edit task");
});

test("every status and flow state has a colour role", () => {
  for (const key of Object.keys(STATUS_GLYPHS)) assert(STATUS_ROLES[key], key);
  for (const key of Object.keys(FLOW_GLYPHS)) assert(FLOW_ROLES[key], key);
});

test("child progress stays beside a truncated title", () => {
  const screen = tasks();
  screen.page.list.rows[0] = { ...screen.page.list.rows[0], depth: 0, title: "Launch the harbour booking service for the entire northern fleet", progress: "[0/3]" };
  for (const width of [60, 80, 110]) {
    const { rows } = frame(screen, width, 14);
    assert(rows.some(line => line.includes("Laun") && line.includes("[0/3]")), width + ":\n" + rows.join("\n"));
  }
});

test("a long section label cannot hide a focused reference at 24 columns", () => {
  const screen = tasks();
  screen.page.expanded = true;
  screen.page.readerLink = 0;
  screen.page.scroll = -1;
  const open = { kind: "subtask", id: "ORI-T-7", title: "Landing", project: screen.page.list.rows[0].project };
  screen.detail = { sections: [
    { label: "Working revision", body: "r2" },
    { label: "Subtask", body: open.id + "  " + open.title, open },
  ] };
  const panel = frame(screen, 24, 20);
  assert.deepEqual(panel.at("▌ Subtask"), { kind: "link", index: 0 });
  assert.deepEqual(panel.at(open.id), { kind: "link", index: 0 });
  assert.deepEqual(panel.at(open.title), { kind: "link", index: 0 });
});

test("a wrapped section value continues under its value", () => {
  const screen = tasks();
  screen.detail = { sections: [{ label: "Waiting for", body: "await: access-code  Need the access code from the harbour master before the crew can sail" }] };
  const { rows } = frame(screen, 60, 24);
  const at = rows.findIndex(row => row.includes("Waiting for"));
  assert(at >= 0, rows.join("\n"));
  const indent = rows[at].indexOf("await:");
  assert(rows[at + 1].startsWith("│" + " ".repeat(indent - 1)) && rows[at + 1][indent] !== " ", rows.join("\n"));
});

test("scope bar pins projects, opens either group of hidden tabs and reserves its modal hint", () => {
  const screen = tasks();
  screen.projects = [undefined, "/working-home", "/first-long-project", "/other-long-project", "/active-long-project", "/unreadable-project"];
  screen.registered = screen.projects.slice(1);
  screen.pinnedProject = screen.projects[1];
  screen.page.route.project = screen.projects[4];
  screen.unreadable.add(screen.projects[5]);
  screen.attention[screen.projects[5]] = "(!)";
  const wide = frame(screen, 100, 16);
  for (const label of ["All Projects", "working", "[active-long-proje…]", "⇥ project", "[F4]"]) assert(wide.rows[1].includes(label), wide.rows[1]);
  for (const label of ["+2", "+1(!)"]) assert.deepEqual(wide.at(label), { kind: "projects" });
  assert(wide.hits.filter(hit => hit.target.kind === "projects").every(hit => hit.width >= 3));
  const narrow = frame(screen, 80, 16);
  assert.match(narrow.rows[1], /\bAll  working/);
  assert(!narrow.rows[1].includes("⇥ project"));
  const folded = frame(screen, 24, 16);
  assert(!folded.hits.some(hit => hit.target.kind === "scope"));
  for (const modal of [
    { form: { render: () => [] } }, { filters: taskFilters(screen) },
    { menu: { items: [], index: 0 } }, { search: { render: () => [] } },
    { review: { project: screen.page.route.project, review: [] } }, { choice: 0 },
  ]) {
    const drawn = frame({ ...screen, ...modal }, 100, 16);
    const hintX = wide.rows[1].indexOf("⇥ project");
    assert.equal(drawn.rows[1].slice(0, hintX), wide.rows[1].slice(0, hintX));
    assert(!drawn.rows[1].includes("⇥ project"));
    assert(!drawn.hits.some(hit => hit.target.kind === "projects" || hit.target.kind === "scope"));
    assert(!drawn.hits.some(hit => hit.target.kind === "tab" || hit.target.kind === "segment"));
  }
  for (const view of ["Projects", "Tasks"]) {
    screen.page.route.view = view;
    screen.page.expanded = view === "Tasks";
    const drawn = frame(screen, 100, 16);
    assert.deepEqual(drawn.at("⇥ project"), { kind: "scope", index: 5 });
    assert.deepEqual(drawn.at("+1(!)"), { kind: "projects" });
  }
});

test("scope overflow precedes the first visible tab after the hidden group", () => {
  const screen = tasks();
  screen.projects = [undefined, "/working-home", "/long-hidden-project", "/neighbour", "/active-long-project"];
  screen.pinnedProject = screen.projects[1];
  screen.page.route.project = screen.projects[4];
  const panel = frame(screen, 94, 16);
  assert.match(panel.rows[1], /All Projects  working-home  \+1  neighbour  \[active-long-proje…\]/);
  assert.deepEqual(panel.at("+1"), { kind: "projects" });
  assert.deepEqual(panel.at("neighbour"), { kind: "scope", index: 3 });
});

test("scope window does not skip an overflowing tab to show a shorter tab farther away", () => {
  const screen = tasks();
  screen.projects = [undefined, "/working-home", "/far", "/long-hidden-project", "/neighbour", "/active-long-project"];
  screen.pinnedProject = screen.projects[1];
  screen.page.route.project = screen.projects[5];
  const panel = frame(screen, 88, 16);
  assert.match(panel.rows[1], /All Projects  working-home  \+3  \[active-long-proje…\]/);
  assert(!panel.rows[1].includes("far"));
});

test("active task filters precede the segment cycling control and keep its click target", () => {
  const screen = tasks();
  screen.page.route.filters = { ...screen.page.route.filters, type: "defect" };
  const panel = frame(screen, 140, 16);
  assert.match(panel.rows[2], /\[Open\]  All  Archived · Defect  v\/V/);
  assert.equal(panel.at("Defect"), undefined);
  assert.deepEqual(panel.at("v/V"), { kind: "segment", index: 1 });
});

test("view bar prioritizes counted segments and active filters over inactive tab names", () => {
  const screen = tasks();
  const route = screen.page.route;
  screen.projects = [undefined, "/workspace/harbour"];
  route.project = screen.projects[1];
  const bar = width => frame(screen, width, 16).rows[2];
  assert.match(bar(106), /1 Needs you.*\[4 Tasks\].*6 Files.*\[Open\]  All  Archived/);
  route.filters = { ...route.filters, type: "defect" };
  assert.match(bar(106), /\[4 Tasks\].* · Defect/);
  route.view = "Decisions";
  screen.page.list.counts = { open: 2, answered: 3, all: 5 };
  assert.match(bar(106), /\[2 Decisions\].*\[Open 2\]  Answered 3  All 5/);
  const decisions = frame(screen, 140, 16);
  assert.deepEqual(decisions.at("Answered 3"), { kind: "segment", index: 1 });
  assert.deepEqual(decisions.at("v/V"), { kind: "segment", index: 1 });
  assert.equal(decisions.at("[Open 2]"), undefined);
  assert.equal(decisions.hits.find(hit => hit.x === decisions.rows[2].indexOf("v/V")).width, 3);
  route.view = "Flows";
  screen.page.list.counts = { active: 6, waiting: 1, running: 2, paused: 3, closed: 4, all: 10 };
  const flowStrip = /\[Active 6\]  Waiting 1  Running 2  Paused 3  Closed 4  All 10/;
  assert.match(bar(100), flowStrip);
  route.project = undefined;
  assert.match(bar(150), /\[5 All flows\]/);
  assert.match(bar(106), /1  2  3  4  \[5 Flows\]  6/);
  assert.match(bar(106), flowStrip);
  route.view = "Tasks";
  route.filters = initialRoute(undefined).filters;
  assert.match(bar(140), /\[4 All tasks\]/);
  assert.match(bar(106), /\[4 Tasks\]/);
  route.view = "Projects";
  assert.match(bar(106), /\[6 All projects\]/);
  route.view = "Search";
  route.query = "Harbour crossing plans and permits";
  assert.match(bar(106), /1  2  3  4  5  6.*Search · Harbour crossing plans and permits · closed shown · 3 matches/);
  assert.match(bar(48), /closed shown/);
  const collapsed = frame(screen, 34, 16);
  for (const [label, index] of [["‹", 5], ["Search", 0], ["›", 0]]) {
    assert.deepEqual(collapsed.at(label), { kind: "tab", index });
  }
  route.view = "Timeline";
  route.timeline = { groups: ["lifecycle"] };
  assert.match(bar(106), /\[3 Timeline\].* · Lifecycle/);
  route.project = screen.projects[1];
  for (const view of ["Search", "Projects"]) {
    route.view = view;
    const wide = frame(screen, 150, 16);
    assert.match(wide.rows[2], /1 Needs you  2 Decisions  3 Timeline  4 Tasks  5 Flows  6 Files/);
    assert.deepEqual(wide.hits.filter(hit => hit.target.kind === "tab").map(hit => hit.target.index), [0, 1, 2, 3, 4, 5]);
  }
  route.view = "Tasks";
  const digit = frame(screen, 48, 16);
  assert.match(digit.rows[2], /1  2  3  \[4 Tasks\]  5  6/);
  const tabHits = digit.hits.filter(hit => hit.target.kind === "tab");
  assert.equal(tabHits.length, 5);
  assert(tabHits.every((hit, i) => hit.width === 3 && (!i || tabHits[i - 1].x + 3 <= hit.x)));
});

test("wide list and reader split evenly up to the reader width limit", () => {
  for (const [width, left, right] of [[96, 45, 44], [100, 47, 46], [140, 67, 66], [180, 89, 84]]) {
    const { hits } = frame(tasks(), width, 24);
    assert.equal(hits.find(hit => hit.target.kind === "list").width, left);
    assert.equal(hits.find(hit => hit.target.kind === "reader").width, right);
  }
});

test("hidden details give browsing a full-width list but leave empty and modal content visible", () => {
  const screen = tasks();
  screen.detailsVisible = false;
  screen.detail = { sections: [{ label: "Note", body: "Selected task details" }] };
  for (const width of [140, 80]) {
    const panel = frame(screen, width, 24);
    assert.deepEqual(panel.hits.find(hit => hit.target.kind === "list"), { x: 2, y: 4, width: width - 4, height: 16, target: { kind: "list" } });
    const rows = panel.hits.filter(hit => hit.target.kind === "row");
    assert.equal(rows.length, 3);
    assert(rows.every(hit => hit.height === 1 && hit.width === width - 4));
    const divider = 3 + Math.round((width - 7) / 2);
    assert(rows.every(hit => panel.rows[hit.y][divider] !== "│"));
    assert(panel.rows.slice(4, 20).every(row => !row.slice(2, -2).includes("────")));
    assert(!panel.hits.some(hit => ["reader", "choice"].includes(hit.target.kind)));
  }
  assert(frame({ ...screen, page: { ...screen.page, list: { rows: [], warnings: [] } } }, 80, 24).rows.some(row => row.includes("No items in this view")));
  const edit = frame({ ...screen, form: { render: () => ["Edit task"] } }, 80, 24);
  assert.deepEqual(edit.at("Selected task details"), { kind: "reader" });
  for (const width of [100, 80]) {
    const panel = frame({ ...screen, filters: taskFilters(screen) }, width, 24);
    assert.equal(panel.at("Inspect the harbour"), undefined);
    assert.deepEqual(panel.at("Tags"), { kind: "field", index: 3 });
    assert.deepEqual(panel.at("Top-level only"), { kind: "field", index: 4 });
    assert(!panel.hits.some(hit => ["row", "list", "reader"].includes(hit.target.kind)));
    assert(!panel.rows.some(line => line.includes("Selected task details")));
    const fields = panel.hits.filter(hit => hit.target.kind === "field");
    assert.equal(fields.length, 5);
    assert(fields.every(hit => hit.width === (width === 100 ? 46 : 76)));
    assert.equal(panel.rows[4][50] === "│", width === 100);
  }
  const review = frame({ ...screen, review: { review: ["Change due date"], project: "/workspace/harbour" } }, 80, 24);
  assert.deepEqual(review.at("Change due date"), { kind: "reader" });
});

test("narrow stacked layout reserves only the reader rows it needs", () => {
  const screen = tasks();
  const row = screen.page.list.rows[0];
  screen.page.list.rows = Array.from({ length: 36 }, (_, i) => ({ ...row, id: "ORI-T-" + i }));
  screen.footer = ["↵ detail", "↑ up", "↓ down", "⇞ page up", "⇟ page down", "e edit", "s status", "r refresh", "? actions", "⎋ close"];
  const large = { sections: Array.from({ length: 10 }, (_, i) => ({ label: "Note", body: "Paragraph " + i })) };
  const small = { sections: [{ label: "Note", body: "Brief" }] };
  for (const [height, detail, listSize, readerSize] of [[14, large, 3, 2], [20, large, 7, 4], [20, small, 9, 2], [36, large, 18, 9], [36, small, 25, 2]]) {
    const { hits } = frame({ ...screen, detail }, 80, height);
    assert.equal(hits.filter(hit => hit.target.kind === "row").length, listSize, String(height));
    assert.equal(hits.find(hit => hit.target.kind === "reader").height, readerSize, String(height));
  }
  screen.page.scroll = 2;
  frame({ ...screen, detail: large }, 80, 20);
  assert.equal(screen.page.scroll, 2);
  screen.page.list.rows.length = 2;
  const { hits } = frame({ ...screen, detail: large }, 80, 20);
  assert.equal(hits.find(hit => hit.target.kind === "reader").height, 9);
});

test("footer drops contextual hints before detail and retry and protects actions and close", () => {
  const screen = tasks();
  screen.footer = ["↵ detail", "↑ up", "↓ down", "e edit", "m move", "d hide details", "/ search", "r retry", "? actions", "⎋ close"];
  for (const width of [44, 60]) {
    const panel = frame(screen, width, 10);
    for (const label of ["↵ detail", "r retry", "? actions", "⎋ close"]) assert.equal(panel.at(label).kind, "hint");
    assert(!panel.rows.some(row => /e edit|m move|d hide details/.test(row)));
  }
  const narrow = frame(screen, 24, 8);
  assert.match(narrow.rows.at(-2), /\? actions.*⎋ close/);
});

test("the 60-column footer keeps answer in Decisions and page up in an expanded task", () => {
  const screen = tasks();
  screen.page.route.view = "Decisions";
  screen.footer = ["↵ detail", "↑ up", "↓ down", "w answer", "v segment", "p projects", "/ search", ": commands", "N new", "⇞ page up", "⇟ page down", "d hide details", "⌫ back", "r refresh", "? actions", "⎋ close"];
  assert.deepEqual(frame(screen, 60, 22).at("w answer"), { kind: "hint", index: screen.footer.indexOf("w answer") });
  screen.page.route.view = "Tasks";
  screen.page.expanded = true;
  screen.footer = ["⇞ page up", "⇟ page down", "e edit", "s status", "p projects", "/ search", ": commands", "N new", "c note", "m move", "←/⌫ back", "r refresh", "? actions", "⎋ close"];
  assert.deepEqual(frame(screen, 60, 22).at("⇞ page up"), { kind: "hint", index: 0 });
});

test("tree guides follow depth on every list line and leave space for the title before progress", () => {
  const screen = tasks();
  const page = screen.page;
  page.route.project = screen.projects[1] = "/workspace/harbour";
  page.list.rows = [
    { ...page.list.rows[0], id: "ORI-T-1", title: "Shallow child", depth: 2 },
    { ...page.list.rows[0], id: "ORI-T-2", title: "Twelve cells of a much longer title", progress: "[123456789/123456789]", depth: 55, flow: "absent" },
  ];
  for (const [width, max] of [[140, 16], [100, 11], [96, 10], [80, 18]]) {
    const { hits, rows } = frame(screen, width, 24);
    const text = (index, line) => {
      const row = hits.find(hit => hit.target.kind === "row" && hit.target.index === index);
      return rows[row.y + line].slice(4, 2 + row.width);
    };
    assert.match(text(0, 0), /^│ │ ORI-T-1/);
    const guides = "│ ".repeat(max - 1) + "… ";
    if (width >= 96) {
      assert(text(0, 1).startsWith("│ │ Shallow child"));
      assert(text(1, 0).startsWith(guides + "ORI-T-2"));
    }
    const title = text(1, width >= 96 ? 1 : 0);
    assert(title.startsWith(guides), title);
    assert(title.includes("Twelve cells"), title);
    assert(!title.includes("[123456789/"), title);
  }
});

test("tight metadata protects status, wait keys and file fields ahead of a project label", () => {
  const screen = tasks();
  const row = { ...screen.page.list.rows[0], id: "COASTGUARDLIAISONPROJECT-T-1234567890", project: "/workspace/coastguard-liaison", depth: 20 };
  screen.page.list.rows = [{ ...row, chip: statusChip("planned") }];
  const metadata = () => {
    const { rows, hits } = frame(screen, 96, 24);
    const hit = hits.find(hit => hit.target.kind === "row");
    return rows[hit.y].slice(hit.x, hit.x + hit.width).trimEnd();
  };
  assert.match(metadata(), /… COASTGUARD.*\[○\]$/);
  screen.page.route.project = screen.projects[1] = row.project;
  screen.page.route.view = "Flows";
  const waiting = flowChip("waiting", "await: harbour-booking-and-pilotage");
  screen.page.list.rows = [{ ...row, chip: { ...waiting, short: { ...waiting, word: "await: harbour-booking-and-pilotage", detail: undefined } } }];
  assert.match(metadata(), /◐ await: .+…$/);
  screen.page.route.view = "Files";
  screen.page.list.rows = [{ ...row, chip: { role: "text", word: "Project  stored  r12  12 B  yesterday", short: { role: "text", word: "Project  stored  12 B" } } }];
  assert.match(metadata(), /Project {2}stor.*…$/);
});

test("unselected context is dim across both lines and stays still in either theme", () => {
  const screen = tasks();
  const row = screen.page.list.rows[1];
  Object.assign(row, { context: true, chip: statusChip("blocked"), flow: "running" });
  for (const mode of ["truecolor", "system"]) {
    const theme = fakeTheme(mode);
    for (const width of [100, 80]) {
      screen.page.index = 0;
      const lines = () => {
        const current = render(screen, theme, width, 24);
        const hit = current.hits.find(hit => hit.target.kind === "row" && hit.target.index === 1);
        return current.lines.slice(hit.y, hit.y + hit.height);
      };
      screen.frame = 0;
      const still = lines();
      screen.frame = 3;
      assert.deepEqual(lines(), still);
      const dim = theme.getFgAnsi("dim");
      for (const line of still) {
        const listSpan = line.slice(line.indexOf(dim, line.indexOf("│") + 1) + dim.length);
        assert(line.includes(dim));
        const textBeforeReset = listSpan.split("\x1b")[0];
        assert(textBeforeReset.includes(row.id) || textBeforeReset.includes(row.title), line);
        if (line.includes("Blocked")) assert(textBeforeReset.includes("Blocked"), line);
      }
      assert(still.some(line => line.includes("● Inspect the harbour")));
      screen.page.index = 1;
      for (const line of lines()) {
        const selected = line.split(SELECTION.background)[1]?.split("\x1b[49m")[0];
        assert(selected?.includes(theme.getFgAnsi("text")) && !selected.includes(dim), line);
      }
    }
  }
});

test("unavailable projects take only one row in the wide split", () => {
  const screen = tasks();
  const row = screen.page.list.rows[0];
  screen.page.list.rows.unshift({ ...row, id: "", project: "", title: "Unavailable projects: 2", chip: { glyph: "!", word: "", role: "warning" }, target: { kind: "unavailable", sources: [] } });
  const { hits, rows } = frame(screen, 100, 24);
  const [unavailable, next] = hits.filter(hit => hit.target.kind === "row");
  assert.equal(unavailable.height, 1);
  assert.match(rows[unavailable.y], /▌ ! Unavailable projects: 2/);
  assert.equal(next.y, unavailable.y + 1);
});
