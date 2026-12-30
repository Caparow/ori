import assert from "node:assert/strict";
import { execFileSync } from "node:child_process";
import { chmod, mkdir, mkdtemp, readFile, stat, writeFile } from "node:fs/promises";
import { isAbsolute, join, resolve } from "node:path";
import test from "node:test";
import { stripVTControlCharacters } from "node:util";
import { Author, FlowService, ProjectService, TaskService, input } from "ori-api";
import { fixture, until } from "./fixture.mjs";

const WIDE = 140;
const NARROW = 60;
const ROWS = 34;
const COMMAND_LIMIT = { timeout: 10000, killSignal: "SIGKILL", encoding: "utf8", stdio: "pipe" };
const DIRECTORY_PERMISSIONS = 0o777;
const owner = new Author("owner", undefined, undefined);
const campaign = "/ori-campaign";

function required(name) {
  const path = process.env[name];
  assert(path && isAbsolute(path), name + " must be an absolute path");
  return path;
}

const native = name => join(required("PI_PONY_EXTENSIONS"), "ponygirls-" + name);
const adapter = name => resolve(import.meta.dirname, "..", name, "dist/index.js");
const workbench = [adapter("ori"), join(native("inbox"), "index.ts"), adapter("ori-pony-inbox")];
const campaigns = [native("codex-goals"), native("subagents"), native("verify-review"), required("ORI_PONY_CAMPAIGN")];

async function offlineSession(env, sdk, project) {
  const sessions = join(env.PI_CODING_AGENT_DIR, "sessions");
  const file = execFileSync(process.execPath, ["--input-type=module", "-e", `
    const [sdk, project, sessions] = process.argv.slice(1);
    const { SessionManager } = await import(sdk);
    const session = SessionManager.create(project, sessions);
    session.appendMessage({ role: "user", content: "Terminal fixture", timestamp: Date.now() });
    process.stdout.write(session.getSessionFile());
  `, join(sdk, "dist/index.js"), project, sessions], { ...COMMAND_LIMIT, cwd: project, env });
  assert((await stat(file)).isFile());
  return file;
}

async function terminal(t, name, fx, extensions, scenario, verifySession) {
  const sdk = required("PI_SDK_ROOT");
  const tmux = required("TUI_TMUX");
  const cli = join(sdk, "dist/cli.js");
  const agent = join(fx.dir, "agent");
  await mkdir(agent, { mode: 0o700 });
  await writeFile(join(agent, "settings.json"), JSON.stringify({ theme: "dark", quietStartup: true }));
  const env = {
    PATH: process.env.PATH, HOME: fx.dir, XDG_CONFIG_HOME: join(fx.dir, "config"),
    XDG_DATA_HOME: join(fx.dir, "data"), XDG_CACHE_HOME: join(fx.dir, "cache"), TMPDIR: fx.dir,
    GIT_CONFIG_NOSYSTEM: "1", PI_CODING_AGENT_DIR: agent, PI_SUBAGENTS_SDK_ROOT: sdk,
    ORI_PORT: fx.port, ORI_ANIMATION: "off", LANG: "en_US.UTF-8",
  };
  const child = { ...COMMAND_LIMIT, cwd: fx.project, env };
  const version = execFileSync(process.execPath, [cli, "--offline", "--version"], child).trim();
  const [major, minor] = version.split(".").map(Number);
  assert(major > 1 || (major === 1 && minor >= 11), "requires patched Pi 1.11 or newer: " + version);
  const session = await offlineSession(env, sdk, fx.project);
  const args = [cli, "--offline", "--no-approve", "--no-extensions", "--no-mcp", "--no-skills",
    "--no-context-files", "--no-prompt-templates", "--no-builtin-tools", "--tui-mode", "fullscreen",
    "--session", session, ...extensions.flatMap(path => ["-e", path])];
  const socket = join(fx.dir, "pty.sock");
  const tm = (...args) => execFileSync(tmux, ["-S", socket, ...args], child);
  const outer = process.env.ORI_TEST_CAPTURES;
  let captures;
  if (outer) {
    await mkdir(outer, { recursive: true });
    captures = await mkdtemp(join(resolve(outer), `pony-${name}-`));
    t.diagnostic(captures);
  }
  const actions = [];
  const screen = () => tm("capture-pane", "-p", "-N");
  const ansi = () => tm("capture-pane", "-p", "-e");
  const pane = format => tm("display-message", "-p", format).trim();
  const observe = () => pane("#{pane_width}x#{pane_height} cursor=#{cursor_x},#{cursor_y} dead=#{pane_dead} status=#{pane_dead_status} signal=#{pane_dead_signal} command=#{pane_current_command} keymode=#{pane_key_mode}");
  const key = name => { actions.push(name); tm("send-keys", name); };
  const type = text => { actions.push(JSON.stringify(text)); tm("send-keys", "-l", "--", text); };
  async function wait(predicate, label) {
    let current;
    await until(() => {
      assert.equal(pane("#{pane_dead}"), "0", "Pi exited: " + observe());
      current = screen();
      return predicate(current);
    }, label);
    return current;
  }
  const see = text => wait(s => typeof text === "string" ? s.includes(text) : text.test(s), String(text));
  async function command(text) {
    type(text);
    await wait(s => s.split("\n").some(line => line.trim() === text), "typed " + text);
    key("Enter");
    await wait(s => !s.split("\n").some(line => line.trim() === text), "submitted " + text);
  }
  async function resize(width) {
    actions.push(`resize ${width}x${ROWS}`);
    tm("resize-window", "-x", String(width), "-y", String(ROWS));
    assert.equal(pane("#{pane_width}x#{pane_height}"), `${width}x${ROWS}`);
  }
  async function capture(label) {
    if (!captures) return;
    await writeFile(join(captures, label + ".txt"), screen());
    await writeFile(join(captures, label + ".ansi"), ansi());
    await writeFile(join(captures, label + ".pane"), observe() + "\n");
  }
  let launched = false;
  try {
    tm("new-session", "-d", "-s", "test", "-x", String(WIDE), "-y", String(ROWS), "-c", fx.project, "sleep", "86400");
    launched = true;
    for (const [name, value] of [["status", "off"], ["default-terminal", "tmux-256color"],
      ["remain-on-exit", "on"], ["extended-keys", "on"], ["extended-keys-format", "csi-u"]]) {
      tm("set-option", "-g", name, value);
    }
    await resize(WIDE);
    if (captures) await writeFile(join(captures, "launch.json"), JSON.stringify({ version, tmux: tm("-V").trim(),
      argv: [process.execPath, ...args], cwd: fx.project }, null, 2));
    tm("respawn-pane", "-k", "-c", fx.project, process.execPath, ...args);
    await see("Terminal fixture");
    await capture("startup");
    await scenario({ screen, ansi, wait, see, key, type, command, resize, capture });
    key("C-d");
    await until(() => pane("#{pane_dead}") === "1", "Pi shutdown");
    assert.equal(pane("#{pane_dead_status}"), "0", observe());
    // Slash commands and notices must not have created new conversation messages.
    const saved = await readFile(session, "utf8");
    const messages = saved.trimEnd().split("\n").map(line => JSON.parse(line))
      .filter(entry => entry.type === "message").map(entry => entry.message.content);
    assert.deepEqual(messages, ["Terminal fixture"]);
    verifySession?.(saved);
  } catch (error) {
    if (launched) {
      await capture("failure");
      throw new Error(error.message + "\n" + observe() + "\n" + screen(), { cause: error });
    }
    throw error;
  } finally {
    if (launched) {
      tm("kill-server");
      assert.throws(() => tm("has-session"), { status: 1 }, "private tmux server stopped");
    }
    if (captures) await writeFile(join(captures, "actions.txt"), actions.join("\n") + "\n");
  }
}

const addTask = async ({ client, project }, title, extra) => (await client.tasks.taskAddJson(input(TaskService.methods.taskadd.In,
  { project, title, author: owner, type: "task", status: "in-progress", ...extra }))).task.id;

function flow({ client, project }, task) {
  const invoke = (method, fields) => client.flows[method + "Json"](input(FlowService.methods[method.toLowerCase()].In,
    { project, task, ...fields }));
  return {
    start: () => invoke("flowStart", { author: owner }),
    adopt: (cap, used) => invoke("flowBudgetAdopt", { author: owner, cap, used }),
    reserve: key => invoke("flowPassReserve", { author: owner, key, assignment: "Inspect the harbour" }),
    finish: key => invoke("flowPassFinish", { author: owner, key, outcome: "Done" }),
    await: (waitKey, reason) => invoke("flowAwait", { author: owner, reason, waitKey }),
    status: async () => (await invoke("flowStatus", {})).flow,
  };
}

function gitInit(fx) {
  execFileSync("git", ["init", "--quiet", "--template="], { ...COMMAND_LIMIT, cwd: fx.project, env: {
    PATH: process.env.PATH, HOME: fx.dir, GIT_CONFIG_NOSYSTEM: "1", XDG_CONFIG_HOME: join(fx.dir, "config"),
  } });
}

async function register(fx, path, key) {
  await mkdir(path, { recursive: true });
  await fx.client.projects.projectAddJson(new ProjectService.methods.projectadd.In(key, path));
}

const lines = screen => screen.split("\n");
const noticeLine = (screen, text) => lines(screen).find(line => line.includes(text))?.trim();

async function changeTheme(ui) {
  await ui.command("/settings");
  await ui.see(/Search|Type to filter/i);
  ui.type("Theme");
  await ui.see(/→\s*Theme\s+dark/);
  ui.key("Enter");
  await ui.see(/→\s*✓\s*dark/);
  ui.key("Down");
  await ui.see(/→\s+light/);
  ui.key("Enter");
  await ui.see(/→\s*Theme\s+light/);
  ui.key("Escape");
  await ui.wait(s => !/→\s*Theme\s+light/.test(s), "closed /settings with the light theme selected");
}

function panelWidth(screen, width) {
  return lines(screen).some(line => /^── Cuckoo /.test(line) && line.trimEnd().length === width);
}

function flowSection(screen) {
  const rows = lines(screen).map(line => line.trim());
  const start = rows.findIndex(line => /^Flows\b/.test(line));
  if (start < 0) return [];
  const end = rows.findIndex((line, index) => index > start && !line);
  return rows.slice(start, end < 0 ? undefined : end);
}

test("live Cuckoo adds current flows without losing tasks; disconnect retains the snapshot", async t => {
  const fx = await fixture(t);
  const title = "Chart the tidal channel";
  const task = await addTask(fx, title);
  const unstarted = "Repair the mooring";
  const withoutFlow = await addTask(fx, unstarted);
  const waitKey = "tide";
  const waitReason = "Need the tide survey";
  const control = "\u202E";
  const cap = 9n;
  const adopted = 2n;
  const completed = ["plan", "review"];
  const local = completed.length + 1;
  const used = adopted + BigInt(local);
  await terminal(t, "flows", fx, [native("cuckoo"), adapter("ori-pony-cuckoo")], async ui => {
    const showsTasks = s => s.includes(title) && s.includes(unstarted);
    const noFlows = s => {
      const [heading, ...rows] = flowSection(s);
      return /\bpartial\b/i.test(heading) && rows.some(line => /\bno flows observed\b/i.test(line)) &&
        !rows.some(line => /\bunavailable\b/i.test(line));
    };
    await ui.command("/cuckoo");
    await ui.wait(s => panelWidth(s, WIDE) && showsTasks(s) && noFlows(s), "wide project reports no observed flows, not unavailable");
    await ui.capture("empty-wide");
    await ui.resize(NARROW);
    await ui.wait(s => panelWidth(s, NARROW) && showsTasks(s) && noFlows(s), "narrow project reports no observed flows, not unavailable");
    await ui.capture("empty-narrow");
    const active = flow(fx, task);
    await active.start();
    await active.adopt(cap, adopted);
    for (const key of [...completed, "survey"]) await active.reserve(key);
    for (const key of completed) await active.finish(key);
    const verdicts = ["fail", "pass"];
    for (const verdict of verdicts) {
      await fx.client.tasks.taskLogJson(input(TaskService.methods.tasklog.In, {
        project: fx.project, task, author: owner, lens: "navigation", verdict, text: "Review tide chart",
      }));
    }
    await active.await(waitKey, waitReason + control + " " + "潮".repeat(48));
    const showsFlow = s => flowSection(s).some(line => line.startsWith(task + " ") && /\bwaiting\b/i.test(line));
    async function checkFlow(width) {
      const screen = await ui.wait(s => panelWidth(s, width) && showsTasks(s) && showsFlow(s),
        `${width}-column Cuckoo project gains the waiting flow without closing the report`);
      const [heading, ...rows] = flowSection(screen);
      const body = rows.join("\n");
      assert.match(heading, /\b\d{2}:\d{2}\b.*\bpartial\b/i);
      assert.match(rows.find(line => line.startsWith(task + " ")), new RegExp(`\\b${local} local rounds\\b.*\\b1 open\\b`, "i"));
      assert.match(body, new RegExp(`Budget ${used}/${cap}r.*${task}.*${adopted} adopted`, "i"));
      assert.match(body, /^Elapsed <?\d.*\bwaiting\b/m);
      assert.match(body, /^Pass activity <?\d/m);
      assert.match(body, new RegExp(`^Reviews ${verdicts.length}\\b.*\\b1 recheck\\b`, "im"));
      assert(rows.some(line => line.includes("await: " + waitKey)), "the wait key belongs to the selected flow");
      const reason = rows.find(line => line.includes(waitReason));
      assert(reason, "the waiting flow includes its reason");
      assert(!rows.some(line => line.includes(withoutFlow)), "a task without a flow stays out of Flows");
      assert(!screen.includes(control), "the reason does not render a bidi control");
      return reason.split("潮").length - 1;
    }
    const narrowReason = await checkFlow(NARROW);
    await ui.capture("narrow");
    await ui.resize(WIDE);
    const wideReason = await checkFlow(WIDE);
    assert(narrowReason > 0 && wideReason > narrowReason, "widening reveals more of the same long reason");
    await ui.capture("wide");
    const beforeDisconnect = flowSection(ui.screen());
    const measurements = rows => rows.filter(line => /^(Elapsed|Pass activity)\b/.test(line));
    assert.match(beforeDisconnect.find(line => line.startsWith("Elapsed ")), /^Elapsed <?\d+s\b/,
      "fixture elapsed time is displayed in seconds");
    assert(fx.proc.kill("SIGINT"));
    const stillStale = s => /Ori · .*stale/i.test(s) && showsFlow(s);
    const stale = await ui.wait(stillStale, "stale project still shows its last flow");
    const staleAt = performance.now();
    assert.deepEqual(flowSection(stale), beforeDisconnect, "disconnect retains the last online observation");
    await ui.capture("offline");
    const elapsedTickMs = 1000;
    await until(() => performance.now() - staleAt > elapsedTickMs, "one elapsed display tick after going stale");
    await ui.resize(NARROW);
    const narrowStale = await ui.wait(s => panelWidth(s, NARROW) && stillStale(s), "narrow stale Cuckoo project");
    assert.deepEqual(measurements(flowSection(narrowStale)), measurements(beforeDisconnect), "narrow redraw freezes the last online measurements");
    await ui.capture("offline-narrow-redraw");
    await ui.resize(WIDE);
    const redrawn = await ui.wait(s => panelWidth(s, WIDE) && stillStale(s), "wide stale Cuckoo project");
    assert.deepEqual(flowSection(redrawn), beforeDisconnect, "wide redraw does not recompute stale flow measurements");
    await ui.capture("offline-wide-redraw");
    ui.key("Escape");
    await ui.wait(s => !s.includes(title), "closed native Cuckoo");
  });
});

function workbenchFrame(screen, width) {
  const rows = lines(screen);
  const first = rows.findIndex(line => line.trimEnd() === "╭" + "─".repeat(width - 2) + "╮");
  const last = rows.findIndex((line, index) => index > first && line.trimEnd() === "╰" + "─".repeat(width - 2) + "╯");
  return first >= 0 && last > first ? rows.slice(first + 1, last).join("\n") : "";
}

const skippedNotice = count => new RegExp(`Inbox skipped ${count} projects?\\b.*\\ba Actions\\b`, "i");
const skippedMenu = count => new RegExp(`Skipped Inbox projects? \\(${count}\\)`, "i");

test("live Inbox skips stay actionable after status replacement and clear on recovery and other scopes", async t => {
  const fx = await fixture(t);
  gitInit(fx);
  const title = "Inspect the west pier";
  const task = await addTask(fx, title);
  const control = "\u202E";
  const roots = [];
  for (const name of ["north", "south"]) {
    const ancestor = join(fx.dir, name + "-locked");
    const project = join(ancestor, "Quay-" + "界".repeat(16), name + control + "-lantern-denied");
    await register(fx, project, name.toUpperCase());
    roots.push({ name, ancestor, project, mode: (await stat(ancestor)).mode & DIRECTORY_PERMISSIONS });
  }
  const restore = root => chmod(root.ancestor, root.mode);
  try {
    for (const { ancestor, project } of roots) {
      await chmod(ancestor, 0);
      await assert.rejects(stat(project), { code: "EACCES" });
    }
    await terminal(t, "inbox", fx, [...workbench, ...campaigns], async ui => {
      const skipped = "Skipped inaccessible Ori projects";
      await ui.see(skipped);
      await ui.capture("transient-warning");
      await ui.command(campaign + " " + task);
      await ui.wait(s => s.includes("Linked project " + task) && !s.includes(skipped), "campaign status replaced the Inbox warning");
      await ui.capture("status-replaced");
      async function open() {
        await ui.command("/ori");
        await ui.see(title);
        if (!workbenchFrame(ui.screen(), WIDE) && !workbenchFrame(ui.screen(), NARROW)) ui.key("F4");
      }
      const scoped = (width, predicate, label) => ui.wait(s => {
        const frame = workbenchFrame(s, width);
        return frame && predicate(frame);
      }, label);
      const showsNotice = (width, count) => scoped(width, s => skippedNotice(count).test(s),
        `${width}-column working project retains the ${count}-project Inbox notice`);
      const close = async () => {
        ui.key("Escape");
        await ui.wait(s => !s.includes(title), "closed /ori");
      };
      await open();
      await showsNotice(WIDE, 2);
      await ui.capture("wide-dark");
      await ui.resize(NARROW);
      await showsNotice(NARROW, 2);
      const dark = noticeLine(ui.ansi(), "Inbox skipped");
      await ui.capture("narrow-dark");
      ui.type("a");
      await ui.see(skippedMenu(2));
      ui.key("Home");
      await ui.wait(s => lines(s).some(line => line.includes("▌") && skippedMenu(2).test(line)), "selected Inbox diagnosis in Actions");
      ui.key("Enter");
      await scoped(NARROW, s => {
        const content = lines(s).map(line => line.trimEnd().slice(1, -1).replace(/\s/gu, "")).join("");
        return roots.every(({ project }) => content.includes(project.replace(control, "")));
      }, "both long sanitized paths are readable in the narrow diagnosis");
      assert(!ui.screen().includes(control));
      assert(dark, "on-screen notice style before changing theme");
      await ui.capture("diagnosis");
      ui.key("BSpace");
      await ui.see(/Actions\s+·\s+\d+\//);
      ui.key("BSpace");
      await showsNotice(NARROW, 2);
      ui.key("BTab");
      await scoped(NARROW, s => s.includes("[All Projects]") && !skippedNotice(2).test(s), "All Projects does not inherit a working-project notice");
      ui.key("Tab");
      await showsNotice(NARROW, 2);
      await close();
      await changeTheme(ui);
      await open();
      await showsNotice(NARROW, 2);
      const light = noticeLine(ui.ansi(), "Inbox skipped");
      assert(light && light !== dark, "notice uses the active theme after reopening");
      await ui.capture("narrow-light");
      await restore(roots[0]);
      await showsNotice(NARROW, 1);
      await restore(roots[1]);
      await scoped(NARROW, s => s.includes(title) && !/Inbox skipped/i.test(s), "access recovery clears the notice while /ori is open");
      ui.key("F1");
      await ui.see(/Actions\s+·\s+\d+\//);
      assert(!/Skipped Inbox projects/i.test(workbenchFrame(ui.screen(), NARROW)));
      await ui.capture("recovered");
      ui.key("BSpace");
      await ui.see(title);
      await close();
    }, saved => {
      for (const { name } of roots) assert(!saved.includes(name + "-locked"), "skipped paths are session-local, not session entries");
    });
  } finally {
    await Promise.all(roots.map(restore));
  }
});

test("live campaign keeps its ledger selection and queue across a theme change and resize", async t => {
  const fx = await fixture(t);
  gitInit(fx);
  const task = await addTask(fx, "Check the harbour rope");
  const active = flow(fx, task);
  await active.start();
  await active.adopt(9n, 2n);
  await active.reserve("rigging");
  const before = await active.status();
  await terminal(t, "campaign", fx, campaigns, async ui => {
    await ui.command(campaign + " " + task);
    await ui.see("Linked project " + task);
    await ui.command(campaign);
    const status = "0 pending";
    await ui.wait(s => s.includes("Linked project " + task) && s.includes(status) && s.includes("Flow running"), "campaign status");
    await ui.capture("wide-dark");
    const statusWithColor = () => noticeLine(ui.ansi(), status);
    const dark = statusWithColor();
    assert(dark && dark !== stripVTControlCharacters(dark), "campaign status has terminal styling");
    await changeTheme(ui);
    await ui.wait(() => statusWithColor() && statusWithColor() !== dark, "campaign status redrawn in another theme");
    await ui.capture("wide-light");
    await ui.resize(NARROW);
    await ui.wait(s => s.includes("Linked project " + task) && s.includes(status) && s.includes("Flow running") &&
      !s.includes(fx.project), "narrow campaign notice wraps the project path, not the queue or flow");
    await ui.capture("narrow-light");
    await ui.resize(WIDE);
    await ui.see(fx.project);
    await ui.capture("wide-restored");

    const linked = s => s.includes("Linked project " + task);
    await ui.command(campaign + " off");
    await ui.see("Off project " + task);
    await ui.command(campaign + " " + task + " --passes");
    await ui.wait(s => linked(s) && /\bpasses on\b/i.test(s), "explicit opt-in links the saved session with pass accounting");
    await ui.command(campaign);
    const budget = new RegExp(`\\b${before.budget.used}\\s*/\\s*${before.budget.cap}(?!\\d)`);
    const accounting = s => linked(s) && s.includes(status) && /\bpasses on\b/i.test(s) && budget.test(s);
    await ui.wait(accounting, "opt-in status shows the selected project's existing pass usage and queue");
    await ui.capture("passes-wide-light");
    await ui.resize(NARROW);
    await ui.wait(s => accounting(s) && !s.includes(fx.project), "narrow opt-in status retains ledger values");
    await ui.capture("passes-narrow-light");
    assert.deepEqual(await active.status(), before, "selecting/reading the campaign does not reserve a new pass");
  });
});
