import assert from "node:assert/strict";
import { execFileSync } from "node:child_process";
import { mkdir, writeFile } from "node:fs/promises";
import { join } from "node:path";
import test from "node:test";
import { readTask } from "../dist/ui/ledger.js";
import { fileURLToPath } from "node:url";
import { fixture, until } from "../../tests/fixture.mjs";
import { MENU_ENTRIES_LIMIT, add, startFlow, unwrapped } from "./ui-support.mjs";

const LEFT_BUTTON = 0;
const MOTION = 32;
const COMMAND_LIMIT = { timeout: 10000, killSignal: "SIGKILL" };

const cli = fileURLToPath(new URL("./cli.js", import.meta.resolve("@earendil-works/pi-coding-agent")));
const extension = process.env.ORI_PI_EXTENSION ?? fileURLToPath(new URL("../dist/index.js", import.meta.url));

// Runs the Ori CLI against the fixture's daemon.
function ori(fx, ...args) {
  return execFileSync(process.env.ORI_BIN, ["--port", fx.port, ...args], {
    ...COMMAND_LIMIT,
    encoding: "utf8", env: { HOME: fx.dir, ORI_HOME: join(fx.dir, "home") },
  });
}

async function terminal(fx, mode, mcp, scenario, expected) {
  const agent = join(fx.dir, "agent");
  await mkdir(agent);
  if (mcp) await writeFile(join(agent, "mcp.json"), JSON.stringify({ mcpServers: {
    ori: { type: "http", url: fx.origin + "/mcp", exposure: "deferred" },
  } }));
  // Pi snapshots the inline editor before ui_prompt_start. Seed while maximized, before restoring inline.
  const prompt = join(fx.dir, "prompt.mjs");
  await writeFile(prompt, `export default function(pi) {
    pi.on("session_start", (_event, ctx) => ctx.ui.setStatus("test", "Ready for commands"));
    let opened = 0;
    pi.on("ui_prompt_start", (event, ctx) => {
      if (event.kind === "custom" && ++opened % 3 === 0) ctx.ui.setEditorText("Retained prompt");
    });
  }`);
  const socket = join(fx.dir, "tmux.sock");
  const captures = process.env.ORI_TEST_CAPTURES;
  if (captures) await mkdir(captures, { recursive: true });
  const tm = (...args) => execFileSync(process.env.TUI_TMUX ?? "tmux", ["-S", socket, ...args], {
    ...COMMAND_LIMIT,
    encoding: "utf8", env: { PATH: process.env.PATH, HOME: fx.dir, PI_CODING_AGENT_DIR: agent, ORI_PORT: fx.port, LANG: "en_US.UTF-8" },
  });
  let failure;
  try {
    tm("new-session", "-d", "-s", "test", "-x", "110", "-y", "36", "-c", fx.project, "sleep", "86400");
    for (const [key, value] of [["status", "off"], ["default-terminal", "tmux-256color"], ["remain-on-exit", "on"],
      ["extended-keys", "on"], ["extended-keys-format", "csi-u"]]) tm("set-option", "-g", key, value);
    tm("resize-window", "-x", "110", "-y", "36");
    tm("respawn-pane", "-k", "-c", fx.project, process.execPath, cli, "--offline", "--no-session", "--no-approve",
      "--no-context-files", "--no-skills", "--tui-mode", mode, ...mcp ? [] : ["--no-mcp"], "-e", extension, "-e", prompt);
    const screen = () => tm("capture-pane", "-p", "-N");
    const wait = async (predicate, label) => {
      try {
        await until(() => {
          assert.equal(tm("display-message", "-p", "#{pane_dead}").trim(), "0", "Pi exited");
          return predicate(screen());
        }, label);
      } catch (error) {
        assert.fail(error.message + "\n" + screen());
      }
    };
    const see = text => wait(s => s.includes(text), text);
    async function capture(name) {
      if (!captures) return;
      await writeFile(join(captures, mode + "-" + name + ".txt"), screen());
      await writeFile(join(captures, mode + "-" + name + ".ansi"), tm("capture-pane", "-p", "-e"));
    }
    const key = name => tm("send-keys", name);
    const type = text => tm("send-keys", "-l", "--", text);
    async function open() {
      await start("w write answer");
      await see("Which crossing?");
      await see("F4 Maximize");
      key("F4");
      await see("F4 Restore");
      await see("Which crossing?");
      key("F4");
      await see("F4 Maximize");
    }
    async function dismiss(from) {
      key("Escape");
      await wait(s => !s.includes("Which crossing?"), "Esc dismisses " + from);
      if (from !== "inline") await see("Retained prompt");
      type(" after " + from);
      await see((from === "inline" ? "" : "Retained prompt") + " after " + from);
      key("C-u");
      await wait(s => !s.includes("after " + from), "Prompt was cleared");
    }
    async function choose(label) {
      key("F1");
      await see("Actions  ·  1/");
      for (let i = 0; i < MENU_ENTRIES_LIMIT && !screen().split("\n").some(line => line.includes("▌") && line.includes(label)); i++) {
        key("Down");
        await see("Actions  ·  " + (i + 2) + "/");
      }
      assert(screen().split("\n").some(line => line.includes("▌") && line.includes(label)), label + "\n" + screen());
      key("Enter");
    }
    async function start(text) {
      type("/ori");
      await wait(s => s.split("\n").some(line => line.trim() === "/ori"), "Typed /ori in the editor");
      key("Enter");
      await see(text);
    }
    async function quit(shown) {
      key("Escape");
      await wait(s => !s.includes(shown), "Esc dismisses the workbench");
      await shutdown();
    }
    async function shutdown() {
      key("C-d");
      await until(() => tm("display-message", "-p", "#{pane_dead}").trim() === "1", "Pi shutdown");
      assert.equal(tm("display-message", "-p", "#{pane_dead_status}").trim(), "0");
    }
    if (scenario === "crossing") await see("🧙 1 💬 1 /ori");
    await see("Ready for commands");
    await capture("status");
    if (scenario === "archive") {
      await start("Harbour");
      type("4");
      await see("[4 Tasks]");
      await see("e edit");
      await choose("Archive branch");
      await see("Archive branch");
      key("Right");
      await see("←  Cancelled  →");
      key("C-s");
      await see("Ctrl+S confirm");
      key("C-s");
      await see("Saved ");
      await capture("archived");
      type("v");
      type("v");
      await see("[Archived]");
      await see("Archived as Cancelled");
      await capture("archived-list");
      await choose("Restore branch");
      key("C-s");
      await see("Ctrl+S confirm");
      key("C-s");
      await see("Saved ");
      await capture("restored");
      await quit("Harbour");
      return;
    }
    if (scenario === "tags") {
      const shows = (...names) => wait(s => ["harbour", "lantern", "buoy", "anchor"]
        .every(name => s.includes("Quay " + name) === names.includes(name)), "only " + names.join(", "));
      const tags = () => JSON.parse(ori(fx, "task", "show", "--project", fx.project, "ORI-T-1", "--json")).tags;
      const tab = async (count, label) => {
        for (let i = 0; i < count; i++) key("Tab");
        await see(label);
      };
      await start("Needs you");
      type("4");
      await see("[4 Tasks]");
      await shows("harbour", "lantern", "buoy", "anchor");
      type("G");
      await wait(s => /tags\s+#api #auth/.test(s), "reader tags");
      await see("e edit");
      await capture("tags-reader");

      type("e");
      await see("Edit task  ·  1/");
      await tab(4, "  Tags");
      await see("api, auth");
      for (let i = 0; i < "auth".length; i++) key("BSpace");
      type("ux");
      await see("api, ux");
      key("C-s");
      await see("Tags: #api #ux");
      await see("Ctrl+S confirm");
      key("C-s");
      await see("Saved ORI-T-1");
      await wait(s => /tags\s+#api #ux/.test(s), "edited reader tags");
      assert.deepEqual(tags(), ["api", "ux"]);
      await capture("tags-edited");

      await see("f filter");
      type("f");
      await see("Filters  ·  1/");
      await tab(3, "Tags · comma-separated (AND)");
      type("api, ux");
      await wait(s => /▌ Tags.*ux/.test(s), "typed tags");
      key("C-s");
      await see("tags:api,ux");
      await shows("harbour");
      const listed = ori(fx, "task", "list", "--project", fx.project, "--tag", "api", "--tag", "ux", "--json");
      assert.deepEqual(JSON.parse(listed).items.map(item => item.id), ["ORI-T-1"]);
      await capture("tags-filtered");
      await choose("Clear filters");
      await shows("harbour", "lantern", "buoy", "anchor");
      await wait(s => !s.includes("tags:"), "filter label cleared");

      type("/");
      type("Quay");
      key("Enter");
      await see("Search · Quay");
      await shows("harbour", "lantern", "buoy", "anchor");
      await see("f filter");
      type("f");
      await see("Filters  ·  1/");
      await tab(5, "Tags · comma-separated (AND)");
      type("api");
      await see("api");
      key("C-s");
      await see("tag:api");
      await shows("harbour", "lantern");
      await capture("tags-search");
      await quit("Quay");
      return;
    }
    const cell = text => {
      const lines = screen().split("\n");
      const y = lines.findIndex(line => line.includes(text));
      assert(y >= 0, text + "\n" + lines.join("\n"));
      return { x: lines[y].indexOf(text), y };
    };
    const at = (text, dx, dy) => ({ x: cell(text).x + dx, y: cell(text).y + dy });
    // One SGR mouse packet; its coordinates count from 1.
    const packet = (button, { x, y }, end) => tm("send-keys", "-H",
      ...Buffer.from("\x1b[<" + button + ";" + (x + 1) + ";" + (y + 1) + end).toString("hex").match(/../g));
    const press = point => packet(LEFT_BUTTON, point, "M");
    const drag = point => packet(LEFT_BUTTON + MOTION, point, "M");
    const release = point => packet(LEFT_BUTTON, point, "m");
    const settled = () => wait(s => !s.includes("Loading…"), "reads finished");
    const click = async place => {
      await settled();
      const point = place();
      press(point);
      release(point);
    };
    if (scenario === "pointer") {
      // The digit of a view tab, which stays when the bar drops the tab names.
      const tab = (digit, dx, dy) => {
        const bar = at("Ori   ", 0, 1).y;
        return { x: screen().split("\n")[bar].search(new RegExp("(?<=[ \\[])" + digit + " ")) + dx, y: bar + dy };
      };
      await start("Needs you");
      for (const presentation of ["inline", "maximized"]) {
        await see("Quay wall");
        await click(() => at("All Projects", 0, -1));
        await see("[All Projects]");
        await see("Quay wall");
        await click(() => at("Tab project", -1, 0));
        await see("[project");
        await click(() => tab(2, -1, 0));
        await see("[2 Decisions");
        await click(() => tab(4, 0, 1));
        await see("[4 Tasks]");
        await see("Quay wall");
        await settled();
        const held = tab(3, 0, 0);
        press(held);
        const emphasis = () => tm("capture-pane", "-p", "-e").split("\n")
          .find(line => line.includes("Quay wall") && line.includes("Blocked"))?.match(/\x1b\[([12])m(?:\x1b\[[\d;]*m)*■/)?.[1];
        const first = emphasis();
        assert(first, screen());
        await wait(() => emphasis() === (first === "1" ? "2" : "1"), "Blocked glyph changed while pressed");
        release(held);
        await see("[3 Timeline]");
        await settled();
        await see("1/25+");
        type("]");
        await see("1/50+");
        type("G");
        await see("▌ Load more");
        await click(() => at("Load more", 1, 0));
        await see("51/52");
        type("r");
        await see("1/25+");
        await settled();
        press(tab(2, 0, 0));
        drag(tab(2, -1, 0));
        release(tab(2, -1, 0));
        await see("[2 Decisions");
        await see("a actions");
        await click(() => at("a actions", 0, 0));
        await see("Actions  ·  1/");
        key("BSpace");
        await wait(s => !s.includes("Actions  ·  1/"), "actions menu closed");
        await capture("pointer-" + presentation);
        type("1");
        await see("[1 Needs you");
        if (presentation === "inline") await click(() => at("[F4 Maximize]", 0, -1));
      }
      await see("[F4 Restore]");
      await quit("Quay wall");
      return;
    }
    if (scenario === "details") {
      const shows = text => screen().includes(text);
      await start("Quay wall");
      type("4");
      await see("[4 Tasks]");
      await see("Survey the footing");
      for (const dx of [0, -1]) {
        await click(() => at("▾", dx, 0));
        await wait(s => s.includes("▸") && !s.includes("Survey the footing"), "the branch is folded");
        if (dx === 0) await capture("folded");
        await click(() => at("▸", dx, 0));
        await wait(s => s.includes("▾") && s.includes("Survey the footing"), "the branch is unfolded");
      }
      await click(() => at("Survey the footing", 0, 0));
      await see("path        Quay wall");
      await click(() => at("path        Quay wall", "path        ".length, 0));
      await see("Bksp back");
      await wait(s => /Subtask +ORI-T-\d+ +Planned +Survey the footing/.test(s), "the parent is open");
      type("2");
      await see("[2 Decisions");
      await see("[2]         West");
      assert(!shows("1–9 choose"), screen());
      await click(() => at("[2]         West", "[2]         ".length, 0));
      await see("1–9 choose");
      assert(!shows("▸ 2  West") && !shows("Ctrl+S review"), screen());
      await capture("option-opened");
      await quit("Which crossing?");
      return;
    }
    if (scenario === "attention") {
      // The task IDs of the list, under the section heading each stands below.
      const listed = () => {
        const sections = {};
        let section = "";
        for (const line of screen().split("\n")) {
          const cells = line.split("│")[1] ?? "";
          section = cells.match(/── (\D+?)(?: \(\d+\))? ──/)?.[1] ?? section;
          const id = cells.match(/\b(?:ORI|HRB)-[A-Z]+-\d+\b/)?.[0];
          if (id) (sections[section] ??= []).push(id);
        }
        return sections;
      };
      await start("Nothing needs you right now");
      key("BTab");
      await see("[All Projects]");
      await see("── IN PROGRESS ──");
      assert.deepEqual(listed(), expected.sections);
      await see("[1 Needs you (3)]");
      await capture("attention");
      for (const [words, ids] of expected.queries) {
        type(":");
        await see("Register project");
        type(words);
        await wait(() => JSON.stringify(Object.values(listed()).flat().sort()) === JSON.stringify([...ids].sort()), words);
        await capture("palette-" + words.replace(" ", "-"));
        key("F2");
        await see("── IN PROGRESS ──");
      }
      await quit("[All Projects]");
      return;
    }
    if (scenario === "removal") {
      const header = () => screen().split("\n").find(line => line.includes("Ori   "));
      await start("Needs you");
      type("4");
      await see("[4 Tasks]");
      await see("Removed work");
      assert(header().includes("[project]"), screen());
      ori(fx, "project", "remove", fx.project);
      await wait(s => s.includes("[All Projects]") && s.includes("Kept work") && !s.includes("Removed work"), "removed project left");
      assert(!/\bproject\b/.test(header().replace(/All Projects|Tab project/g, "")), screen());
      ori(fx, "task", "add", "--owner", "--project", join(fx.dir, "second"), "--type", "task", "--title", "Later work", "--status", "in-progress");
      await see("Later work");
      assert(!/unregistered|Register it with|could not/i.test(screen()), screen());
      await capture("project-removed");
      await quit("Later work");
      return;
    }
    key("M-C-o");
    await see("w write answer");
    await see("Which crossing?");
    await capture("initial");
    await dismiss("inline");
    await open();
    type("2");
    await see("[2 Decisions (1)]");
    await see("Which crossing?");
    key("Enter");
    await see("Bksp back");
    await see("PgUp/PgDn scroll");
    await dismiss("decision detail");
    await open();
    type("4");
    await see("[4 Tasks]");
    await see("Inspect the harbour");
    tm("resize-window", "-x", "60", "-y", "22");
    await wait(s => tm("display-message", "-p", "#{pane_width}x#{pane_height}").trim() === "60x22" &&
      s.split("\n").some(line => /╭─{45,58}╮/.test(line)), "narrow frame");
    await see("[4 Tasks]");
    await see("a actions");
    await see("Esc close");
    await capture("narrow");
    key("F1");
    await see("Actions  ·  1/");
    await see("Open detail");
    key("Down");
    await see("Actions  ·  2/");
    key("Up");
    await see("Actions  ·  1/");
    key("Enter");
    await see("PgUp/PgDn scroll");
    key("BSpace");
    await see("Enter open");
    await see("[4 Tasks]");
    type("2");
    await see("[2 Decisions (1)]");
    await see("w write answer");
    key("Tab");
    await see("[All Projects]");
    await see("[Open");
    key("Tab");
    await see("[project");
    type("v");
    type("v");
    await see("[All 1]");
    key("Enter");
    await see("1–9 choose");
    type("2");
    await see("▸ 2  West");
    key("C-s");
    await see("Ctrl+S confirm");
    tm("resize-window", "-x", "32", "-y", "10");
    await see("enlarge terminal");
    type("2");
    key("C-s");
    await capture("too-small");
    tm("resize-window", "-x", "60", "-y", "22");
    await see("Ctrl+S confirm");
    assert.equal((await readTask(fx.client, fx.project, expected.id)).task.resolution, "open");
    key("BSpace");
    await see("Bksp cancel");
    key("BSpace");
    await see("1–9 choose");
    key("BSpace");
    await see("[All 1]");
    await see("Enter open");
    key("Enter");
    await see("1–9 choose");
    type("2");
    await see("▸ 2  West");
    await wait(s => unwrapped(s).includes(fx.project), fx.project);
    assert.equal(unwrapped(screen()).split(fx.project).length - 1, 1);
    await capture("choice");
    tm("resize-window", "-x", "110", "-y", "36");
    await see("[2 Decisions (1)]");
    await see("▸ 2  West");
    await wait(s => unwrapped(s).includes(fx.project), fx.project);
    key("Enter");
    await see("Ctrl+S review");
    key("BSpace");
    await see("1–9 choose");
    type("w");
    await see("Written answer");
    type("2");
    key("Enter");
    await see("Ctrl+S review");
    for (let i = 0; i < 8; i++) {
      type("X");
      key("Enter");
    }
    type("LAST");
    await see("LAST");
    tm("resize-window", "-x", "32", "-y", "14");
    await see("‹  2 Decisions (1)  ›");
    await see("LAST");
    await capture("small-editor");
    tm("resize-window", "-x", "110", "-y", "36");
    await see("[2 Decisions (1)]");
    await see("LAST");
    await dismiss("editing");
    await open();
    type("2");
    await see("[2 Decisions (1)]");
    await see("w write answer");
    type("v");
    type("v");
    await see("[All 1]");
    await see("w write answer");
    type("w");
    await see("Draft restored");
    await see("LAST");
    await capture("draft");
    key("F2");
    await see("w write answer");
    key("Enter");
    await see("1–9 choose");
    type("2");
    await see("▸ 2  West");
    key("C-s");
    await see("Ctrl+S confirm");
    key("C-s");
    await see("R reopen");
    await see("Answer #2");
    await capture("answered");
    await dismiss("answering");
    await shutdown();
  } catch (error) {
    failure = error;
    throw error;
  } finally {
    try {
      tm("kill-server");
    } catch (error) {
      if (failure) throw new AggregateError([failure, error]);
      throw error;
    }
  }
}

for (const mode of ["fullscreen", "regular"]) test("stock Pi inline and maximized in " + mode, async t => {
  const fx = await fixture(t);
  const parent = await add(fx.client, fx.project, "Inspect the harbour", { status: "in-progress" });
  const decision = await add(fx.client, fx.project, "Which crossing?", { type: "decision", parent: parent.id, options: ["East", "West"] });
  await terminal(fx, mode, mode === "regular", "crossing", decision);
});

test("stock Pi archives and restores through the actions menu", async t => {
  const fx = await fixture(t);
  await add(fx.client, fx.project, "Harbour", { status: "in-progress" });
  await terminal(fx, "fullscreen", false, "archive");
});

test("stock Pi shows, edits and filters task tags", async t => {
  const fx = await fixture(t);
  for (const [name, ...tags] of [["harbour", "api", "auth"], ["lantern", "api"], ["buoy", "ux"], ["anchor"]]) {
    ori(fx, "task", "add", "--owner", "--project", fx.project, "--type", "task", "--title", "Quay " + name,
      ...tags.flatMap(tag => ["--tag", tag]));
  }
  await terminal(fx, "fullscreen", false, "tags");
});

test("stock Pi takes clicks beside a control, held clicks and one-cell slips", async t => {
  const fx = await fixture(t);
  for (let i = 0; i < 50; i++) await add(fx.client, fx.project, "Timeline entry " + i);
  await add(fx.client, fx.project, "Quay wall", { status: "blocked" });
  await add(fx.client, fx.project, "Which crossing?", { type: "decision", options: ["East", "West"] });
  await terminal(fx, "fullscreen", false, "pointer");
});

test("stock Pi folds a branch, opens a parent and opens a decision by clicks", async t => {
  const fx = await fixture(t);
  const wall = await add(fx.client, fx.project, "Quay wall", { status: "in-progress" });
  await add(fx.client, fx.project, "Survey the footing", { parent: wall.id });
  await add(fx.client, fx.project, "Which crossing?", { type: "decision", options: ["East", "West"] });
  await terminal(fx, "fullscreen", false, "details");
});

test("stock Pi leaves a project removed while the workbench shows it", async t => {
  const fx = await fixture(t);
  const other = join(fx.dir, "second");
  await mkdir(other);
  ori(fx, "project", "add", "--project", other, "--key", "SECOND");
  await add(fx.client, fx.project, "Removed work", { status: "in-progress" });
  await add(fx.client, other, "Kept work", { status: "in-progress" });
  await terminal(fx, "fullscreen", false, "removal");
});

test("stock Pi lists each task once in Needs you and finds tasks by words", async t => {
  const fx = await fixture(t);
  const harbour = join(fx.dir, "Harbour");
  await mkdir(harbour);
  ori(fx, "project", "add", "--project", harbour, "--key", "HRB");
  const { task: blocked } = await startFlow(fx.client, harbour, "Blocked and waiting", "crew", { status: "blocked" });
  const { task: decision } = await startFlow(fx.client, harbour, "Which beacon?", "owner", { type: "decision", status: "planned" });
  const { task: waiting } = await startFlow(fx.client, harbour, "Inspect the lantern", "tide");
  const working = await add(fx.client, harbour, "Review tide tables", { status: "in-progress" });
  const titled = await add(fx.client, fx.project, "Map the harbour lantern");
  await terminal(fx, "fullscreen", false, "attention", {
    sections: { DECISIONS: [decision.id], BLOCKED: [blocked.id], "WAITING ON A REPLY": [waiting.id], "IN PROGRESS": [working.id] },
    queries: [["lantern inspect", [waiting.id]], ["Harbour lantern", [waiting.id, titled.id]]],
  });
});
