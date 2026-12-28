import assert from "node:assert/strict";
import test from "node:test";
import { stripTerminalSequences, visibleWidth } from "@earendil-works/pi-tui";
import { detailColumns, render } from "../dist/ui/render.js";
import { FILTER_SHEETS } from "../dist/ui/filters.js";
import { FilterForm } from "../dist/ui/form.js";
import { fakeTheme, frame, getThemeByName, SELECTION, timelineEvent } from "./ui-support.mjs";
import { initialRoute } from "../dist/ui/browse.js";
import { KEYS } from "../dist/ui/keys.js";
import { FLOW_GLYPHS, FLOW_ROLES, STATUS_GLYPHS, STATUS_ROLES, flowChip, statusChip } from "../dist/ui/vocabulary.js";

function tasks() {
  const rows = ["Ship the release", "Inspect the harbour", "Review the manifest"].map((title, i) => ({
    id: "FIRETETHER-T-" + (123 + i), project: "/workspace/harbour", title,
    state: "in-progress", chip: { glyph: "◐", word: "In progress", role: "text", wordOnly: true }, depth: i, target: { kind: "task" },
  }));
  return {
    presentation: "inline", projects: [undefined], registered: [], attention: {}, decisions: {}, unreadable: new Set(),
    page: { route: { ...initialRoute(undefined), view: "Tasks" }, list: { rows, warnings: [] }, index: 0, reader: { scroll: 0 }, expanded: false },
    online: true, busy: false, frame: undefined, message: "", footer: [{ id: "open" }, { id: "keys" }, { id: "close-pi" }],
  };
}

// Shows the rows in another view; in the Timeline each stands for an event of its record.
function showView(screen, view) {
  screen.page.route.view = view;
  for (const row of screen.page.list.rows) {
    row.source = view === "Files" ? { author: "You", address: "https://example.org/" + row.id } : undefined;
    row.target = view === "Timeline" ? { kind: "event", event: timelineEvent("note", { taskId: row.id, taskTitle: row.title }) } : { kind: "task" };
  }
}

const hints = ids => ids.split(" ").map(id => ({ id }));

function taskFilters(screen) {
  return new FilterForm(fakeTheme("plain"), FILTER_SHEETS.Tasks.open(screen.page.route));
}

test("calm text yields its last line to In progress when a notice is present", () => {
  const screen = tasks();
  showView(screen, "Needs you");
  const { list } = screen.page;
  list.calm = true;
  list.rows.length = 1;
  list.rows[0].section = "In progress";
  screen.message = "Draft restored";
  for (const width of [24, 40, 80]) {
    const panel = frame(screen, width, 8);
    assert.match(panel.rows.join("\n"), /IN PROGRESS/);
    assert(panel.row(0));
  }
});

for (const [height, label] of [[8, "compact"], [9, "inline"], [24, "separate"]]) {
  test("the " + label + " project retry hint claims exactly its text and one cell either side", () => {
    const screen = tasks();
    showView(screen, "Timeline");
    const { list } = screen.page;
    list.rows[0].section = "Undated";
    list.unavailableProjects = 1;
    list.unreadable = [{ headline: "! lost could not be read", message: "Missing", fix: "Restore the folder" }];
    const panel = frame(screen, 80, height);
    const y = panel.rows.findIndex(line => line.includes("r retry"));
    assert(y > 0, panel.rows.join("\n"));
    const x = panel.rows[y].indexOf("r retry");
    if (label === "separate") assert.equal(x, 2);
    else assert(panel.rows[y].includes((label === "compact" ? "Unavailable projects: 1" : "Missing") + " · r retry"), panel.rows[y]);
    const target = panel.at("r retry");
    assert.equal(target?.kind, "refresh");
    const hit = panel.hits.find(h => h.target === target);
    assert.deepEqual([hit.x, hit.y, hit.width, hit.height], [x - 1, y, 9, 1]);
    if (label === "compact") {
      const narrow = frame(screen, 24, height);
      const edge = narrow.hits.find(h => h.target.kind === "refresh");
      assert.deepEqual([edge.x, edge.width], [14, 8]);
    }
    const theme = fakeTheme("truecolor");
    const styled = render(screen, theme, 80, height).lines[y];
    assert(styled.includes(theme.fg("accent", theme.bold("r")) + theme.fg("muted", " retry")), styled);
    screen.filters = taskFilters(screen);
    assert(!frame(screen, 80, height).hits.some(h => h.target.kind === "refresh"));
  });
}

test("New activity refresh claims only the padded hint cells while browsing", () => {
  const screen = tasks();
  showView(screen, "Timeline");
  screen.page.newActivity = true;
  const panel = frame(screen, 80, 24);
  const y = panel.rows.findIndex(line => line.includes("New activity · r refresh"));
  const x = panel.rows[y].indexOf("r refresh");
  const hit = panel.hits.find(h => h.target.kind === "refresh");
  assert(hit);
  assert.deepEqual([hit.x, hit.y, hit.width, hit.height], [x - 1, y, 11, 1]);
  const theme = fakeTheme("truecolor");
  assert(render(screen, theme, 80, 24).lines[y].includes(theme.fg("accent", theme.bold("r")) + theme.fg("muted", " refresh")));
  screen.menu = { items: [{ key: "e", label: "Edit", group: "Task" }], index: 0 };
  assert(!frame(screen, 80, 24).hits.some(h => h.target.kind === "refresh"));
});

test("a short Files list reserves the heading and both file lines before fitting a project failure", () => {
  const screen = tasks();
  showView(screen, "Files");
  const { list } = screen.page;
  list.rows[0].section = "Harbour";
  list.unavailableProjects = 1;
  list.unreadable = [{ headline: "! lost could not be read", message: "Missing " + "folder ".repeat(30), fix: "Restore ".repeat(30) }];
  for (const height of [10, 11]) {
    const { rows, hits } = frame(screen, 80, height);
    const file = hits.find(hit => hit.target.kind === "row" && hit.target.index === 0);
    assert.equal(file?.height, 2, rows.join("\n"));
    assert.match(rows[file.y - 1], /Harbour/);
    assert.match(rows[file.y], /▌.*Ship the release/);
    assert.match(rows[file.y + 1], /example.org/);
    if (height === 10) assert.match(rows.join("\n"), /! lost could not be read: Missing/);
    assert.match(rows.join("\n"), /Unavailable projects: 1 · r retry/);
  }
  screen.message = "Could not load more";
  for (const width of [24, 37]) assert.match(frame(screen, width, 10).rows.join("\n"), /r retry/);
});

test("scope and segment controls follow the registered bindings at full and compact widths", t => {
  const original = { ...KEYS };
  t.after(() => Object.assign(KEYS, original));
  Object.assign(KEYS, { maximize: "f2", tab: "shift+tab", segment: "q", prevSegment: "Q" });
  const screen = tasks();
  screen.projects = [undefined, "/working"];
  const wide = frame(screen, 140, 16);
  assert.deepEqual(wide.at("[F2 Maximize]"), { kind: "maximize" });
  assert.deepEqual(wide.at("Shift+Tab project"), { kind: "scope", index: 1 });
  assert.deepEqual(wide.at("q/Q"), { kind: "segment", index: 1 });
  screen.presentation = "maximized";
  assert.deepEqual(frame(screen, 140, 16).at("[F2 Restore]"), { kind: "maximize" });
  assert.deepEqual(frame(screen, 30, 16).at("[F2]"), { kind: "maximize" });
});

test("project targets distinguish duplicate names and retain the active tab at narrow widths", () => {
  const screen = tasks();
  screen.projects = [undefined, "/working/harbour", "/other/harbour"];
  screen.registered = screen.projects.slice(1);
  screen.page.route.project = screen.projects[2];
  const wide = frame(screen, 120, 16);
  assert.deepEqual(wide.at("All Projects"), { kind: "scope", index: 0 });
  assert.deepEqual(wide.at("working/harbour"), { kind: "scope", index: 1 });
  assert.deepEqual(wide.at("Tab project"), { kind: "scope", index: 0 });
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
  screen.footer = hints("open move edit new note projects search refresh actions keys close-pi");
  const { at, hits } = frame(screen, 76, 16);
  assert(hits.filter(hit => hit.target.kind === "hint").every(hit => hit.width >= 4));
  ["Enter open", "↑↓ move", "e edit", "N new task", "c add note", "p projects", "/ search", "r refresh", "a actions", "? keys", "Esc close"].forEach((label, index) => assert.deepEqual(at(label), { kind: "hint", index }));
  screen.message = "Unavailable";
  screen.page.newActivity = true;
  for (const width of [24, 32, 58, 96, 140]) {
    for (const height of [8, 9, 10, 12, 16, 35]) {
      const panel = frame(screen, width, height);
      assert.equal(panel.at("? keys").index, 9);
      assert.equal(panel.at("Esc close").index, 10);
      assert(["row", "reader"].includes(panel.at("FIR").kind));
      panel.at("Unavailable");
      panel.at("New activity");
    }
  }
});

test("a stale form keeps its field and controls when no reader rows remain", () => {
  const screen = tasks();
  screen.message = "Changed elsewhere";
  screen.form = { stale: true, render: () => ["Note", "Draft text"] };
  screen.footer = hints("adopt leave-f2 close-pi");
  const panel = frame(screen, 24, 8);
  assert(panel.rows.some(line => line.includes("Draft text")));
  assert.equal(panel.at("F2 back").index, 1);
  assert(!panel.hits.some(hit => hit.target.kind === "reader"));
});

test("scrolling a menu or wrapped options targets only visible items", () => {
  const screen = tasks();
  screen.menu = { items: Array.from({ length: 12 }, (_, i) => ({ key: "x", label: "Run " + i, group: "Task" })), index: 11 };
  const menu = frame(screen, 48, 10);
  const checkMenu = drawn => {
    const visible = drawn.rows.flatMap((line, y) => [...line.matchAll(/Run (\d+)/g)].map(match => [y, Number(match[1])]));
    assert.deepEqual(drawn.hits.filter(hit => hit.target.kind === "menu").map(hit => [hit.y, hit.target.index]), visible);
  };
  checkMenu(menu);
  assert.deepEqual(menu.at("Run 11"), { kind: "menu", index: 11 });
  assert(!menu.hits.some(hit => hit.target.kind === "tab"));
  const tall = frame(screen, 110, 32);
  checkMenu(tall);
  assert.deepEqual(tall.at("Esc close"), { kind: "hint", index: 2 });
  delete screen.menu;
  screen.choice = 2;
  screen.page.reader.revealFocus = true;
  screen.detail = { sections: [], record: { task: { type_: "task", status: "planned" }, options: ["One", "Two", "港 ".repeat(15) + "Final pier"] } };
  const choice = frame(screen, 38, 14);
  assert.deepEqual(choice.at("▸ 3"), { kind: "choice", index: 2 });
  assert.deepEqual(choice.at("Final pier"), { kind: "choice", index: 2 });
  const visible = choice.rows.flatMap((line, y) => /One|Two|港|Final pier/.test(line) ? [[y, line.includes("One") ? 0 : line.includes("Two") ? 1 : 2]] : []);
  assert.deepEqual(choice.hits.filter(hit => hit.target.kind === "choice").flatMap(hit => Array.from({ length: hit.height }, (_, i) => [hit.y + i, hit.target.index])), visible);
});

test("long task IDs stay readable without leaking terminal controls", () => {
  const screen = tasks();
  screen.page.list.rows[1].title = "\x1b[31mPier 🛟\x1b[0m";
  const plain = render(screen, fakeTheme("plain"), 160, 24).lines.join("\n");
  assert.doesNotMatch(plain, /\x1b\[(31|0)m/);
  assert.match(plain, /Pier 🛟/);
  for (const name of ["dark", "light"]) {
    const theme = getThemeByName(name);
    for (const width of [24, 32, 58, 96, 110, 136, 160]) {
      const lines = render(screen, theme, width, 24).lines;
      assert(lines.every(line => visibleWidth(line) === width));
      const text = stripTerminalSequences(lines.join("\n"));
      assert.doesNotMatch(text, /\[0m|\[31m/);
      assert.match(text, /FIRETETHER-T-123/);
      assert.match(text, /Esc close/);
      assert.match(text, /\? keys/);
    }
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
  assert.equal(text.split("Ship the release").length, 3);
  assert.match(text, /Ship the release.* │ ── PREVIEW · FIRETETHER-T-123 ──/);
  assert.match(text, /Inspect the harbour.* │ Ship the release/);
  assert.match(text, /Review the manifest.* │ status/);
  assert.match(text, / │ Line one */);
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
  for (const action of ["Ctrl+S review", "Ctrl+S confirm", "Ctrl+S save"]) {
    screen.footer = [{ id: "submit", label: action.split(" ")[1] }, ...hints("leave-f2 close-pi")];
    for (const width of [24, 32, 60]) {
      const frame = render(screen, getThemeByName("dark"), width, 14).lines;
      const footer = stripTerminalSequences(frame.slice(-3, -1).join("\n"));
      assert(footer.includes(action), footer);
      assert.match(footer, /Esc close/);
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

test("the selection bar stands on the pane and the fill after it holds the text colour and one-cell marks only", () => {
  for (const mode of ["truecolor", "system", "256color"]) {
    const theme = fakeTheme(mode);
    const bar = theme.fg("accent", "▌") + SELECTION.background;
    const roles = ["muted", "dim", "accent", "success", "warning", "error"];
    const check = (screen, text, marks) => {
      const line = render(screen, theme, 140, 24).lines.find(line => line.includes("▌") && stripTerminalSequences(line).includes(text));
      assert(line?.includes(bar), mode + " " + text + " " + JSON.stringify(line));
      let fill = line.slice(line.indexOf(bar) + bar.length).split("\x1b[49m")[0];
      assert(fill.includes(theme.getFgAnsi("text")), JSON.stringify(fill));
      for (const [role, mark] of theme.getColorMode() === "truecolor" ? marks : []) {
        assert(fill.includes(theme.getFgAnsi(role) + mark), mode + " " + mark + " " + JSON.stringify(fill));
        fill = fill.replace(theme.getFgAnsi(role) + mark, mark);
      }
      for (const role of roles) assert(!fill.includes(theme.getFgAnsi(role)), mode + " " + text + " " + role + " " + JSON.stringify(fill));
      return fill;
    };
    const screen = tasks();
    Object.assign(screen.page.list.rows[0], { flow: "waiting", chip: statusChip("blocked"), severity: "high", type: "defect", children: { done: 1n, total: 3n } });
    assert(check(screen, "Ship the release", [["accent", "◐"], ["error", "■"]]).includes(theme.bold("Ship the release")));
    for (const view of ["Needs you", "Decisions", "Timeline", "Flows", "Files", "Search"]) {
      showView(screen, view);
      screen.page.list.rows[0].chip = flowChip("waiting", "await: crew");
      const marks = ["Timeline", "Files"].includes(view) ? [] : Array(view === "Flows" ? 2 : 1).fill(["accent", "◐"]);
      check(screen, "FIRETETHER-T-123", marks);
      check(screen, "Ship the release", marks);
    }
    screen.page.expanded = true;
    screen.page.reader.focusKey = "ORI-T-7";
    screen.detail = { sections: [{ key: "ORI-T-7", label: "Subtask", body: "ORI-T-7  Landing", open: { kind: "subtask", id: "ORI-T-7", title: "Landing", project: "/workspace/harbour" } }] };
    check(screen, "ORI-T-7", []);
    screen.menu = { items: [{ key: "e", label: "Edit task", group: "Task" }], index: 0 };
    check(screen, "Edit task", []);
  }
});

test("every status and flow state has a colour role", () => {
  for (const key of Object.keys(STATUS_GLYPHS)) assert(STATUS_ROLES[key], key);
  for (const key of Object.keys(FLOW_GLYPHS)) assert(FLOW_ROLES[key], key);
});

test("child progress stays beside a truncated title", () => {
  const screen = tasks();
  screen.page.list.rows[0] = { ...screen.page.list.rows[0], depth: 0, title: "Launch the harbour booking service for the entire northern fleet", children: { done: 0n, total: 3n } };
  for (const width of [60, 80, 110]) {
    const { rows } = frame(screen, width, 14);
    assert(rows.some(line => line.includes("Launch the h") && line.includes(width === 60 ? "In progress" : "  [0/3] In progress")), width + ":\n" + rows.join("\n"));
  }
});

test("a long section label cannot hide a focused reference at 24 columns", () => {
  const screen = tasks();
  screen.page.expanded = true;
  screen.page.reader.focusKey = "ORI-T-7";
  screen.page.reader.revealFocus = true;
  const open = { kind: "subtask", id: "ORI-T-7", title: "Landing", project: screen.page.list.rows[0].project };
  screen.detail = { sections: [
    { label: "Working revision", body: "r2" },
    { key: open.id, label: "Subtask", body: open.id + "  " + open.title, open },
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
  for (const label of ["All Projects", "working", "[active-long-proje…]", "Tab project", "[F4]"]) assert(wide.rows[1].includes(label), wide.rows[1]);
  for (const label of ["+2", "+1(!)"]) assert.deepEqual(wide.at(label), { kind: "projects" });
  assert(wide.hits.filter(hit => hit.target.kind === "projects").every(hit => hit.width >= 3));
  const narrow = frame(screen, 80, 16);
  assert.match(narrow.rows[1], /\bAll  working/);
  assert(!narrow.rows[1].includes("Tab project"));
  const folded = frame(screen, 24, 16);
  assert(!folded.hits.some(hit => hit.target.kind === "scope"));
  for (const modal of [
    { form: { render: () => [] } }, { filters: taskFilters(screen) },
    { menu: { items: [], index: 0 } }, { search: { render: () => [] } },
    { review: { project: screen.page.route.project, review: [] } }, { choice: 0 },
  ]) {
    const drawn = frame({ ...screen, ...modal }, 100, 16);
    const hintX = wide.rows[1].indexOf("Tab project");
    assert.equal(drawn.rows[1].slice(0, hintX), wide.rows[1].slice(0, hintX));
    assert(!drawn.rows[1].includes("Tab project"));
    assert(!drawn.hits.some(hit => hit.target.kind === "projects" || hit.target.kind === "scope"));
    assert(!drawn.hits.some(hit => hit.target.kind === "tab" || hit.target.kind === "segment"));
  }
  for (const view of ["Projects", "Tasks"]) {
    screen.page.route.view = view;
    screen.page.expanded = view === "Tasks";
    const drawn = frame(screen, 100, 16);
    assert.deepEqual(drawn.at("Tab project"), { kind: "scope", index: 5 });
    assert.deepEqual(drawn.at("+1(!)"), { kind: "projects" });
  }
});

test("scope overflow precedes the first visible tab after the hidden group", () => {
  const screen = tasks();
  screen.projects = [undefined, "/working-home", "/long-hidden-project", "/neighbour", "/active-long-project"];
  screen.pinnedProject = screen.projects[1];
  screen.page.route.project = screen.projects[4];
  const panel = frame(screen, 96, 16);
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
  assert.equal(decisions.hits.find(hit => hit.x === decisions.rows[2].indexOf("v/V") - 1).width, 5);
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
  showView(screen, "Timeline");
  route.timeline = { groups: ["lifecycle"] };
  assert.match(bar(106), /\[3 Timeline\].* · Lifecycle/);
  route.project = screen.projects[1];
  for (const view of ["Search", "Projects"]) {
    showView(screen, view);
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

test("from 100 columns the details stand beside the list with a third of the width, from 38 to 60 columns, in every view", () => {
  for (const [width, list, details] of [[100, 55, 38], [120, 75, 38], [140, 89, 44], [160, 102, 51], [200, 133, 60]]) {
    for (const view of ["Needs you", "Decisions", "Timeline", "Tasks", "Flows", "Projects", "Files", "Search"]) {
      const screen = tasks();
      showView(screen, view);
      const { hits, rows } = frame(screen, width, 24);
      assert.equal(hits.find(hit => hit.target.kind === "list").width, list + 1, view + " " + width);
      assert.equal(hits.find(hit => hit.target.kind === "reader").width, details, view + " " + width);
      assert.equal(rows[6][list + 3], "│", view + " " + width);
    }
  }
  for (const width of [99, 96, 71, 24]) {
    const { hits } = frame(tasks(), width, 24);
    const reader = hits.find(hit => hit.target.kind === "reader");
    assert(reader.y > hits.findLast(hit => hit.target.kind === "row").y, String(width));
    assert(!hits.some(hit => hit.target.kind === "list"), String(width));
  }
});

test("a pane too short for both shows the list, not the details alone", () => {
  for (const width of [24, 60, 99]) {
    const { hits } = frame(tasks(), width, 8);
    assert.deepEqual(hits.filter(hit => hit.target.kind === "row").map(hit => hit.target.index), [0, 1, 2], String(width));
    assert(!hits.some(hit => hit.target.kind === "reader"), String(width));
  }
});

test("hidden details give browsing a full-width list but leave empty and modal content visible", () => {
  const screen = tasks();
  screen.detailsVisible = false;
  screen.detail = { sections: [{ label: "Note", body: "Selected task details" }] };
  for (const width of [140, 80]) {
    const panel = frame(screen, width, 24);
    assert.deepEqual(panel.hits.find(hit => hit.target.kind === "list"), { x: 1, y: 4, width: width - 2, height: 17, target: { kind: "list" } });
    const rows = panel.hits.filter(hit => hit.target.kind === "row");
    assert.equal(rows.length, 3);
    assert(rows.every(hit => hit.height === 1 && hit.x === 1 && hit.width === width - 2));
    const divider = width - 4 - detailColumns(width - 7);
    assert(rows.every(hit => panel.rows[hit.y][divider] !== "│"));
    assert(panel.rows.slice(4, 20).every(row => !row.slice(2, -2).includes("────")));
    assert(!panel.hits.some(hit => ["reader", "choice"].includes(hit.target.kind)));
  }
  assert(frame({ ...screen, page: { ...screen.page, list: { rows: [], warnings: [] } } }, 80, 24).rows.some(row => row.includes("No items in this view")));
  const list = { rows: [], warnings: [], pages: { tasks: { items: [], loaded: 1 } } };
  assert(frame({ ...screen, online: false, page: { ...screen.page, list } }, 80, 24).rows.some(row => row.includes("No items in this view")));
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
    assert(fields.every(hit => hit.width === (width === 100 ? detailColumns(93) : 76)));
    assert.equal(panel.rows[4][100 - 4 - detailColumns(93)] === "│", width === 100);
  }
  const review = frame({ ...screen, review: { review: ["Change due date"], project: "/workspace/harbour" } }, 80, 24);
  assert.deepEqual(review.at("Change due date"), { kind: "reader" });
});

test("narrow stacked layout reserves only the reader rows it needs", () => {
  const screen = tasks();
  const row = screen.page.list.rows[0];
  screen.page.list.rows = Array.from({ length: 36 }, (_, i) => ({ ...row, id: "ORI-T-" + i }));
  screen.footer = hints("open edit status actions projects search commands refresh keys close-pi");
  const large = { sections: Array.from({ length: 10 }, (_, i) => ({ label: "Note", body: "Paragraph " + i })) };
  const small = { sections: [{ label: "Note", body: "Brief" }] };
  for (const [height, detail, listSize, readerSize] of [[14, large, 3, 2], [20, large, 7, 4], [20, small, 7, 4], [36, large, 18, 9], [36, small, 21, 6]]) {
    const { hits } = frame({ ...screen, detail }, 80, height);
    assert.equal(hits.filter(hit => hit.target.kind === "row").length, listSize, String(height));
    assert.equal(hits.find(hit => hit.target.kind === "reader").height, readerSize, String(height));
  }
  screen.page.reader.scroll = 2;
  frame({ ...screen, detail: large }, 80, 20);
  assert.equal(screen.page.reader.scroll, 2);
  screen.page.list.rows.length = 2;
  const { hits } = frame({ ...screen, detail: large }, 80, 20);
  assert.equal(hits.find(hit => hit.target.kind === "reader").height, 9);
});

test("a segment hint appears only when the view bar omits v/V", () => {
  const screen = tasks();
  screen.footer = hints("segment close-pi");
  for (const width of [34, 140]) {
    const { rows } = frame(screen, width, 14);
    assert.equal(rows[2].includes("v/V"), width === 140);
    assert.equal(rows.at(-2).includes("v segment"), width !== 140);
  }
});

test("tight metadata protects status, wait keys and file fields ahead of a project label", () => {
  const screen = tasks();
  const row = { ...screen.page.list.rows[0], id: "COASTGUARDLIAISONPROJECT-T-1234567890", project: "/workspace/coastguard-liaison", depth: 24 };
  screen.page.list.rows = [{ ...row, chip: statusChip("planned") }];
  const metadata = () => {
    const { rows, hits } = frame(screen, 100, 24);
    const hit = hits.find(hit => hit.target.kind === "row");
    return rows[hit.y].slice(hit.x, hit.x + hit.width).trimEnd();
  };
  assert.match(metadata(), /▌ · COASTGUARDLIAISONPROJECT… Ship the re… {2}Planned$/);
  screen.page.route.project = screen.projects[1] = row.project;
  screen.page.route.view = "Flows";
  screen.page.list.rows = [{ ...row, chip: { ...flowChip("waiting", "await: harbour-booking-and-pilotage"), rounds: "3r" } }];
  assert.match(metadata(), /◐ COASTGUARDLIAISONPROJECT-T\S*… Ship the \S*… +harb… +3r$/);
  screen.page.route.project = undefined;
  assert.match(metadata(), /harb… +3r$/);
  screen.page.route.project = row.project;
  screen.page.route.view = "Files";
  screen.page.list.rows = [{ ...row, chip: { role: "muted", word: "stored", detail: "r12  2 h ago  12 B" }, source: { author: "You", address: "sha256:01234567" } }];
  assert.match(frame(screen, 100, 24).row(0).split("\n")[1], /stored  r12  2 h ago  12 B · You · sha256:01234567/);
  assert.match(metadata(), /Ship the rele… {2}COASTGUARDLIAISONPROJECT-T-1234567890$/);
});

test("unselected context is dim across its line and stays still in either theme", () => {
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
        const list = stripTerminalSequences(line).split("│")[1].trim();
        assert.equal(textBeforeReset.trim(), list, line);
        assert(textBeforeReset.includes(row.id) || textBeforeReset.includes(row.title), line);
        if (line.includes("Blocked")) assert(textBeforeReset.includes("Blocked"), line);
      }
      assert(still.some(line => line.includes("● Inspect t")));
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

const HARBOUR = "/workspace/harbour";
const WORKSPACE = "";

function countedScreen() {
  const screen = tasks();
  screen.projects = [undefined, HARBOUR];
  screen.registered = [HARBOUR];
  screen.attention = { [WORKSPACE]: "(456)", [HARBOUR]: "(123)" };
  screen.decisions = { [WORKSPACE]: "(78)", [HARBOUR]: "(45)" };
  screen.page.route.project = HARBOUR;
  screen.page.route.view = "Needs you";
  return screen;
}

test("the project tab and the Needs you and Decisions tabs carry the counts of the scope", () => {
  const screen = countedScreen();
  const project = frame(screen, 140, 16);
  assert(project.rows[1].includes("All Projects  [harbour (123)]"), project.rows[1]);
  assert(project.rows[2].includes("[1 Needs you (123)]  2 Decisions (45)  3 Timeline"), project.rows[2]);
  assert.deepEqual(project.at("(45)"), { kind: "tab", index: 1 });
  screen.page.route.project = undefined;
  const all = frame(screen, 140, 16);
  assert(all.rows[1].includes("[All Projects]  harbour (123)"), all.rows[1]);
  assert(all.rows[2].includes("[1 Needs you (456)]  2 Decisions (78)  3 Timeline"), all.rows[2]);
});

test("a tab without a count shows none", () => {
  const screen = countedScreen();
  screen.attention = {};
  screen.decisions = {};
  const drawn = frame(screen, 140, 16);
  assert(drawn.rows[1].includes("All Projects  [harbour]"), drawn.rows[1]);
  assert(drawn.rows[2].includes("[1 Needs you]  2 Decisions  3 Timeline"), drawn.rows[2]);
});

test("an unreadable project marks its tab and leaves the view tabs without counts", () => {
  const screen = countedScreen();
  screen.attention[HARBOUR] = "(!)";
  screen.unreadable = new Set([HARBOUR]);
  const drawn = frame(screen, 140, 16);
  assert(drawn.rows[1].includes("[harbour (!)]"), drawn.rows[1]);
  assert(drawn.rows[2].includes("[1 Needs you]  2 Decisions  3 Timeline"), drawn.rows[2]);
});

test("view captions follow a rebound key in named, compact and single tabs", t => {
  const original = { ...KEYS };
  t.after(() => Object.assign(KEYS, original));
  const screen = countedScreen();
  KEYS.two = "z";
  const named = frame(screen, 140, 16).rows[2];
  const compact = frame(screen, 60, 16).rows[2];
  screen.page.route.view = "Decisions";
  const single = frame(screen, 30, 16).rows[2];
  assert.match(named, /z Decisions \(45\)/);
  assert.match(compact, /\]  z  3/);
  assert.match(single, /‹  z Decisions \(45\)  ›/);
});

test("a view tab collapsed to its digit has no count and the single tab keeps it", () => {
  const screen = countedScreen();
  const digits = frame(screen, 60, 16).rows[2];
  assert(digits.includes("[1 Needs you (123)]  2  3"), digits);
  assert(!digits.includes("(45)"), digits);
  screen.page.route.view = "Decisions";
  const single = frame(screen, 30, 16).rows[2];
  assert(single.includes("‹  2 Decisions (45)  ›"), single);
});

test("narrow tabs cut the name and keep the count whole", () => {
  for (let width = 24; width <= 40; width++) {
    for (const view of ["Needs you", "Decisions", "Tasks"]) {
      const screen = countedScreen();
      screen.page.route.view = view;
      const { rows } = frame(screen, width, 16);
      for (const row of [rows[1], rows[2]]) {
        assert(!/[()]/.test(row.replace(/ \((?:123|45)\)/g, "")), width + " " + view + " " + row);
      }
      assert(rows[1].includes(" (123)"), width + " " + view + " " + rows[1]);
      if (view !== "Tasks") assert(rows[2].includes(view === "Decisions" ? " (45)" : " (123)"), width + " " + view + " " + rows[2]);
    }
  }
});

test("counts are coloured on inactive tabs and take the tab colour on the active one", () => {
  const theme = fakeTheme("256color");
  const screen = countedScreen();
  screen.projects = [undefined, HARBOUR, "/workspace/quay", "/workspace/lost"];
  screen.registered = screen.projects.slice(1);
  screen.attention["/workspace/quay"] = "(7)";
  screen.attention["/workspace/lost"] = "(!)";
  screen.unreadable = new Set(["/workspace/lost"]);
  const lines = render(screen, theme, 140, 16).lines;
  const painted = (role, mark) => theme.fg(role, theme.bold(mark));
  assert(lines[1].includes("quay " + painted("accent", "(7)")), lines[1]);
  assert(lines[1].includes("lost " + painted("error", "(!)")), lines[1]);
  assert(lines[1].includes(painted("accent", "[harbour (123)]")), lines[1]);
  assert(lines[2].includes("2 Decisions " + painted("accent", "(45)")), lines[2]);
  assert(lines[2].includes(painted("accent", "[1 Needs you (123)]")), lines[2]);
});

test("a project count is whole or absent beside any state label and name length", () => {
  for (let width = 24; width <= 40; width++) {
    for (const state of [{}, { busy: true }, { online: false }]) {
      for (const name of ["ab", "harbour"]) {
        for (const count of ["(1)", "(123)", "(12345)", "(!)"]) {
          const screen = { ...countedScreen(), ...state };
          const path = "/workspace/" + name;
          screen.projects = [undefined, path];
          screen.registered = [path];
          screen.page.route.project = path;
          screen.attention = { [path]: count };
          const header = frame(screen, width, 16).rows[1];
          assert(!/[()!]/.test(header.replace(" " + count, "")), width + " " + count + " " + header);
        }
      }
    }
  }
});

const CONTROLS = ["tab", "segment", "scope", "projects", "maximize", "hint"];

function controlScreen(view, counts) {
  const screen = countedScreen();
  screen.projects.push("/workspace/quay", "/workspace/lighthouse");
  screen.registered = screen.projects.slice(1);
  screen.page.route.view = view;
  screen.footer = hints("open move actions segment filter search commands refresh keys close-pi");
  if (!counts) screen.attention = screen.decisions = {};
  return screen;
}

// The cells an active, bracketed tab or segment and the cell on each side of it take.
function bracketSpan(row, pattern) {
  const match = pattern.exec(row);
  return match ? [{ x: visibleWidth(row.slice(0, match.index)) - 1, width: visibleWidth(match[0]) + 2 }] : [];
}

test("controls take adjacent cells without overlapping or covering the footer separator", () => {
  for (const counts of [false, true]) for (const view of ["Needs you", "Decisions", "Tasks", "Flows", "Search"]) {
    for (const width of [24, 34, 48, 60, 80, 96, 100, 140, 200]) for (const height of [8, 12, 13, 14, 24]) {
      const { hits, rows } = frame(controlScreen(view, counts), width, height);
      const label = [counts, view, width, height].join(" ") + "\n" + rows.join("\n");
      const controls = hits.filter(hit => CONTROLS.includes(hit.target.kind));
      for (const hit of controls) assert(hit.width >= 3 && hit.x >= 1 && hit.x + hit.width <= width - 1, JSON.stringify(hit) + label);
      for (const [i, a] of hits.entries()) for (const b of hits.slice(i + 1)) {
        if (["list", "reader"].includes(b.target.kind)) continue;
        assert(a.x + a.width <= b.x || b.x + b.width <= a.x || a.y + a.height <= b.y || b.y + b.height <= a.y, JSON.stringify([a, b]) + label);
      }
      const contiguous = (kinds, spans, y) => {
        const strip = [...controls.filter(hit => kinds.includes(hit.target.kind) && (y === undefined || hit.y === y)), ...spans].sort((a, b) => a.x - b.x);
        strip.slice(1).forEach((span, i) => assert.equal(strip[i].x + strip[i].width, span.x, JSON.stringify(strip) + label));
      };
      contiguous(["scope", "projects"], bracketSpan(rows[1], /\[(?!F4)[^\]]*\]/));
      contiguous(["tab"], bracketSpan(rows[2], /\[\d [^\]]*\]/));
      if (controls.some(hit => hit.target.kind === "segment")) contiguous(["segment"], bracketSpan(rows[2], /\[[A-Z][^\]]*\]/));
      for (const y of [height - 3, height - 2]) {
        const row = controls.filter(hit => hit.y === y && hit.target.kind === "hint");
        if (row.length > 1) {
          const separators = [...rows[y].matchAll(/ · /g)];
          if (width === 200) assert.equal(separators.length, row.length - 1, label);
          for (const separator of separators) {
            const x = visibleWidth(rows[y].slice(0, separator.index + 1));
            assert(!row.some(hit => hit.x <= x && x < hit.x + hit.width), label);
          }
        }
        row.slice(1).forEach((hit, i) => {
          const end = row[i].x + row[i].width;
          assert(end === hit.x || rows[y].slice(end, hit.x) === "·", label);
        });
      }
    }
  }
});

test("header and footer controls take the frame border or rule beside them, and nothing else", () => {
  const screen = controlScreen("Tasks", false);
  const target = ({ hits }, x, y) => hits.find(h => h.x <= x && x < h.x + h.width && h.y <= y && y < h.y + h.height)?.target;
  for (const width of [80, 140]) {
    const short = frame(screen, width, 13);
    const tall = frame(screen, width, 14);
    const x = (panel, label, y) => visibleWidth(panel.rows[y].slice(0, panel.rows[y].indexOf(label)));
    assert.deepEqual(target(tall, x(tall, "quay", 1), 0), { kind: "scope", index: 2 });
    assert.deepEqual(target(tall, x(tall, "[F4", 1), 0), { kind: "maximize" });
    assert.deepEqual(target(tall, x(tall, "3", 2), 3), { kind: "tab", index: 2 });
    assert.deepEqual(target(short, x(short, "3", 2), 3), { kind: "row", index: 0 });
    assert.deepEqual(target(tall, x(tall, "3", 2), 4), { kind: "row", index: 0 });
    for (const panel of [short, tall]) {
      const bottom = panel.rows.length - 1;
      assert.deepEqual(target(panel, x(panel, "Esc close", bottom - 1), bottom), { kind: "hint", index: 9 });
    }
    const rule = tall.rows.findLastIndex(row => row.includes("───") && row.startsWith("│"));
    assert(rule >= 0, tall.rows.join("\n"));
    for (let cell = 0; cell < width; cell++) assert.equal(target(tall, cell, rule), undefined, String(cell));
  }
});

test("the collapsed view bar has one target for its label and the arrow after it", () => {
  const { hits, rows } = frame(controlScreen("Tasks", true), 34, 14);
  const tabs = hits.filter(hit => hit.target.kind === "tab");
  assert.equal(tabs.length, 2);
  const [previous, next] = tabs;
  assert.deepEqual([previous.x, previous.x + previous.width], [1, rows[2].indexOf("4 Tasks")]);
  assert.equal(next.x + next.width, rows[2].indexOf("›") + 2);
});

test("the two spaces in a tight footer belong to their respective neighbours", () => {
  const panel = frame({ ...tasks(), footer: hints("bksp close-pi") }, 24, 8);
  const y = panel.rows.findIndex(row => row.includes("Bksp back  Esc close"));
  assert(y >= 0, panel.rows.join("\n"));
  const gap = panel.rows[y].indexOf("  Esc");
  for (const index of [0, 1]) {
    assert.deepEqual(panel.hits.find(hit => hit.y === y && hit.x <= gap + index && gap + index < hit.x + hit.width)?.target,
      { kind: "hint", index });
  }
});

test("drawing the reader and the Keys list leaves their scroll to the caller", () => {
  const screen = tasks();
  screen.detail = { sections: Array.from({ length: 30 }, (_, i) => ({ key: String(i), label: "Note", body: "Paragraph " + i })) };
  screen.page.expanded = true;
  screen.page.reader = { scroll: 1000, focusKey: "20", revealFocus: true, restoreTop: { section: "gone", offset: 0 } };
  const before = structuredClone(screen.page.reader);
  const { placement } = frame(screen, 80, 20);
  assert(placement.reader.scroll < 1000);
  assert.equal(placement.reader.focusVisible, true);
  assert.deepEqual(screen.page.reader, before);
  assert.deepEqual(frame(screen, 80, 20).placement, placement);
  const help = { ...screen, keysHelp: { scroll: 1000 } };
  assert(frame(help, 80, 20).placement.keysScroll < 1000);
  assert.equal(help.keysHelp.scroll, 1000);
});
