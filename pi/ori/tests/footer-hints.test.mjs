import assert from "node:assert/strict";
import test from "node:test";
import { join } from "node:path";
import { visibleWidth } from "@earendil-works/pi-tui";
import { Daemon, TaskService, input } from "ori-api";
import { readTask } from "../dist/ui/ledger.js";
import { fixture } from "../../tests/fixture.mjs";
import { add, addFile, counted, trackedUI, back, clickCell, ctrlR, down, enter, esc, f2, isSelected, owner, pageDown, registerProject, right, save, tab, ui } from "./ui-support.mjs";

const WIDE = 320;
const FOOTER_START = -3;
const FOOTER_END = -1;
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
  clickCell(pane, point, () => pane.render(WIDE));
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
  await addFile(client, project, "blob.bin", undefined, "bytes");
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
  await view.ready("w write answer");
  view.send("w", ..."West", save, save);
  await view.ready("Delivery uncertain");
}

async function stagedNote(view) {
  await onTask(view);
  view.send("c", "x", save);
  await view.ready("Ctrl+S confirm");
}

async function chooseOption(view) {
  await expandedDecision(view);
  view.send("1");
  await view.ready("↑↓ move");
}

async function projects(view) {
  await onTask(view);
  view.send("p");
  await view.ready("→/Enter open");
}

async function actions(view) {
  await onTask(view);
  view.send("a");
  await view.ready("→/Enter choose");
}

async function palette(view) {
  await openTasks(view);
  view.send(":");
  await view.ready("Enter run");
}

async function searchQuery(view) {
  await openTasks(view);
  view.send("/", ..."Plain");
  await view.ready("Enter search");
}

// The bytes come from ui-support, an independent table: a footer hint must act as the key it names.
const CASES = [
  { state: "list", label: "→/Enter open", byte: enter, setup: onTask },
  { state: "list", label: "d hide details", byte: "d", setup: onTask },
  { state: "list (hidden)", label: "d show details", byte: "d", async setup(view) {
    await onTask(view);
    view.send("d");
    await view.ready("d show details");
  } },
  { state: "list", label: "e edit", byte: "e", setup: onTask },
  { state: "list", label: "s status", byte: "s", setup: onTask },
  { state: "list", label: "f filter", byte: "f", setup: onTask },
  { state: "list", label: "p projects", byte: "p", setup: onTask },
  { state: "list", label: "/ search", byte: "/", setup: onTask },
  { state: "list", label: ": commands", byte: ":", setup: onTask },
  { state: "list", label: "N new task", byte: "N", setup: onTask },
  { state: "list", label: "c add note", byte: "c", setup: onTask },
  { state: "list", label: "r refresh", byte: "r", setup: onTask, unchanged: true },
  { state: "list", label: "a actions", byte: "a", setup: onTask },
  { state: "list", label: "Esc close", byte: esc, setup: onTask },
  { state: "files after a page", label: "Bksp back", byte: back, async setup(view) {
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
  { state: "archived", label: "R restore", byte: "R", async setup(view) {
    await openTasks(view);
    view.send("v", "v");
    await view.ready("Harbour");
    await view.ready("R restore");
  } },
  { state: "timeline", label: "] load more", byte: "]", async setup(view) {
    await view.ready("Question");
    view.send("3");
    await view.ready("] load more");
  } },
  { state: "timeline event", label: "→/Enter open", byte: enter, async setup(view) {
    await view.ready("Question");
    view.send("3");
    await view.ready("Enter open");
    view.send(down, enter);
    await view.ready("→/Enter open");
  } },
  { state: "tab", label: "W close tab", byte: "W", async setup(view) {
    await view.ready("Question");
    view.send("p");
    await view.ready("Enter open");
    view.send(down, enter);
    await view.ready("Away task");
    await view.ready("W close tab");
  } },
  { state: "expanded", label: "←/Bksp back", byte: back, async setup(view) {
    await onTask(view);
    view.send(enter);
    await view.ready("←/Bksp back");
  } },
  { state: "expanded", label: "PgUp/PgDn scroll", byte: pageDown, async setup(view) {
    await onTask(view, "Long");
    view.send(enter);
    await view.ready("PgUp/PgDn scroll");
  } },
  { state: "expanded decision", label: "1–9 choose", byte: "1", setup: expandedDecision },
  { state: "expanded decision", label: "w write answer", byte: "w", setup: expandedDecision },
  { state: "choice", label: "↑↓ move", byte: down, setup: chooseOption },
  { state: "choice", label: "e edit option", byte: "e", setup: chooseOption },
  { state: "choice", label: "w write answer", byte: "w", setup: chooseOption },
  { state: "choice", label: "Ctrl+S review", byte: save, setup: chooseOption },
  { state: "choice", label: "Bksp cancel", byte: back, setup: chooseOption },
  { state: "choice", label: "Esc close", byte: esc, setup: chooseOption },
  { state: "projects", label: "→/Enter open", byte: enter, setup: projects },
  { state: "projects", label: "↑↓ move", byte: down, async setup(view) {
    await projects(view);
    view.send(down);
  } },
  { state: "projects", label: "←/Bksp back", byte: back, setup: projects },
  { state: "menu", label: "→/Enter choose", byte: enter, setup: actions },
  { state: "menu", label: "↑↓ move", byte: down, setup: actions },
  { state: "menu", label: "←/Bksp back", byte: back, setup: actions },
  { state: "menu", label: "Esc close", byte: esc, setup: actions },
  { state: "palette", label: "Enter run", byte: enter, setup: palette },
  { state: "palette", label: "↑↓ move", byte: down, setup: palette },
  { state: "palette", label: "F2 back", byte: f2, setup: palette },
  { state: "palette", label: "Esc close", byte: esc, setup: palette },
  { state: "search", label: "Enter search", byte: enter, setup: searchQuery },
  { state: "search", label: "F2 back", byte: f2, setup: searchQuery },
  { state: "search", label: "Esc close", byte: esc, setup: searchQuery },
  { state: "filters", label: "Ctrl+S apply", byte: save, setup: searchFilters },
  { state: "filters", label: "Ctrl+R reset", byte: ctrlR, async setup(view) {
    await searchFilters(view);
    view.send(tab, right);
  } },
  { state: "filters", label: "Tab next field", byte: tab, setup: searchFilters },
  { state: "filters", label: "F2 back", byte: f2, setup: searchFilters },
  { state: "filters", label: "Esc close", byte: esc, setup: searchFilters },
  { state: "form", label: "Ctrl+S review", byte: save, setup: editForm },
  { state: "form", label: "Tab next field", byte: tab, setup: editForm },
  { state: "form", label: "F2 back", byte: f2, setup: editForm },
  { state: "form", label: "Esc close", byte: esc, setup: editForm },
  { state: "stale form", label: "Ctrl+R adopt latest", byte: ctrlR, disturbed: true, async setup(view) {
    await onTask(view, "Buoy");
    view.send("e", tab, ..." red");
    await view.ready("Ctrl+S review");
  } },
  { state: "staged", label: "←/Bksp back", byte: back, setup: stagedNote },
  { state: "staged", label: "Esc close", byte: esc, setup: stagedNote },
  { state: "uncertain", label: "! review", byte: "!", lossy: true, setup: lost },
  { state: "uncertain staged", label: "d abandon", byte: "d", lossy: true, async setup(view) {
    await lost(view);
    view.send("!");
    await view.ready("Ctrl+S retry");
  } },
  { state: "uncertain staged", label: "←/Bksp cancel", byte: back, lossy: true, async setup(view) {
    await lost(view);
    view.send("!");
    await view.ready("Ctrl+S retry");
  } },
  { state: "abandoning", label: "←/Bksp cancel", byte: back, lossy: true, async setup(view) {
    await lost(view);
    view.send("!", "d");
    await view.ready("Ctrl+S abandon");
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
    click(view.pane, "Ctrl+R reset", COLUMN_FIRST);
    assert.deepEqual(view.pane.render(WIDE), original);
    view.send(f2);
    view.send("f", right, save);
    await view.ready("X clear");
    view.send("f");
    const applied = view.pane.render(WIDE);
    view.send(right);
    click(view.pane, "Ctrl+R reset", COLUMN_FIRST);
    view.send(f2);
    await view.ready("X clear");
    view.send("f");
    assert.deepEqual(view.pane.render(WIDE), applied);
    view.send(f2);
  }
});

async function searchFilters(view) {
  await openTasks(view);
  view.send("/", ..."Plain", enter);
  await view.ready("Search · Plain");
  view.send("f");
  await view.ready("Ctrl+S apply");
}

async function editForm(view) {
  await onTask(view);
  view.send("e");
  await view.ready("Ctrl+S review");
}

test("every footer hint acts as the key it names", async t => {
  const { fx, stale } = await world(t);
  for (const entry of CASES) {
    const column = entry.column ?? COLUMN_FIRST;
    await t.test(entry.state + ": " + entry.label + (entry.column === undefined ? "" : " at column " + column), async st => {
      async function arrange() {
        const lossy = entry.lossy ? lossyAnswers(fx) : undefined;
        const view = trackedUI(st, fx, { done() { view.closed++; }, ...(lossy && { client: lossy.client }) });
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
      await clicked.idle();
      await pressed.idle();
      const observe = view => ({ screen: view.pane.render(WIDE).join("\n"), closed: view.closed });
      const before = observe(pressed);
      clicked.reads.length = pressed.reads.length = 0;
      click(clicked.pane, entry.label, column);
      pressed.send(entry.byte);
      await clicked.idle();
      await pressed.idle();
      const after = observe(pressed);
      if (entry.unchanged) {
        for (const view of [clicked, pressed]) assert(view.reads.includes("taskListJson"), view.reads.join());
      } else assert.notDeepEqual(after, before, "the key " + JSON.stringify(entry.byte) + " changed nothing\n" + before.screen);
      assert.deepEqual(observe(clicked), after);
    });
  }
});

test("a footer hint that writes writes once and leaves its record", async t => {
  await t.test("Ctrl+S confirm saves the staged answer", async st => {
    const fx = await fixture(st);
    const question = await add(fx.client, fx.project, "Which way?", { type: "decision" });
    const answers = counted(fx, "/taskAnswer");
    const view = ui(st, fx, answers);
    await view.ready("w write answer");
    view.send("w", ..."West", save);
    await view.ready("Ctrl+S confirm");
    click(view.pane, "Ctrl+S confirm", COLUMN_FIRST);
    await view.ready("Saved " + question.id);
    assert.equal(answers.bodies.length, 1);
    assert.equal(answers.bodies[0].task, question.id);
    const { task } = await readTask(fx.client, fx.project, question.id);
    assert.equal(task.answer, "West");
    assert.equal(task.resolution, "answered");
  });
  await t.test("Ctrl+S retry sends the lost request again", async st => {
    const fx = await fixture(st);
    const second = await add(fx.client, fx.project, "Which road?", { type: "decision" });
    const lossy = lossyAnswers(fx);
    const view = ui(st, fx, { client: lossy.client });
    await view.ready("Which road?");
    view.send("w", ..."East", save, save);
    await view.ready("Delivery uncertain");
    assert.equal(lossy.attempts.length, 1);
    assert.equal(lossy.attempts[0].task, second.id);
    assert(lossy.attempts[0].requestKey);
    view.send("!");
    await view.ready("Ctrl+S retry");
    click(view.pane, "Ctrl+S retry", COLUMN_FIRST);
    await view.ready("Saved " + second.id);
    assert.equal(lossy.attempts.length, 2);
    assert.deepEqual(lossy.attempts[1], lossy.attempts[0]);
    assert.equal((await readTask(fx.client, fx.project, second.id)).task.answer, "East");
  });
  await t.test("Ctrl+S abandon sends nothing and drops the uncertain request", async st => {
    const fx = await fixture(st);
    const third = await add(fx.client, fx.project, "Which door?", { type: "decision" });
    const lossy = lossyAnswers(fx);
    const view = ui(st, fx, { client: lossy.client });
    await view.ready("Which door?");
    view.send("w", ..."Red", save, save);
    await view.ready("Delivery uncertain");
    assert.equal(lossy.attempts.length, 1);
    assert.equal(lossy.attempts[0].task, third.id);
    view.send("!", "d");
    await view.ready("Ctrl+S abandon");
    click(view.pane, "Ctrl+S abandon", COLUMN_FIRST);
    await view.ready("Retry abandoned");
    assert.equal(view.session.uncertain, undefined);
    assert.equal(lossy.attempts.length, 1);
    assert.equal((await readTask(fx.client, fx.project, third.id)).task.resolution, "open");
  });
});
