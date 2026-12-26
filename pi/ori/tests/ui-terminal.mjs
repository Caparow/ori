import assert from "node:assert/strict";
import { execFileSync } from "node:child_process";
import { mkdir, writeFile } from "node:fs/promises";
import { join } from "node:path";
import test from "node:test";
import { fileURLToPath } from "node:url";
import { fixture, until } from "../../tests/fixture.mjs";
import { MENU_ENTRIES_LIMIT, add, unwrapped } from "./ui-support.mjs";

const cli = fileURLToPath(new URL("./cli.js", import.meta.resolve("@earendil-works/pi-coding-agent")));
const extension = process.env.ORI_PI_EXTENSION ?? fileURLToPath(new URL("../dist/index.js", import.meta.url));

// Runs the Ori CLI against the fixture's daemon.
function ori(fx, ...args) {
  return execFileSync(process.env.ORI_BIN, ["--port", fx.port, ...args], {
    encoding: "utf8", env: { HOME: fx.dir, ORI_HOME: join(fx.dir, "home") },
  });
}

async function terminal(fx, mode, mcp, scenario) {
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
    encoding: "utf8", env: { PATH: process.env.PATH, HOME: fx.dir, PI_CODING_AGENT_DIR: agent, ORI_PORT: fx.port, LANG: "en_US.UTF-8" },
  });
  tm("new-session", "-d", "-s", "test", "-x", "110", "-y", "36", "-c", fx.project, "sleep", "86400");
  try {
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
    async function launch() {
      type("/ori");
      await wait(s => s.split("\n").some(line => line.trim() === "/ori"), "Typed /ori in the editor");
      key("Enter");
      await see("w answer");
      await see("Which crossing?");
    }
    async function open() {
      await launch();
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
      for (let i = 0; i < MENU_ENTRIES_LIMIT && !screen().split("\n").some(line => line.includes("▌") && line.includes(label)); i++) key("Down");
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
      key("C-d");
      await until(() => tm("display-message", "-p", "#{pane_dead}").trim() === "1", "Pi shutdown");
    }
    if (scenario === "crossing") await see("🧙 1 /ori");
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
      await see("⌃S confirm");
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
      await see("⌃S confirm");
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
      await wait(s => /Tags\s+#api #auth/.test(s), "reader tags");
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
      await see("⌃S confirm");
      key("C-s");
      await see("Saved ORI-T-1");
      await wait(s => /Tags\s+#api #ux/.test(s), "edited reader tags");
      assert.deepEqual(tags(), ["api", "ux"]);
      await capture("tags-edited");

      await see("f filter");
      type("f");
      await see("Filters  ·  1/");
      await tab(3, "Tags · comma-separated (AND)");
      type("api, ux");
      await see("api, ux");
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
    if (scenario === "removal") {
      const header = () => screen().split("\n").find(line => line.includes("Ori   "));
      await start("Needs you");
      type("4");
      await see("[4 Tasks]");
      await see("Removed work");
      assert(header().includes("[project]"), screen());
      ori(fx, "project", "remove", fx.project);
      await wait(s => s.includes("[All Projects]") && s.includes("Kept work") && !s.includes("Removed work"), "removed project left");
      assert(!/\bproject\b/.test(header().replace(/All Projects|⇥ project/g, "")), screen());
      ori(fx, "task", "add", "--owner", "--project", join(fx.dir, "second"), "--type", "task", "--title", "Later work", "--status", "in-progress");
      await see("Later work");
      assert(!/unregistered|Register it with|could not/i.test(screen()), screen());
      await capture("project-removed");
      await quit("Later work");
      return;
    }
    await launch();
    await capture("initial");
    await dismiss("inline");
    await open();
    type("2");
    await see("[2 Decisions]");
    await see("Which crossing?");
    key("Enter");
    await see("⌫ back");
    await see("⇞ page up");
    await dismiss("decision detail");
    await open();
    type("4");
    await see("[4 Tasks]");
    await see("Inspect the harbour");
    tm("resize-window", "-x", "60", "-y", "22");
    await see("[4 Tasks]");
    await see("? actions");
    await see("⎋ close");
    await capture("narrow");
    key("F1");
    await see("Actions  ·  1/");
    await see("Open detail");
    key("Down");
    await see("Actions  ·  2/");
    key("Up");
    await see("Actions  ·  1/");
    key("Enter");
    await see("⇞ page up");
    key("BSpace");
    await see("↵ detail");
    await see("[4 Tasks]");
    type("2");
    await see("[2 Decisions]");
    await see("w answer");
    key("Tab");
    await see("[All Projects]");
    await see("[Open");
    key("Tab");
    await see("[project");
    type("v");
    type("v");
    await see("[All 1]");
    tm("resize-window", "-x", "32", "-y", "10");
    await see("enlarge terminal");
    type("2");
    key("C-s");
    await capture("too-small");
    tm("resize-window", "-x", "60", "-y", "22");
    await see("[All 1]");
    key("Enter");
    await see("1–9 choose");
    type("2");
    await see("▸ 2  West");
    await wait(s => unwrapped(s).includes(fx.project), fx.project);
    assert.equal(unwrapped(screen()).split(fx.project).length - 1, 1);
    await capture("choice");
    tm("resize-window", "-x", "110", "-y", "36");
    await see("[2 Decisions]");
    await see("▸ 2  West");
    await wait(s => unwrapped(s).includes(fx.project), fx.project);
    key("Enter");
    await see("⌃S review");
    key("BSpace");
    await see("1–9 choose");
    type("w");
    await see("Written answer");
    type("2");
    key("Enter");
    await see("⌃S review");
    for (let i = 0; i < 8; i++) {
      type("X");
      key("Enter");
    }
    type("LAST");
    await see("LAST");
    tm("resize-window", "-x", "32", "-y", "14");
    await see("‹  2 Decisions  ›");
    await see("LAST");
    await capture("small-editor");
    tm("resize-window", "-x", "110", "-y", "36");
    await see("[2 Decisions]");
    await see("LAST");
    await dismiss("editing");
    await open();
    type("2");
    await see("[2 Decisions]");
    await see("w answer");
    type("v");
    type("v");
    await see("[All 1]");
    await see("w answer");
    type("w");
    await see("Draft restored");
    await see("LAST");
    await capture("draft");
    key("F2");
    await see("w answer");
    key("Enter");
    await see("1–9 choose");
    type("2");
    await see("▸ 2  West");
    key("C-s");
    await see("⌃S confirm");
    key("C-s");
    await see("R reopen");
    await see("Answer #2");
    await capture("answered");
    await dismiss("answering");
    key("C-d");
    await until(() => tm("display-message", "-p", "#{pane_dead}").trim() === "1", "Pi shutdown");
    assert.equal(tm("display-message", "-p", "#{pane_dead_status}").trim(), "0");
  } finally {
    tm("kill-server");
  }
}

for (const mode of ["fullscreen", "regular"]) test("stock Pi inline and maximized in " + mode, async t => {
  const fx = await fixture(t);
  const parent = await add(fx.client, fx.project, "Inspect the harbour", { status: "in-progress" });
  await add(fx.client, fx.project, "Which crossing?", { type: "decision", parent: parent.id, options: ["East", "West"] });
  await terminal(fx, mode, mode === "regular", "crossing");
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

test("stock Pi leaves a project removed while the workbench shows it", async t => {
  const fx = await fixture(t);
  const other = join(fx.dir, "second");
  await mkdir(other);
  ori(fx, "project", "add", "--project", other, "--key", "SECOND");
  await add(fx.client, fx.project, "Removed work", { status: "in-progress" });
  await add(fx.client, other, "Kept work", { status: "in-progress" });
  await terminal(fx, "fullscreen", false, "removal");
});
