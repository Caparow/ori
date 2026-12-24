import assert from "node:assert/strict";
import test from "node:test";
import { stripTerminalSequences, visibleWidth } from "@earendil-works/pi-tui";
import { render } from "../dist/ui/render.js";
import { initialRoute, UNREADABLE_CHIP } from "../dist/ui/browse.js";
import { FLOW_GLYPHS, FLOW_ROLES, STATUS_GLYPHS, STATUS_ROLES } from "../dist/ui/vocabulary.js";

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
  assert(!narrow.hits.some(hit => hit.target.kind === "scope"));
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
  screen.presentation = "maximized";
  const small = frame(screen, 48, 12);
  assert.deepEqual(small.at("[F4 Restore]"), { kind: "maximize" });
  assert.deepEqual(small.at("‹"), { kind: "tab", index: 2 });
  assert.deepEqual(small.at("›"), { kind: "tab", index: 4 });
  assert.deepEqual(small.at("FIRETETHER-T-125"), { kind: "row", index: 2 });
  assert(!small.hits.some(hit => hit.target.kind === "row" && hit.target.index === 0));
});

test("wrapped shortcuts keep original action indices and leave room for content", () => {
  const screen = tasks();
  screen.footer = ["↵ detail", "↑↓ select", "1–6 views", "e edit", "N new", "c note", "p project", "/ search", "r refresh", "? actions", "⎋ close"];
  const { at } = frame(screen, 60, 16);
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
  const navigation = ["↵ detail", "↑↓ select", "1–6 views"];
  const common = ["p project", "/ search", "⇞⇟ scroll", "N new", "v files", "r refresh", "? actions", "⎋ close"];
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
    if (width <= 120) assert.match(metadata, /FIRETETHER-T-123  +harbour  +flo\w*…$/);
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
  assert(UNREADABLE_CHIP.role);
});

test("child progress stays beside a truncated title", () => {
  const screen = tasks();
  screen.page.list.rows[0] = { ...screen.page.list.rows[0], depth: 0, title: "Launch the harbour booking service for the entire northern fleet", progress: "[0/3]" };
  for (const width of [60, 80, 110]) {
    const { rows } = frame(screen, width, 14);
    assert(rows.some(line => line.includes("Laun") && line.includes("[0/3]")), width + ":\n" + rows.join("\n"));
  }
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
