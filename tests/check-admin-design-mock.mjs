import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import test from "node:test";
import { runInNewContext } from "node:vm";

const html = readFileSync(new URL("../docs/ui/design-mock.html", import.meta.url), "utf8");
const script = html.split("<script>")[1].split("</script>")[0];

function loadMock() {
  const handlers = {};
  const pane = {
    clientWidth: 960, querySelectorAll: () => [], querySelector: () => null,
    classList: { toggle() {} }, setAttribute() {},
  };
  const document = {
    documentElement: { dataset: {} },
    querySelector: () => null,
    getElementById: () => pane,
    addEventListener(type, fn) { handlers[type] = fn; },
  };
  const mock = runInNewContext(script.replace("// Boot!\nrender();",
    "render = renderTUI; toast = () => {}; return { store, renderTUI, renderInspector, renderWebTimeline, renderWebTaskTree, fmtSize, tagList, getFilteredTasks, mutateCreateTask, mutateMoveTask, renderWebFiles, " +
    "bulkKey, bulkSelection, bulkReview, applyBulkEdits, bulkPreview, applyDeletion, filePin, swimScale, swimTicks, " +
    "zoom: zoomSwim, pan: panSwim, layoutSwimMarkers };"), {
    document, window: { addEventListener() {} }, getComputedStyle: el => el.style,
    setInterval() {}, matchMedia: () => ({ matches: true, addEventListener() {} }),
  });
  return { ...mock, handlers, pane };
}

test("Select isolates task checks from inspection, filtered context and other projects", () => {
  const { store, renderWebTaskTree, bulkKey, bulkSelection } = loadMock();
  const task = store.data.tasks.find(t => t.id === "BCN-D-3");
  const other = store.data.tasks.find(t => t.id === "ORI-T-1");
  store.view = "tasks";
  assert.doesNotMatch(renderWebTaskTree(), /data-pick=/);
  assert.doesNotMatch(renderWebTaskTree(), /data-bulk="export"/);
  store.bulk = { files: false, retired: false, picks: new Map() };
  const visible = new Set([bulkKey(task), bulkKey(other)]);
  assert(bulkSelection(store.bulk, visible).ambiguous);
  store.bulk.picks.set(bulkKey(task), { ...task });
  const locked = bulkSelection(store.bulk, visible);
  assert.equal(locked.project, task.project);
  assert.deepEqual(Array.from(locked.available), [task]);
  store.taskQuery = "502 burst";
  for (const taskView of ["tree", "table", "kanban", "swimlanes"]) {
    store.taskView = taskView;
    const page = renderWebTaskTree();
    assert.match(page, /aria-label="Select beacon · BCN-D-3" checked/);
    assert.doesNotMatch(page, /aria-label="Select beacon · BCN-T-1"/);
    assert.match(page, /data-bulk="visible"/);
    assert.match(page, /data-bulk="edit"[^]*data-bulk="export"[^]*id="bulk-export-panel"[^]*data-bulk="delete"/);
  }
  const hidden = bulkSelection(store.bulk, new Set());
  assert.deepEqual(Array.from(hidden.stale), [bulkKey(task)]);
  assert.equal(hidden.missing, 1);
  task.revision++;
  task.archived = true;
  const refreshed = bulkSelection(store.bulk, visible);
  assert.equal(refreshed.missing, 0);
  assert.deepEqual(Array.from(refreshed.stale), [bulkKey(task)]);
  assert.deepEqual(Array.from(refreshed.archived), [bulkKey(task)]);
});

test("Edit retains the common patch when the second task changes and requires a fresh review", () => {
  const { store, bulkReview, applyBulkEdits } = loadMock();
  const rows = store.data.tasks.filter(t => ["BCN-D-3", "BCN-M-5"].includes(t.id));
  const draft = { assignee: "", value: "", addTags: "", removeTags: "", status: "", reason: "", disposition: "" };
  store.bulk = { files: false, retired: false };
  const edit = { owner: store, items: rows.map(t => ({ ...t })), deleting: false, draft };
  assert.equal(bulkReview(edit).count, 0);
  draft.status = "closed";
  assert.equal(bulkReview(edit).count, 0);
  Object.assign(draft, { disposition: "rejected", reason: "Superseded", assignee: "clear", addTags: "#Release", removeTags: "release" });
  assert.match(bulkReview(edit).error, /cannot be added and removed/);
  draft.removeTags = "";
  const first = rows[0].revision;
  rows[1].revision++;
  assert(bulkReview(edit).stale);
  assert.equal(bulkReview(edit).count, 0);
  assert.equal(rows[0].revision, first);
  assert.equal(draft.reason, "Superseded");
  edit.items = rows.map(t => ({ ...t }));
  const result = bulkReview(edit);
  assert.equal(result.error, "");
  assert.equal(result.count, 2);
  applyBulkEdits(result.rows, result.changes, draft);
  assert.equal(rows[0].revision, first + 1);
  for (const row of rows) {
    assert.equal(row.assignee, "");
    assert(row.tags.includes("release"));
    assert.equal(row.status, "closed");
    assert.equal(row.disposition, "rejected");
  }
  assert(store.data.events.slice(0, 2).every(e => e.type === "status" && e.reason === draft.reason));
});

test("Rename keeps old history, actual owners and retired scope separate", () => {
  const { store, bulkReview, applyBulkEdits, renderWebFiles, bulkKey } = loadMock();
  const [file, projectFile, child] = store.data.artifacts;
  const rows = [file, child];
  const before = file.versions;
  store.inspector = { project: file.project, id: file.taskId, bulk: { files: true, retired: false, picks: new Map() } };
  const draft = { names: ["final.md", "trace"] };
  const edit = { owner: store.inspector, items: rows.map(t => ({ ...t })), deleting: false, draft };
  assert.notEqual(bulkKey(file), bulkKey({ ...file, taskId: null }));
  child.revision++;
  assert(bulkReview(edit).stale);
  edit.items = rows.map(t => ({ ...t }));
  const result = bulkReview(edit);
  assert.equal(result.count, 2);
  applyBulkEdits(result.rows, result.changes, draft);
  assert.equal(file.name, "final.md");
  assert.equal(store.retired[0].versions, before);
  assert.equal(store.retired[1].taskId, child.taskId);
  edit.items = rows.map(t => ({ ...t }));
  draft.names = ["reviews/report.md", "second"];
  assert.match(bulkReview(edit).error, /unused name/);
  store.inspector.bulk.retired = true;
  const retired = renderWebFiles(file.project, rows);
  assert(retired.includes("BCN-D-3 · envoy-502-trace"));
  assert(!retired.includes(projectFile.name));
  assert(!retired.includes("final.md"));
  assert.doesNotMatch(retired, /data-bulk="edit"/);
  assert.doesNotMatch(retired, /data-bulk="export"|bulk-export-panel/);
  const trace = store.retired[1];
  const finding = store.data.tasks.find(t => t.id === trace.taskId);
  assert.equal(trace.source, "linked");
  assert.equal(finding.logs.length, 0);
  const deletion = { owner: store.inspector, items: [trace], deleting: true, keepCurrent: false };
  assert(bulkReview(deletion).error);
  delete finding.evidencePin;
  assert.equal(bulkReview(deletion).error, "");
});

test("Prune skips pins and current, counts only eligible names and invalidates an unchanged file revision", () => {
  const { store, bulkKey, bulkSelection, bulkPreview, applyDeletion, filePin } = loadMock();
  const [file, other] = store.data.artifacts;
  file.revision = 5;
  file.versions = [5, 4, 3].map(revision => ({ ...file.versions[0], revision }));
  const key = bulkKey(file);
  const bulk = { files: true, retired: false, picks: new Map([[key, { ...file }]]) };
  store.data.tasks[0].logs.push({ pin: filePin(file, 3) });
  assert.match(bulkPreview([file], true, false).error, /pins/);
  const preview = bulkPreview([file, other], true, true);
  assert.equal(preview.names, 1);
  assert.deepEqual(Array.from(preview.versions, v => v.revision), [4]);
  assert.equal(file.versions.length, 3);
  applyDeletion(preview);
  assert.equal(file.revision, 5);
  assert.deepEqual(Array.from(file.versions, v => v.revision), [5, 3]);
  assert.equal(bulkPreview([file], true, true).versions.size, 0);
  assert.deepEqual(Array.from(bulkSelection(bulk, new Set([key])).stale), [key]);
});

test("Delete counts overlapping descendants once and checks boundary links and active flows", () => {
  const { store, bulkPreview, applyDeletion, mutateCreateTask } = loadMock();
  const root = store.data.tasks.find(t => t.id === "BCN-T-1");
  const child = store.data.tasks.find(t => t.id === "BCN-D-3");
  assert.match(bulkPreview([child], false, false).error, /links/);
  const preview = bulkPreview([root, child], false, false);
  assert.match(preview.error, /flows/);
  assert.equal(preview.tasks.size, 4);
  assert.equal(preview.names, 2);
  assert.equal(preview.versions.size, 3);
  const archived = store.data.tasks.find(t => t.id === "BCN-T-6");
  const allowed = bulkPreview([archived], false, false);
  assert.equal(allowed.error, "");
  applyDeletion(allowed);
  assert(!store.data.tasks.includes(archived));
  mutateCreateTask({ project: root.project, type: "task", title: "Replacement", tags: [] });
  assert(!store.data.tasks.some(t => t.id === archived.id), "Never reuse a deleted task ID");
});

test("Moving a task into a project cannot reuse the last deleted ID", () => {
  const { store, bulkPreview, applyDeletion, mutateMoveTask } = loadMock();
  const archived = store.data.tasks.find(t => t.id === "BCN-T-6");
  const incoming = store.data.tasks.find(t => t.id === "ORI-T-1");
  applyDeletion(bulkPreview([archived], false, false));
  const moved = mutateMoveTask(incoming.project, incoming.id, archived.project, null);
  assert.equal(moved.id, "BCN-T-7");
});

function needsYou(blocked) {
  const { store, renderTUI, handlers, pane } = loadMock();
  store.mode = "tui";
  const project = store.data.projects[0].path;
  store.data.flows = [];
  store.data.tasks = Array.from({ length: blocked + 1 }, (_, i) => ({
    logs: [],
    project, id: "BCN-T-" + (i + 1), type: "task", title: "Task " + (i + 1), status: i < blocked ? "blocked" : "in-progress",
  }));
  renderTUI();
  return {
    store,
    pane,
    renderTUI,
    selected: () => store._tuiRows[store.tuiCursor],
    key: key => handlers.keydown({ key, target: {}, preventDefault() {} }),
    click(index) {
      const row = { hasAttribute: name => name === "data-tui-row", dataset: { tuiRow: String(index) } };
      handlers.click({ target: { closest: selector => selector.includes("[data-tui-row]") ? row : null } });
    },
  };
}

for (const [view, count, total] of [
  ["decisions", 0, "0 open"], ["decisions", 1, "1 open"], ["flows", 0, "0 flows"], ["flows", 1, "1 flow"],
]) {
  test(view + " counts the unavailable row only in the position with " + total, () => {
    const { store, renderTUI, pane } = loadMock();
    store.mode = "tui";
    store.view = view;
    store.data.projects[1].error = "Access denied";
    const project = store.data.projects[0].path;
    store.data.tasks = count ? [{ project, id: "D-1", type: "decision", status: "open", resolution: "open", title: "Choose" }] : [];
    store.data.flows = count ? [{ project, taskId: "T-1", state: "running" }] : [];
    renderTUI();
    assert.equal(store._tuiRows[0].kind, "unavailable");
    assert.equal(pane.innerHTML.match(/class="tui-dim" role="status">([^<]*)/)[1], total + "  1/" + (count + 1));
  });
}

const { footers } = JSON.parse(readFileSync(new URL("fixtures/footers.json", import.meta.url), "utf8"));
for (const [pixels, columns] of [[640, 80], [768, 100]]) {
  test("Needs you fits both detail states at " + pixels + " px", () => {
    const ui = needsYou(12);
    ui.store.data.projects = ui.store.data.projects.filter(project => !project.error);
    ui.pane.clientWidth = pixels;
    ui.renderTUI();
    const expected = footers.find(f => f.ui === "tui" && f.state === "needs-task" && f.columns === columns);
    const line = () => Array.from(ui.store._tuiFooterActions, ([key, label]) => key + " " + label).join(" · ");
    assert.equal(line(), expected.lines[0]);
    assert.equal(ui.store.tuiHideDetails, false);
    assert.match(ui.pane.innerHTML, /class="tui-pane-right"/);
    ui.key("d");
    assert.equal(line(), expected.lines[0]);
    assert.equal(ui.store.tuiHideDetails, true);
    assert.doesNotMatch(ui.pane.innerHTML, /class="tui-pane-right"/);
    ui.key("d");
    assert.match(ui.pane.innerHTML, /class="tui-pane-right"/);
  });
}

test("Terminal previews render the full task title", () => {
  const ui = needsYou(1);
  const title = "Long task title ".repeat(20).trim();
  ui.store.data.tasks[0].title = title;
  ui.renderTUI();
  assert(ui.pane.innerHTML.includes(`class="tui-preview-title">${title}</div>`));
});

test("Right opens the blocked Needs you task and Left returns", () => {
  const ui = needsYou(1);
  ui.pane.clientWidth = 1600;
  ui.renderTUI();
  const id = ui.selected().id;
  assert.equal(ui.store._tuiFooterActions[0][0], "→/Enter");
  ui.key("ArrowRight");
  assert.equal(ui.store.inspector?.id, id);
  ui.key("ArrowLeft");
  assert.equal(ui.store.inspector, null);
});

test("Right unfolds a Tasks branch and opens its leaf", () => {
  const ui = needsYou(1);
  ui.pane.clientWidth = 1600;
  const [parent, child] = ui.store.data.tasks;
  child.parent = parent.id;
  ui.store.expanded.clear();
  ui.key("4");
  const visible = () => Array.from(ui.store._tuiRows, row => row.id);
  assert.deepEqual(visible(), [parent.id]);
  assert.equal(ui.store._tuiFooterActions[0][0], "Enter");
  ui.key("ArrowRight");
  assert.deepEqual(visible(), [parent.id, child.id]);
  assert.equal(ui.selected().id, parent.id);
  assert.equal(ui.store.inspector, null);
  ui.key("j");
  assert.equal(ui.selected().id, child.id);
  ui.key("ArrowLeft");
  assert.equal(ui.selected().id, parent.id);
  ui.key("j");
  assert.equal(ui.store._tuiFooterActions[0][0], "→/Enter");
  ui.key("ArrowRight");
  assert.equal(ui.store.inspector?.id, child.id);
});

test("Tasks arrows unfold, enter the first child, return to the parent, fold and go back", () => {
  const ui = needsYou(2);
  const [root, child, leaf] = ui.store.data.tasks;
  child.parent = root.id;
  leaf.parent = child.id;
  ui.store.expanded.clear();
  ui.key("p"); // Record Needs you in history before the direct view switch.
  ui.key("4");
  ui.key("ArrowRight");
  assert.equal(ui.selected().id, root.id);
  ui.key("ArrowRight");
  const entered = ui.selected().id;
  ui.key("g");
  ui.key("j");
  assert.equal(ui.selected().id, child.id);
  ui.key("ArrowLeft");
  const returned = ui.selected().id;
  ui.key("g");
  ui.key("ArrowLeft");
  assert.equal(ui.store.view, "tasks");
  assert.equal(ui.store.expanded.size, 0);
  ui.key("ArrowLeft");
  assert.deepEqual([entered, returned, ui.store.view], [child.id, root.id, "needs"]);
});

test("Tasks keeps a nonmatching parent dimmed and navigable under a filter", () => {
  const ui = needsYou(1);
  const [child, root] = ui.store.data.tasks;
  child.parent = root.id;
  ui.pane.clientWidth = 1600;
  ui.store.taskStatus = "blocked";
  ui.key("4");
  assert.deepEqual(Array.from(ui.store._tuiRows, row => row.id), [root.id, child.id]);
  ui.key("ArrowRight");
  assert.equal(ui.selected().id, child.id);
  assert.match(ui.pane.innerHTML, /class="tui-row [^"]*tui-context[^"]*" data-tui-row="0"/);
  assert(ui.store._tuiFooterActions.some(([key, label]) => key === "←" && label === "parent"));
  ui.key("ArrowLeft");
  assert.equal(ui.selected().id, root.id);
  ui.key("ArrowLeft");
  assert.deepEqual(Array.from(ui.store._tuiRows, row => row.id), [root.id]);
});

test("Tasks hides the parent hint and goes back when the parent is absent", () => {
  const ui = needsYou(1);
  const [child] = ui.store.data.tasks;
  child.parent = "BCN-T-404";
  ui.pane.clientWidth = 1600;
  ui.store.taskStatus = "blocked";
  ui.key("p");
  ui.key("4");
  assert.equal(ui.selected().id, child.id);
  const hint = ui.store._tuiFooterActions.some(([key, label]) => key === "←" && label === "parent");
  ui.key("ArrowLeft");
  assert.deepEqual({ hint, view: ui.store.view }, { hint: false, view: "needs" });
});

test("The project picker leaves project scope while Browse keeps Files on 6", () => {
  for (const [key, view] of [["4", "tasks"], ["5", "flows"], ["6", "projects"]]) {
    const ui = needsYou(1);
    ui.store.tuiScopeProject = ui.store.data.projects[0].path;
    ui.key("6");
    assert.equal(ui.store.view, "files");
    ui.key("P");
    assert.equal(ui.store.modal.kind, "picker");
    ui.key(key);
    assert.equal(ui.store.modal, null);
    assert.equal(ui.store.tuiScopeProject, null);
    assert.equal(ui.store.view, view);
    if (key === "6") {
      assert.equal(ui.store.projSegment, "open");
      ui.key("p");
      assert.equal(ui.store.projSegment, "all");
    }
  }
});

test("Task tags normalize, reject invalid input and filter on every selected tag", () => {
  const { store, tagList, getFilteredTasks } = loadMock();
  store.taskTags = tagList("#Review api, review", true);
  assert.deepEqual([...store.taskTags], ["api", "review"]);
  for (const input of ["-test", "a".repeat(49), "é", Array.from({ length: 17 }, (_, i) => i).join(",")]) {
    assert.throws(() => tagList(input, true), { name: "RangeError" });
  }
  const project = store.data.projects[0].path;
  store.data.tasks = [["api"], ["review"], ["review", "api"]].map((tags, id) =>
    ({ project, id: "T-" + id, type: "task", status: "planned", tags }));
  assert.deepEqual(Array.from(getFilteredTasks(project), row => row.task.id), ["T-2"]);
});

test("Tasks discloses secondary filters, counts categories and keeps the view when cleared", () => {
  const { store, handlers, renderWebTaskTree } = loadMock();
  const click = button => handlers.click({ target: { closest: selector => selector.startsWith("button,") ? button : null } });
  const disclosure = { hasAttribute: name => name === "data-task-filters" };
  store.taskView = "table";
  for (const scope of [null, store.data.projects[0].path]) {
    const page = () => renderWebTaskTree(scope);
    assert.match(page(), /data-task-filters[^>]*aria-expanded="false"[^>]*>Filters</);
    assert.match(page(), /id="task-subfilters" hidden/);
    assert.doesNotMatch(page(), /data-clear-filters/);
    store.taskQuery = "502";
    assert.match(page(), /data-clear-filters[^]*data-task-filters[^>]*>Filters</);
    store.taskQuery = "";
    store.taskRootsOnly = true;
    assert.match(page(), /data-clear-filters[^]*data-task-filters[^>]*>Filters \(1\)</);
    store.taskRootsOnly = false;
    click(disclosure);
    store.taskSegment = "all";
    const toolbar = page().split('class="tree-subfilters"')[0];
    assert.match(toolbar, /id="inp-task-q"[^]*data-task-seg="archived"[^]*data-task-view="tree"[^]*data-task-view="swimlanes"[^]*data-clear-filters[^>]*>Clear(?: filters)?<\/button>\s*<button[^>]*data-task-filters[^]*data-bulk="select"/);
    assert.equal(page().match(/data-clear-filters>([^<]+)/)[1], scope ? "Clear" : "Clear filters");
    store.taskQuery = "502";
    store.taskStatus = "blocked";
    store.taskTags = ["review", "api"];
    assert.match(page(), /data-task-filters[^>]*aria-expanded="true"[^>]*>Filters \(2\)</);
    assert.match(page(), /id="task-subfilters">[^]*sel-task-status[^]*sel-task-type[^]*sel-task-flow[^]*task-tag-picker[^]*btn-task-roots/);
    click(disclosure);
    assert.match(page(), /aria-expanded="false"[^>]*>Filters \(2\)</);
    click({ id: "btn-task-clear", hasAttribute: () => false });
    assert.equal(store.taskSegment, "open");
    assert.equal(store.taskView, "table");
    assert.doesNotMatch(page(), /data-clear-filters/);
  }
});

test("Swimlanes offers one focusable time ruler only when the range can zoom", () => {
  const { store, renderWebTaskTree } = loadMock();
  store.taskView = "swimlanes";
  const task = store.data.tasks.find(t => t.id === "BCN-T-6");
  store.taskSegment = "archived";
  const axis = () => renderWebTaskTree(task.project).match(/class="swim-axis"[^]*?<\/div>/)[0];
  assert.match(axis(), /class="swim-ticks"[^>]*tabindex="0"/);
  assert.match(axis(), /aria-label="Time axis[^"]*zoom[^"]*pan[^"]*reset\."/);
  assert.match(axis(), /title="[^"]*zoom/);
  assert.doesNotMatch(axis(), /<button/);
  const start = new Date(2024, 7, 19, 1, 0, 0);
  for (const duration of [0, 1, 1000, 5000, 15000, 500, 240000]) {
    task.statusHistory.changes = [
      { status: "planned", recordedAt: start.toISOString() },
      { status: "closed", recordedAt: new Date(+start + duration).toISOString() },
    ];
    const ruler = axis();
    assert.equal(ruler.includes('tabindex="0"'), duration > 1 && duration !== 1000);
    if (!duration) assert.equal(ruler.match(/<time /g).length, 1);
    const last = [...ruler.matchAll(/<time [^>]*>([^<]*)<\/time>/g)].at(-1)[1];
    if (duration === 500) assert.equal(last, "01:00:00.500");
    if (duration === 5000) assert.equal(last, "01:00:05.0");
    if (duration === 15000) assert.equal(last, "01:00:15");
    if (duration === 240000) assert.equal(last, "01:04");
  }
  task.statusHistory.changes = [];
  assert.doesNotMatch(axis(), /tabindex|<time/);
});

test("Swimlanes shows hollow diamonds only at their exact starts, including the right endpoint", () => {
  const { layoutSwimMarkers } = loadMock();
  const stamp = ms => new Date(ms).toISOString();
  const marks = [[-50, 50], [0, 0], [100000, 100100], [100001, 100001]].map(([start, end]) => ({
    dataset: { start: stamp(start), end: stamp(end), label: "History" },
    className: start === end ? "swim-marker" : "swim-segment",
    classList: { contains: () => false },
    style: { setProperty() {} }, setAttribute(name, value) { this[name] = value; },
  }));
  const strip = { children: marks, style: { setProperty() {} } };
  layoutSwimMarkers({ querySelectorAll: () => [strip] }, { start: 0, end: 100000 }, 500);
  assert.deepEqual(marks.map(mark => mark.hidden), [true, false, false, true]);
  assert.equal(marks[1].className, "swim-marker");
  assert.equal(marks[1].style.left, "0%");
  assert.equal(marks[2].className, "swim-marker swim-subpixel");
  assert.equal(marks[2].style.left, "100%");
  assert.match(marks[2]["aria-label"], /History.*< 1px/);
  assert.equal(marks[2].title, undefined);
});

test("Swimlanes clamps zoom, preserves its anchor and reconciles loaded bounds", () => {
  const { swimScale, zoom, pan } = loadMock();
  const scale = (a, b, previous) => swimScale([{ stamps: [a, b], current: false }], previous);
  const range = scale(1000, 11000, null);
  const ends = r => [r.start, r.end];
  assert.deepEqual(ends(range), [1000, 11000]);
  zoom(range, 1 / 1.25, 0.25);
  assert.deepEqual(ends(range), [1500, 9500]);
  assert.deepEqual(ends(scale(0, 12000, range)), [1500, 9500]);
  assert.deepEqual(ends(scale(2400, 12000, range)), [2400, 10400]);
  assert.deepEqual(ends(scale(0, 6000, range)), [0, 6000]);
  pan(range, 5000);
  assert.deepEqual(ends(range), [3000, 11000]);
  pan(range, -1000);
  assert.deepEqual(ends(range), [1000, 9000]);
  zoom(range, 0.01, 0.5);
  assert.deepEqual(ends(range), [4500, 5500]);
  zoom(range, 9.95, 0.5);
  assert.deepEqual(ends(range), [1000, 11000]);
  const short = scale(0, 800, null);
  zoom(short, 0.001, 0.5);
  assert.equal(short.end - short.start, 1);
  const pinned = { ...range, start: 9000, now: range.end };
  const live = swimScale([{ stamps: [1000], current: true }], pinned);
  assert.deepEqual(ends(live), [live.now - 2000, live.now]);
  assert.deepEqual(ends(scale(1000, 14000, pinned)), [9000, 11000]);
});

test("Swimlanes puts one dated track per match under a shared axis, in visual order", () => {
  const { store, renderWebTaskTree } = loadMock();
  const project = store.data.projects[0].path;
  store.taskView = "swimlanes";
  store.taskSegment = "all";
  for (const scope of [null, project]) {
    const html = renderWebTaskTree(scope);
    assert.equal(html.match(/class="swim-axis"/g)?.length, 1);
    assert.match(html, /class="swim-axis-plot"[^]*class="swim-ticks"[^]*class="swim-readout"[^]*class="swim-viewport"/);
    assert.match(html, /<time class="swim-tick[^"]*" datetime="/);
    assert.match(html, /<time class="[^"]*swim-now"[^>]*>Now</);
    assert.doesNotMatch(html, /data-swim-status|swim-col-heads/);
    const cards = [...html.matchAll(/<article class="swim-card [^]*?<\/article>/g)].map(m => m[0]);
    const ids = cards.map(card => card.match(/data-tree-key="[^"]+::([^"]+)"/)[1]);
    assert.equal(new Set(ids).size, ids.length);
    assert.equal(cards.filter(card => /task-open" tabindex="0"/.test(card)).length, 1);
    assert(cards.every(card => card.includes('class="swim-label"') && card.includes('class="swim-track')));
    for (const card of cards) {
      assert.match(card, /class="swim-label"[^]*class="swim-plot"[^]*class="swim-track/);
      assert.match(card, /class="swim-gridlines"[^]*class="swim-crosshair"/);
      for (const [mark] of card.matchAll(/<span class="swim-(?:marker|segment)\b[^>]*>/g)) {
        assert.match(mark, /tabindex="-1"/);
        assert.match(mark, /aria-label="[^"]+"/);
        assert.doesNotMatch(mark, / title=/);
      }
    }
    assert(ids.indexOf("BCN-S-4") < ids.indexOf("BCN-D-3"));
    const closed = cards[ids.indexOf("BCN-T-1")].match(/<span class="swim-segment" data-status="closed"[^>]+>/)[0];
    const [start, end] = [...closed.matchAll(/data-(?:start|end)="([^"]+)"/g)].map(m => Date.parse(m[1]));
    assert.equal(end - start, 10 * 60 * 1000);
    assert.match(closed, /aria-label="Closed, [^"]+\.\d{3} [^"]+ – [^"]+\.\d{3} [^"]+, 600000000000 ns"/);
    assert.match(cards[ids.indexOf("BCN-S-4")], /swim-marker" data-status="closed"[^]*swim-cap/);
    assert.doesNotMatch(cards[ids.indexOf("BCN-S-4")], /data-current/);
    assert.match(cards[ids.indexOf("BCN-D-3")], /swim-parent-btn[^]*swim-segment" data-status="blocked"[^>]*data-current/);
    if (!scope) {
      assert.match(html, /History truncated/);
      assert.match(html, /No timestamps/);
    }
  }
  store.taskSegment = "archived";
  const archived = renderWebTaskTree(project);
  assert.match(archived, /swim-cap/);
  assert.doesNotMatch(archived, /swim-now|data-current/);
  store.taskView = "kanban";
  assert.match(renderWebTaskTree(project), /swim-col-heads[^]*data-status="closed"/);
  assert.doesNotMatch(renderWebTaskTree(project), /swim-track|swim-axis/);
});

test("Swimlanes shows local years on historical and cross-year axes", () => {
  const { store, renderWebTaskTree, swimScale, swimTicks } = loadMock();
  const task = store.data.tasks.find(t => t.id === "BCN-T-6");
  store.taskView = "swimlanes";
  store.taskSegment = "archived";
  const year = new Date().getFullYear();
  function ticks(start, end) {
    task.statusHistory.changes = [
      { status: "planned", recordedAt: start.toISOString() },
      { status: "closed", recordedAt: end.toISOString() },
    ];
    return [...renderWebTaskTree(task.project).matchAll(/<time class="swim-tick"[^>]*>([^<]+)<\/time>/g)].map(m => m[1]);
  }
  const past = ticks(new Date(year - 2, 0, 1, 1, 59), new Date(year - 2, 0, 1, 3));
  assert(past[0].includes(String(year - 2)));
  assert(past[0].includes("01:59"));
  assert.equal(past.at(-1), "03:00");
  const across = ticks(new Date(year - 1, 11, 26), new Date(year, 0, 5));
  assert.equal(across.length, 3);
  assert(across[0].includes(String(year - 1)));
  assert(across.at(-1).includes(String(year)));
  const local = ticks(new Date(year, 0, 1), new Date(year, 0, 8));
  assert(local.every(label => !label.includes(String(year))));
  const stamps = [+new Date(year, 0, 1, 12), +new Date(year, 0, 11, 12)];
  const ruler = swimTicks(swimScale([{ stamps, current: false }], null), 505);
  const dates = Array.from(ruler.matchAll(/datetime="([^"]+)"/g), m => new Date(m[1]));
  assert.deepEqual([+dates[0], +dates.at(-1)], stamps);
  assert([4, 5].includes(dates.length) && dates.slice(1, -1).every(d => d.getHours() === 0), ruler);
});

test("Swimlanes stops at a closed ancestor and never fills a gap in the history", () => {
  const { store, renderWebTaskTree } = loadMock();
  const root = store.data.tasks.find(t => t.id === "BCN-T-1");
  const child = store.data.tasks.find(t => t.id === "BCN-D-3");
  store.taskView = "swimlanes";
  store.taskSegment = "all";
  store.taskQuery = "502 burst";
  root.status = "closed";
  const { changes } = child.statusHistory;
  changes.splice(2, 0, { status: "paused", recordedAt: null });
  const html = renderWebTaskTree(root.project);
  assert.match(html, /swim-context-pill/);
  assert.match(html, /Missing timestamps/);
  assert.match(html, /swim-cap/);
  assert.equal(html.match(/class="swim-marker"/g).length, 3);
  assert.doesNotMatch(html, /swim-now|swim-segment|data-current/);
  root.status = "in-progress";
  const reopened = renderWebTaskTree(root.project);
  assert.match(reopened, /swim-segment" data-status="blocked"[^>]*data-current/);
  assert.doesNotMatch(reopened, /swim-cap/);
  store.collapsedRootLanes.add(root.project + "::" + root.id);
  const folded = renderWebTaskTree(root.project);
  assert.match(folded, /swim-now/);
  assert.doesNotMatch(folded, /swim-track/);
});

test("Table and Kanban keep filtered children and parent actions across both Tasks scopes", () => {
  const { store, renderWebTaskTree } = loadMock();
  const project = store.data.projects[0].path;
  const initial = renderWebTaskTree(project);
  assert.deepEqual(Array.from(initial.matchAll(/data-task-view="([^"]+)"/g), m => m[1]), ["tree", "table", "kanban", "swimlanes"]);
  assert.match(initial, /aria-pressed="true" data-task-view="tree"/);
  store.taskQuery = "502 burst";
  for (const scope of [null, project]) {
    for (const view of ["table", "kanban"]) {
      store.taskView = view;
      const html = renderWebTaskTree(scope);
      assert.deepEqual(Array.from(html.matchAll(/class="[^"]*task-open"[^>]*data-tree-key="([^"]+)"/g), m => m[1]),
        [project + "::BCN-D-3"]);
      assert.match(html, /class="swim-parent-btn"[^>]*data-open-task="[^"]+::BCN-T-1"/);
      assert.equal(html.includes('data-retry-proj='), !scope);
      assert.doesNotMatch(html, /data-toggle-(group|lane)|class="swim-lane"/);
      if (view === "table") {
        assert.equal(html.includes('data-sort-task="project"'), !scope);
        assert.match(html, /<table .*aria-label="Loaded tasks"/);
        assert.doesNotMatch(html, /aria-sort=/);
      } else {
        assert.equal(html.includes('class="swim-project-name"'), !scope);
        assert.equal(html.includes('aria-label="beacon · BCN-D-3:'), !scope);
      }
    }
  }
});

test("Returning to Tree chooses one selected tab stop after a parent link or a folded child", () => {
  const { store, handlers, renderWebTaskTree } = loadMock();
  const project = store.data.projects[0].path;
  const parent = project + "::BCN-T-1";
  const child = project + "::BCN-D-3";
  const tree = { hasAttribute: name => name === "data-task-view", dataset: { taskView: "tree" } };
  for (const scope of [null, project]) {
    store.project = scope;
    store.view = scope ? "project" : "tasks";
    for (const view of ["table", "kanban", "swimlanes"]) {
      for (const folded of [false, true]) {
        if (folded) store.expanded.delete(parent);
        else store.expanded.add(parent);
        store.taskView = view;
        store.treeFocus = child;
        store.treeSelection = folded ? child : parent;
        handlers.click({ target: { closest: selector => selector.startsWith("button,") ? tree : null } });
        const treeHTML = renderWebTaskTree(scope);
        const stops = Array.from(treeHTML.matchAll(/role="treeitem"[^>]*tabindex="0" data-tree-key="([^"]+)"/g), m => m[1]);
        assert.deepEqual(stops, [parent]);
        assert.equal(store.treeSelection, parent);
        assert.equal(store.expanded.has(parent), !folded);
      }
    }
  }
});

test("Task table sorts loaded matches by vocabulary or name with stable ties and missing values last", () => {
  const { store, renderWebTaskTree } = loadMock();
  const project = store.data.projects[0].path;
  store.taskView = "table";
  store.data.tasks = [
    { id: "T1", title: "item 12", status: "blocked", severity: "critical" },
    { id: "T2", title: "Item 2", status: "planned" },
    { id: "T3", title: "item 2", status: "planned", severity: "high" },
  ].map(task => ({ ...task, project, type: "task" }));
  for (const [sort, ids] of [
    ["title ascending", ["T2", "T3", "T1"]],
    ["title descending", ["T1", "T2", "T3"]],
    ["status ascending", ["T2", "T3", "T1"]],
    ["severity descending", ["T1", "T3", "T2"]],
    ["severity ascending", ["T3", "T1", "T2"]],
    ["", ["T1", "T2", "T3"]],
  ]) {
    store.taskSorts.set(project, sort);
    const html = renderWebTaskTree(project);
    assert.deepEqual(Array.from(html.matchAll(/aria-sort="([^"]+)"/g), m => m[1]), sort.split(" ").slice(1));
    assert.deepEqual(Array.from(html.matchAll(/data-open-task="[^"]+::([^"]+)"/g), m => m[1]), ids);
  }
});

test("Task Timeline includes descendant events in web and terminal views", () => {
  const { store, renderTUI, renderWebTimeline, pane } = loadMock();
  const project = store.data.projects[0].path;
  const ids = ["R1", "C1", "G1", "R2"];
  store.data.tasks = ids.map((id, i) => ({
    project, id, parent: [null, "R1", "C1", null][i], type: "task", status: "planned", title: id, logs: [],
  }));
  store.data.events = ids.map(taskId => ({
    project, taskId, type: "created", taskTitle: "Event-" + taskId, recordedAt: new Date().toISOString(),
  }));
  store.mode = "tui";
  store.inspector = { project, id: "R1", tab: "timeline" };
  renderTUI();
  const titles = html => html.match(/Event-\w+/g);
  const expected = ["Event-R1", "Event-C1", "Event-G1"];
  assert.deepEqual({ web: titles(renderWebTimeline(project, "R1")), tui: titles(pane.innerHTML) },
    { web: expected, tui: expected });
});

function taskInspector() {
  const { store, renderTUI, renderInspector, handlers, pane } = loadMock();
  const project = store.data.projects[0].path;
  const root = { project, id: "BCN-T-1", type: "task", status: "planned", title: "Inspect", revision: 1, logs: [] };
  store.data.tasks = [root];
  store.data.artifacts = [];
  store.data.flows = [{ project, taskId: root.id, state: "running", revision: 1 }];
  store.mode = "tui";
  store.inspector = { project, id: root.id, tab: "timeline" };
  const labels = () => Array.from(pane.innerHTML.matchAll(/data-insp-tab="\w+">(.+?)<\/button>/g),
    match => match[1].replace(/<[^>]+>/g, ""));
  const tab = shiftKey => handlers.keydown({ key: "Tab", shiftKey, target: {}, preventDefault() {} });
  return { store, root, pane, renderTUI, renderInspector, labels, tab };
}

function selectedEntry(pane) {
  const rows = [...pane.innerHTML.matchAll(/class="tui-row cursor" data-tui-row="\d+"[^>]*>([^]*?)<\/div>/g)];
  assert.equal(rows.length, 1);
  return rows[0][1].replace(/<[^>]+>/g, "");
}

test("Work entries select the link title or complete note without selecting the next entry", () => {
  const { store, pane, handlers, renderTUI } = loadMock();
  const task = store.data.tasks.find(t => t.id === "BCN-T-1");
  const peer = store.data.tasks.find(t => t.id === "BCN-D-3");
  task.notes = [{ author: { kind: "owner" }, text: "First\n\nLast", recordedAt: new Date().toISOString() }];
  store.mode = "tui";
  store.inspector = { project: task.project, id: task.id, tab: "work" };
  renderTUI();
  const key = key => handlers.keydown({ key, target: {}, preventDefault() {} });
  const link = store._tuiRows.findIndex(r => r.kind === "link");
  assert(link >= 0, "Links have a cursor position");
  store.tuiCursor = link;
  renderTUI();
  const text = selectedEntry(pane);
  assert.match(text, /▌BCN-D-3 · Blocked by▌/);
  assert(text.endsWith(peer.title));
  key("ArrowDown");
  assert.match(selectedEntry(pane), /▌BCN-M-5 · Relates to▌/);
  key("u");
  assert.equal(store.modal.kind, "unlink");
  assert.equal(store.modal.link, 1);
  store.modal = null;
  key("ArrowDown");
  assert.match(selectedEntry(pane), /^▌You.*▌First\n\nLast$/);
  key("Enter");
  assert.equal(store.inspector.id, task.id);
  assert.equal(store.modal, null);
  key("ArrowUp");
  key("ArrowUp");
  key("ArrowRight");
  assert.equal(store.inspector.id, peer.id);
});

test("Work entries scroll within a tall note before reaching Load more", () => {
  const { store, pane, handlers, renderTUI } = loadMock();
  const task = store.data.tasks.find(t => t.id === "BCN-T-1");
  task.notes = Array.from({ length: 17 }, (_, i) => ({ author: { kind: "owner" }, text: "Text " + i }));
  store.mode = "tui";
  store.inspector = { project: task.project, id: task.id, tab: "work" };
  renderTUI();
  const key = key => handlers.keydown({ key, target: {}, preventDefault() {} });
  const last = store._tuiRows.findLastIndex(row => row.kind === "note");
  store.tuiCursor = last;
  renderTUI();
  const body = { scrollTop: 0, clientHeight: 40, getBoundingClientRect: () => ({ top: 0, bottom: 40 }) };
  const active = { style: { lineHeight: "20px" }, closest: () => body, scrollIntoView() {},
    getBoundingClientRect: () => ({ top: -body.scrollTop, bottom: 60 - body.scrollTop, height: 60 }) };
  pane.querySelector = selector => selector === ".tui-row.cursor" ? active : null;
  key("ArrowDown");
  assert.equal(body.scrollTop, 20);
  assert.equal(store.tuiCursor, last);
  key("ArrowUp");
  assert.equal(body.scrollTop, 0);
  key("ArrowDown");
  assert.equal(store.tuiCursor, last);
  key("ArrowDown");
  assert.equal(store._tuiRows[store.tuiCursor].kind, "more");
  pane.querySelector = () => null;
  key("]");
  assert.match(selectedEntry(pane), /▌Text 0$/);
});

test("Timeline selection includes the quotation and expanded details in the list and task", () => {
  const { store, pane, handlers, renderTUI } = loadMock();
  const task = store.data.tasks.find(t => t.id === "BCN-T-1");
  const event = { id: "first", taskId: task.id, project: task.project, type: "note", revision: 4,
    text: "Match\ncontinuation", recordedAt: new Date().toISOString(), author: { kind: "owner" } };
  store.data.events = [event, { ...event, id: "second", text: "Neighbour" }];
  store.mode = "tui";
  store.view = "timeline";
  for (const inspector of [null, { project: task.project, id: task.id, tab: "timeline" }]) {
    store.inspector = inspector;
    store.tuiShowDetails = false;
    renderTUI();
    assert.match(selectedEntry(pane), /▌“Match\ncontinuation”$/);
    handlers.keydown({ key: "i", target: {}, preventDefault() {} });
    assert.match(selectedEntry(pane), /▌“Match\ncontinuation”▌Event first · r4\nRecorded /);
    assert.doesNotMatch(selectedEntry(pane), /Neighbour|Today|Branch activity/);
    assert.doesNotMatch(pane.innerHTML, /created=.* · updated=/);
  }
});

test("Files and Log select complete entries and only files open", () => {
  const { store, pane, handlers, renderTUI } = loadMock();
  store.mode = "tui";
  const project = store.data.projects[0].path;
  store.tuiScopeProject = project;
  store.view = "files";
  const key = key => handlers.keydown({ key, target: {}, preventDefault() {} });
  const click = i => {
    const row = { hasAttribute: name => name === "data-tui-row", dataset: { tuiRow: String(i) } };
    handlers.click({ target: { closest: selector => selector.includes("[data-tui-row]") ? row : null } });
  };
  const selected = () => pane.innerHTML.match(/class="tui-row cursor" data-tui-row="\d+"[^>]*>([^]*?)<\/div>/)?.[1];
  for (const inspector of [null, { project, id: "BCN-T-1", tab: "files" }]) {
    store.inspector = inspector;
    renderTUI();
    assert.match(selected(), /reviews\/report\.md[^]*reviewer · sha256:8f94c2e1/);
    assert.equal(selected().split("▌").length - 1, 2);
  }
  click(1);
  assert.equal(store.modal, null);
  assert.match(selected(), /envoy-502-trace/);
  click(1);
  assert.equal(store.modal.name, "envoy-502-trace");
  store.modal = null;
  const logs = store.data.tasks.find(t => t.id === "BCN-T-1").logs;
  logs[0].file = "report.md";
  logs[0].text = "First\nSecond";
  key("Tab");
  assert.equal(store._tuiRows.length, 2);
  assert.match(selected(), /runner[^]*First\nSecond[^]*Pinned file  report.md/);
  key("ArrowDown");
  assert.match(selected(), /Verified SHA-256/);
  click(0);
  click(0);
  key("Enter");
  key("ArrowRight");
  assert.equal(store.modal, null);
  assert.equal(store.inspector.tab, "log");
  assert.equal(store.tuiCursor, 0);
});

test("Home and End select the first and last files in the project", () => {
  const { store, handlers, renderTUI } = loadMock();
  store.mode = "tui";
  store.tuiScopeProject = store.data.projects[0].path;
  store.view = "files";
  renderTUI();
  const key = key => handlers.keydown({ key, target: {}, preventDefault() {} });
  key("End");
  assert.equal(store.tuiCursor, 2);
  key("Home");
  assert.equal(store.tuiCursor, 0);
});

test("The last Log entry reveals Load more only when both fit the pane", () => {
  const { store, pane, renderTUI } = loadMock();
  const task = store.data.tasks.find(t => t.id === "BCN-T-1");
  task.logs = Array(17).fill(task.logs[0]);
  store.mode = "tui";
  store.inspector = { project: task.project, id: task.id, tab: "log" };
  store.tuiCursor = 15;
  const revealed = [];
  const body = { clientHeight: 300 };
  const entry = {
    hasAttribute: name => name === "data-entry", closest: () => body,
    getBoundingClientRect: () => ({ top: 50 }), scrollIntoView: () => revealed.push("entry"),
    nextElementSibling: { getBoundingClientRect: () => ({ bottom: 350 }), scrollIntoView: () => revealed.push("more") },
  };
  pane.querySelector = selector => selector === ".tui-row.cursor" ? entry : null;
  renderTUI();
  assert.deepEqual(revealed, ["more", "entry"]);
  body.clientHeight--;
  revealed.length = 0;
  renderTUI();
  assert.deepEqual(revealed, ["entry"]);
});

test("Page keys scroll loaded task Files and Log by ten lines without changing record", () => {
  const { store, pane, handlers } = loadMock();
  store.mode = "tui";
  const body = { scrollTop: 0, style: { lineHeight: "17.5px" } };
  pane.querySelector = selector => selector === ".tui-body" ? body : null;
  const key = key => handlers.keydown({ key, target: {}, preventDefault() {} });
  for (const tab of ["files", "log"]) {
    store.inspector = { project: store.data.projects[0].path, id: "BCN-T-1", tab };
    key("PageDown");
    assert.equal(body.scrollTop, 175);
    key("PageUp");
    assert.equal(body.scrollTop, 0);
    assert.equal(store.tuiCursor, 0);
  }
});

test("Files and Log page independently and count loaded records once", () => {
  const { store, pane, handlers, renderTUI } = loadMock();
  store.mode = "tui";
  const task = store.data.tasks.find(t => t.id === "BCN-T-1");
  const file = store.data.artifacts.find(f => f.taskId === task.id);
  task.logs = Array.from({ length: 18 }, (_, i) => ({ ...task.logs[0], text: "Entry " + i }));
  store.data.artifacts = task.logs.map(log => ({ ...file, name: log.text + ".md" }));
  store.inspector = { project: task.project, id: task.id, tab: "files" };
  const key = key => handlers.keydown({ key, target: {}, preventDefault() {} });
  renderTUI();
  assert.match(pane.innerHTML, /role="status">1\/16\+<\/div>/);
  key("ArrowDown");
  key("]");
  assert.equal(store._tuiRows[store.tuiCursor].file.name, "Entry 1.md");
  assert.match(pane.innerHTML, /role="status">2\/18<\/div>/);
  key("Tab");
  key("End");
  assert.equal(store._tuiRows[store.tuiCursor].kind, "more");
  assert.match(pane.innerHTML, /role="status">16\/16\+<\/div>/);
  key("Enter");
  assert.equal(store._tuiRows[store.tuiCursor].log.text, "Entry 16");
  assert.match(pane.innerHTML, /role="status">17\/18<\/div>/);
});

test("At 60 columns the task identity and all six inspector tabs share one row", () => {
  const bar = html.match(/\.tui-subbar\s*\{([^}]+)\}/)[1];
  assert.match(bar, /align-items:\s*baseline/);
  assert.match(bar, /white-space:\s*nowrap/);
  assert.doesNotMatch(bar, /flex-wrap:\s*wrap/);
  const { root, pane, renderTUI, labels, tab } = taskInspector();
  pane.clientWidth = 452;
  root.logs.push({ text: "Started", recordedAt: new Date().toISOString() });
  renderTUI();
  const tabs = ["Work", "Decisions", "Files", "Log", "Flow", "Timeline"];
  for (const active of ["Timeline", ...tabs]) {
    assert.deepEqual(labels(), tabs);
    assert(pane.innerHTML.includes("┌ TASK " + root.id));
    assert.match(pane.innerHTML, new RegExp('class="tui-seg active" data-insp-tab="' + active.toLowerCase() + '"'));
    tab(false);
  }
});

test("At 40 columns the visible inspector tabs follow the active tab in both directions", () => {
  const { root, pane, renderTUI, labels, tab } = taskInspector();
  pane.clientWidth = 302;
  renderTUI();
  for (const reverse of [true, false]) {
    const tabs = ["Timeline", "Work", "Decisions", "Files", "Log", "Flow"];
    for (const active of reverse ? ["Timeline", ...tabs.slice(1).reverse()] : tabs) {
      assert(("┌ TASK " + root.id + " " + labels().join("  ")).length <= 40);
      assert(pane.innerHTML.includes('class="tui-seg active" data-insp-tab="' + active.toLowerCase() + '"'));
      tab(reverse);
    }
  }
});

test("Wide inspector tabs parenthesize positive counts and omit zeroes", () => {
  const { store, root, pane, renderTUI, labels } = taskInspector();
  pane.clientWidth = 1054;
  renderTUI();
  assert.deepEqual(labels(), ["Work", "Decisions", "Files", "Log", "Flow", "Timeline"]);
  for (let i = 0; i < 20; i++) store.data.tasks.push({ ...root, parent: root.id, id: "BCN-Q-" + i, type: "decision", resolution: "open" });
  store.data.artifacts = Array.from({ length: 23 }, () => ({ project: root.project, taskId: root.id }));
  renderTUI();
  assert.deepEqual(labels(), ["Work", "Decisions (20)", "Files (23)", "Log", "Flow", "Timeline"]);
});

test("Inspector tabs and keyboard navigation skip Flow without a flow", () => {
  const { store, root, renderTUI, labels, tab } = taskInspector();
  store.data.flows = [];
  renderTUI();
  assert.deepEqual(labels(), ["Work", "Decisions", "Files", "Log", "Timeline"]);
  tab(true);
  assert.equal(store.inspector.tab, "log");
  tab(false);
  assert.equal(store.inspector.tab, "timeline");
  store.data.tasks.push({ ...root, parent: root.id, id: "BCN-T-2" });
  store.inspector.id = "BCN-T-2";
  renderTUI();
  assert.deepEqual(labels(), ["Work", "Decisions", "Files", "Timeline"]);
  tab(true);
  assert.equal(store.inspector.tab, "files");
});

test("Work lists subtasks through decisions in branch order and keeps direct child progress", () => {
  const { store, mutateCreateTask, renderTUI, renderInspector, pane, handlers } = loadMock();
  const { path: project } = store.data.projects[0];
  store.mode = "tui";
  store.inspector = { project, id: "BCN-T-1", tab: "work" };
  const subtasks = () => Array.from(store._tuiRows.filter(r => r.section === "subtasks"), r => r.id);
  renderTUI();
  assert.deepEqual(subtasks(), ["BCN-D-3", "BCN-S-4"]);
  const cargo = mutateCreateTask({ project, parent: "BCN-Q-2", type: "sub_task", title: "Promoted cargo" });
  const nested = mutateCreateTask({ project, parent: cargo.parent, type: "decision", title: "Which port?" });
  const dock = mutateCreateTask({ project, parent: nested.id, type: "sub_task", title: "Book dock" });
  mutateCreateTask({ project, parent: dock.id, type: "sub_task", title: "Below ordinary child" });
  Object.assign(nested, { resolution: "answered", status: "closed", answer: "Port 2" });
  store.data.tasks.push({ ...cargo, project: "/other", title: "Foreign cargo" });
  renderTUI();
  assert.deepEqual(subtasks(), [cargo.id, dock.id, "BCN-D-3", "BCN-S-4"]);
  assert.match(pane.innerHTML.replace(/<[^>]+>/g, ""), /Subtasks\s+\[1\/2\][^]*BCN-S-7\s+◌ Promoted cargo\s+Planned[^]*Book dock/);
  assert.doesNotMatch(pane.innerHTML, /Below ordinary child|Foreign cargo/);
  store.mode = "web";
  renderInspector();
  assert.match(pane.innerHTML, /BCN-D-3/);
  assert.doesNotMatch(pane.innerHTML, /Promoted cargo|Book dock/);
  store.mode = "tui";
  store.tuiCursor = store._tuiRows.findIndex(row => row.id === dock.id);
  handlers.keydown({ key: "Enter", target: {}, preventDefault() {} });
  assert.deepEqual([store.inspector.project, store.inspector.id, dock.parent], [project, dock.id, nested.id]);
  assert.match(pane.innerHTML, /Below ordinary child/);
  store.inspector.id = nested.id;
  renderTUI();
  assert.deepEqual(subtasks(), [dock.id]);
});

test("Filtered tasks keep the nearest ordinary ancestor through decisions", () => {
  const { store, mutateCreateTask, getFilteredTasks, renderTUI, handlers } = loadMock();
  const { path: project } = store.data.projects[0];
  const child = mutateCreateTask({ project, parent: "BCN-Q-2", type: "sub_task", title: "Promoted cargo" });
  store.taskQuery = child.title;
  const tree = getFilteredTasks(project, true);
  assert.deepEqual(Array.from(tree, r => [r.task.id, r.depth, r.context]), [["BCN-T-1", 0, true], [child.id, 1, false]]);
  store.mode = "tui";
  store.view = "tasks";
  store.tuiScopeProject = project;
  renderTUI();
  assert.deepEqual(Array.from(store._tuiRows, r => [r.id, r.parent]), [["BCN-T-1", null], [child.id, "BCN-T-1"]]);
  const key = key => handlers.keydown({ key, target: {}, preventDefault() {} });
  key("ArrowRight");
  assert.equal(store._tuiRows[store.tuiCursor].id, child.id);
  key("ArrowLeft");
  assert.equal(store._tuiRows[store.tuiCursor].id, "BCN-T-1");
  assert.equal(child.parent, "BCN-Q-2");
  store.taskRootsOnly = true;
  assert.equal(getFilteredTasks(project, true).length, 0);
  const question = store.data.tasks.find(t => t.id === child.parent);
  question.parent = null;
  assert.deepEqual(Array.from(getFilteredTasks(project, true), r => [r.task.id, r.depth]), [[child.id, 0]]);
  assert.equal(child.parent, question.id);
});

test("All projects aligns counts using the widest readable rows and keeps the whole flow label", () => {
  const { store, mutateCreateTask, renderTUI, pane } = loadMock();
  store.mode = "tui";
  store.view = "projects";
  store.projSegment = "all";
  const fields = () => {
    renderTUI();
    return Array.from(pane.innerHTML.matchAll(/<span class="tui-dim">([^<]* open · [^<]+)<\/span>/g), match => match[1]);
  };
  assert.deepEqual(fields(), [" 2 open ·  1 dec ·   1 flow", " 1 open ·  1 dec ·  2 flows", " 1 open ·  0 dec ·  0 flows"]);
  const [beacon, ori, docs] = store.data.projects;
  for (let i = 0; i < 122; i++) mutateCreateTask({ project: beacon.path, type: "decision", title: "Question " + i });
  for (let i = 0; i < 100; i++) mutateCreateTask({ project: ori.path, type: "task", title: "Task " + i });
  for (let i = 0; i < 123; i++) store.data.flows.push({ project: docs.path, taskId: "DOC-T-" + i, state: "running" });
  assert.deepEqual(fields(), ["  2 open · 123 dec ·    1 flow", "101 open ·   1 dec ·   2 flows", "  1 open ·   0 dec · 123 flows"]);
  assert.match(pane.innerHTML, /legacy-sync[^]*class="tui-err">ERROR<[^]*Register project…/);
  assert.equal(store._tuiRows.at(-1).kind, "register");
});

test("Web inspector omits Flow without a flow", () => {
  const { store, renderInspector, pane } = taskInspector();
  store.mode = "web";
  renderInspector();
  assert.match(pane.innerHTML, /data-insp-tab="flow"/);
  store.data.flows = [];
  renderInspector();
  assert.doesNotMatch(pane.innerHTML, /data-insp-tab="flow"/);
});

test("Web branch tabs retain the owning descendant and exclude other projects", () => {
  const { store, root, renderInspector, pane } = taskInspector();
  store.mode = "web";
  const child = { ...root, parent: root.id, id: "BCN-T-2" };
  const question = { ...root, id: "BCN-Q-3", type: "decision", parent: child.id, title: "Which retry?", resolution: "open" };
  store.data.tasks.push(child, question, { ...question, project: "/other", title: "Wrong question" });
  const file = { project: root.project, taskId: child.id, name: "child.md", source: "stored", revision: 2 };
  store.data.artifacts.push(file, { ...file, project: "/other", name: "foreign.md" });
  store.inspector.tab = "decisions";
  renderInspector();
  assert.match(pane.innerHTML, /Which retry\?/);
  assert.doesNotMatch(pane.innerHTML, /Wrong question/);
  assert(pane.innerHTML.includes(child.id));
  store.inspector.tab = "files";
  renderInspector();
  assert(pane.innerHTML.includes("child.md::" + child.id));
  assert.doesNotMatch(pane.innerHTML, /foreign.md/);
});

test("Web drawer Flow keeps keyed and unkeyed waits distinct", () => {
  const { store, renderInspector, pane } = taskInspector();
  store.mode = "web";
  store.inspector.tab = "flow";
  const flow = store.data.flows[0];
  Object.assign(flow, { state: "waiting", wait: { key: "approve", reason: "Waiting on the review" },
    openPasses: [{ round: 2, key: "build", startedAt: "2026-01-01T03:00:00Z" }], budget: { used: 2, cap: 4, open: 1 },
    history: [{ kind: "wait", at: "2026-01-01T04:00:00Z" }, { kind: "pass_closed", round: 1, at: "2026-01-01T02:00:00Z" },
      { kind: "pass", key: "build", round: 1, at: "2026-01-01T01:00:00Z" }] });
  renderInspector();
  assert.match(pane.innerHTML, /flow-summary-card[\s\S]*flow-round-blocks/);
  assert.match(pane.innerHTML, /banner wait[^]*await: approve/);
  for (const label of ["Live", "Pass", "Finished"]) assert(pane.innerHTML.includes(">" + label + "<"), label);
  assert.match(pane.innerHTML, />Pass<[^]*>Finished<[^]*>Live<[^]*>Waiting</);
  assert.doesNotMatch(pane.innerHTML, /Waiting for a reply|Pass done|Checkpoint/);
  flow.wait.key = null;
  renderInspector();
  assert.match(pane.innerHTML, /banner wait[^]*Waiting for a reply/);
  assert.doesNotMatch(pane.innerHTML, /await:/);
});

function terminal() {
  const mock = loadMock();
  const { store, handlers, pane } = mock;
  store.mode = "tui";
  store.tuiScopeProject = store.data.projects[0].path;
  const click = (attr, value) => {
    const field = attr.replace(/-(.)/g, (_, letter) => letter.toUpperCase());
    const btn = { hasAttribute: name => name === "data-" + attr, dataset: { [field]: String(value) } };
    handlers.click({ target: { closest: selector => selector.includes("button") ? btn : null } });
  };
  return {
    ...mock, click,
    key: key => handlers.keydown({ key, target: {}, preventDefault() {} }),
    hint(key) {
      const index = store._tuiFooterActions.findIndex(([k]) => k === key);
      assert.notEqual(index, -1, key);
      click("tui-foot", index);
    },
    text: () => pane.innerHTML.replace(/<[^>]+>/g, "").replace(/\s+/g, " ").trim(),
    cursor: () => pane.innerHTML.match(/class="tui-row cursor"[^]*?<\/div>/)?.[0].replace(/<[^>]+>/g, "").replace(/\s+/g, " "),
  };
}

function workspaceTasks(children) {
  const ui = terminal();
  const { data } = ui.store;
  const [beacon, ori] = data.projects;
  data.projects = [beacon, ori];
  data.flows = [];
  const root = { project: beacon.path, id: "BCN-T-1", type: "task", title: "Root", status: "planned" };
  data.tasks = [
    root,
    ...Array.from({ length: children }, (_, i) => ({
      ...root, id: "BCN-S-" + (i + 2), parent: root.id, type: "sub_task", title: "Child " + i,
    })),
    { ...root, project: ori.path, id: "ORI-T-1", title: "Other" },
  ];
  ui.store.expanded.add(beacon.path + "::" + root.id);
  ui.key("P");
  ui.key("4");
  return ui;
}

function checkTaskCounts(ui, position, ...headings) {
  const text = ui.text();
  assert.deepEqual(text.match(/(?:BCN|ORI) \d+\+?(?= shown · open)/g), headings);
  assert.equal(text.split(" ").at(-1), position);
}

test("All tasks keeps a new root with its project in tab order", () => {
  const ui = workspaceTasks(1);
  const added = ui.mutateCreateTask({ project: ui.store.data.projects[0].path, type: "task", title: "Added" });
  ui.renderTUI();
  assert.deepEqual(Array.from(ui.store._tuiRows, row => row.id), ["BCN-T-1", "BCN-S-2", added.id, "ORI-T-1"]);
  checkTaskCounts(ui, "1/4", "BCN 3", "ORI 1");
});

test("All tasks counts the filtered child even when folded and excludes its context parent", () => {
  const ui = workspaceTasks(1);
  ui.store.taskQuery = "Child";
  ui.renderTUI();
  assert.match(ui.pane.innerHTML, /class="tui-row [^"]*tui-context[^"]*" data-tui-row="0"/);
  checkTaskCounts(ui, "1/2", "BCN 1");
  ui.key("ArrowLeft");
  checkTaskCounts(ui, "1/1", "BCN 1");
  ui.key("ArrowRight");
  checkTaskCounts(ui, "1/2", "BCN 1");
});

test("All tasks discloses the context parent only when its matching child loads", () => {
  const ui = workspaceTasks(48);
  const parent = ui.store.data.tasks.at(-1);
  parent.status = "blocked";
  ui.mutateCreateTask({ project: parent.project, parent: parent.id, type: "sub_task", title: "Tail" });
  ui.store.taskStatus = "planned";
  ui.renderTUI();
  checkTaskCounts(ui, "1/50+", "BCN 49", "ORI 0+");
  assert.match(ui.text(), /· ORI-T-1 ◌ Other/);
  ui.key("]");
  checkTaskCounts(ui, "1/51", "BCN 49", "ORI 1");
  assert.match(ui.text(), /▾ ORI-T-1 ◌ Other/);
});

for (const [children, heading] of [[49, "BCN 50"], [50, "BCN 50+"]]) {
  test("All tasks counts the loaded page across folds with " + children + " children", () => {
    const ui = workspaceTasks(children);
    checkTaskCounts(ui, "1/50+", heading);
    ui.key("ArrowLeft");
    checkTaskCounts(ui, "1/1+", heading);
    assert.match(ui.cursor(), /BCN-T-1/);
    ui.key("ArrowRight");
    checkTaskCounts(ui, "1/50+", heading);
    ui.key("]");
    checkTaskCounts(ui, "1/" + (children + 2), "BCN " + (children + 1), "ORI 1");
    assert.match(ui.cursor(), /BCN-T-1/);
  });
}

for (const children of [100, 800]) {
  test("All tasks advances through at most 15 hidden pages with " + children + " children", () => {
    const ui = workspaceTasks(children);
    ui.key("ArrowLeft");
    if (children === 800) {
      ui.key("]");
      checkTaskCounts(ui, "1/1+", "BCN 800+");
    }
    ui.key("G");
    assert.match(ui.cursor(), /Load more/);
    ui.key("Enter");
    assert.match(ui.cursor(), /ORI-T-1/);
    checkTaskCounts(ui, "2/2", "BCN " + (children + 1), "ORI 1");
  });
}

function sharedFlow(ui, budget) {
  const { data } = ui.store;
  const owner = data.flows[0];
  Object.assign(owner, { state: "running", wait: null, budget: { used: 3, cap: 8, open: 0 }, openPasses: [] });
  const child = { ...owner, taskId: "BCN-D-3", budgetRoot: owner.taskId, budget, openPasses: [] };
  data.flows = [{ ...owner, project: data.projects[1].path, budget: { used: 7, cap: 8 } }, owner, child];
  return owner;
}

for (const input of ["key", "hint"]) {
  test("Terminal owner opens an answered decision's parent in Work by " + input, () => {
    const ui = terminal();
    ui.store.tuiScopeProject = ui.store.data.projects[1].path;
    for (const key of ["2", "v", "Enter"]) ui.key(key);
    assert.match(ui.text(), /ORI-Q-3.*Answer Slide-over.*open ORI-T-1/);
    ui[input]("o");
    assert.equal(ui.store.inspector.id, "ORI-T-1");
    assert.equal(ui.store.inspector.tab, "work");
    ui.key("Escape");
    assert.equal(ui.store.inspector?.id, "ORI-Q-3");
  });

  test("Terminal owner opens Flow and returns to the child event or list by " + input, () => {
    const ui = terminal();
    const owner = sharedFlow(ui, null);
    ui.key("5");
    ui.key("j");
    assert.match(ui.cursor(), /BCN-D-3/);
    for (const reader of [false, true]) {
      if (reader) { ui.key("Enter"); ui.key("j"); }
      if (input === "key") { ui.pane.clientWidth = 452; ui.renderTUI(); }
      ui.handlers.keydown({ key: "o", target: { tagName: "INPUT" }, preventDefault() {} });
      ui.key("?");
      ui.key("o");
      ui.key("Escape");
      assert.equal(ui.store.inspector?.id, reader ? "BCN-D-3" : undefined);
      ui[input]("o");
      const root = ui.store.inspector;
      assert(root, "opens owner even when the hint does not fit");
      assert.deepEqual([root.project, root.id, root.tab], [owner.project, owner.taskId, "flow"]);
      assert.doesNotMatch(ui.text(), /open BCN-T-1/);
      ui.key("o");
      assert.equal(ui.store.inspector, root);
      ui[input](input === "key" ? "Backspace" : "←/Esc");
      if (reader) {
        assert.equal(ui.store.inspector.id, "BCN-D-3");
        assert.match(ui.cursor(), /chaos-502/);
        ui.key("Escape");
      }
      assert.equal(ui.store.inspector, null);
      assert.match(ui.cursor(), /BCN-D-3/);
    }
  });
}

for (const used of [null, 2, 3]) {
  test("Terminal budget uses the current owner in the task preview with child usage " + used, () => {
    const ui = terminal();
    const owner = sharedFlow(ui, used === null ? null : { used, cap: 8, open: 0 });
    ui.key("4");
    ui.key("j");
    assert.match(ui.text(), /PREVIEW · BCN-D-3.*flow● Running 3\/8r/);
    owner.budget.used++;
    ui.renderTUI();
    assert.match(ui.text(), /PREVIEW · BCN-D-3.*flow● Running 4\/8r/);
    assert.doesNotMatch(ui.text(), /open BCN-T-1|[█░]/);
  });

  test("Terminal budget separates the owner reference from effective amounts with child usage " + used, () => {
    const ui = terminal();
    const owner = sharedFlow(ui, used === null ? null : { used, cap: 8, open: 0 });
    ui.key("5");
    ui.key("j");
    assert.match(ui.cursor(), /BCN-D-3.*→BCN-T-1/);
    assert.match(ui.text(), /FLOW · BCN-D-3.*budget\[███░░░░░░░\] 3\/8r/);
    ui.key("Enter");
    assert.match(ui.text(), /STATE:.*\[███░░░░░░░\] 3\/8 rounds/);
    assert.equal(ui.text().match(/shared with BCN-T-1/g).length, 1);
    owner.budget = { used: 5, cap: 8, deadline: "2030-06-01T00:00:00Z" };
    owner.openPasses.push({ key: "another" });
    ui.renderTUI();
    assert.match(ui.text(), /STATE:.*\[█████▒░░░░\] 5\/8 rounds.*0 open passes.*4 of 8 rounds used, 1 in progress.*Deadline .*2030/);
  });
}

test("Terminal budget keeps direct consumption with positive, absent and zero caps", () => {
  const ui = terminal();
  ui.key("5");
  ui.key("Enter");
  assert.match(ui.text(), /4\/6 rounds.*3 of 6 rounds used, 1 in progress/);
  ui.key("Escape");
  const owner = sharedFlow(ui, null);
  for (const [used, cap, value] of [[3, 8, "3/8"], [3, null, "3"], [2, 0, "2/0"]]) {
    owner.budget = { used, cap, open: 0 };
    ui.renderTUI();
    assert(ui.cursor().includes(value + "r"));
    ui.key("Enter");
    assert(ui.text().includes(value + " rounds"));
    if (!cap) assert.doesNotMatch(ui.text(), /[∞█░]/);
    ui.key("Escape");
  }
});

test("Terminal budget uses supplied amounts without the owner and omits self-links", () => {
  const ui = terminal();
  const owner = sharedFlow(ui, { used: 2, cap: 8, open: 0 });
  owner.budgetRoot = owner.taskId;
  ui.key("5");
  assert.match(ui.cursor(), /3\/8r/);
  assert.doesNotMatch(ui.text(), /open BCN-T-1/);
  ui.store.data.flows = ui.store.data.flows.filter(f => f !== owner);
  ui.renderTUI();
  assert.match(ui.cursor(), /→BCN-T-1/);
  assert.match(ui.text(), /FLOW · BCN-D-3.*budget\[██░░░░░░░░\] 2\/8r/);
});

test("Terminal Flow orders live and completed occurrences and opens the selected details", () => {
  const ui = terminal();
  ui.key("5");
  ui.key("Enter");
  assert.deepEqual(ui.text().match(/\[(?:STARTED|PASS \w+|LIVE|WAIT)\]/g),
    ["[STARTED]", "[PASS FINISHED]", "[PASS STARTED]", "[PASS FINISHED]", "[LIVE]", "[WAIT]"]);
  assert.match(ui.text(), /Flow timeline 6 .*1\/6$/);
  ui.key("ArrowDown");
  assert.match(ui.cursor(), /chaos-502/);
  assert.match(ui.text(), /2\/6$/);
  ui.key("j");
  assert.match(ui.text(), /3\/6$/);
  ui.key("i");
  assert.match(ui.text(), /Technical details.*Reserved pass rollback-check.*Validate the rollback migration/);
  ui.key("ArrowLeft");
  assert.match(ui.cursor(), /PASS STARTED.*rollback-check/);
  ui.click("tui-row", 4);
  ui.click("tui-row", 4);
  ui.key("Enter");
  ui.key("ArrowRight");
  assert.match(ui.text(), /5\/6$/);
  for (const back of ["i", "Escape", "Backspace", "←/Esc"]) {
    ui.hint("i");
    const detail = ui.text();
    for (const value of ["Technical details", "Verify release manifest &amp; collect chaos retry logs", "reviewer", "rel-17", "round", "4", "evidence-audit"]) assert(detail.includes(value), value);
    assert.doesNotMatch(detail, /Flow timeline|STATE:/);
    for (const key of ["j", "G", "o", "]"]) ui.key(key);
    if (back === "←/Esc") ui.hint(back);
    else ui.key(back);
    assert.match(ui.cursor(), /LIVE.*evidence-audit/);
  }
  ui.key("G");
  assert.match(ui.cursor(), /WAIT.*release-report-choice/);
  ui.key("ArrowUp");
  ui.key("k");
  assert.match(ui.cursor(), /PASS FINISHED.*rollback-check/);
  ui.key("i");
  ui.key("Tab");
  ui.click("insp-tab", "flow");
  assert.match(ui.cursor(), /STARTED.*flow-start/);
  ui.key("i");
  ui.click("insp-tab", "work");
  ui.click("insp-tab", "flow");
  assert.match(ui.text(), /1\/6$/);
});

test("Terminal Flow without events has no selection, position or event actions", () => {
  const ui = terminal();
  Object.assign(ui.store.data.flows[0], { history: [], openPasses: [] });
  ui.key("5");
  ui.key("Enter");
  assert.match(ui.text(), /Flow timeline 0 /);
  assert.equal(ui.cursor(), undefined);
  assert.doesNotMatch(ui.text(), /\d+\/\d+$/);
  assert(!ui.store._tuiFooterActions.some(([key]) => ["i", "→/Enter"].includes(key)));
});

for (const action of ["Enter", "click", "]", "preserve"]) {
  test("Terminal Flow prepends older events via " + action, () => {
    const ui = terminal();
    const owner = sharedFlow(ui, null);
    const history = Array.from({ length: 17 }, (_, i) => ({
      ...owner.history[0], title: "Occurrence " + i, at: new Date(i * 60000).toISOString(),
    }));
    for (const flow of ui.store.data.flows) flow.history = history;
    ui.key("5");
    ui.key("Enter");
    assert.match(ui.text(), /Flow timeline 16\+ .*1\/16\+$/);
    assert.match(ui.cursor(), /Occurrence 1 /);
    ui.key("End");
    assert.match(ui.cursor(), /Load more/);
    ui.key("Home");
    assert.match(ui.cursor(), /Occurrence 1 /);
    ui.key("G");
    assert.match(ui.cursor(), /Load more/);
    assert.match(ui.text(), /16\/16\+$/);
    if (action === "preserve") {
      ui.key("k");
      ui.key("i");
      ui.key("]");
      ui.key("Escape");
      assert.match(ui.text(), /16\/16\+$/);
      ui.hint("]");
      assert.match(ui.cursor(), /Occurrence 16 /);
      assert.match(ui.text(), /17\/17$/);
    } else {
      if (action === "click") { ui.key("g"); ui.click("tui-row", 16); }
      else ui.key(action);
      assert.match(ui.cursor(), /Occurrence 0 /);
      assert.match(ui.text(), /1\/17$/);
    }
    assert.doesNotMatch(ui.text(), /Load more/);
    ui.key("Escape");
    ui.key("j");
    ui.key("Enter");
    assert.match(ui.text(), /1\/16\+$/);
  });
}

test("Terminal Projects distinguishes active work from registered and selectable rows", () => {
  const ui = terminal();
  const active = /3 with open work 1\/4 · Unavailable projects: 1$/;
  const all = /4 registered 1\/5 · Unavailable projects: 1$/;
  ui.key("6");
  assert.equal(ui.store.view, "files");
  ui.key("P");
  ui.key("6");
  assert.match(ui.text(), active);
  ui.key("G");
  assert.match(ui.text(), /4\/4 · Unavailable projects: 1$/);
  ui.key("v");
  assert.match(ui.text(), all);
  ui.key("G");
  assert.match(ui.text(), /5\/5 · Unavailable projects: 1$/);
  ui.key("v");
  assert.match(ui.text(), active);
  ui.key("V");
  assert.match(ui.text(), all);
  ui.click("proj-seg", "open");
  assert.match(ui.text(), active);
  ui.click("proj-seg", "all");
  assert.match(ui.text(), all);
  ui.key("P");
  ui.click("picker-view", "6");
  assert.match(ui.text(), active);
  ui.key("p");
  assert.match(ui.text(), all);
});

test("Terminal Projects includes active flows on closed work and counts no errors as active", () => {
  const ui = terminal();
  const { data } = ui.store;
  data.tasks.forEach(t => { t.status = "closed"; });
  data.flows = ["running", "waiting", "paused"].map((state, i) => ({ ...data.flows[0], project: data.projects[i].path, state }));
  ui.key("P");
  ui.key("6");
  assert.match(ui.text(), /3 with open work 1\/4 · Unavailable projects: 1$/);
  data.flows.pop();
  data.flows[0].state = "closed";
  ui.renderTUI();
  assert.match(ui.text(), /1 with open work 1\/2 · Unavailable projects: 1$/);
  data.projects = Array.from({ length: 6 }, (_, i) => ({ ...data.projects[3], path: "/offline/" + i }));
  ui.renderTUI();
  assert.match(ui.text(), /0 with open work 1\/6 · Unavailable projects: 6$/);
});

test("Paging keeps the cursor position when the selected task disappears", () => {
  const ui = needsYou(12);
  ui.key("G");
  const cursor = ui.store.tuiCursor;
  const removed = ui.store.data.tasks.pop();
  assert.equal(ui.selected().id, removed.id);
  ui.key("]");
  assert.equal(ui.store.tuiCursor, cursor);
  assert.equal(ui.selected().id, "BCN-T-12");
});

test("File sizes advance units after rounding and omit trailing zeros", () => {
  const { fmtSize } = loadMock();
  const sizes = [null, 999, 1000, 1500, 999_949, 999_950, 999_999, 1_000_000, 2_300_000, 1_000_000_000];
  assert.deepEqual(sizes.map(fmtSize), [
    "—", "999 B", "1 KB", "1.5 KB", "999.9 KB", "1 MB", "1 MB", "1 MB", "2.3 MB", "1000 MB",
  ]);
});

test("One click on Load more selects the first added task", () => {
  const ui = needsYou(22);
  ui.click(1);
  assert.equal(ui.selected().id, "BCN-T-2");
  ui.click(10);
  assert.equal(ui.selected().id, "BCN-T-11");
  assert.equal(ui.store._tuiRows[20].kind, "more");
});

for (const key of ["]", "Enter"]) {
  test(key + " on Load more selects the first added task", () => {
    const ui = needsYou(12);
    ui.key("G");
    ui.key("k");
    assert.equal(ui.selected().kind, "more");
    ui.key(key);
    assert.equal(ui.selected().id, "BCN-T-11");
  });
}

for (const action of ["keyboard", "footer"]) {
  for (const [selection, added] of [["root", "R51"], ["child", "C51"], ["child Load more", "C51"], ["root Load more", "R51"]]) {
    test(action + " ] pages the selected branch from " + selection, () => {
      const { store, renderTUI, handlers } = loadMock();
      const project = store.data.projects[0].path;
      const tasks = (prefix, parent) => Array.from({ length: 51 }, (_, i) => ({
        project, id: prefix + (i + 1), type: "task", parent, title: "Task " + i, status: "planned",
      }));
      store.data.tasks = [...tasks("R", null), ...tasks("C", "R1")];
      store.expanded.add(project + "::R1");
      store.mode = "tui";
      store.view = "tasks";
      store.tuiScopeProject = project;
      store.tuiCursor = { root: 0, child: 1, "child Load more": 51, "root Load more": 101 }[selection];
      renderTUI();
      const before = store._tuiRows[store.tuiCursor];
      assert.equal(before.kind, selection.endsWith("more") ? "more" : "task");
      if (action === "keyboard") handlers.keydown({ key: "]", target: {}, preventDefault() {} });
      else store._tuiFooterActions.find(([key]) => key === "]")[2]();
      assert.deepEqual(Array.from(store._tuiRows.filter(row => row.id?.endsWith("51")), row => row.id), [added]);
      assert.equal(store._tuiRows[store.tuiCursor].id, before.kind === "more" ? added : before.id);
    });
  }

  test(action + " ] keeps In progress selected when Blocked grows", () => {
    const ui = needsYou(12);
    ui.key("G");
    assert.equal(ui.selected().id, "BCN-T-13");
    if (action === "keyboard") ui.key("]");
    else ui.store._tuiFooterActions.find(([key]) => key === "]")[2]();
    assert.equal(ui.store._tuiRows[11].id, "BCN-T-12");
    assert.equal(ui.selected().id, "BCN-T-13");
  });
}

test("Tasks places retry immediately after open when one project is unavailable", () => {
  const { store, renderTUI } = loadMock();
  store.mode = "tui";
  store.view = "tasks";
  renderTUI();
  const first = Array.from(store._tuiFooterActions.slice(0, 2), ([key, label]) => key + " " + label);
  assert.equal(first.join(" · "), "Enter open · r retry");
});

for (const view of ["needs", "decisions", "timeline", "tasks", "flows"]) {
  test(view + " shows one project error beside readable rows and retries it", () => {
    const { store, renderTUI, handlers, pane } = loadMock();
    store.mode = "tui";
    store.view = view;
    const failed = store.data.projects.find(p => p.error);
    pane.clientWidth = 320;
    renderTUI();
    const first = store._tuiRows[0];
    assert(first && first.kind !== "unavailable");
    assert(pane.innerHTML.includes(failed.name + "</strong> could not be read"));
    assert(pane.innerHTML.includes("permission denied opening"));
    assert(pane.innerHTML.includes("Check the project folder and restore access"));
    assert(pane.innerHTML.includes('data-retry-proj="' + failed.path + '"'));
    assert(pane.innerHTML.includes("Unavailable projects: 1"));
    const button = { hasAttribute: name => name === "data-retry-proj", dataset: { retryProj: failed.path } };
    pane.querySelector = selector => selector === "[data-retry-proj]" ? {
      click: () => handlers.click({ target: { closest: query => query.includes("button") ? button : null } }),
    } : null;
    handlers.keydown({ key: "r", target: {}, preventDefault() {} });
    assert.equal(failed.error, null);
    assert(!pane.innerHTML.includes("data-retry-proj"));
    assert(store._tuiRows.some(row => row.project === first.project && row.id === first.id));
  });

  test(view + " collapses several project errors into a single selectable row", () => {
    const { store, renderTUI, pane } = loadMock();
    store.mode = "tui";
    store.view = view;
    store.simState = "errors";
    renderTUI();
    assert.equal(store._tuiRows[0].kind, "unavailable");
    assert.equal(pane.innerHTML.match(/Unavailable projects: 3/g)?.length, 1);
    assert(!pane.innerHTML.includes("data-retry-proj"));
  });
}
