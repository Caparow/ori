import assert from "node:assert/strict";
import { execFileSync } from "node:child_process";
import { createHash } from "node:crypto";
import { mkdir, mkdtemp, readFile, readdir, realpath, rm, writeFile } from "node:fs/promises";
import { tmpdir } from "node:os";
import { join, resolve } from "node:path";
import { startDaemon, stopProcess } from "./support/daemon.mjs";
import { TOUCH_VIEWPORT_WIDTH } from "./support/design.mjs";
import { mousePress, pressKey } from "./support/input.mjs";
import { OWNER, pageProbes } from "./support/page.mjs";
import { adminApi, finishSuite, methodPath, portalSession, registerProject, TOUCH_HEIGHT } from "./support/portal.mjs";

const output = process.argv[3];
const directory = await realpath(await mkdtemp(join(tmpdir(), "ori-portal-export-")));
const session = portalSession(directory);
const { cdp, evaluate, wait, navigate } = session;
const { attr, exists, shown, gone, visible, node, text, contains, ready } = pageProbes(evaluate, wait);
const click = selector => mousePress(cdp, evaluate, wait, selector);
const press = (key, modifiers) => pressKey(cdp, key, modifiers);
const js = JSON.stringify;
const frame = () => evaluate("new Promise(resolve=>requestAnimationFrame(()=>requestAnimationFrame(()=>resolve(true))))");

const project = join(directory, "beacon");
const other = join(directory, "ori-core");
const bytes = Buffer.alloc(256 * 1024, Buffer.from([0, 255, 13, 10, 128, 9]));
const childBytes = Buffer.from("Evidence from the child task");
const missingLink = "missing.bin";
const rootTitle = "Verify v2.4 release evidence & retry timeout handling";
const childTitle = "Connection pool leaks sockets after 502 burst";
const secondTitle = "Telemetry pipeline cutover";
const archivedTitle = "Legacy XML webhook adapter";

async function seed(api) {
  await registerProject(api, project, "BCN");
  await registerProject(api, other, "ORI");
  const add = async (title, fields) => (await api("task_add", { project, title, author: OWNER, type: "task", ...fields })).id;
  const root = await add(rootTitle, { status: "in-progress" });
  const child = await add(childTitle, { parent: root, type: "defect" });
  const second = await add(secondTitle, { type: "milestone" });
  const archived = await add(archivedTitle, {});
  await api("task_archive", { project, task: archived, archive_disposition: "completed", author: OWNER });
  const foreign = await add("Unify Web Portal & TUI interaction model", { project: other });
  await api("artifact_add", { project, task: root, name: "report", filename: "report.bin",
    bytes_base64: bytes.toString("base64"), author: OWNER });
  const file = join(project, missingLink);
  await writeFile(file, childBytes);
  await api("artifact_link", { project, task: child, name: missingLink, location: missingLink, author: OWNER });
  await rm(file);
  await api("task_update", { project, task: root, author: OWNER, tags: ["release"] });
  const items = await Promise.all([second, root].map(async task => ({
    task, if_revision: (await api("task_show", { project, task })).revision,
  })));
  return { root, child, second, archived, foreign, items };
}

const trigger = "[data-bulk=export]";
const panel = "#bulk-export-panel";
const close = "[data-export-close]";
const cancel = "[data-export-cancel]";
const option = format => "[data-export-format=" + format + "]";
const pick = id => ".bulk-check input[aria-label$=" + js(" · " + id) + "]";
const focus = selector => node(selector, "focus()");
const focused = selector => ready(selector + ":focus");
const view = mode => click("[data-task-view=" + mode + "]");
const endpoint = "/admin/api/tasks/export";
const formats = ["summary", "handoff", "snapshot"];
const url = (base, params) => base + "?" + new URLSearchParams(params);
const mockUrl = new URL("../docs/ui/design-mock.html", import.meta.url).href;
const portal = base => url(base, { project, tab: "tasks" });
const sha256 = data => createHash("sha256").update(data).digest("hex");

async function capture(name) {
  if (!output) return;
  await wait(() => evaluate(`!document.getAnimations().some(a => a.playState === "running" &&
    a.effect.getTiming().iterations !== Infinity)`), "Finite transitions finish before " + name);
  const { data } = await cdp("Page.captureScreenshot", { format: "png" });
  await writeFile(join(output, "export-" + name + ".png"), Buffer.from(data, "base64"));
}

async function scope(base, fixture, all, mock) {
  await session.layout(1280, 900, "light");
  await navigate(mock ? mockUrl : all ? url(base, { view: "tasks" }) : portal(base));
  if (mock) {
    await ready("#web-main [data-kpi]");
    if (await evaluate("document.documentElement.dataset.theme") !== "light") await click("#btn-theme");
    await click("#web-sidebar " + (all ? "[data-nav=tasks]" : '[data-open-proj$="/beacon"]'));
  }
  await shown(".bulk-select");
  assert(!await exists(trigger + "," + panel));
  await click(".bulk-select");
  await shown(trigger + ":disabled");
  assert(await exists("[data-bulk=edit] + " + trigger + " + " + panel + " + [data-bulk=delete]"));
  const second = pick(mock ? "BCN-M-5" : fixture.second);
  await click(second);
  await click(pick(fixture.root));
  await contains(".bulk-count", "2 selected");
  await shown(trigger + ":enabled");
  if (all) assert(await node(pick(fixture.foreign), "disabled"));
  else assert(!await exists(pick(fixture.foreign)));
}

async function checkOpen() {
  await shown(panel + ":popover-open");
  assert.equal(await attr(trigger, "aria-expanded"), "true");
  assert.equal(await attr(trigger, "aria-controls"), panel.slice(1));
  assert.equal(await attr(trigger, "aria-haspopup"), null);
  assert.equal(await attr(panel, "role"), "region");
  assert.equal(await attr(panel, "aria-label"), "Export selected tasks");
  assert.equal(await text(".bulk-export-summary"), "Export 2 selected · " + await text(".bulk-project"));
  assert.equal(await text(".bulk-export-scope"), "Includes full subtrees and decisions, even if collapsed, filtered, or unloaded.");
  assert.deepEqual(await evaluate("[...document.querySelectorAll('[data-export-format]')].map(e=>e.dataset.exportFormat)"), formats);
  assert.match(await text(option("snapshot")), /unzip.*ori project import/i);
  await focused(option("summary"));
}

async function checkClosed() {
  await shown(trigger + '[aria-expanded="false"]');
  assert(!await visible(panel));
  await contains(".bulk-count", "2 selected");
}

async function keyboard() {
  await focus(trigger);
  await press("ArrowDown");
  await checkOpen();
  await press("Tab", 8);
  await focused(close);
  await press("Tab", 8);
  await focused(trigger);
  await checkClosed();
  await press("ArrowDown");
  await checkOpen();
  assert.equal(await text(".bulk-export-summary"), "Export 2 selected · beacon");
  for (const [key, format] of [["ArrowUp", "snapshot"], ["ArrowDown", "summary"], ["ArrowDown", "handoff"],
    ["End", "snapshot"], ["Home", "summary"]]) {
    await press(key);
    await focused(option(format));
  }
  await press("Tab", 8);
  await focused(close);
  for (const format of formats) {
    await press("Tab");
    await focused(option(format));
  }
  await press("Tab");
  await focused("[data-bulk=delete]");
  await checkClosed();
  await press("Tab", 8);
  await focused(trigger);
  await press(" ");
  await checkOpen();
  await press("Escape");
  await checkClosed();
  await focused(trigger);
  await press("Enter");
  await checkOpen();
  await click(close);
  await checkClosed();
  await focused(trigger);
}

async function offsets() {
  await frame();
  return evaluate(`(()=>{
    const bar=document.querySelector(".bulk-bar");
    const head=document.querySelector(".swim-axis,.task-table thead");
    const style=getComputedStyle(head);
    return {bar:bar.offsetHeight, bulk:style.getPropertyValue("--bulk-height"),
      selection:style.getPropertyValue("--selection-height"), top:style.top, sticky:style.position};
  })()`);
}

async function geometry(width, mock) {
  const layout = await evaluate(`(()=>{
    const bar=document.querySelector(".bulk-bar"), panel=bar.querySelector("#bulk-export-panel");
    const controls=[...bar.querySelectorAll("button")].filter(b=>b.checkVisibility()).map(b=>{
      const r=b.getBoundingClientRect(), target=document.elementFromPoint(r.x+r.width/2,r.y+r.height/2);
      return {label:b.innerText, format:b.hasAttribute("data-export-format"), hit:b.contains(target), ...r.toJSON()};
    });
    return {bar:bar.getBoundingClientRect().toJSON(),panel:panel.getBoundingClientRect().toJSON(), controls,
      overflow:[document.documentElement,bar,panel].some(e=>e.scrollWidth>e.clientWidth),
      button:bar.querySelector("[data-bulk=export]").offsetHeight};
  })()`);
  const { panel: box, bar, controls } = layout;
  const where = (mock ? "Mock" : "Portal") + " at " + width + ": " + js(layout);
  assert(!layout.overflow && box.left >= 0 && box.right <= width && box.top >= 0 && box.bottom <= 900, where);
  assert.equal(controls.filter(c => c.format).length, 3, where);
  assert(controls.every(c => c.hit && (!c.format || c.height >= 44)), where);
  if (width <= TOUCH_VIEWPORT_WIDTH) {
    assert(box.bottom <= bar.top && bar.bottom <= 900 + 1, where);
    for (const [index, a] of controls.entries()) {
      assert(a.width >= TOUCH_HEIGHT && a.height >= TOUCH_HEIGHT, where);
      for (const b of controls.slice(index + 1)) {
        assert(Math.max(a.left - b.right, b.left - a.right, a.top - b.bottom, b.top - a.bottom) >= 8, where);
      }
    }
  } else {
    assert.equal(layout.button, 26, where);
  }
}

async function layouts(mock, all) {
  for (const mode of ["kanban", "table", "swimlanes"]) {
    await view(mode);
    await contains(".bulk-count", "2 selected");
    await shown(trigger + ":enabled");
    if (mode === "kanban") continue;
    for (const width of mode === "table" ? [1280] : [320, 520, 760, 888, 1280]) {
      await session.viewport(width, 900);
      const before = await offsets();
      assert.equal(before.sticky, "sticky");
      if (!mock) assert.equal(before.bulk, before.bar + "px");
      await focus(trigger);
      await press("Enter");
      await checkOpen();
      assert.deepEqual(await offsets(), before);
      if (mode === "swimlanes") {
        await checkPanelContents(".bulk-export-head", ".bulk-export-scope");
        await checkPanelContents(".bulk-export-scope", option("summary"));
        await capture((all ? "all-" : "project-") + width + (mock ? "-mock" : "-portal"));
        await geometry(width, mock);
      }
      await press("Escape");
      await checkClosed();
      assert.deepEqual(await offsets(), before);
    }
  }
  await view("tree");
}

// Allow delayed fetches to settle even after an abort so stale continuations are observable.
function observe(endpoint) {
  if (location.protocol === "file:") return;
  const send = window.fetch;
  const source = window.EventSource;
  const probe = window.probe = { manual: false, count: 0, urls: new Set(), clicks: [] };
  document.addEventListener("click", event => {
    if (event.target.closest("[data-export-format]")) probe.started = performance.now();
  }, true);
  window.EventSource = class extends source {
    constructor(...args) {
      super(...args);
      probe.events = this;
    }
  };
  const create = URL.createObjectURL;
  URL.createObjectURL = blob => {
    const url = create(blob);
    probe.urls.add(url);
    return url;
  };
  const revoke = URL.revokeObjectURL;
  URL.revokeObjectURL = url => {
    probe.urls.delete(url);
    revoke(url);
  };
  const click = HTMLAnchorElement.prototype.click;
  HTMLAnchorElement.prototype.click = function () {
    if (this.download) probe.clicks.push(this.download);
    return click.call(this);
  };
  window.fetch = async (path, options) => {
    if (path !== endpoint) return send(path, options);
    probe.count++;
    probe.signal = options.signal;
    if (probe.manual) {
      probe.pending = Promise.withResolvers();
      return probe.pending.promise;
    }
    const response = await send(path, options);
    probe.digest = response.clone().arrayBuffer().then(async data =>
      new Uint8Array(await crypto.subtle.digest("SHA-256", data)).toHex());
    return response;
  };
}

async function destination(name) {
  const path = join(directory, name);
  await mkdir(path);
  await cdp("Browser.setDownloadBehavior", { behavior: "allow", downloadPath: path });
  return path;
}

function checkArchive(file, format) {
  const manifest = format === "handoff" ? "handoff.md" : "snapshot.jsonl";
  const report = "files/000001/data.bin";
  const linked = "files/000002/data.bin";
  const result = execFileSync("python3", ["-c", `
from hashlib import sha256
import json, sys, zipfile
with zipfile.ZipFile(sys.argv[1]) as archive:
    print(json.dumps([archive.namelist(), archive.read(sys.argv[2]).decode(),
                      [sha256(archive.read(path)).hexdigest() for path in sys.argv[3:]]]))
`, file, manifest, report, linked], { encoding: "utf8" });
  const [names, content, hashes] = JSON.parse(result);
  assert.deepEqual(names.sort(), [manifest, report, linked].sort());
  assert.deepEqual(hashes, [sha256(bytes), sha256(childBytes)]);
  if (format === "snapshot") {
    const [header, ...rows] = content.trimEnd().split("\n").map(line => JSON.parse(line));
    assert.deepEqual(header, { version: 1 });
    const entries = rows.filter(row => row.record === "entry");
    assert.deepEqual(entries.map(row => row.title).sort(), [rootTitle, childTitle, secondTitle].sort());
    assert.equal(entries.find(row => row.title === childTitle).parent, entries.find(row => row.title === rootTitle).id);
  }
  return content;
}

async function snapshotToast(count, name) {
  const toast = "#toasts .toast:last-child";
  const message = "Exported Snapshot for " + count + " selected (full subtrees included). Unzip before running ori project import.";
  await contains(toast, message);
  assert.equal(await node(toast, "firstChild.textContent"), message);
  assert(await evaluate(`(()=>{
    const el=document.querySelector(${js(toast)}), box=el.getBoundingClientRect();
    return innerWidth===320 && box.left>=0 && box.right<=innerWidth && box.top>=0 && box.bottom<=innerHeight &&
      el.scrollWidth<=el.clientWidth && el.scrollHeight<=el.clientHeight;
  })()`));
  await capture(name + "-snapshot-320");
  await session.viewport(1280, 900);
}

async function downloads(fixture, all) {
  const path = await destination(all ? "workspace" : "project");
  for (const format of formats) {
    const filename = "ori-" + format + (format === "summary" ? ".md" : ".zip");
    const file = join(path, filename);
    const label = format[0].toUpperCase() + format.slice(1);
    if (format === "snapshot") await session.viewport(320, 900);
    const requests = await session.captureRequests(async () => {
      await click(trigger);
      await checkOpen();
      await click(option(format));
      await contains("#toasts", "Exported " + label + " for 2 selected (full subtrees included).");
      if (format === "snapshot") await snapshotToast(2, all ? "all-portal" : "project-portal");
      await checkClosed();
      await focused(trigger);
    });
    const posts = requests.filter(r => r.url.endsWith(endpoint));
    assert.equal(posts.length, 1);
    assert.equal(posts[0].method, "POST");
    assert.deepEqual(JSON.parse(posts[0].postData), { project, format, items: fixture.items });
    await wait(async () => (await readdir(path)).includes(filename), "Chrome saves " + filename);
    const data = await readFile(file);
    assert.equal(sha256(data), await evaluate("probe.digest"));
    const content = format === "summary" ? data.toString() : checkArchive(file, format);
    assert(content.includes(secondTitle) && content.includes(childTitle) && content.includes(sha256(bytes)));
    assert(!content.includes(archivedTitle) && content.includes(missingLink));
    console.log(all ? "All tasks" : "Project Tasks", filename, data.length, sha256(data));
  }
  assert.deepEqual(await evaluate("probe.clicks"), ["ori-summary.md", "ori-handoff.zip", "ori-snapshot.zip"]);
  assert.equal(await evaluate("probe.urls.size"), 3);
  await evaluate("dispatchEvent(new PageTransitionEvent('pagehide', {persisted:true}))");
  assert.equal(await evaluate("probe.urls.size"), 0);
  await evaluate("dispatchEvent(new PageTransitionEvent('pageshow', {persisted:true}))");
}

async function disabledSelection(hint) {
  await contains(".bulk-hint", hint);
  for (const key of ["edit", "delete", "export"]) assert(await node("[data-bulk=" + key + "]", "disabled"));
}

async function gating(api, fixture) {
  await click("[data-bulk=clear]");
  await click(pick(fixture.child));
  await click(trigger);
  await click(option("handoff"));
  await contains(alert, missingLink);
  await contains(alert, fixture.child);
  await contains(alert, "Summary");
  await checkRefusal();
  assert.deepEqual(await evaluate("probe.clicks"), []);
  await capture("missing-file");
  await press("Escape");
  const fold = "[data-task-id=" + fixture.root + "] .disc";
  await click(fold);
  await disabledSelection("1 hidden.");
  await click(fold);
  await shown(trigger + ":enabled");
  const search = ".tree-tools input[type=text]";
  const type = value => evaluate(`(()=>{
    const input=document.querySelector(${js(search)});
    input.value=${js(value)};
    input.dispatchEvent(new Event("input",{bubbles:true}));
  })()`);
  const list = await session.interceptRequests("*" + methodPath("task_list"), () => "hold");
  try {
    await click(trigger);
    await type("Telemetry");
    await wait(list.held, "Pending task filter");
    assert(!await visible(panel));
    assert(await node(trigger, "disabled"));
  } finally {
    await list.remove();
  }
  await disabledSelection("1 hidden.");
  await type("");
  await shown(trigger + ":enabled");
  await destination("hidden");
  await evaluate("probe.manual=true");
  await click(trigger);
  await click(option("summary"));
  await busy();
  await click(fold);
  await disabledSelection("1 hidden.");
  await focus("[data-bulk=done]");
  await response(200, markdown, "data");
  await focused("[data-bulk=drop]");
  await contains(".bulk-count", "1 selected");
  assert(!await visible(panel));
  await click(fold);
  await view("kanban");
  await session.viewport(390, 844);
  await click(".swim-narrow-btn[data-status=in-progress]");
  await disabledSelection("1 hidden.");
  await click('.swim-narrow-btn[data-status=""]');
  await shown(trigger + ":enabled");
  await session.viewport(1280, 900);
  await view("tree");
  await click(trigger);
  await api("task_update", { project, task: fixture.child, author: OWNER, title: "Revised child" });
  await disabledSelection("1 stale.");
  assert(!await visible(panel));
  await focused("[data-bulk=drop]");
  await click("[data-bulk=drop]");
  await contains(".bulk-count", "0 selected");
}

async function archiveAndFiles(base, fixture) {
  await navigate(url(base, { project, filter: "archived" }));
  await click(".bulk-select");
  await click(pick(fixture.archived));
  await contains(".bulk-hint", "Archived tasks cannot be edited.");
  assert(await node("[data-bulk=edit]", "disabled"));
  assert(!await node("[data-bulk=delete]", "disabled"));
  await click(trigger + ":enabled");
  assert.equal(await text(".bulk-export-summary"), "Export 1 selected (1 archived) · beacon");
  await press("Escape");
  for (const drawer of [false, true]) {
    const params = drawer ? { project, tproject: project, task: fixture.root, dtab: "files" } : { project, tab: "files" };
    const scope = drawer ? "#modal " : "#view ";
    await navigate(url(base, params));
    await click(scope + ".bulk-select");
    await shown(scope + ".file-row .bulk-check input");
    assert(!await exists(trigger + "," + panel));
  }
}

async function subscriptions() {
  const counts = await evaluate(`(async()=>{
    const {createSelection,emptySelection}=await import("/admin/selection.js");
    const root=document.createElement("div"), listeners=new Set(), counts=[];
    const ui={live:{online:()=>true,onStatus(fn){listeners.add(fn);return ()=>listeners.delete(fn)}}};
    const bulk=createSelection(ui,root,emptySelection(),null);
    root.append(bulk.select,bulk.bar);
    for(const act of [()=>bulk.start(false),()=>root.querySelector("[data-bulk=done]").click(),
      ()=>bulk.start(false),()=>bulk.dispose()]){
      act();
      counts.push(listeners.size);
    }
    return counts;
  })()`);
  assert.deepEqual(counts, [1, 0, 1, 0]);
}

const progressDelayMs = 250;
const status = panel + ' [role=status]';
const alert = panel + " .refusal";
const network = state => evaluate("probe.events.dispatchEvent(new Event(" + js(state) + "))");
const response = (status, headers, body) => evaluate(
  `probe.pending.resolve(new Response(${js(body)},${js({ status, headers })}))`);
const markdown = { "Content-Type": "text/markdown", "Content-Length": "4" };

async function busy() {
  await focused(cancel);
  assert(Math.ceil(await evaluate("performance.now() - probe.started")) >= progressDelayMs);
  assert.equal(await attr(status, "aria-live"), "polite");
  await contains(status, "Preparing Summary");
  assert(await exists(option("summary") + '[aria-busy="true"]'));
  assert(!await exists("[data-export-format]:enabled,.bulk-check input:enabled,.bulk-bar [data-bulk]:not([data-bulk=done]):enabled"));
  assert(await exists("[data-bulk=done]:enabled"));
  assert.equal(await evaluate("probe.signal.aborted"), false);
}

async function cancelled() {
  assert(await evaluate("probe.signal.aborted"));
  await contains(status, "Export cancelled.");
  await focused(option("summary"));
  await checkPanelContents(option("summary"), "[role=status]");
  await contains(".bulk-count", "2 selected");
  assert(!await visible(alert));
}

async function cancelWhileUnavailable(api, fixture) {
  const fold = "[data-task-id=" + fixture.root + "] .disc";
  await press("Escape");
  await click(pick(fixture.child));
  for (const reason of ["offline", "folded", "stale"]) {
    for (const action of ["Cancel", "Escape"]) {
      await click(trigger);
      await click(option("summary"));
      await busy();
      const requests = await evaluate("probe.count");
      if (reason === "offline") {
        await network("error");
        await session.viewport(520, 440);
        await frame();
      } else if (reason === "folded") await click(fold);
      else await api("task_update", { project, task: fixture.child, title: "Revised before " + action, author: OWNER });
      if (reason !== "offline") await disabledSelection(reason === "folded" ? "1 hidden." : "1 stale.");
      if (action === "Cancel") await click(cancel);
      else await press("Escape");
      assert(await evaluate("probe.signal.aborted"));
      await shown(status);
      await contains(status, "Export cancelled.");
      await focused(close);
      await checkPanelContents(close, "[role=status]");
      assert(!await exists("[data-export-format]:enabled"));
      await contains(".bulk-count", "3 selected");
      await response(200, markdown, "late");
      if (reason === "offline") {
        await session.viewport(1280, 900);
        const retained = action === "Cancel" ? close : "[data-bulk=done]";
        if (retained !== close) await focus(retained);
        await network("open");
        await shown(option("summary") + ":enabled");
        await focused(retained);
        await contains(status, "Export cancelled.");
        assert.equal(await evaluate("probe.count"), requests);
        await click(option("summary"));
        await busy();
        await press("Escape");
        await focused(option("summary"));
        await response(200, markdown, "late");
      } else {
        await shown("[data-bulk=drop]:enabled");
      }
      await press("Escape");
      await gone(panel + ":popover-open");
      if (reason === "folded") await click(fold);
      if (reason === "stale") {
        await click("[data-bulk=drop]");
        await click(pick(fixture.child));
      }
      await shown(trigger + ":enabled");
      assert.deepEqual(await evaluate("probe.clicks"), []);
      assert.equal(await evaluate("probe.count"), reason === "offline" ? requests + 1 : requests);
    }
  }
  await click(pick(fixture.child));
  await click(trigger);
}

async function checkBusyAnchor() {
  await frame();
  const gap = await evaluate(`document.querySelector("#bulk-export-panel").getBoundingClientRect().top -
    document.querySelector("[data-bulk=export]").getBoundingClientRect().bottom`);
  assert(Math.abs(gap - 6) <= 1, "Export panel gap " + gap);
}

async function cancellation(api, fixture) {
  await click(trigger);
  await network("error");
  await shown(trigger + ":disabled");
  assert(!await visible(panel));
  await focused("[data-bulk=done]");
  await network("open");
  await click(trigger + ":enabled");
  await evaluate("probe.manual=true");
  await click(option("summary"));
  await busy();
  assert.equal(await node(cancel, "offsetHeight"), 26);
  await checkBusyAnchor();
  await capture("preparing");
  await network("error");
  await shown("#banner");
  await busy();
  await checkBusyAnchor();
  await network("open");
  await ready("#banner[hidden]");
  await checkBusyAnchor();
  await click(cancel);
  await cancelled();

  await evaluate("probe.previous=probe.pending;void 0");
  await click(option("summary"));
  await evaluate(`probe.previous.resolve(new Response("late",{headers:${js(markdown)}}))`);
  await busy();
  await evaluate(`probe.pending.resolve(new Response(new ReadableStream({start(c){probe.stream=c}}),
    {headers:{"Content-Type":"text/markdown","Content-Length":"1500"}}))`);
  await contains(status, "Downloading Summary");
  await contains(status, "1.5 KB");
  await session.viewport(320, 900);
  await frame();
  await geometry(320, false);
  await capture("downloading");
  await session.viewport(320, 440);
  await frame();
  await press("Escape");
  await cancelled();
  await capture("cancelled-320");
  await evaluate("probe.stream.enqueue(new Uint8Array(1500));probe.stream.close()");
  await session.viewport(1280, 900);
  await frame();
  await focused(option("summary"));
  assert(!await visible(cancel));

  await cancelWhileUnavailable(api, fixture);
  for (const leave of ["pagehide", "done", "route"]) {
    await click(option("summary"));
    await busy();
    if (leave === "pagehide") {
      await evaluate("dispatchEvent(new PageTransitionEvent('pagehide',{persisted:true}))");
      await evaluate("dispatchEvent(new PageTransitionEvent('pageshow',{persisted:true}))");
      await checkClosed();
    } else {
      await click(leave === "done" ? "[data-bulk=done]" : '#sidebar [data-focus="view:flows"]');
      await gone(trigger);
    }
    assert(await evaluate("probe.signal.aborted"), leave);
    await response(200, markdown, "late");
    await frame();
    assert.deepEqual(await evaluate("probe.clicks"), []);
    assert(!await exists("#toasts .toast"));
    if (leave === "done") {
      await click(".bulk-select");
      for (const { task } of fixture.items) await click(pick(task));
    }
    if (leave !== "route") await click(trigger + ":enabled");
  }
}

async function refusals(api, fixture) {
  await evaluate("probe.manual=true");
  await click(trigger);
  const message = "Missing " + fixture.root + " report.bin";
  const fix = "Deselect the task or export Summary.";
  const conflict = js({ code: "conflict", message, fix, detail: null });
  const missing = js({ code: "not_found", message, fix, detail: null });
  const json = { "Content-Type": "application/json" };
  const cases = [
    [409, json, conflict], [404, json, missing], [500, {}, "Internal Server Error"],
    [206, markdown, "part"], [200, { "Content-Type": "text/html", "Content-Length": "4" }, "html"],
    [200, { "Content-Type": "text/markdown" }, "data"], [200, markdown, "cut"],
  ];
  let attempts = 0;
  for (const [code, headers, body] of cases) {
    await click(option("summary"));
    await response(code, headers, body);
    await contains(alert, headers === json ? message : code === 500 ? "HTTP 500" : "incomplete or unexpected export");
    if (headers === json) await contains(alert, fix);
    await checkRefusal();
    await contains(".bulk-count", "2 selected");
    assert.equal(await evaluate("probe.count"), ++attempts);
  }
  const refresh = await session.interceptRequests("*" + methodPath("project_status"), () => "hold");
  try {
    await click(option("summary"));
    await evaluate('probe.pending.reject(new TypeError("Network failure"))');
    await contains(alert, "Ori daemon is not reachable.");
    await shown("#banner");
    await focused(close);
    assert(!await exists("[data-export-format]:enabled"));
    await capture("offline");
    await wait(refresh.held, "Network failure prompts a live refresh");
  } finally {
    await refresh.remove();
  }
  await shown(option("summary") + ":enabled");
  await checkRefusal();
  assert.equal(await evaluate("probe.count"), ++attempts);
  assert.deepEqual(await evaluate("probe.clicks"), []);
  await click(option("summary"));
  await response(200, { ...markdown, "Content-Disposition": 'attachment; filename="../unsafe.txt"' }, "data");
  await checkClosed();
  await focused(trigger);
  assert.deepEqual(await evaluate("probe.clicks"), ["ori-summary.md"]);
  assert.equal(await evaluate("probe.count"), ++attempts);
  await click(trigger);
  await click(option("handoff"));
  await api("task_update", { project, task: fixture.second, title: "Updated cutover", author: OWNER });
  await disabledSelection("1 stale.");
  assert(!await evaluate("probe.signal.aborted"));
  await response(409, json, conflict);
  await contains(alert, message);
  await focused(close);
  assert(!await exists("[data-export-format]:enabled"));
  await capture("conflict");
  await network("error");
  await contains(alert, fix);
  await network("open");
  await contains(alert, message);
  assert.equal(await evaluate("probe.count"), ++attempts);
}

async function checkPanelContents(first, second) {
  await frame();
  const state = await evaluate(`(()=>{
    const panel=document.querySelector("#bulk-export-panel"), box=panel.getBoundingClientRect();
    const [first,second]=${js([first,second])}.map(s=>panel.querySelector(s).getBoundingClientRect());
    const inside=r=>r.top>=Math.max(box.top,0) && r.bottom<=Math.min(box.bottom,innerHeight) &&
      r.left>=Math.max(box.left,0) && r.right<=Math.min(box.right,innerWidth);
    return {first:inside(first),second:inside(second),separate:first.bottom<=second.top};
  })()`);
  assert.deepEqual(state, { first: true, second: true, separate: true }, first + " above " + second);
}

async function checkRefusal() {
  await focused(close);
  const role = panel + " [role=alert]";
  assert.equal(await evaluate("document.querySelectorAll(" + js(role) + ").length"), 1);
  assert(!await exists(role + " [role=alert]"));
  assert(await exists(alert + "[role=alert]," + role + " .refusal"));
  await checkPanelContents(close, ".refusal b");
  assert.equal(await node(panel, "scrollTop"), 0);
}

async function noticeActions(base, api, fixture, mock) {
  await scope(base, fixture, false, mock);
  const child = pick(mock ? "BCN-D-3" : fixture.child);
  const dialog = '[data-dialog^="bulk-"]';
  const filter = value => evaluate(`(()=>{
    const input = document.querySelector("#inp-task-q");
    input.value = ${js(value)};
    input.dispatchEvent(new Event("input", { bubbles: true }));
  })()`);
  await click("[data-bulk=clear]");
  for (const notice of [alert, status]) {
    for (const action of ["edit", "delete", "clear", "uncheck", "drop"]) {
      if (!await node(child, "checked")) await click(child);
      await click(trigger);
      if (notice === alert) {
        await click(option(mock ? "snapshot" : "handoff"));
        await checkRefusal();
      } else {
        if (!mock) await evaluate("probe.manual=true");
        await click(option("summary"));
        await press("Escape");
        await focused(option("summary"));
        await contains(status, "Export cancelled.");
        if (!mock) await response(200, markdown, "late");
        await press("Tab", 8);
        await focused(close);
      }
      if (action === "edit") {
        await press("Tab", 8);
        await focused(trigger);
        assert(await visible(notice), "Reverse Tab keeps the notice");
        await press("Tab", 8);
      } else if (action === "uncheck") {
        const root = pick(fixture.root);
        await focus(root);
        await press(" ");
        await contains(".bulk-count", "2 selected");
        assert(await visible(notice));
        await press(" ");
        await focus(child);
      } else {
        if (action === "drop") {
          if (mock) await filter("Telemetry");
          else await api("task_update", { project, task: fixture.child, author: OWNER,
            title: notice === alert ? "Revised after refusal" : "Revised after cancellation" });
          await disabledSelection(mock ? "1 hidden." : "1 stale.");
        }
        await focus("[data-bulk=" + action + "]");
      }
      await focused(action === "uncheck" ? child : "[data-bulk=" + action + "]");
      await contains(".bulk-count", "1 selected");
      assert(await visible(notice), "Notice retained before " + action);
      await press(action === "uncheck" ? " " : "Enter");
      if (action === "edit" || action === "delete") {
        await shown(dialog);
        assert(!await exists(panel + ":popover-open"));
        await press("Escape");
        await gone(dialog);
        await contains(".bulk-count", "1 selected");
      } else {
        await contains(".bulk-count", "0 selected");
        assert.doesNotMatch(await text(".bulk-export-summary"), /·\s*$/);
      }
      assert(!await visible(panel));
      assert.equal(await attr(trigger, "aria-expanded"), "false");
      if (mock && action === "drop") await filter("");
    }
  }
}

async function longRefusal(base, fixture, all, mock) {
  await scope(base, fixture, all, mock);
  const child = pick(mock ? "BCN-D-3" : fixture.child);
  const name = (all ? "all-" : "project-") + "refusal-";
  const details = alert + " summary";
  const done = "[data-bulk=done]";
  const state = offline => mock ? evaluate(`(()=>{
    const sim=document.querySelector("#sim-state");
    sim.value=${js(offline ? "offline" : "live")};
    sim.dispatchEvent(new Event("change",{bubbles:true}));
  })()`) : network(offline ? "error" : "open");
  async function reconnect(target) {
    const message = await text(alert);
    const requests = !mock && await evaluate("probe.count");
    for (const offline of [true, false]) {
      await state(offline);
      if (target === close && offline) await checkRefusal();
      else await focused(target);
      assert.equal(await text(alert), message);
      assert.equal(await exists("[data-export-format]:enabled"), !offline);
      if (!mock) assert.equal(await evaluate("probe.count"), requests);
    }
  }

  await click(child);
  await view("swimlanes");
  for (const width of [320, 520, 1280]) {
    await session.viewport(width, 900);
    const before = await offsets();
    await click(trigger);
    await click(option(mock ? "snapshot" : "handoff"));
    await contains(alert, mock ? "envoy-502-trace (r1)" : missingLink);
    await checkRefusal();
    assert.deepEqual(await offsets(), before);
    if (width > TOUCH_VIEWPORT_WIDTH) {
      assert.equal(await evaluate('getComputedStyle(document.querySelector("#bulk-export-panel")).maxHeight'), "460px");
    }
    await capture(name + width + (mock ? "-mock" : "-portal"));
    await press("Tab");
    await focused(details);
    await press("Enter");
    await shown(alert + " details[open]");
    await reconnect(details);
    assert(await exists(alert + " details[open]"));
    await press("Tab");
    await focused(option("summary"));
    await press("End");
    await focused(option("snapshot"));
    await reconnect(close);
    await checkRefusal();
    await focus(done);
    await reconnect(done);
    await contains(".bulk-count", "3 selected");
    if (width === 1280) {
      if (!mock) await destination(name + "retry");
      await focus(close);
      await press("Tab");
      await focused(details);
      await press("Tab");
      await focused(option("summary"));
      await press("Enter");
      await contains("#toasts", "Exported Summary for 3 selected (full subtrees included).");
      await focused(trigger);
    } else {
      await press("Escape");
    }
    assert(!await visible(panel));
    assert.deepEqual(await offsets(), before);
  }
  await contains(".bulk-count", "3 selected");
}

async function interaction(base, fixture, all, mock) {
  await scope(base, fixture, all, mock);
  await keyboard();
  await layouts(mock, all);
  if (mock) {
    await click(pick(fixture.root));
    await session.viewport(320, 900);
    await click(trigger);
    await click(option("snapshot"));
    await snapshotToast(1, all ? "all-mock" : "project-mock");
    await focused(trigger);
    await contains(".bulk-count", "1 selected");
    await click(pick(fixture.root));
    await checkClosed();
  } else {
    const path = join(project, missingLink);
    const fold = "[data-task-id=" + fixture.root + "] .disc";
    if (!all) {
      await click(fold);
      assert(!await visible(pick(fixture.child)));
    }
    await writeFile(path, childBytes);
    try {
      await downloads(fixture, all);
    } finally {
      await rm(path);
    }
    if (!all) await click(fold);
    for (const action of ["edit", "delete"]) {
      await click("[data-bulk=" + action + "]");
      await shown(".bulk-dialog");
      await press("Escape");
      await gone(".bulk-dialog");
      await contains(".bulk-count", "2 selected");
    }
  }
  await click(trigger);
  await click(option(mock ? "snapshot" : "handoff"));
  await contains(alert, mock ? "BCN-D-3" : fixture.child);
  await contains(alert, mock ? "envoy-502-trace (r1)" : missingLink);
  await checkRefusal();
  await press("Escape");
  await checkClosed();
  await press("Escape");
  await contains(".bulk-count", "0 selected");
  await press("Escape");
  await shown(".bulk-select");
  await longRefusal(base, fixture, all, mock);
}

let service;
let failure;
try {
  service = await startDaemon({ binary: resolve(process.argv[2] || "./result/bin/ori"), home: join(directory, "home"),
    port: "0", extraArguments: [], wait, name: "Portal export" });
  const api = adminApi(service.port);
  const fixture = await seed(api);
  await session.start();
  if (output) await mkdir(output, { recursive: true });
  await cdp("Page.addScriptToEvaluateOnNewDocument", { source: "(" + observe + ")(" + js(endpoint) + ")" });
  for (const mock of [true, false]) {
    for (const all of [true, false]) await interaction(service.base, fixture, all, mock);
    await noticeActions(service.base, api, fixture, mock);
  }
  await archiveAndFiles(service.base, fixture);
  await subscriptions();
  await scope(service.base, fixture, false, false);
  await gating(api, fixture);
  await scope(service.base, fixture, false, false);
  await cancellation(api, fixture);
  await scope(service.base, fixture, false, false);
  await destination("retry");
  await refusals(api, fixture);
  console.log("Verified selection, downloads, focus, cancellation, recovery and layout in both Tasks scopes.");
  assert.deepEqual(session.errors, []);
} catch (error) {
  failure = error;
  throw error;
} finally {
  await finishSuite(session, failure, [() => stopProcess(service?.daemon, "SIGINT"),
    () => rm(directory, { recursive: true, force: true })]);
}
