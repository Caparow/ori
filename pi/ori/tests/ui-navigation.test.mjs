import assert from "node:assert/strict";
import test from "node:test";
import { visibleWidth } from "@earendil-works/pi-tui";
import { ArtifactChange, Daemon, EventData_File, EventData_Pass, EventData_Update, input, TaskPatch, TaskService } from "ori-api";
import { readTask } from "../dist/ui/ledger.js";
import { inspect } from "../dist/ui/inspect.js";
import { createWorkbenchSession } from "../dist/ui/index.js";
import { fixture, until } from "../../tests/fixture.mjs";
import { add, back, clickCell, counted, down, dragCells, end, enter, esc, f2, f4, fakeClock, home, isSelected, left, owner, pageDown, pageUp, registerProject, right, save, scrollPreview, shiftTab, startFlow, tab, ui, up } from "./ui-support.mjs";

test("Esc dismisses any layer and preserves edited text", async t => {
  const fx = await fixture(t);
  await add(fx.client, fx.project, "Gate?", { type: "decision", options: ["West", "East"] });
  for (const [keys, marker] of [
    [["3", enter], "PgUp/PgDn scroll"], [["?"], "1 2 3 4 5 6"], [["/", "j"], "> j"],
    [["p"], "Register project…"], [[enter, "1"], "Bksp cancel"], [["w", "?"], "Written answer"],
    [["w", "X", save], "Ctrl+S confirm"],
  ]) {
    let closed = false;
    const view = ui(t, fx, { done() { closed = true; view.pane.dispose(); } });
    await view.ready("Gate?");
    for (const key of keys) {
      view.send(key);
      await view.ready("");
    }
    await view.ready(marker);
    view.send(esc);
    assert(closed, JSON.stringify(keys));
    if (keys[0] === "w") assert.equal([...view.session.drafts.values()][0].fields[0].value, keys[1]);
  }
});

test("Esc closes Ori from a filter sheet", async t => {
  const fx = await fixture(t);
  await add(fx.client, fx.project, "Gate?", { type: "decision", options: ["West", "East"] });
  for (const [key, entry] of [["4", "Filters"], ["3", "Filters"], ["/", "Filters"]]) {
    let closed = false;
    const view = ui(t, fx, { done() { closed = true; view.pane.dispose(); } });
    await view.ready("Gate?");
    view.send(key, ...(key === "/" ? ["Gate", enter] : []));
    await view.ready("");
    view.choose(entry);
    assert(view.screen().includes(entry + "  ·"), view.screen());
    view.send(esc);
    assert(closed, entry);
  }
});

test("Esc during save keeps the exact request for explicit retry", async t => {
  const fx = await fixture(t);
  await add(fx.client, fx.project, "Gate?", { type: "decision" });
  const calls = [];
  const daemon = new Daemon(fx.port, async (url, init) => {
    if (url.endsWith("/taskAnswer")) {
      calls.push(init);
      if (calls.length === 1) await new Promise(resolve => init.signal.addEventListener("abort", resolve));
    }
    return fetch(url, init);
  });
  const client = signal => daemon.client(signal);
  const first = ui(t, fx, { client });
  await first.ready("Gate?");
  first.send("w", ..."West", save, save);
  await until(() => calls.length, "answer pending");
  first.send(f4);
  assert(first.screen().includes("Saving…"));
  assert.equal(calls.length, 1);
  assert(!calls[0].signal.aborted);
  first.send(esc);
  assert(calls[0].signal.aborted);
  const second = ui(t, fx, { client, session: first.session });
  await second.ready("Delivery uncertain");
  second.send("!", save);
  await second.ready("Saved");
  assert.equal(calls[0].body, calls[1].body);
});

async function timeline(t, respond) {
  const fx = await fixture(t);
  for (let n = 1; n <= 30; n++) await add(fx.client, fx.project, "Entry " + n);
  const reads = [];
  const daemon = new Daemon(fx.port, async (url, init) => {
    if (url.endsWith("/timeline")) {
      reads.push(JSON.parse(init.body));
      const response = await respond(reads.length, init);
      if (response) return response;
    }
    return fetch(url, init);
  });
  const view = ui(t, fx, { client: signal => daemon.client(signal) });
  await view.ready("Nothing needs you right now");
  view.send("3");
  return { ...view, reads, fx };
}

test("All Projects Needs you lists a task once under Blocked when it moves at a project page boundary", async t => {
  const after = await blockAtBoundary(t, false);
  assert.match(after, /1\/12\b/);
});

test("All Projects Needs you replays an already-read project when its root becomes blocked", async t => {
  const after = await blockAtBoundary(t, true);
  assert.match(after, /\d+\/12\b/);
});

async function blockAtBoundary(t, alreadyRead) {
  const fx = await fixture(t);
  const other = await registerProject(fx, `${fx.dir}/quay`, "QUAY");
  for (let i = 1; i <= 10; i++) await add(fx.client, fx.project, "Pier " + i, { status: "blocked" });
  await add(fx.client, other, "Quay gate", { status: "blocked" });
  const project = alreadyRead ? fx.project : other;
  const x = await add(fx.client, project, "Quay crane", { status: "in-progress" });
  const { ready, screen, send } = ui(t, fx, { currentProject: () => undefined, rows: 40 });
  await ready("Quay crane");
  const before = screen();
  assert.match(before, /BLOCKED \(11\)[\s\S]*Load more[\s\S]*IN PROGRESS[\s\S]*Quay crane/);
  assert.doesNotMatch(before, /Quay gate/);

  await fx.client.tasks.taskUpdateJson(input(TaskService.methods.taskupdate.In, {
    project, task: x.id, author: owner, status: "blocked", ifRevision: x.revision,
  }));
  send("]");
  await ready("Quay gate");
  const after = screen();
  assert.equal(after.match(/Quay crane/g)?.length, 1, after);
  assert.match(after, /BLOCKED \(12\)[\s\S]*Quay crane/);
  assert.doesNotMatch(after, /IN PROGRESS|Load more/);
  assert.match(after, /Needs you \(12\)/);
  return after;
}

test("paging takes priority over a head refresh and keeps the displayed cursor", async t => {
  let pending;
  const { pane, reads, ready, send, screen } = await timeline(t, async (n, init) => {
    if (n === 2) {
      pending = init.signal;
      await new Promise(resolve => pending.addEventListener("abort", resolve));
    }
  });
  await ready("Entry 30");
  pane.refresh();
  await until(() => pending, "following");
  assert(screen().includes("1/25+"));
  send("]", "]");
  assert(pending.aborted);
  await ready("1/30");
  assert(isSelected(screen(), "Entry 30"));
  assert.equal(reads.length, 3);
  assert(reads[2].cursor);
  assert(screen().includes("New activity"));
});

test("changes during the coalesced read wait for an explicit refresh", async t => {
  const first = Promise.withResolvers(), follow = Promise.withResolvers();
  const { pane, reads, ready, screen, send, fx } = await timeline(t, async n => {
    if (n === 1) await first.promise;
    if (n === 2) await follow.promise;
  });
  await until(() => reads.length, "loading");
  pane.refresh();
  first.resolve();
  await until(() => reads.length === 2, "coalesced read");
  await add(fx.client, fx.project, "Updated head");
  pane.refresh();
  follow.resolve();
  await ready("Updated head");
  pane.refresh();
  assert.equal(reads.length, 2);
  assert.match(screen(), /New activity.*r refresh/);
  send("r");
  await ready("Updated head");
  assert.equal(reads.length, 3);
  assert(!screen().includes("New activity"));
});

test("Timeline shows prose before fetching a complete event, preserving the preview on error and Back", async t => {
  const fx = await fixture(t);
  await add(fx.client, fx.project, "Inspect the quay", { desc: "First line\nSecond line\n" + "Harbour ".repeat(1200) + "Completed" });
  const reads = [];
  const daemon = new Daemon(fx.port, async (url, init) => {
    if (url.endsWith("/taskRead")) {
      reads.push(init.signal);
      if (reads.length === 1) return new Response("missing", { status: 400 });
      if (reads.length === 2) await new Promise(resolve => init.signal.addEventListener("abort", resolve));
    }
    return fetch(url, init);
  });
  const { ready, send, screen } = ui(t, fx, { client: signal => daemon.client(signal) });
  await ready("Nothing needs you right now");
  send("3");
  await ready("Inspect the quay");
  assert.equal(reads.length, 0);
  assert.match(screen(), /First line.*\n.*Second line/);
  assert.doesNotMatch(screen(), /"desc"|\\n|Completed/);
  send(enter);
  await ready("400");
  assert(screen().includes("First line"));
  send(back, enter);
  await until(() => reads.length === 2, "continuation pending");
  send(back);
  assert(reads[1].aborted);
  await ready("First line");
  send(enter);
  await ready("First line");
  send(end);
  assert(screen().includes("Completed"), screen());
  assert(reads.length >= 4);
});

test("reconnecting Timeline restores the event selected offline and returns to its preview", async t => {
  const fx = await fixture(t);
  await add(fx.client, fx.project, "First", { type: "decision", desc: "First detail", options: ["East pier", "West pier"] });
  await add(fx.client, fx.project, "Second", { desc: "Second detail" });
  const { pane, ready, send, screen } = ui(t, fx);
  await ready("First");
  send("3");
  await ready("Second detail");
  pane.setOnline(false);
  send(down);
  pane.setOnline(true);
  await ready("2/2");
  assert(screen().includes("First detail"), screen());
  send(enter);
  await ready("East pier");
  pane.setOnline(false);
  send(back);
  pane.setOnline(true);
  await ready("2/2");
  assert(screen().includes("First detail") && !screen().includes("East pier"));
});

test("Timeline expands a pinned update into readable prose", async t => {
  const fx = await fixture(t);
  const task = await add(fx.client, fx.project, "Quay");
  await fx.client.tasks.taskUpdateJson(input(TaskService.methods.taskupdate.In, {
    project: fx.project, task: task.id, author: owner, ifRevision: task.revision,
    desc: "Harbour\n- New **lights**\n" + "Docks ".repeat(300) + "\nFinal buoy",
  }));
  const { ready, send, screen } = ui(t, fx);
  await ready("Nothing needs you right now");
  send("3");
  await ready("Changed");
  send(enter);
  await ready("Harbour");
  assert.match(screen(), /Harbour.*\n.*- New lights/);
  send(end);
  assert(screen().includes("Final buoy"), screen());
});

test("event sections preserve generated values and expand technical fields", async () => {
  const event = { type_: "flow_pass_reserve", payload: new EventData_Pass("review", 9007199254740993n, "Review\n- Check proofs", undefined) };
  const row = { target: { kind: "event", event }, title: "Proofs" };
  const preview = await inspect({}, row, false);
  assert(preview.sections.some(s => s.body === "9007199254740993"));
  assert(preview.sections.some(s => s.markdown && s.body === "Review\n- Check proofs"));
  event.payload = new EventData_Update(input(TaskPatch, {
    desc: "Harbour\n- New **lights**", blocking: false, artifactRevision: 0n, options: ["One\n- Turn", "Two"],
  }));
  const summary = await inspect({}, row, false);
  assert.match(summary.sections.find(s => s.label === "Changed").body, /blocking/);
  const detail = await inspect({}, row, true);
  const text = detail.sections.map(s => s.body).join("\n");
  for (const value of ["false", "0", "Two"]) assert(detail.sections.some(s => s.body === value), text);
  for (const value of ["Harbour\n- New **lights**", "One\n- Turn"])
    assert(detail.sections.some(s => s.body === value && s.markdown), text);
  event.payload = new EventData_File(new ArtifactChange("Manifest", undefined, 1n));
  assert((await inspect({}, row, false)).sections.some(s => s.body === "Manifest"));
  event.cursor = "pin";
  const client = { tasks: { taskReadJson: async () => ({ eof: true, text: JSON.stringify({ note: { text: "Line\n- Quay" } }) }) } };
  assert((await inspect(client, row, true)).sections.some(s => s.markdown && s.body === "Line\n- Quay"));
});

test("Back from a complete event restores the preview and scroll without loading older rows", async t => {
  const fx = await fixture(t);
  const desc = Array.from({ length: 53 }, (_, i) => "Sample " + i).join("\n");
  for (let i = 0; i < 25; i++) await add(fx.client, fx.project, "Older " + i);
  await add(fx.client, fx.project, "Ship arrival", { desc });
  const reads = counted(fx, "/timeline");
  const { ready, send, screen, pane } = ui(t, fx, reads);
  await ready("Nothing needs you right now");
  send("3");
  await ready("Sample 0");
  assert(screen().includes("1/25+"), screen());
  scrollPreview(pane, 16);
  const preview = screen();
  assert(!preview.includes("Sample 0"));
  send(enter);
  await ready("Sample 0");
  assert(screen().includes("Ship arrival"));
  send(back);
  await ready("You created");
  assert.equal(screen(), preview);
  assert.equal(reads.bodies.filter(body => body.cursor).length, 0);
});

test("a head refresh cannot replace the event opened while it was pending", async t => {
  const gate = Promise.withResolvers();
  const { pane, reads, ready, send, screen, fx } = await timeline(t, async n => {
    if (n === 2) await gate.promise;
  });
  await ready("Entry 30");
  await add(fx.client, fx.project, "Newer event");
  pane.refresh();
  await until(() => reads.length === 2, "refresh in flight");
  send(enter);
  gate.resolve();
  await ready("PgUp/PgDn scroll");
  assert(!screen().includes("Newer event"));
  assert(screen().includes("Entry 30"));
  await ready("New activity");
  send(back, "r");
  await ready("Newer event");
});

test("an open action menu cannot target a replacement selection", async t => {
  const fx = await fixture(t);
  const item = await add(fx.client, fx.project, "First", { status: "in-progress" });
  const { pane, ready, send, screen } = ui(t, fx);
  await ready("First");
  send("a", down);
  await ready("Edit fields");
  await add(fx.client, fx.project, "Different", { status: "in-progress" });
  await fx.client.tasks.taskUpdateJson(input(TaskService.methods.taskupdate.In, {
    project: fx.project, task: item.id, ifRevision: item.revision, author: owner, status: "planned",
  }));
  pane.refresh();
  await ready("Edit fields");
  send(enter);
  assert(!screen().includes("Ctrl+S review"));
  assert(screen().includes("Different"));
});

test("Timeline paints one page, coalesces changes and keeps older history stable", async t => {
  const gate = Promise.withResolvers();
  const view = await timeline(t, async n => { if (n === 1) await gate.promise; });
  const { reads, pane, send, ready, screen } = view;
  const pageReads = () => reads.filter(read => read.limit === "25");
  await until(() => reads.length, "first timeline request");
  for (let n = 0; n < 6; n++) pane.refresh();
  assert.equal(reads.length, 1);
  gate.resolve();
  await ready("Entry 30");
  assert.equal(reads.length, 2);
  assert.equal(Number(reads[0].limit), 25);
  assert(screen().includes("25+"));
  send(end, down, down);
  assert(isSelected(screen(), "Load more"));
  assert.equal(reads.length, 2);
  send(enter);
  await ready("ORI-T-5");
  assert.equal(reads.length, 3);
  assert(reads[2].cursor);
  pane.refresh();
  await ready("New activity");
  send(enter, enter);
  await ready("[4 Tasks]");
  send(back);
  await ready("New activity");
  assert.equal(pageReads().length, 3);
  send(back, "r");
  await ready("Entry 30");
  assert.equal(pageReads().length, 4);
  assert(!reads[3].cursor);
});

test("an older page failure keeps rows, stale cursor restarts once, leaving cancels", async t => {
  let pending;
  const { reads, send, ready, screen } = await timeline(t, async (n, init) => {
    if (n === 2) return new Response("invalid", { status: 400 });
    if (n === 3 || n === 4) return Response.json({ code: "cursor_stale", message: "Expired", fix: "Reload" }, { status: 409 });
    if (n === 5) {
      pending = init.signal;
      await new Promise(resolve => pending.addEventListener("abort", resolve));
    }
  });
  await ready("Entry 30");
  assert.equal(reads.length, 1);
  send("]");
  await ready("400");
  assert(screen().includes("Entry 30"));
  send("]");
  await ready("Expired");
  assert.equal(reads.length, 4);
  assert(!reads[3].cursor);
  assert(screen().includes("Entry 30"));
  send("r");
  await until(() => pending, "held Timeline read");
  send("5");
  await ready("[5 Flows]");
  assert(pending.aborted);
});

test("left backs out and right opens from actions, expanded events and the project picker", async t => {
  const fx = await fixture(t);
  await add(fx.client, fx.project, "Inspect the locks");
  const { ready, send, screen } = ui(t, fx);
  await ready("Nothing needs you right now");
  send("p");
  await ready("Enter open");
  send(right);
  await ready("[4 Tasks]");
  send("3");
  await ready("[3 Timeline]");
  send("a");
  await ready("Open detail");
  send(left);
  assert(!screen().includes("Open detail"));
  send("a", right);
  await ready("Enter open");
  send(right);
  await ready("[4 Tasks]");
  send(left);
  await ready("Enter open");
  assert(screen().includes("PgUp/PgDn scroll"));
  send(left);
  await ready("Enter open");
  assert(screen().includes("[3 Timeline]"));
  assert(screen().includes("f filter"), screen());
  assert(!screen().includes("PgUp/PgDn scroll"), screen());
});

test("Backspace at the top level leaves the workbench open and Esc closes it", async t => {
  const fx = await fixture(t);
  await add(fx.client, fx.project, "Active", { status: "in-progress" });
  let closed = false;
  const { send, ready } = ui(t, fx, { done() { closed = true; } });
  await ready("Active");
  send(back);
  assert.equal(closed, false);
  send(esc);
  assert.equal(closed, true);
});

test("browse keys never capture editor text, Backspace unwinds detail and view switches", async t => {
  const fx = await fixture(t);
  await add(fx.client, fx.project, "Active", { status: "in-progress" });
  let closed = false;
  const { send, ready, screen } = ui(t, fx, { done() { closed = true; } });
  await ready("Active");
  send("4");
  await ready("[4 Tasks]");
  send(enter, back, "c", ..."jk?1", back);
  assert(screen().includes("jk?"));
  send(f2);
  await ready("Active");
  send("a", home, enter);
  assert(screen().includes("PgUp/PgDn scroll"));
  send(back);
  await ready("[4 Tasks]");
  send(back);
  await ready("[1 Needs you]");
  send(back);
  assert(screen().includes("[1 Needs you]"));
  assert(!closed);
});

test("inline controls use painted rows, wheel direction and the current presentation", async t => {
  const fx = await fixture(t);
  for (const title of ["First", "Second", "Third"]) await add(fx.client, fx.project, title);
  const { ready, send, screen, pane, tui } = ui(t, fx, { size: "inline" });
  await ready("Nothing needs you right now");
  assert(screen().includes("F4 Maximize"), screen());
  assert(screen().split("\n").length < tui.terminal.rows * 0.75);
  const { point, click } = mouse(pane, screen);
  click("Tasks");
  await ready("First");
  const row = point("First");
  pane.handleMouse({ ...row, type: "wheel", wheelDelta: 4 });
  await ready("2/3");
  clickCell(pane, row, () => send(down));
  await ready("3/3");
  send(up);
  await ready("2/3");
  send(down);
  await ready("3/3");
  assert(!screen().includes("1–6 views"));
  click("1 Needs you");
  await ready("[1 Needs you]");
  click("Tasks");
  await ready("[4 Tasks]");
  send(end);
  await ready("3/3");
  assert(screen().includes("Enter open"));
  click("F4 Maximize");
  await ready("F4 Restore");
  assert(screen().includes("3/3"));
  send(f4);
  await ready("F4 Maximize");
  click("a actions");
  await ready("Open detail");
  click("Edit fields");
  await ready("Ctrl+S review");
  send("X");
  click("Ctrl+S review");
  await ready("Ctrl+S confirm");
  send(f4);
  await ready("Ctrl+S confirm");
});

test("allocation keeps clicks on a matching frame and clears them after a resize", async t => {
  const fx = await fixture(t);
  const { pane, ready, tui } = ui(t, fx);
  await ready("Nothing needs you right now");
  const root = pane.view("inline");
  assert.equal(root.capturesViewportInput, true);
  const lines = root.render(106);
  const event = { button: "left", x: lines[2].indexOf("Tasks"), y: 2, width: 106, height: lines.length };
  let frames = 0;
  tui.requestRender = () => frames++;
  root.updateLayout(lines.length, lines.length, () => {});
  assert.equal(frames, 0);
  clickCell(root, event, () => root.updateLayout(lines.length, lines.length - 1, () => {}));
  assert.equal(frames, 1);
  await ready("[1 Needs you]");
  const fresh = pane.view("inline");
  const repainted = fresh.render(106);
  assert.equal(repainted[2].indexOf("Tasks"), event.x);
  clickCell(fresh, { ...event, height: repainted.length }, () => fresh.updateLayout(repainted.length, repainted.length, () => {}));
  await ready("[4 Tasks]");
});

function mouse(pane, screen) {
  function point(label) {
    const lines = screen().split("\n");
    const y = lines.findIndex(line => line.includes(label));
    assert(y >= 0, label + "\n" + screen());
    const x = visibleWidth(lines[y].slice(0, lines[y].indexOf(label)));
    return { x, y, width: visibleWidth(lines[y]), height: lines.length, button: "left" };
  }
  function click(label) {
    clickCell(pane, point(label), screen);
  }
  return { point, click };
}

test("mouse activates scope overflow, segments and views from Search", async t => {
  const fx = await fixture(t);
  for (let i = 0; i < 5; i++) await registerProject(fx, `${fx.dir}/extra-project-number-${i}`, `EXTRA${i}`);
  const session = createWorkbenchSession();
  session.projects.push(...Array.from({ length: 5 }, (_, i) => `${fx.dir}/extra-project-number-${i}`));
  await startFlow(fx.client, fx.project, "Crew wait", "crew");
  const { pane, screen, send, ready } = ui(t, fx, { session });
  const controls = mouse(pane, screen);
  await ready("Crew wait");
  send("5");
  await ready("[Active 1]");
  controls.click("Waiting 1");
  await ready("[Waiting 1]");
  controls.click("v/V");
  await ready("[Running 0]");
  const marker = screen().split("\n")[1].match(/\+\d+/)[0];
  controls.click(marker);
  await ready("Register project…");
  send(back);
  for (const label of ["1 Needs you", "2 Decisions", "3 Timeline", "4 Tasks", "5 Flows", "6 Files"]) {
    send("/", "\x15", ..."Crew", enter);
    await ready("Search · Crew");
    mouse(pane, () => pane.render(150).join("\n")).click(label);
    await ready(`[${label}${label === "1 Needs you" ? " (1)" : ""}]`);
  }
  send("4");
  await ready("[4 Tasks]");
  mouse(pane, () => pane.render(34).join("\n")).click("4 Tasks");
  await ready("[5 Flows]");
});

test("mouse choices stage without writing and a dragged or invalidated save does nothing", async t => {
  const fx = await fixture(t);
  const decision = await add(fx.client, fx.project, "Destination?", { type: "decision", options: ["North", "South"] });
  const answers = counted(fx, "/taskAnswer");
  const { pane, ready, screen, send } = ui(t, fx, answers);
  const { point, click } = mouse(pane, screen);
  await ready("Destination?");
  send(enter);
  await ready("South");
  click("South");
  await ready("▸ 2  South");
  dragCells(pane, point("Ctrl+S review"), [[0, -3], [0, 0]]);
  await ready("Ctrl+S review");
  clickCell(pane, point("Ctrl+S review"), () => pane.refresh());
  await ready("Ctrl+S review");
  click("Ctrl+S review");
  await ready("Ctrl+S confirm");
  assert.equal(answers.bodies.length, 0);
  assert.equal((await readTask(fx.client, fx.project, decision.id)).task.resolution, "open");
  click("Ctrl+S confirm");
  await ready("Saved");
  assert.equal(answers.bodies.length, 1);
  assert.equal((await readTask(fx.client, fx.project, decision.id)).task.chosenOption, 2n);
});

test("an animation step while the button is held keeps the click", async t => {
  const fx = await fixture(t);
  await add(fx.client, fx.project, "Stuck", { status: "blocked" });
  const clock = fakeClock();
  const { pane, ready, screen } = ui(t, fx, { animate: true, clock });
  await ready("Stuck");
  const { point } = mouse(pane, screen);
  assert.equal(clock.callbacks.length, 1);
  clickCell(pane, point("2 Decisions"), () => { clock.tick(); screen(); });
  await ready("[2 Decisions]");
  clickCell(pane, point("4 Tasks"), () => clock.tick());
  await ready("[4 Tasks]");
  await ready("Stuck");
  assert.equal(clock.callbacks.length, 1);
  clickCell(pane, point("1 Needs you"), () => clock.tick());
  await ready("[1 Needs you (1)]");
});

test("a press that slips inside its target activates it and a plain click acts once", async t => {
  const fx = await fixture(t);
  await add(fx.client, fx.project, "Harbour", { status: "in-progress" });
  const { pane, ready, screen } = ui(t, fx);
  await ready("Harbour");
  const { point, click } = mouse(pane, screen);
  dragCells(pane, point("2 Decisions"), [[-1, 0]]);
  await ready("[2 Decisions]");
  dragCells(pane, point("4 Tasks"), [[0, 1]]);
  await ready("[4 Tasks]");
  click("d hide details");
  await ready("d show details");
  click("v/V");
  await ready("[All]");
});

test("a press whose pointer leaves the target does nothing, also when it comes back", async t => {
  const fx = await fixture(t);
  await add(fx.client, fx.project, "Harbour", { status: "in-progress" });
  const { pane, ready, screen } = ui(t, fx);
  await ready("Harbour");
  const { point } = mouse(pane, screen);
  dragCells(pane, point("2 Decisions"), [[0, 5]]);
  dragCells(pane, point("2 Decisions"), [[0, 5], [0, 0]]);
  dragCells(pane, point("2 Decisions"), [[point("3 Timeline").x - point("2 Decisions").x, 0]]);
  await ready("[1 Needs you]");
});

test("reader wheel scrolls by logical lines independently of list selection", async t => {
  const fx = await fixture(t);
  const acceptance = Array.from({ length: 60 }, (_, i) => "Line " + i).join("\n");
  await add(fx.client, fx.project, "Alongside", { status: "in-progress" });
  await add(fx.client, fx.project, "Survey", { status: "in-progress", acceptance });
  const { pane, ready, screen } = ui(t, fx);
  await ready("Line 0");
  const { point } = mouse(pane, screen);
  assert(screen().includes("Alongside"));
  assert(isSelected(screen(), "Survey"));
  const reader = point("Line 0");
  pane.handleMouse({ ...reader, type: "wheel", wheelDelta: 4 });
  assert.equal(point("Line 5").y, reader.y + 1);
  assert(isSelected(screen(), "Survey"));
  pane.handleMouse({ ...reader, type: "wheel", wheelDelta: -4 });
  assert.equal(point("Line 0").y, reader.y);
  assert(isSelected(screen(), "Survey"));
});

test("browse shortcuts keep their cells while a selection loads", async t => {
  const fx = await fixture(t);
  for (const title of ["First", "Second"]) await add(fx.client, fx.project, title, { status: "in-progress" });
  let release;
  let reads = 0;
  const daemon = new Daemon(fx.port, async (url, init) => {
    if (url.endsWith("/taskShow") && ++reads === 2) await new Promise(resolve => { release = resolve; });
    return fetch(url, init);
  });
  const { pane, ready, send } = ui(t, fx, { client: signal => daemon.client(signal), size: "inline" });
  const shortcuts = () => [160, 140, 130, 120, 110, 106, 60, 57].map(width => {
    const lines = pane.render(width);
    return [width, ...["Enter open", "? keys"].map(label => {
      const y = lines.findIndex(line => line.includes(label));
      assert(y >= 0, lines.join("\n"));
      return [lines[y].indexOf(label), y];
    })];
  });
  await ready("e edit");
  const initial = shortcuts();
  send(down);
  await until(() => release, "detail request pending");
  const loading = shortcuts();
  release();
  await ready("e edit");
  assert.deepEqual(loading, initial, JSON.stringify({ initial, loading }));
  assert.deepEqual(shortcuts(), initial);
});

for (const change of ["allocation", "invalidation", "remount"]) test(change + " blocks decision writes until repaint", async t => {
  const fx = await fixture(t);
  const decision = await add(fx.client, fx.project, "Destination?", { type: "decision", options: ["East", "West"] });
  const answers = counted(fx, "/taskAnswer");
  const { pane, ready, send, session } = ui(t, fx, answers);
  await ready("Destination?");
  send(enter);
  await ready("West");
  send("2");
  await ready("Ctrl+S review");
  send(save);
  await ready("Ctrl+S confirm");
  let root = pane.view("inline");
  const lines = root.render(106);
  assert(lines.join("\n").includes("Ctrl+S confirm"));
  if (change === "allocation") {
    root.updateLayout(lines.length, lines.length, () => {});
    root.updateLayout(lines.length, lines.length + 1, () => {});
  } else if (change === "invalidation") root.invalidate();
  else {
    root.dispose();
    root = pane.view("maximized");
  }
  root.handleInput(save);
  await until(() => !session.uncertain, "any pending writes settled");
  const task = (await readTask(fx.client, fx.project, decision.id)).task;
  assert.equal(task.resolution, "open", task.answer);
  assert.equal(answers.bodies.length, 0);
  await ready("Ctrl+S confirm");
  send(save);
  await ready("Saved");
  assert.equal(answers.bodies.length, 1);
  assert.equal((await readTask(fx.client, fx.project, decision.id)).task.chosenOption, 2n);
});

test("an expanded task event has a clickable Enter shortcut to the related task", async t => {
  const fx = await fixture(t);
  await add(fx.client, fx.project, "Inspect the locks");
  const { pane, ready, send } = ui(t, fx);
  await ready("Nothing needs you right now");
  send("3");
  await ready("Inspect the locks");
  send(enter);
  await ready("Bksp back");
  const wide = () => pane.render(160).join("\n");
  mouse(pane, wide).click("Enter open");
  await ready("[4 Tasks]");
  assert(wide().includes("Inspect the locks"));
});

test("details toggle keeps its session value, while Enter still opens the reader", async t => {
  const fx = await fixture(t);
  const session = createWorkbenchSession();
  for (let i = 1; i <= 12; i++) {
    await add(fx.client, fx.project, `Task ${i}`, { status: "in-progress", desc: Array.from({ length: 40 }, (_, j) => `Paragraph ${j}`).join("\n\n") });
  }
  const { ready, send, screen, choose } = ui(t, fx, { session });
  await ready("d hide details");
  send("4");
  await ready("[4 Tasks]");
  send(pageDown);
  await ready("11/12");
  send(pageUp, "d");
  await ready("d show details");
  assert.equal(session.detailsVisible, false);
  assert(!/PgUp/.test(screen()));
  send(pageDown);
  await ready("11/12");
  assert(!screen().includes(" 1/12 "));
  send(pageUp);
  await ready("1/12");
  send(enter);
  await ready("←/Bksp back");
  send("d", pageDown);
  assert.equal(session.detailsVisible, false);
  assert(screen().includes("PgUp"));
  send(back);
  await ready("d show details");
  choose("Show details");
  await ready("d hide details");
  send(":", ..."hide details pane");
  await ready("Hide details pane");
  send(enter);
  await ready("d show details");
  send("p");
  await ready("Register project…");
  await ready("d show details");
  send("d");
  await ready("d hide details");
  send("d", esc);
  const reopened = ui(t, fx, { session });
  await reopened.ready("d show details");
  assert.equal(session.detailsVisible, false);
});

test("places preserve selection and filters independently across views and scopes", async t => {
  const fx = await fixture(t);
  for (const title of ["Active A", "Active B"]) await add(fx.client, fx.project, title, { status: "in-progress" });
  await add(fx.client, fx.project, "Planned C");
  const view = ui(t, fx);
  const { screen, ready, send } = view;
  await ready("Active A");
  send("4");
  await ready("Planned C");
  send("f", tab, right, right, save);
  await ready("· In progress");
  send(down);
  await ready("2/2");
  const selected = ["Active A", "Active B"].find(title => isSelected(screen(), title));
  assert(selected);
  send("1");
  await ready("[1 Needs you]");
  send("4");
  await ready("· In progress");
  assert(isSelected(screen(), selected));
  send(back);
  await ready("[1 Needs you]");
  send(back);
  await ready("· In progress");
  assert(isSelected(screen(), selected));
  send(shiftTab);
  await ready("[All Projects]");
  await ready("Planned C");
  assert(!screen().includes("· In progress"));
  send(tab);
  await ready("· In progress");
  assert(isSelected(screen(), selected));
  send(back);
  await ready("[All Projects]");
});

test("history restores Timeline, project picker and expanded places and passes Search to a fresh tab", async t => {
  const fx = await fixture(t);
  const other = await registerProject(fx, `${fx.dir}/other-project`, "OTHER");
  for (const title of ["Harbour alpha", "Harbour beta", "Harbour gamma", "Harbour delta"]) {
    await add(fx.client, fx.project, title, { status: "in-progress" });
  }
  const view = ui(t, fx);
  const { send, ready, screen } = view;
  await ready("Harbour alpha");
  send(enter, "4", back);
  await ready("[1 Needs you]");
  assert(screen().includes("←/Bksp back"));
  send(back, "3");
  await ready("[3 Timeline]");
  send(down, down, down);
  await ready("4/4");
  send("4", back);
  await ready("4/4");
  send(shiftTab);
  await ready("[All Projects]");
  send(tab);
  await ready("4/4");
  send("r");
  await ready("1/4");
  send("/", ..."Harbour", enter);
  await ready("Search · Harbour");
  send(shiftTab);
  await ready("[All Projects]");
  await ready("Search · Harbour");
  send(back);
  await ready("Search · Harbour");
  send("p");
  await ready("Register project…");
  send(home);
  await ready("other-project");
  assert(isSelected(screen(), "other-project"));
  send(enter);
  await ready("[other-project]");
  await ready("[4 Tasks]");
  send(back);
  await ready("Register project…");
  assert(isSelected(screen(), "other-project"));
  send("4", "p");
  await ready("Register project…");
  assert(isSelected(screen(), "other-project"));
  assert(view.session.projects.includes(other));
});

test("closing a project removes duplicate places from Backspace history", async t => {
  const fx = await fixture(t);
  const extra = await registerProject(fx, `${fx.dir}/extra`, "EXTRA");
  const session = createWorkbenchSession();
  session.projects.push(extra);
  const { ready, send, screen } = ui(t, fx, { session });
  await ready("[1 Needs you]");
  send("4", tab);
  await ready("[extra]");
  send(shiftTab, "1", "4", tab, "W");
  await ready("[4 Tasks]");
  assert(!screen().includes("[extra]"));
  for (const label of ["[1 Needs you]", "[4 Tasks]", "[1 Needs you]"]) {
    send(back);
    assert(screen().includes(label), screen());
  }
  send(back);
  assert(screen().includes("[1 Needs you]"));
});

test("history caps navigation, deduplicates repeated places and prunes a closed project", async t => {
  const fx = await fixture(t);
  const other = await registerProject(fx, `${fx.dir}/extra`, "EXTRA");
  const session = createWorkbenchSession();
  session.projects.push(other);
  await add(fx.client, fx.project, "Harbour alpha", { status: "in-progress" });
  const { ready, send, screen } = ui(t, fx, { session });
  await ready("Harbour alpha");
  send("4", "/", ..."Harbour", enter, "/", enter, "/", enter);
  await ready("Search · Harbour");
  send(back);
  await ready("Search · Harbour");
  send(back);
  await ready("[4 Tasks]");
  send(tab);
  await ready("[extra]");
  send("1", "4", "W");
  await ready("[project");
  assert(!session.projects.includes(other));
  send(back);
  await ready("[project");
  for (let i = 0; i < 55; i++) send(i === 5 ? "3" : i % 2 ? "4" : "1");
  await ready("[1 Needs you]");
  for (let i = 0; i < 49; i++) send(back);
  await ready("[3 Timeline]");
  send(back);
  await ready("[1 Needs you]");
  send(back);
  assert(screen().includes("[1 Needs you]"));
  assert(!screen().includes("[extra]"));
});

test("a new width while the button is held drops the click", async t => {
  const fx = await fixture(t);
  for (const title of ["Quay", "Pier", "Lamp"]) await add(fx.client, fx.project, title);
  const view = ui(t, fx);
  await view.ready("Nothing needs you right now");
  view.send("4");
  await view.ready("Lamp");
  const { point } = mouse(view.pane, view.screen);
  clickCell(view.pane, point("◌ Pier"), () => view.pane.render(105));
  assert(isSelected(view.screen(), "Lamp"), view.screen());
  clickCell(view.pane, point("◌ Pier"));
  assert(isSelected(view.screen(), "Pier"), view.screen());
});
