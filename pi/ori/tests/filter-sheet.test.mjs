import assert from "node:assert/strict";
import test from "node:test";
import { stripTerminalSequences, visibleWidth } from "@earendil-works/pi-tui";
import { initialRoute } from "../dist/ui/browse.js";
import { FILTER_SHEETS } from "../dist/ui/filters.js";
import { FilterForm } from "../dist/ui/form.js";
import { render } from "../dist/ui/render.js";
import { fixture } from "../../tests/fixture.mjs";
import { activeTask, add, clickCell, counted, ctrlR, down, f2, fakeTheme, left, right, save, shiftTab, tab, ui, up } from "./ui-support.mjs";

const del = "\x1b[3~";

test("task filter fields stay beside the original list until applied, cancelled or reset", async t => {
  const fx = await fixture(t);
  const parent = await add(fx.client, fx.project, "Harbour", { status: "in-progress" });
  await add(fx.client, fx.project, "Breakwater", { parent: parent.id });
  const { ready, screen, send } = ui(t, fx, { rows: 24 });
  await ready("Harbour");
  send("4");
  await ready("Breakwater");
  send("f");
  for (const name of ["Type", "Status", "Flow", "Tags · comma-separated (AND)", "Top-level only", "Breakwater", "Ctrl+R reset"]) assert(screen().includes(name), screen());
  send(down, down, tab, tab, " ");
  assert.match(screen(), /▌ Top-level only.*Yes/);
  assert(screen().includes("Breakwater"));
  send(save);
  await ready("· Top-level only");
  assert(!screen().split("\n").some(line => line.split(" │ ")[0].includes("Breakwater")));
  send("f", shiftTab, ctrlR);
  assert.match(screen(), /▌ Top-level only.*No/);
  send(f2);
  assert.match(screen(), /· Top-level only/);
  send("f", right, tab, right, tab, right, ctrlR, save);
  await ready("Breakwater");
  assert(!screen().includes("Top-level only"));
});

test("Timeline text fields own caret movement, Space, x and Delete; reset clears their editors and restores default groups", async t => {
  const { fx } = await activeTask(t, "Harbour");
  const { send, ready, screen } = ui(t, fx);
  await ready("Harbour");
  send("3");
  await ready("[3 Timeline]");
  send("f", " ", down, down, " ");
  assert.match(screen(), /▌ Logs.*On/);
  send(...Array(5).fill(tab), ..."AB", left, "x", " ", right, left, del);
  const plain = () => stripTerminalSequences(screen());
  assert.match(plain(), /▌ Task ID.*Ax +│/);
  send("Z");
  assert.match(plain(), /▌ Task ID.*Ax Z +│/);
  send(tab, ..."2026-02-01 13:57", tab, ..."2026-02-02");
  assert.match(plain(), /Period from.*2026-02-01 13:57/);
  assert.match(plain(), /▌ Period to.*2026-02-02/);
  send(ctrlR);
  assert(!plain().includes("2026-02") && !plain().includes("Ax"));
  assert.match(plain(), /Status.*On/);
  assert.match(plain(), /Logs.*Off/);
  send(up, ..."2025-01-02", save);
  await ready("from 2025-01-02");
});

test("filter clicks focus then change a field, wheels step focus and the visible list is inert", async t => {
  const { fx } = await activeTask(t, "Harbour");
  await add(fx.client, fx.project, "Ferry");
  const reads = counted(fx, "/taskShow");
  const { pane, ready, send } = ui(t, fx, { rows: 24, client: reads.client });
  await ready("Harbour");
  send("4");
  await ready("Ferry");
  send("d", "f");
  const before = reads.bodies.length;
  for (const width of [100, 80]) {
    const panel = () => pane.render(width);
    const point = text => {
      const lines = panel();
      const y = lines.findIndex(line => line.includes(text));
      assert(y >= 0, lines.join("\n"));
      return { x: lines[y].indexOf(text), y, width, height: lines.length, button: "left" };
    };
    const click = text => clickCell(pane, point(text));
    const wheel = text => pane.handleMouse({ ...point(text), type: "wheel", wheelDelta: 1 });
    const original = panel();
    click("Harbour");
    click("Ferry");
    wheel("Harbour");
    assert.deepEqual(panel(), original);
    click("Top-level only:");
    assert.match(panel().join("\n"), /▌ Top-level only.*No/);
    click("Top-level only:");
    assert.match(panel().join("\n"), /▌ Top-level only.*Yes/);
    wheel("Top-level only:");
    assert.match(panel().join("\n"), /▌ Type/);
    send(ctrlR);
  }
  assert.equal(reads.bodies.length, before);
});

test("a 24×8 search sheet shows the check mark when toggling Descriptions", async t => {
  const { fx } = await activeTask(t, "Harbour");
  const view = ui(t, fx, { rows: 12 });
  await view.ready("");
  view.send("/", ..."Harbour", "\r");
  await view.ready("Search ·");
  view.send("f", shiftTab, shiftTab, right);
  const panel = () => view.pane.render(24).map(stripTerminalSequences);
  const before = panel();
  assert.equal(before.length, 8);
  assert(before.some(line => line.includes("▌ Field: Desc")), before.join("\n"));
  view.send(" ");
  const after = panel();
  assert.notDeepEqual(after, before);
  assert(after.some(line => /▌ Field: .*✓/.test(line)), after.join("\n"));
  view.send(" ");
  assert.deepEqual(panel(), before);
});

test("tiny panels keep the focused field and its hit within bounds without a list or divider", () => {
  const theme = fakeTheme("truecolor");
  for (const view of ["Timeline", "Tasks", "Search"]) {
    const route = { ...initialRoute("/harbour"), view };
    const draft = FILTER_SHEETS[view].open(route);
    const filters = new FilterForm(theme, draft);
    const row = { project: route.project, id: "ORI-T-1", title: "Breakwater", chip: { word: "", role: "muted" }, target: { kind: "task" } };
    const screen = { filters, page: { route, list: { rows: [row], warnings: [] }, index: 0, reader: { scroll: 0 }, expanded: false },
      projects: [route.project], registered: [], attention: {}, decisions: {}, unreadable: new Set(), online: true, busy: false, message: "", footer: [{ id: "submit", label: "apply" }, { id: "reset" }, { id: "leave-f2" }, { id: "close-pi" }] };
    for (const [i, field] of draft.fields.entries()) {
      filters.focus(i);
      for (const width of [24, 96]) {
        for (const height of [1, 2, 3]) {
          const { lines } = filters.renderPanel(width - 4, height);
          assert(lines.length <= height && lines.every(line => visibleWidth(line) <= width - 4));
          assert(lines.map(stripTerminalSequences).some(line => line.includes("▌ " + field.label.split(" ")[0])));
        }
        const { lines, hits } = render(screen, theme, width, 8);
        assert.equal(lines.length, 8);
        assert(lines.every(line => visibleWidth(line) === width));
        assert(!lines.map(stripTerminalSequences).some(line => line.includes("Breakwater") || line.includes(" │ ")));
        const hit = hits.find(hit => hit.target.kind === "field" && hit.target.index === i);
        assert(hit && hit.width >= 3 && hit.x + hit.width <= width && lines[hit.y].includes("▌"));
      }
    }
  }
});

test("the focused field has the bar on the pane and the selection's fill after it", () => {
  const theme = fakeTheme("truecolor");
  const filters = new FilterForm(theme, FILTER_SHEETS.Tasks.open(initialRoute("/harbour")));
  const { lines } = filters.renderPanel(60, 10);
  const focused = lines.filter(line => line.includes("▌"));
  assert.equal(focused.length, 1);
  assert(focused[0].startsWith(theme.fg("accent", "▌") + theme.getBgAnsi("selectedBg")), JSON.stringify(focused[0]));
  assert(focused[0].endsWith("\x1b[49m"), JSON.stringify(focused[0]));
});
