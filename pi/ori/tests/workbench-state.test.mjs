import assert from "node:assert/strict";
import test from "node:test";
import { setImmediate as settle } from "node:timers/promises";
import { createWorkbenchSession } from "../dist/ui/index.js";
import { FILTER_SHEETS } from "../dist/ui/filters.js";
import { FilterForm } from "../dist/ui/form.js";
import { initialRoute } from "../dist/ui/browse.js";
import { previewOf } from "../dist/ui/preview.js";
import { projectStatus, branchCounts, servedPage, browsedScreen, end, fakeTheme, frame, left, save, tab, ui } from "./ui-support.mjs";

const project = "/one";
const empty = async () => servedPage([]);
function services() {
  return {
    projects: {
      projectListJson: async () => ({ projects: [project] }),
      projectStatusJson: async () => projectStatus({ projects: [], counts: { attention: 0n, openDecisions: 0n } }),
    },
    tasks: { taskListJson: empty }, flows: { flowListJson: empty }, decisions: { taskDecisionsJson: empty },
  };
}

async function open(t, client, session) {
  const view = ui(t, { project }, { session, client: () => client });
  view.screen();
  await settle();
  return view;
}

for (const kind of ["search", "filter"]) test(kind + " restores the cursor when the workbench reopens", async t => {
  const session = createWorkbenchSession();
  const client = services();
  const first = await open(t, client, session);
  first.send("4");
  await settle();
  const key = kind === "search" ? "/" : "f";
  first.send(key);
  if (kind === "filter") first.send(tab, tab, tab);
  first.send("a", "c", left);
  first.pane.dispose();
  const next = await open(t, client, session);
  next.send("4");
  await settle();
  next.send(key, "b", end);
  assert.match(next.screen(), /abc/);
});

test("project removal preserves an uncertain submission", async t => {
  const client = services();
  const session = createWorkbenchSession();
  const write = Promise.withResolvers();
  client.tasks.taskAddJson = () => write.promise;
  const v = await open(t, client, session);
  v.send("4");
  await settle();
  v.send("N", "A", save, save);
  const pending = session.uncertain;
  assert.equal(pending.project, project);
  client.projects.projectListJson = async () => ({ projects: [] });
  write.reject(new Error("Disconnected"));
  await settle();
  const tabs = v.screen().split("\n")[1];
  assert.match(tabs, /\[All Projects\]/);
  assert.doesNotMatch(tabs, /\bone\b/);
  assert.match(v.screen(), /Delivery uncertain/);
  assert.equal(session.uncertain, pending);
});

test("a late count reply cannot replace a newer tab count or repaint a disposed host", async t => {
  const client = services();
  const v = await open(t, client, createWorkbenchSession());
  const status = attention => projectStatus({ projects: [{ project, attention, openDecisions: 0n }], counts: { attention, openDecisions: 0n } });
  for (const dispose of [false, true]) {
    const pending = Promise.withResolvers();
    let requested = false;
    client.projects.projectStatusJson = () => { requested = true; return pending.promise; };
    v.pane.refresh();
    await settle();
    assert(requested, "count read started");
    if (dispose) v.pane.dispose();
    else {
      client.projects.projectStatusJson = async () => status(3n);
      v.pane.refresh();
      await settle();
      assert.match(v.screen(), /one \(3\)/);
    }
    let paints = 0;
    v.tui.requestRender = () => paints++;
    pending.resolve(status(9n));
    await settle();
    assert.equal(paints, 0);
    if (!dispose) assert.match(v.screen(), /one \(3\)/);
  }
});

test("a decision preview uses the frame time and counts continuations before the parent link", async t => {
  const now = new Date("2026-01-01T12:00:00Z");
  t.mock.timers.enable({ apis: ["Date"], now: now.getTime() + 3_600_000 });
  const task = { title: "Which?", type_: "decision", status: "planned", resolution: "open",
    author: { agent: "beacon" }, createdAt: "2026-01-01T10:00:00Z",
    ancestors: [{ title: "Harbour" }], tags: [], counts: {}, branchCounts: branchCounts(1n, 1n, 1n, 0n) };
  const sections = [{ open: { kind: "more", page: "links" } }, { label: "Notes" }, { open: { kind: "parent" } }];
  const { facts } = previewOf({ now, row: { target: { kind: "task" } }, project, rows: 20,
    detail: { record: { task, options: [] }, sections } });
  assert.equal(facts.find(f => f.name === "asked by").value(80).lines[0].at(-1).text, " · 2 h ago");
  assert.deepEqual(facts.find(f => f.name === "path").target, { kind: "link", index: 1 });
  const screen = await browsedScreen({ ...initialRoute(project), view: "Decisions" }, [{ ...task, project, id: "B-D-1" }], [project]);
  const detail = { record: { task, options: [] }, sections: [] };
  assert.match(frame({ ...screen, now, detail }, 140, 32).rows.join("\n"), /beacon · 2 h ago/);
});

test("resizing the filter panel preserves focus and the insertion point", () => {
  const form = new FilterForm(fakeTheme("plain"), FILTER_SHEETS.Tasks.open(initialRoute(project)));
  form.focus(3);
  for (const key of ["a", "c", left]) form.handleInput(key);
  for (const width of [80, 40, 80]) {
    const { lines } = form.renderPanel(width, 6);
    assert(lines.some(line => line.includes("▌") && line.includes("Tags")));
  }
  form.handleInput("b");
  assert.equal(form.field.value, "abc");
});

for (const hide of [true, false]) test(hide ? "hiding closed removes only the closed status" : "choosing closed makes it visible", () => {
  const sheet = FILTER_SHEETS.Search;
  const route = initialRoute(project);
  route.search = { ...route.search, visibility: hide ? "shown" : "hidden", status: hide ? ["planned", "closed"] : ["planned"] };
  const draft = sheet.open(route);
  const closed = draft.fields.find(f => f.label === "Closed");
  const status = draft.fields.find(f => f.label === "Status");
  const changed = hide ? closed : status;
  changed.value = hide ? "hidden" : "planned,closed";
  const expected = hide ? ["hidden", "planned"] : ["shown", "planned,closed"];
  sheet.apply(route, draft);
  assert.deepEqual([route.search.visibility, route.search.status.join(",")], expected);
  changed.derive(changed.value, draft.fields);
  assert.deepEqual([closed.value, status.value], expected);
});
