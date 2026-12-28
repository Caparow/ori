import assert from "node:assert/strict";
import { mkdir, rename } from "node:fs/promises";
import { join } from "node:path";
import { sliceByColumn, stripTerminalSequences, visibleWidth } from "@earendil-works/pi-tui";
import { ActivityService, ArtifactService, Author, Daemon, Event, input, FlowService, ProjectService, TaskService } from "ori-api";
import { browse as browseRegistered, initialRoute, workspaceAttention } from "../dist/ui/browse.js";
import { createWorkbench, createWorkbenchSession } from "../dist/ui/index.js";
import { detailColumns, render } from "../dist/ui/render.js";
import { setImmediate as settle } from "node:timers/promises";
import { fixture, until } from "../../tests/fixture.mjs";

const sdk = import.meta.resolve("@earendil-works/pi-coding-agent");
export const { getThemeByName } = await import(new URL("./modes/interactive/theme/theme.js", sdk));

export const owner = new Author("owner", undefined, undefined);

const EVENT_FIELDS = ["id", "eventId", "project", "taskId", "taskTitle", "taskType", "author", "revision", "recordedAt", "recordedDate",
  "description", "reason", "status", "previousStatus", "previousDisposition", "newStatus", "artifact", "originalOwner", "evidence", "workingRevision", "truncated",
  "cursor", "continuations", "title", "next", "payload"];
let events = 0;

// An event as the daemon serves it, by the owner unless `extra` says otherwise.
export const timelineEvent = (type, extra) =>
  Event.fromPlain({ ...Object.fromEntries(EVENT_FIELDS.map(key => [key, undefined])), type, eventId: "e" + ++events, author: owner, ...extra });

export const LIST_WIDTH = { 80: 76, 100: 55, 140: 89, 200: 133 };

// A screen drawn without a workbench; `row(index)` gives the cells of a list row inside the frame margin.
export function frame(screen, width, height) {
  const { lines, hits, placement } = render(screen, getThemeByName("dark"), width, height);
  assert.equal(lines.length, height);
  const rows = lines.map(stripTerminalSequences);
  assert(rows.every(row => visibleWidth(row) === width));
  for (const hit of hits) {
    assert(hit.x >= 0 && hit.y >= 0 && hit.width > 0 && hit.height > 0);
    assert(hit.x + hit.width <= width && hit.y + hit.height <= height);
  }
  const at = text => {
    const y = rows.findIndex(row => row.includes(text));
    assert(y >= 0, text + "\n" + rows.join("\n"));
    const x = visibleWidth(rows[y].slice(0, rows[y].indexOf(text)));
    return hits.find(h => h.x <= x && x < h.x + h.width && h.y <= y && y < h.y + h.height)?.target;
  };
  const row = index => {
    const hit = hits.find(item => item.target.kind === "row" && item.target.index === index);
    return hit && rows.slice(hit.y, hit.y + hit.height).map(line => sliceByColumn(line, hit.x + 1, hit.width - 1, true)).join("\n");
  };
  return { rows, hits, placement, at, row };
}

export function servedPage(items, nextCursor, nextProject) {
  return { items, nextCursor, nextProject, unavailable: [] };
}

export function projectStatus({ counts, projects, ...fields }) {
  return {
    counts: {
      openTasks: 0n, openDecisions: 0n, blocked: 0n, inProgress: 0n, needsInput: 0n, runningFlows: 0n,
      attention: 0n, states: {}, projects: BigInt(projects.length), activeProjects: 0n, ...counts,
    },
    projects, countsComplete: !projects.some(item => item.error),
    more: { decisionsOpen: false, blocked: false, inProgress: false, needsInput: false, reviews: false },
    decisionsOpen: [], blocked: [], inProgress: [], needsInput: [], recent: [], items: [], priorityItems: [],
    ...fields,
  };
}

export function searchHit(item) {
  return { type_: item.taskType ?? (item.taskId ? "task" : "artifact"), line: 1n, ...item };
}

export function recordSummary(item) {
  const { id, title } = item;
  return {
    tags: [], revision: 1n, archived: false, hasChildren: false, childDone: 0n, childTotal: 0n, needsInput: false, context: false,
    root: { id, title }, ancestorHistorical: false, optionPreviews: [], descTruncated: false, optionsTotal: 0n, freeResponse: true,
    ...item,
  };
}

export function branchCounts(tasks, decisions, openDecisions, artifacts) {
  return { tasks, decisions, openDecisions, artifacts };
}

// A client that serves the given task, decision or timeline items to `browse`.
function served(items, registered) {
  const scoped = (project, projectOrder = []) => (project ? [project] : [...new Set([...projectOrder, ...registered])])
    .flatMap(path => items.filter(item => item.project === path));
  const questions = (project, state, order) => scoped(project, order).filter(item =>
    !state || (state === "answered" ? item.resolution === "answered" : item.resolution !== "answered"));
  const summary = project => ({ project, openDecisions: BigInt(questions(project, "open").length),
    answeredDecisions: BigInt(questions(project, "answered").length), allDecisions: BigInt(scoped(project).length) });
  return {
    projects: { projectStatusJson: async ({ project }) => projectStatus({
      projects: [...new Set(items.map(item => item.project))].map(summary), counts: summary(project),
    }) },
    activity: { timelineJson: async () => servedPage(items) },
    tasks: { taskListJson: async ({ project, parent, root, projectOrder }) => {
      const all = scoped(project, projectOrder);
      const childOf = (child, ancestor) => child.project === ancestor.project && child.parent === ancestor.id;
      const direct = all.filter(item => parent ? item.parent === parent : !root || !all.some(other => childOf(item, other)));
      return servedPage(direct.map(item => recordSummary({ ...item, hasChildren: all.some(child => childOf(child, item)) })));
    } },
    decisions: { taskDecisionsJson: async ({ project, state, projectOrder }) => servedPage(questions(project, state, projectOrder).map(recordSummary)) },
  };
}

// Only Projects needs the registry in daemon order.
export async function browse(client, route, paging) {
  const registered = route.view === "Projects" ? (await client.projects.projectListJson(input(ProjectService.methods.projectlist.In, {}))).projects : [];
  return browseRegistered(client, route, paging, undefined, registered);
}

export async function browsedScreen(route, items, registered, client = served(items, registered)) {
  return {
    presentation: "inline", projects: [undefined], registered, attention: {}, decisions: {}, unreadable: new Set(),
    page: { route, list: await browseRegistered(client, route, undefined, undefined, registered), index: 0, reader: { scroll: 0 }, expanded: false },
    online: true, busy: false, frame: undefined, message: "", footer: [{ id: "open" }, { id: "keys" }, { id: "close-pi" }],
  };
}

// The rows of the left (list) pane of a rendered screen, without the frame.
export function listPane(view, width) {
  const inner = width - 7;
  const left = inner - detailColumns(inner);
  return view.pane.render(width).map(line => {
    if (!stripTerminalSequences(line).startsWith("│ ")) return "";
    const split = width >= 100 && stripTerminalSequences(sliceByColumn(line, left + 3, 1, true)) === "│";
    return sliceByColumn(line, 1, split ? left + 1 : width - 2, true).trimEnd();
  });
}

// Starts a flow on a new in-progress task; with a wait key the flow then waits on it.
export async function startFlow(client, project, title, wait, extra) {
  const task = await add(client, project, title, { status: "in-progress", ...extra });
  const started = await client.flows.flowStartJson(input(FlowService.methods.flowstart.In, { project, task: task.id, author: owner }));
  if (wait) {
    await client.flows.flowAwaitJson(input(FlowService.methods.flowawait.In, {
      project, task: task.id, author: owner, ifRevision: started.flow.revision, waitKey: wait, reason: "Need " + wait, checkpoint: "x",
    }));
  }
  return { task, revision: started.flow.revision };
}

export async function attentionProject(t) {
  const fx = await fixture(t);
  await add(fx.client, fx.project, "Which?", { type: "decision", options: ["a", "b"] });
  await add(fx.client, fx.project, "Stuck", { status: "blocked" });
  return fx;
}

export async function activeTask(t, title) {
  const fx = await fixture(t);
  const task = await add(fx.client, fx.project, title, { status: "in-progress" });
  return { fx, task };
}

export async function openFlow(view) {
  view.send("5");
  await view.ready("[5 Flows]");
  view.send(enter);
  await view.ready("→/Enter open");
}

export async function registerForm(view) {
  await view.ready("Nothing needs you right now");
  view.send("p");
  await view.ready("Enter open");
  view.send(end);
  await view.ready("Register project…");
  view.send(enter);
  await view.ready("Path");
}

export async function savePath(view) {
  view.send("s");
  await view.ready("Save to local path");
}

export async function surveyFlow(client, project) {
  await startFlow(client, project, "Survey run", "access-code");
}

export async function openFiles(view, name) {
  view.send("6");
  await view.ready(name);
}

export async function openAlpha(view) {
  await view.ready("Alpha");
  view.send("4");
  await view.ready("[4 Tasks]");
}

export function addFile(client, project, name, task, bytes) {
  return client.artifacts.artifactAddJson(input(ArtifactService.methods.artifactadd.In, {
    project, task, author: owner, name, filename: name, bytesBase64: Buffer.from(bytes).toString("base64"),
  }));
}

export async function lostProject(fx, name, key) {
  const path = await registerProject(fx, join(fx.dir, name), key);
  await rename(path, path + "-moved");
  return path;
}

export async function moveLedger(project) {
  await rename(join(project, ".ori"), join(project, ".ori-away"));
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
export const isSelected = (screen, text) => screen.split("\n").some(line => {
  const divider = line.endsWith("│") ? line.lastIndexOf(" │ ") : -1;
  const cells = divider < 0 ? [line] : [line.slice(0, divider), line.slice(divider + 3)];
  return cells.some(cell => cell.includes("▌") && (text instanceof RegExp ? text.test(cell) : cell.includes(text)));
});

export const enter = "\r", save = "\x13", esc = "\x1b", back = "\x7f", home = "\x1b[H", end = "\x1b[F", f1 = "\x1bOP", f2 = "\x1bOQ", f4 = "\x1bOS", ctrlR = "\x12";
export const right = "\x1b[C", left = "\x1b[D", down = "\x1b[B", up = "\x1b[A", pageUp = "\x1b[5~", pageDown = "\x1b[6~", tab = "\t", shiftTab = "\x1b[Z";
export const listing = { ...initialRoute(undefined), view: "Tasks" };
const SEARCH_VIEW_MARK = "Search ·";

export async function indexed(client, route, titles) {
  let list;
  await until(async () => {
    list = await browse(client, route);
    return list.warnings.length === 0 && list.rows.length >= titles.length;
  }, "complete search index for " + route.query);
  assert.deepEqual(list.rows.map(row => row.title).sort(), [...titles].sort());
  return list.rows;
}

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

export async function freezeAtLatestEvent(t, { client, project }) {
  const { items: [event] } = await client.activity.timelineJson(input(ActivityService.methods.timeline.In, { project, limit: 1n }));
  t.mock.timers.enable({ apis: ["Date"], now: Date.parse(event.recordedAt) });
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

export function scrollPreview(pane, delta) {
  const width = 106;
  const lines = pane.render(width);
  const y = lines.findIndex(line => line.includes("│", 2) && line.lastIndexOf("│") !== line.indexOf("│", 2));
  assert(y >= 0, lines.join("\n"));
  pane.handleMouse({ type: "wheel", wheelDelta: delta, x: width - 6, y: y + 1, width, height: lines.length });
}

// The events the host sends for a left click on one cell; `held` runs while the button is down.
export function clickCell(pane, cell, held = () => {}) {
  pane.handleMouse({ ...cell, type: "press" });
  held();
  pane.handleMouse({ ...cell, type: "release" });
  pane.handleMouse({ ...cell, type: "click" });
}

// The events the host sends when the pointer moves over `path` with the button down; a moved press ends without a click.
export function dragCells(pane, cell, path) {
  pane.handleMouse({ ...cell, type: "press" });
  const points = path.map(([dx, dy]) => ({ ...cell, x: cell.x + dx, y: cell.y + dy }));
  for (const point of points) pane.handleMouse({ ...point, type: "drag" });
  pane.handleMouse({ ...points.at(-1), type: "release" });
}

export function fakeClock() {
  const clock = {
    callbacks: [],
    intervals: [],
    every(callback, ms) {
      clock.callbacks.push(callback);
      clock.intervals.push(ms);
      return () => { clock.callbacks = clock.callbacks.filter(item => item !== callback); };
    },
    tick() { for (const callback of [...clock.callbacks]) callback(); },
  };
  return clock;
}

export const SELECTION = { background: SELECTION_BACKGROUND };

// A read may leave the visible rows unchanged while it or a follow-up is in flight.
export function trackedUI(t, fx, overrides) {
  let pending = 0;
  const reads = [];
  const client = overrides?.client ?? (signal => fx.daemon.client(signal));
  const view = ui(t, fx, { ...overrides, client: signal => new Proxy(client(signal), {
    get(target, service) {
      return new Proxy(target[service], {
        get(api, method) {
          return async (...args) => {
            pending++;
            reads.push(method);
            try {
              return await api[method](...args);
            } finally {
              pending--;
            }
          };
        },
      });
    },
  }) });
  async function idle() {
    await until(async () => {
      const before = reads.length;
      await settle();
      return pending === 0 && before === reads.length && !view.screen().includes("Loading…");
    }, "completed workbench requests");
  }
  return { ...view, reads, idle };
}

export function ui(t, fx, overrides) {
  const theme = fakeTheme("plain");
  const tui = { terminal: { rows: overrides?.rows ?? 32 }, requestRender() {} };
  let size = overrides?.size ?? "maximized";
  const host = {
    toggleSize() {
      view.dispose();
      size = size === "inline" ? "maximized" : "inline";
      view = controller.view(size);
    },
    session: createWorkbenchSession(), client: signal => fx.daemon.client(signal),
    currentProject: () => fx.project, projectResolved: true, workingDirectory: () => fx.project, theme, tui, online: true, done: () => pane.dispose(),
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
  return { pane, tui, session: host.session, screen, ready, send, choose };
}
