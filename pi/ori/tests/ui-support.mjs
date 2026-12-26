import assert from "node:assert/strict";
import { mkdir } from "node:fs/promises";
import { join } from "node:path";
import { sliceByColumn, stripTerminalSequences } from "@earendil-works/pi-tui";
import { Author, Daemon, input, FlowService, ProjectService, TaskService } from "ori-api";
import { initialRoute, workspaceAttention } from "../dist/ui/browse.js";
import { createWorkbench, createWorkbenchSession } from "../dist/ui/index.js";
import { until } from "../../tests/fixture.mjs";

export const owner = new Author("owner", undefined, undefined);

// The rows of the left (list) pane of a rendered screen, without the frame.
export function listPane(view, width) {
  const inner = width - 7;
  const left = Math.max(Math.round(inner / 2), inner - 84);
  return view.pane.render(width).map(line => {
    if (!stripTerminalSequences(line).startsWith("│ ")) return "";
    const split = width >= 96 && stripTerminalSequences(sliceByColumn(line, left + 3, 1, true)) === "│";
    return sliceByColumn(line, 1, split ? left + 1 : width - 2, true).trimEnd();
  });
}

// Starts a flow on a new in-progress task; with a wait key the flow then waits on it.
export async function startFlow(client, project, title, wait) {
  const task = await add(client, project, title, { status: "in-progress" });
  const started = await client.flows.flowStartJson(input(FlowService.methods.flowstart.In, { project, task: task.id, author: owner }));
  if (wait) {
    await client.flows.flowAwaitJson(input(FlowService.methods.flowawait.In, {
      project, task: task.id, author: owner, ifRevision: started.flow.revision, waitKey: wait, reason: "Need " + wait, checkpoint: "x",
    }));
  }
  return { task, revision: started.flow.revision };
}

export async function registerProject(fx, path, key) {
  await mkdir(path, { recursive: true });
  await fx.client.projects.projectAddJson(new ProjectService.methods.projectadd.In(key, path));
  return path;
}

// Projects of the same folder name under different parents, to exercise label disambiguation.
export const beaconProject = (fx, parent, key) => registerProject(fx, join(fx.dir, parent, "beacon"), key);

// Records the JSON bodies of the requests whose URL ends with `suffix`.
export function counted(fx, suffix) {
  const bodies = [];
  const daemon = new Daemon(fx.port, async (url, init) => {
    if (url.endsWith(suffix)) bodies.push(JSON.parse(init.body));
    return fetch(url, init);
  });
  return { bodies, client: signal => daemon.client(signal) };
}

export const MENU_ENTRIES_LIMIT = 40;

// Whether the selected row (marked ▌) of a rendered screen contains the text.
export const isSelected = (screen, text) => screen.split("\n").some(line => line.includes("▌") && line.includes(text));

export const enter = "\r", save = "\x13", esc = "\x1b", back = "\x7f", home = "\x1b[H", end = "\x1b[F", f1 = "\x1bOP", f2 = "\x1bOQ", f4 = "\x1bOS", ctrlR = "\x12";
export const right = "\x1b[C", left = "\x1b[D", down = "\x1b[B", up = "\x1b[A", pageUp = "\x1b[5~", pageDown = "\x1b[6~", tab = "\t", shiftTab = "\x1b[Z";
export const listing = { ...initialRoute(undefined), view: "Tasks" };
const SEARCH_VIEW_MARK = "Search ·";

export async function search(view, text) {
  view.send("/", ...text, enter);
  await view.ready(SEARCH_VIEW_MARK);
}

export async function projectTab(t, fx, path) {
  const session = createWorkbenchSession();
  session.projects.push(path);
  const view = ui(t, fx, { session });
  await view.ready("Nothing needs you right now");
  view.send("\t");
  return view;
}

export async function saveReviewed(view, ...keys) {
  view.send(...keys, save);
  await view.ready("Review");
  view.send(save);
}

export async function add(client, project, title, extra) {
  return (await client.tasks.taskAddJson(input(TaskService.methods.taskadd.In, {
    project, title, type: "task", author: owner, ...extra,
  }))).task;
}

// Joins the panel's inner lines so a wrapped path reads as one string. Each line loses its indent first. Precondition: the paths contain no spaces.
export function unwrapped(text) {
  return text.split("\n").filter(line => line.startsWith("│ ") && line.trimEnd().endsWith(" │"))
    .map(line => line.trimEnd().slice(2, -2).trim()).join("");
}

const CORE_RGB = {
  text: [250, 250, 250], muted: [140, 140, 140], dim: [100, 100, 100], accent: [170, 110, 230],
  success: [60, 180, 90], warning: [230, 170, 40], error: [220, 60, 60],
};
const CORE_256 = { text: 255, muted: 245, dim: 240, accent: 135, success: 71, warning: 214, error: 160 };
// The other roles the renderer asks the host theme for, drawn as muted.
const MUTED_ROLES = ["borderMuted", "mdCode", "mdCodeBlock", "mdCodeBlockBorder", "mdHeading", "mdHr", "mdLink", "mdLinkUrl", "mdListBullet", "mdQuote", "mdQuoteBorder"];
const ROLE_RGB = { ...CORE_RGB, ...Object.fromEntries(MUTED_ROLES.map(role => [role, CORE_RGB.muted])) };
const ROLE_256 = { ...CORE_256, ...Object.fromEntries(MUTED_ROLES.map(role => [role, CORE_256.muted])) };
const SELECTION_BACKGROUND = "\x1b[48;5;24m";

function knownRole(role) {
  if (!(role in ROLE_RGB)) throw new Error("Unknown theme color: " + role);
  return role;
}

// The host's `system` theme on a terminal that reports no palette, in truecolor mode: no role has an RGB colour.
// Text is the default foreground, the neutral roles are the default foreground faint, the others are ANSI palette indices.
const SYSTEM_INDEXED = { accent: 5, success: 2, warning: 3, error: 1 };
const SYSTEM_DEFAULT = "\x1b[39m";
const SYSTEM_FAINT = "\x1b[39m\x1b[2m";

function systemTheme(identity) {
  const open = role => {
    knownRole(role);
    if (role === "text") return SYSTEM_DEFAULT;
    return role in SYSTEM_INDEXED ? "\x1b[38;5;" + SYSTEM_INDEXED[role] + "m" : SYSTEM_FAINT;
  };
  return {
    fg: (role, text) => open(role) + text + (open(role) === SYSTEM_FAINT ? "\x1b[22;39m" : "\x1b[39m"),
    bg: (_, text) => SELECTION_BACKGROUND + text + "\x1b[49m",
    bold: text => "\x1b[1m" + text + "\x1b[22m",
    italic: identity, underline: identity, strikethrough: identity,
    getFgAnsi: open,
    getBgAnsi: () => SELECTION_BACKGROUND,
    getColorMode: () => "truecolor",
  };
}

// A theme as the host builds it in one colour mode: "plain" leaves text unstyled, "256color" and "truecolor" emit the escapes
// the host emits, and getFgAnsi returns the opening escape that fg uses.
export function fakeTheme(mode) {
  const identity = text => text;
  const open = role => {
    knownRole(role);
    if (mode === "truecolor") return "\x1b[38;2;" + ROLE_RGB[role].join(";") + "m";
    return "\x1b[38;5;" + ROLE_256[role] + "m";
  };
  if (mode === "system") return systemTheme(identity);
  if (mode === "plain") {
    return { fg: (role, text) => (knownRole(role), text), bg: (_, text) => text, bold: identity, italic: identity, underline: identity, strikethrough: identity,
      getFgAnsi: role => (knownRole(role), ""), getBgAnsi: () => "", getColorMode: () => "256color" };
  }
  return {
    fg: (role, text) => open(role) + text + "\x1b[39m",
    bg: (_, text) => SELECTION_BACKGROUND + text + "\x1b[49m",
    bold: text => "\x1b[1m" + text + "\x1b[22m",
    italic: identity, underline: identity, strikethrough: identity,
    getFgAnsi: open,
    getBgAnsi: () => SELECTION_BACKGROUND,
    getColorMode: () => mode,
  };
}

export const SELECTION = { background: SELECTION_BACKGROUND };

export function ui(t, fx, overrides) {
  const theme = fakeTheme("plain");
  const tui = { terminal: { rows: overrides?.rows ?? 32 }, requestRender() {} };
  const session = createWorkbenchSession();
  let size = overrides?.size ?? "maximized";
  const host = {
    toggleSize() {
      view.dispose();
      size = size === "inline" ? "maximized" : "inline";
      view = controller.view(size);
    },
    session, client: signal => fx.daemon.client(signal),
    currentProject: () => fx.project, workingDirectory: () => fx.project, theme, tui, online: true, done: () => pane.dispose(),
    animate: false, clock: { every() { throw new Error("A timer started with animation off"); } }, ...overrides,
  };
  const controller = createWorkbench({
    workspaceAttention: () => workspaceAttention(host.client(new AbortController().signal), host.currentProject()),
    registeredProjects: () => [fx.project, ...host.session.projects],
    ...host,
  });
  let view = controller.view(size);
  const pane = {
    ...controller,
    render: width => view.render(width),
    handleInput: data => view.handleInput(data),
    handleMouse: event => view.handleMouse(event),
  };
  t.after(() => pane.dispose());
  const screen = () => pane.render(106).join("\n");
  async function ready(text) {
    try {
      await until(() => !screen().includes("Loading…") && screen().includes(text), text);
    } catch (error) {
      assert.fail(error.message + "\n" + screen());
    }
  }
  function send(...keys) {
    for (const key of keys) pane.handleInput(key);
  }
  function choose(label) {
    send(f1);
    for (let step = 0; step < MENU_ENTRIES_LIMIT; step++) {
      if (isSelected(screen(), label)) return send(enter);
      send(down);
    }
    assert.fail("No menu entry " + label + "\n" + screen());
  }
  return { pane, tui, session, screen, ready, send, choose };
}
