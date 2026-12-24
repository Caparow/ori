import assert from "node:assert/strict";
import test from "node:test";
import { visibleWidth } from "@earendil-works/pi-tui";
import { ArtifactChange, Daemon, EventData_File, EventData_Pass, EventData_Update, input, TaskPatch, TaskService } from "ori-api";
import { readTask } from "../dist/ui/ledger.js";
import { inspect } from "../dist/ui/browse.js";
import { fixture, until } from "../../tests/fixture.mjs";
import { add, back, down, end, enter, esc, f2, home, owner, right, save, ui } from "./ui-support.mjs";

test("Esc dismisses any layer and preserves edited text", async t => {
  const fx = await fixture(t);
  await add(fx.client, fx.project, "Gate?", { type: "decision", options: ["West", "East"] });
  for (const keys of [["3", enter], ["?"], ["/", "j"], ["p"], [enter, "1"], ["w", "?"], ["w", "X", save]]) {
    let closed = false;
    const view = ui(t, fx, { done() { closed = true; view.pane.dispose(); } });
    await view.ready("Gate?");
    for (const key of keys) {
      view.send(key);
      await view.ready("");
    }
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
  first.send("\x1bOS");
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
  await ready("Entry 5");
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
  await add(fx.client, fx.project, "Ship arrival", { desc });
  const { ready, send, screen } = ui(t, fx);
  await ready("Nothing needs you right now");
  send("3");
  await ready("Sample 0");
  send("\x1b[6~", "\x1b[6~");
  const preview = screen();
  assert(!preview.includes("Sample 0"));
  send(enter);
  await ready("Sample 0");
  assert(screen().includes("Ship arrival"));
  send(back);
  await ready("You created");
  assert.equal(screen(), preview);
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
  await ready("⇞⇟ scroll");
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
  send("?", down);
  await ready("Edit task");
  await add(fx.client, fx.project, "Different", { status: "in-progress" });
  await fx.client.tasks.taskUpdateJson(input(TaskService.methods.taskupdate.In, {
    project: fx.project, task: item.id, ifRevision: item.revision, author: owner, status: "planned",
  }));
  pane.refresh();
  await ready("Edit task");
  send(enter);
  assert(!screen().includes("⌃S review"));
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
  send(end, down, down, "]");
  await ready("ORI-T-5");
  assert.equal(reads.length, 3);
  assert(reads[2].cursor);
  pane.refresh();
  await ready("New activity");
  send(enter, enter);
  await ready("[Tasks]");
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
  await ready("[Flows]");
  assert(pending.aborted);
});

test("left backs out and right opens from actions, expanded events and the project picker", async t => {
  const fx = await fixture(t);
  await add(fx.client, fx.project, "Inspect the locks");
  const { ready, send, screen } = ui(t, fx);
  const left = "\x1b[D";
  await ready("Nothing needs you right now");
  send("p");
  await ready("↵ open");
  send(right);
  await ready("[Tasks]");
  send("3");
  await ready("[Timeline]");
  send("?");
  await ready("Open detail");
  send(left);
  assert(!screen().includes("Open detail"));
  send("?", right);
  await ready("↵ task");
  send(right);
  await ready("[Tasks]");
  send(left);
  await ready("↵ task");
  send(left);
  await ready("↵ detail");
  assert(screen().includes("[Timeline]"));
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

test("browse keys never capture editor text, Backspace unwinds detail but not tab switches", async t => {
  const fx = await fixture(t);
  await add(fx.client, fx.project, "Active", { status: "in-progress" });
  let closed = false;
  const { send, ready, screen } = ui(t, fx, { done() { closed = true; } });
  await ready("Active");
  send("4");
  await ready("[Tasks]");
  send(enter, back, "c", ..."jk?1", back);
  assert(screen().includes("jk?"));
  send(f2);
  await ready("Active");
  send("?", home, enter);
  assert(screen().includes("⇞⇟ scroll"));
  send(back);
  assert(!closed);
  send(back);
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
  pane.handleMouse({ ...row, type: "press" });
  send(down);
  pane.handleMouse({ ...row, type: "click" });
  await ready("3/3");
  click("↑↓ select");
  await ready("2/3");
  click("↓ select");
  await ready("3/3");
  click("1–6 views");
  await ready("[Needs you]");
  click("Tasks");
  await ready("[Tasks]");
  send(end);
  await ready("3/3");
  assert(screen().includes("⇞⇟ scroll"));
  click("F4 Maximize");
  await ready("F4 Restore");
  assert(screen().includes("3/3"));
  send("\x1bOS");
  await ready("F4 Maximize");
  click("? actions");
  await ready("Open detail");
  click("Edit task");
  await ready("⌃S review");
  send("X");
  click("⌃S review");
  await ready("⌃S confirm");
  send("\x1bOS");
  await ready("⌃S confirm");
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
  root.handleMouse({ ...event, type: "press" });
  root.updateLayout(lines.length, lines.length - 1, () => {});
  assert.equal(frames, 1);
  root.handleMouse({ ...event, type: "click" });
  await ready("[Needs you]");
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
    const cell = point(label);
    pane.handleMouse({ ...cell, type: "press" });
    screen();
    pane.handleMouse({ ...cell, type: "click" });
  }
  return { point, click };
}

test("mouse choices stage without writing and a dragged or invalidated save does nothing", async t => {
  const fx = await fixture(t);
  const decision = await add(fx.client, fx.project, "Destination?", { type: "decision", options: ["North", "South"] });
  const { pane, ready, screen, send } = ui(t, fx);
  const { point, click } = mouse(pane, screen);
  await ready("Destination?");
  send(enter);
  await ready("South");
  click("South");
  await ready("▸ 2  South");
  for (const action of ["drag", "refresh"]) {
    const save = point("⌃S review");
    pane.handleMouse({ ...save, type: "press" });
    if (action === "drag") pane.handleMouse({ ...save, type: "drag" });
    else pane.refresh();
    await ready("⌃S review");
    pane.handleMouse({ ...save, type: "click" });
    await ready("⌃S review");
  }
  click("⌃S review");
  await ready("⌃S confirm");
  click("⌃S confirm");
  await ready("Saved");
  assert.equal((await readTask(fx.client, fx.project, decision.id)).task.chosenOption, 2n);
});

test("reader wheel scrolls by logical lines independently of list selection", async t => {
  const fx = await fixture(t);
  const desc = Array.from({ length: 60 }, (_, i) => "Line " + i).join("\n");
  await add(fx.client, fx.project, "Survey", { status: "in-progress", desc });
  const { pane, ready, screen } = ui(t, fx);
  await ready("Line 0");
  const { point } = mouse(pane, screen);
  const reader = point("Line 0");
  pane.handleMouse({ ...reader, type: "wheel", wheelDelta: 4 });
  assert.equal(point("Line 5").y, reader.y + 1);
  pane.handleMouse({ ...reader, type: "wheel", wheelDelta: -4 });
  assert.equal(point("Line 0").y, reader.y);
});

test("browse arrows keep their cells while a selection loads", async t => {
  const fx = await fixture(t);
  for (const title of ["First", "Second"]) await add(fx.client, fx.project, title, { status: "in-progress" });
  let release;
  let reads = 0;
  const daemon = new Daemon(fx.port, async (url, init) => {
    if (url.endsWith("/taskShow") && ++reads === 2) await new Promise(resolve => { release = resolve; });
    return fetch(url, init);
  });
  const { pane, ready, send } = ui(t, fx, { client: signal => daemon.client(signal), size: "inline" });
  const arrows = () => [160, 140, 130, 120, 110, 106, 60, 57].map(width => {
    const lines = pane.render(width);
    return [width, ...["↑↓ select", "1–6 views"].map(label => {
      const y = lines.findIndex(line => line.includes(label));
      assert(y >= 0, lines.join("\n"));
      return [lines[y].indexOf(label), y];
    })];
  });
  await ready("e edit");
  const initial = arrows();
  send(down);
  await until(() => release, "detail request pending");
  const loading = arrows();
  release();
  await ready("e edit");
  assert.deepEqual(loading, initial, JSON.stringify({ initial, loading }));
  assert.deepEqual(arrows(), initial);
});

for (const change of ["allocation", "invalidation", "remount"]) test(change + " blocks decision writes until repaint", async t => {
  const fx = await fixture(t);
  const decision = await add(fx.client, fx.project, "Destination?", { type: "decision", options: ["East", "West"] });
  const { pane, ready, session } = ui(t, fx);
  await ready("West");
  let root = pane.view("inline");
  const rows = root.render(106).length;
  if (change === "allocation") {
    root.updateLayout(rows, rows, () => {});
    root.updateLayout(rows, 4, () => {});
  } else if (change === "invalidation") root.invalidate();
  else {
    root.dispose();
    root = pane.view("maximized");
  }
  root.handleInput("2");
  root.handleInput(save);
  await until(() => !session.uncertain, "any pending writes settled");
  const task = (await readTask(fx.client, fx.project, decision.id)).task;
  assert.equal(task.resolution, "open", task.answer);
});

test("an expanded task event has a clickable Enter shortcut to the related task", async t => {
  const fx = await fixture(t);
  await add(fx.client, fx.project, "Inspect the locks");
  const { pane, ready, send } = ui(t, fx);
  await ready("Nothing needs you right now");
  send("3");
  await ready("Inspect the locks");
  send(enter);
  await ready("⌫ back");
  const wide = () => pane.render(160).join("\n");
  mouse(pane, wide).click("↵ task");
  await ready("[Tasks]");
  assert(wide().includes("Inspect the locks"));
});
