import assert from "node:assert/strict";
import { execFileSync } from "node:child_process";
import { mkdir, writeFile } from "node:fs/promises";
import { join } from "node:path";
import test from "node:test";
import { fileURLToPath } from "node:url";
import { fixture, until } from "../../tests/fixture.mjs";
import { add } from "./ui-support.mjs";

const cli = fileURLToPath(new URL("./cli.js", import.meta.resolve("@earendil-works/pi-coding-agent")));
const extension = process.env.ORI_PI_EXTENSION ?? fileURLToPath(new URL("../dist/index.js", import.meta.url));

async function terminal(fx, mode, mcp) {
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
      await see("1–9 choose");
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
    await see("🧙 1 /ori");
    await see("Ready for commands");
    await capture("status");
    await launch();
    await capture("initial");
    await dismiss("inline");
    await open();
    key("Right");
    await see("[Tasks]");
    key("Right");
    await see("[Decisions]");
    await see("Which crossing?");
    key("Enter");
    await see("⌫ back");
    await see("⇞⇟ scroll");
    await dismiss("decision detail");
    await open();
    key("Right");
    await see("[Tasks]");
    await see("Inspect the harbour");
    tm("resize-window", "-x", "60", "-y", "22");
    await see("‹ Tasks ›");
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
    await see("⇞⇟ scroll");
    key("BSpace");
    await see("↵ detail");
    await see("‹ Tasks ›");
    key("Right");
    await see("‹ Decisions ›");
    await see("a answer");
    key("Tab");
    await see("[All Projects]");
    await see("‹ Decisions ›  open");
    key("Tab");
    await see("[project]");
    type("f");
    await see("‹ Decisions ›  all");
    tm("resize-window", "-x", "32", "-y", "10");
    await see("enlarge terminal");
    type("2");
    key("C-s");
    await capture("too-small");
    tm("resize-window", "-x", "60", "-y", "22");
    await see("a answer");
    type("2");
    await see("▸ 2  West");
    await see(fx.project);
    assert.equal(screen().split(fx.project).length - 1, 1);
    await capture("choice");
    tm("resize-window", "-x", "110", "-y", "36");
    await see("[Decisions]");
    await see("▸ 2  West");
    await see(fx.project);
    key("Enter");
    await see("⌃S save");
    key("BSpace");
    await see("1–9 choose");
    type("a");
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
    await see("‹ Decisions ›");
    await see("LAST");
    await capture("small-editor");
    tm("resize-window", "-x", "110", "-y", "36");
    await see("[Decisions]");
    await see("LAST");
    await dismiss("editing");
    await open();
    key("Right");
    await see("[Tasks]");
    key("Right");
    await see("[Decisions]");
    await see("a answer");
    type("f");
    await see("Search  all");
    await see("a answer");
    type("a");
    await see("Draft restored");
    await see("LAST");
    await capture("draft");
    key("F2");
    await see("1–9 choose");
    type("2");
    await see("▸ 2  West");
    key("C-s");
    await see("u reopen");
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
  await terminal(fx, mode, mode === "regular");
});
