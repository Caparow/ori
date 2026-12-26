import assert from "node:assert/strict";
import test from "node:test";
import { join } from "node:path";
import { setTimeout as pause } from "node:timers/promises";
import { visibleWidth } from "@earendil-works/pi-tui";
import { ArtifactService, Daemon, TaskService, input } from "ori-api";
import { readTask } from "../dist/ui/ledger.js";
import { fixture } from "../../tests/fixture.mjs";
import { add, back, ctrlR, down, enter, esc, f1, f2, isSelected, owner, pageDown, pageUp, registerProject, right, save, tab, ui, up } from "./ui-support.mjs";

const WIDE = 320;
const FOOTER_START = -3;
const FOOTER_END = -1;
const SETTLE_POLLS = 3;
const SETTLE_MS = 40;
const SETTLE_POLL_LIMIT = 250;
const SELECT_LIMIT = 60;
const TIMELINE_EVENTS = 30;
const LONG_LINES = 150;
const COLUMN_FIRST = 0;

// Clicks the hint whose label the footer shows, `column` cells to the right of its first cell.
function click(pane, label, column) {
  const lines = pane.render(WIDE);
  const footer = lines.slice(FOOTER_START, FOOTER_END);
  const row = footer.findIndex(line => line.includes(label));
  assert(row >= 0, "No footer hint " + label + "\n" + lines.join("\n"));
  const y = lines.length + FOOTER_START + row;
  const x = visibleWidth(footer[row].slice(0, footer[row].indexOf(label))) + column;
  const point = { x, y, width: visibleWidth(footer[row]), height: lines.length, button: "left" };
  pane.handleMouse({ ...point, type: "press" });
  pane.render(WIDE);
  pane.handleMouse({ ...point, type: "click" });
}

async function settle(view, state) {
  let previous;
  let stable = 0;
  for (let poll = 0; stable < SETTLE_POLLS; poll++) {
    assert(poll < SETTLE_POLL_LIMIT, "The screen never settled in state " + state + "\n" + view.pane.render(WIDE).join("\n"));
    await view.ready("");
    const now = view.pane.render(WIDE).join("\n");
    stable = now === previous ? stable + 1 : 0;
    previous = now;
    await pause(SETTLE_MS);
  }
}

async function storeBlob(fx, name) {
  await fx.client.artifacts.artifactAddJson(input(ArtifactService.methods.artifactadd.In, {
    project: fx.project, author: owner, name, filename: name, bytesBase64: Buffer.from("bytes").toString("base64"),
  }));
}

async function world(t) {
  const fx = await fixture(t);
  const { client, project } = fx;
  await add(client, project, "Question", { type: "decision", options: ["North", "South"] });
  const harbour = await add(client, project, "Harbour", { status: "in-progress" });
  await add(client, project, "Pier", { parent: harbour.id });
  await client.tasks.taskArchiveJson(input(TaskService.methods.taskarchive.In, { project, task: harbour.id, author: owner, archiveDisposition: "cancelled" }));
  await add(client, project, "Long", { desc: Array.from({ length: LONG_LINES }, (_, i) => "Line " + i).join("\n") });
  const stale = await add(client, project, "Buoy", { desc: "Paint" });
  for (let i = 0; i < TIMELINE_EVENTS; i++) await add(client, project, "Plain " + i, {});
  await storeBlob(fx, "blob.bin");
  const second = await registerProject(fx, join(fx.dir, "second"), "SECOND");
  await add(client, second, "Away task", {});
  return { fx, stale };
}

function lossyAnswers(fx) {
  const attempts = [];
  const daemon = new Daemon(fx.port, async (url, init) => {
    if (url.endsWith("/taskAnswer")) {
      attempts.push(JSON.parse(init.body));
      if (attempts.length === 1) throw new Error("Network unavailable");
    }
    return fetch(url, init);
  });
  return { attempts, client: signal => daemon.client(signal) };
}

async function openTasks(view) {
  await view.ready("Question");
  view.send("4");
  await view.ready("[4 Tasks]");
}

async function select(view, title) {
  for (let i = 0; i < SELECT_LIMIT && !isSelected(view.screen(), title); i++) view.send(down);
  assert(isSelected(view.screen(), title), view.screen());
  await view.ready("e edit");
}

async function onTask(view, title = "Plain 10") {
  await openTasks(view);
  await select(view, title);
}

async function expandedDecision(view) {
  await view.ready("Question");
  view.send(enter);
  await view.ready("1–9 choose");
}

async function lost(view) {
  await view.ready("w answer");
  view.send("w", ..."West", save, save);
  await view.ready("Delivery uncertain");
}

async function stagedNote(view) {
  await onTask(view);
  view.send("c", "x", save);
  await view.ready("⌃S confirm");
}

// The bytes come from ui-support, an independent table: a footer hint must act as the key it names.
const CASES = [
  { state: "list", label: "↵ detail", byte: enter, setup: onTask },
  { state: "list", label: "↑ up", byte: up, setup: onTask },
  { state: "list", label: "↓ down", byte: down, setup: onTask },
  { state: "list", label: "d hide details", byte: "d", setup: onTask },
  { state: "list (hidden)", label: "d show details", byte: "d", async setup(view) {
    await onTask(view);
    view.send("d");
    await view.ready("d show details");
  } },
  { state: "list", label: "e edit", byte: "e", setup: onTask },
  { state: "list", label: "s status", byte: "s", setup: onTask },
  { state: "list", label: "v segment", byte: "v", setup: onTask },
  { state: "list", label: "f filter", byte: "f", setup: onTask },
  { state: "list", label: "p projects", byte: "p", setup: onTask },
  { state: "list", label: "/ search", byte: "/", setup: onTask },
  { state: "list", label: ": commands", byte: ":", setup: onTask },
  { state: "list", label: "N new", byte: "N", setup: onTask },
  { state: "list", label: "c note", byte: "c", setup: onTask },
  { state: "list", label: "m move", byte: "m", setup: onTask },
  { state: "list", label: "r refresh", byte: "r", setup: onTask, unchanged: true },
  { state: "list", label: "? actions", byte: f1, setup: onTask },
  { state: "list", label: "⎋ close", byte: esc, setup: onTask },
  { state: "files after a page", label: "⌫ back", byte: back, async setup(view) {
    await openTasks(view);
    view.send("6");
    await view.ready("[6 Files]");
  } },
  { state: "files", label: "s save copy", byte: "s", async setup(view) {
    await openTasks(view);
    view.send("6");
    await view.ready("blob.bin");
    view.send(enter);
    await view.ready("s save copy");
  } },
  { state: "archived", label: "R restore branch", byte: "R", async setup(view) {
    await openTasks(view);
    view.send("v", "v");
    await view.ready("Harbour");
    await view.ready("R restore branch");
  } },
  { state: "timeline", label: "] older", byte: "]", async setup(view) {
    await view.ready("Question");
    view.send("3");
    await view.ready("] older");
  } },
  { state: "timeline event", label: "→/↵ task", byte: enter, async setup(view) {
    await view.ready("Question");
    view.send("3");
    await view.ready("↵ detail");
    view.send(down, enter);
    await view.ready("→/↵ task");
  } },
  { state: "tab", label: "⇧P close tab", byte: "P", async setup(view) {
    await view.ready("Question");
    view.send("p");
    await view.ready("↵ open");
    view.send(down, enter);
    await view.ready("Away task");
    await view.ready("⇧P close tab");
  } },
  { state: "expanded", label: "←/⌫ back", byte: back, async setup(view) {
    await onTask(view);
    view.send(enter);
    await view.ready("←/⌫ back");
  } },
  { state: "expanded", label: "⇟ page down", byte: pageDown, async setup(view) {
    await onTask(view, "Long");
    view.send(enter);
    await view.ready("⇞ page up");
  } },
  { state: "expanded", label: "⇞ page up", byte: pageUp, async setup(view) {
    await onTask(view, "Long");
    view.send(enter);
    await view.ready("⇞ page up");
    view.send(pageDown, pageDown);
  } },
  { state: "expanded decision", label: "1–9 choose", byte: "o", setup: expandedDecision },
  { state: "expanded decision", label: "w answer", byte: "w", setup: expandedDecision },
  { state: "choice", label: "↑ up", byte: up, async setup(view) {
    await expandedDecision(view);
    view.send("2");
    await view.ready("↑ up");
  } },
  { state: "choice", label: "↓ down", byte: down, async setup(view) {
    await expandedDecision(view);
    view.send("1");
    await view.ready("↑ up");
  } },
  { state: "choice", label: "e edit", byte: "e", async setup(view) {
    await expandedDecision(view);
    view.send("1");
    await view.ready("↑ up");
  } },
  { state: "choice", label: "w answer", byte: "w", async setup(view) {
    await expandedDecision(view);
    view.send("1");
    await view.ready("↑ up");
  } },
  { state: "choice", label: "⌃S review", byte: save, async setup(view) {
    await expandedDecision(view);
    view.send("1");
    await view.ready("↑ up");
  } },
  { state: "choice", label: "⌫ cancel", byte: back, async setup(view) {
    await expandedDecision(view);
    view.send("1");
    await view.ready("↑ up");
  } },
  { state: "choice", label: "⎋ close", byte: esc, async setup(view) {
    await expandedDecision(view);
    view.send("1");
    await view.ready("↑ up");
  } },
  { state: "projects", label: "→/↵ open", byte: enter, async setup(view) {
    await onTask(view);
    view.send("p");
    await view.ready("→/↵ open");
  } },
  { state: "projects", label: "↑ up", byte: up, async setup(view) {
    await onTask(view);
    view.send("p");
    await view.ready("→/↵ open");
    view.send(down);
  } },
  { state: "projects", label: "↓ down", byte: down, async setup(view) {
    await onTask(view);
    view.send("p");
    await view.ready("→/↵ open");
    view.send(down);
  } },
  { state: "projects", label: "←/⌫ back", byte: back, async setup(view) {
    await onTask(view);
    view.send("p");
    await view.ready("→/↵ open");
  } },
  { state: "menu", label: "→/↵ run", byte: enter, async setup(view) {
    await onTask(view);
    view.send("?");
    await view.ready("→/↵ run");
  } },
  { state: "menu", label: "↑ up", byte: up, async setup(view) {
    await onTask(view);
    view.send("?", down);
    await view.ready("→/↵ run");
  } },
  { state: "menu", label: "↓ down", byte: down, async setup(view) {
    await onTask(view);
    view.send("?");
    await view.ready("→/↵ run");
  } },
  { state: "menu", label: "← back", byte: f1, async setup(view) {
    await onTask(view);
    view.send("?");
    await view.ready("→/↵ run");
  } },
  { state: "menu", label: "⎋ close", byte: esc, async setup(view) {
    await onTask(view);
    view.send("?");
    await view.ready("→/↵ run");
  } },
  { state: "palette", label: "↵ run", byte: enter, async setup(view) {
    await openTasks(view);
    view.send(":");
    await view.ready("↵ run");
  } },
  { state: "palette", label: "↑ up", byte: up, async setup(view) {
    await openTasks(view);
    view.send(":", down);
    await view.ready("↵ run");
  } },
  { state: "palette", label: "↓ down", byte: down, async setup(view) {
    await openTasks(view);
    view.send(":");
    await view.ready("↵ run");
  } },
  { state: "palette", label: "F2 back", byte: f2, async setup(view) {
    await openTasks(view);
    view.send(":");
    await view.ready("↵ run");
  } },
  { state: "palette", label: "⎋ close", byte: esc, async setup(view) {
    await openTasks(view);
    view.send(":");
    await view.ready("↵ run");
  } },
  { state: "search", label: "↵ search", byte: enter, async setup(view) {
    await openTasks(view);
    view.send("/", ..."Plain");
    await view.ready("↵ search");
  } },
  { state: "search", label: "F2 back", byte: f2, async setup(view) {
    await openTasks(view);
    view.send("/", ..."Plain");
    await view.ready("↵ search");
  } },
  { state: "search", label: "⎋ close", byte: esc, async setup(view) {
    await openTasks(view);
    view.send("/", ..."Plain");
    await view.ready("↵ search");
  } },
  { state: "filters", label: "⌃S apply", byte: save, setup: searchFilters },
  { state: "filters", label: "⌃R reset", byte: ctrlR, async setup(view) {
    await searchFilters(view);
    view.send(tab, right);
  } },
  { state: "filters", label: "⇥ field", byte: tab, setup: searchFilters },
  { state: "filters", label: "F2 back", byte: f2, setup: searchFilters },
  { state: "filters", label: "⎋ close", byte: esc, setup: searchFilters },
  { state: "form", label: "⌃S review", byte: save, setup: editForm },
  { state: "form", label: "⇥ field", byte: tab, setup: editForm },
  { state: "form", label: "F2 back", byte: f2, setup: editForm },
  { state: "form", label: "⎋ close", byte: esc, setup: editForm },
  { state: "stale form", label: "⌃R adopt latest", byte: ctrlR, disturbed: true, async setup(view) {
    await onTask(view, "Buoy");
    view.send("e", tab, ..." red");
    await view.ready("⌃S review");
  } },
  { state: "staged", label: "←/⌫ back", byte: back, setup: stagedNote },
  { state: "staged", label: "⎋ close", byte: esc, setup: stagedNote },
  { state: "uncertain", label: "! retry", byte: "!", lossy: true, setup: lost },
  { state: "uncertain staged", label: "d abandon", byte: "d", lossy: true, async setup(view) {
    await lost(view);
    view.send("!");
    await view.ready("⌃S retry");
  } },
  { state: "uncertain staged", label: "⌫ cancel", byte: back, lossy: true, async setup(view) {
    await lost(view);
    view.send("!");
    await view.ready("⌃S retry");
  } },
  { state: "abandoning", label: "⌫ cancel", byte: back, lossy: true, async setup(view) {
    await lost(view);
    view.send("!", "d");
    await view.ready("⌃S abandon");
  } },
];

test("Tasks and Timeline filter reset hints reset only the draft", async t => {
  const fx = await fixture(t);
  await add(fx.client, fx.project, "Harbour", { status: "in-progress" });
  const view = ui(t, fx);
  await view.ready("Harbour");
  for (const key of ["4", "3"]) {
    view.send(key);
    await view.ready("f filter");
    view.send("f");
    const original = view.pane.render(WIDE);
    view.send(right);
    assert.notDeepEqual(view.pane.render(WIDE), original);
    click(view.pane, "⌃R reset", COLUMN_FIRST);
    assert.deepEqual(view.pane.render(WIDE), original);
    view.send(f2);
  }
});

async function searchFilters(view) {
  await openTasks(view);
  view.send("/", ..."Plain", enter);
  await view.ready("Search · Plain");
  view.send("f");
  await view.ready("⌃S apply");
}

async function editForm(view) {
  await onTask(view);
  view.send("e");
  await view.ready("⌃S review");
}

test("every footer hint acts as the key it names", async t => {
  const { fx, stale } = await world(t);
  for (const entry of CASES) {
    const column = entry.column ?? COLUMN_FIRST;
    await t.test(entry.state + ": " + entry.label + (entry.column === undefined ? "" : " at column " + column), async st => {
      async function arrange() {
        const lossy = entry.lossy ? lossyAnswers(fx) : undefined;
        const view = ui(st, fx, { done() { view.closed++; }, ...(lossy && { client: lossy.client }) });
        view.closed = 0;
        await entry.setup(view);
        return view;
      }
      const clicked = await arrange();
      const pressed = await arrange();
      if (entry.disturbed) {
        const { task } = await readTask(fx.client, fx.project, stale.id);
        await fx.client.tasks.taskUpdateJson(input(TaskService.methods.taskupdate.In, {
          project: fx.project, task: stale.id, author: owner, ifRevision: task.revision, title: "Port buoy " + task.revision,
        }));
        for (const view of [clicked, pressed]) {
          view.pane.refresh();
          await view.ready("Changed elsewhere");
        }
      }
      await settle(clicked, entry.state + " before " + entry.label);
      await settle(pressed, entry.state + " before " + entry.label);
      const observe = view => ({ screen: view.pane.render(WIDE).join("\n"), closed: view.closed });
      const before = observe(pressed);
      click(clicked.pane, entry.label, column);
      pressed.send(entry.byte);
      await settle(clicked, entry.state + " after " + entry.label);
      await settle(pressed, entry.state + " after " + entry.label);
      const after = observe(pressed);
      if (!entry.unchanged) assert.notDeepEqual(after, before, "the key " + JSON.stringify(entry.byte) + " changed nothing\n" + before.screen);
      assert.deepEqual(observe(clicked), after);
    });
  }
});

test("a footer hint that writes writes once and leaves its record", async t => {
  const fx = await fixture(t);
  const question = await add(fx.client, fx.project, "Which way?", { type: "decision" });
  const answered = async () => (await readTask(fx.client, fx.project, question.id)).task;
  await t.test("⌃S confirm saves the staged answer", async st => {
    const view = ui(st, fx);
    await view.ready("w answer");
    view.send("w", ..."West", save);
    await view.ready("⌃S confirm");
    click(view.pane, "⌃S confirm", COLUMN_FIRST);
    await view.ready("Saved " + question.id);
    const task = await answered();
    assert.equal(task.answer, "West");
    assert.equal(task.resolution, "answered");
  });
  const second = await add(fx.client, fx.project, "Which road?", { type: "decision" });
  const open = async () => (await readTask(fx.client, fx.project, second.id)).task;
  async function lostAnswer(st) {
    const lossy = lossyAnswers(fx);
    const view = ui(st, fx, { client: lossy.client });
    await view.ready("Which road?");
    view.send("w", ..."East", save, save);
    await view.ready("Delivery uncertain");
    return { view, lossy };
  }
  await t.test("⌃S retry sends the lost request again", async st => {
    const { view, lossy } = await lostAnswer(st);
    view.send("!");
    await view.ready("⌃S retry");
    click(view.pane, "⌃S retry", COLUMN_FIRST);
    await view.ready("Saved " + second.id);
    assert.equal(lossy.attempts.length, 2);
    assert.equal((await open()).answer, "East");
  });
  const third = await add(fx.client, fx.project, "Which door?", { type: "decision" });
  await t.test("⌃S abandon sends nothing and drops the uncertain request", async st => {
    const lossy = lossyAnswers(fx);
    const view = ui(st, fx, { client: lossy.client });
    await view.ready("Which door?");
    view.send("w", ..."Red", save, save);
    await view.ready("Delivery uncertain");
    view.send("!", "d");
    await view.ready("⌃S abandon");
    click(view.pane, "⌃S abandon", COLUMN_FIRST);
    await view.ready("Retry abandoned");
    assert.equal(view.session.uncertain, undefined);
    assert.equal(lossy.attempts.length, 1);
    assert.equal((await readTask(fx.client, fx.project, third.id)).task.resolution, "open");
  });
});
