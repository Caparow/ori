// One task query, two representations. Drive both served views and the real continuation through Chrome.
import assert from "node:assert/strict";
import { mkdtemp, realpath, rm } from "node:fs/promises";
import { tmpdir } from "node:os";
import { join, resolve } from "node:path";
import { mouseClick, mousePress, pressKey } from "./support/input.mjs";
import { OWNER, pageProbes } from "./support/page.mjs";
import { adminApi, calls, finishSuite, methodPath, pageProgress, portalSession, readRequest, registerProject, startFixture, withParkedProjects } from "./support/portal.mjs";

const binary = resolve(process.argv[2] || "./result/bin/ori");
const directory = await realpath(await mkdtemp(join(tmpdir(), "ori-swimlanes-")));
const session = portalSession(directory);
const { cdp, evaluate, wait, viewport, navigate, captureRequests } = session;
const { attr, exists, text, shown, gone, node, visible } = pageProbes(evaluate, wait);
const js = JSON.stringify;
const press = key => pressKey(cdp, key);
const click = selector => mousePress(cdp, evaluate, wait, selector);
const focus = selector => node(selector, "focus()");
const count = selector => evaluate("document.querySelectorAll(" + js(selector) + ").length");
const active = selector => evaluate("document.activeElement.matches(" + js(selector) + ")");
const title = id => '[data-task-id="' + id + '"] .swim-card-open';
const card = id => '.swim-card[data-task-id="' + id + '"]';
const row = id => '[role=treeitem][data-task-id="' + id + '"]';
const TREE = "[data-task-view=tree]";
const BOARD = "[data-task-view=swimlanes]";
const OPEN = ".swim-card-open";
const STOP = OPEN + '[tabindex="0"]';
const LOAD = ".swim-load";
const FILTERS = "button[data-task-filters]";
const AXIS = ".swim-axis";
const RULER = ".swim-ticks";
const TRACK = ".swim-track";
const TICKS = AXIS + " time.swim-tick[datetime]";
const ZONE = "#view [data-zone]:not([hidden])";
const HINT = ".flow-hint:popover-open";
const TIP = ".swim-tip[role=tooltip]:popover-open";
const PIN = TIP + '[data-pinned="true"]';
const MARK = ":is(.swim-marker,.swim-segment)";
const DIALOG = "#modal[open]";
const ALERT = ".workspace-read-error";
const route = (base, project) => base + "?" + new URLSearchParams(project ? { view: "project", project, tab: "tasks" } : { view: "tasks" });
const frame = () => evaluate("new Promise(resolve => requestAnimationFrame(() => requestAnimationFrame(() => resolve(true))))");

async function switchTo(picker) {
  const url = await evaluate("location.href");
  const requests = await captureRequests(async () => {
    await click(picker);
    await frame();
  });
  assert.deepEqual(requests.filter(request => new URL(request.url).pathname !== "/favicon.svg").map(request => request.url), [], "Changing task representation uses the loaded page");
  assert.equal(await evaluate("location.href"), url);
  assert.equal(await attr(picker, "aria-pressed"), "true");
  assert.equal(await count(picker === BOARD ? "[role=treeitem]" : ".swim-panel"), 0);
}

async function oneStop() {
  assert.equal(await count(STOP), 1);
  assert(await visible(STOP));
}

async function range() {
  return evaluate(`(() => {
    const ticks = document.querySelectorAll(${js(TICKS)});
    return [Date.parse(ticks[0].dateTime), Date.parse(ticks[ticks.length - 1].dateTime)];
  })()`);
}

async function axisKey(key, modifiers) {
  for (const type of ["keyDown", "keyUp"]) await cdp("Input.dispatchKeyEvent", { type, key, modifiers });
}

async function zoom(fraction) {
  const [start, end] = await range();
  const { left, width } = await node(RULER, "getBoundingClientRect().toJSON()");
  const { top, height } = await node(AXIS, "getBoundingClientRect().toJSON()");
  const x = Math.round(left + width * fraction);
  await cdp("Input.dispatchMouseEvent", { type: "mouseWheel", x, y: top + 2, deltaX: 0, deltaY: -100 });
  await frame();
  const [a, b] = await range();
  assert(Math.abs(b - a - (end - start) / 1.25) <= 2, "Plain wheel anywhere on the ruler zooms by one step");
  const instant = start + (x - left) / width * (end - start);
  assert(Math.abs((instant - a) / (b - a) * width - (x - left)) <= 1, "Zoom preserves pointer time");
  return [a, b];
}

const mouse = (type, x, y, clickCount) => cdp("Input.dispatchMouseEvent",
  { type, x, y, button: "left", buttons: type === "mouseReleased" ? 0 : 1, clickCount });
const rect = selector => node(selector, "getBoundingClientRect().toJSON()");
const move = point => cdp("Input.dispatchMouseEvent", { type: "mouseMoved", ...point });

async function center(selector) {
  const box = await rect(selector);
  const x = Math.round(box.left + box.width / 2), y = Math.round(box.top + box.height / 2);
  assert(await evaluate(`(() => {
    const el = document.querySelector(${js(selector)}), hit = document.elementFromPoint(${x},${y});
    return el.contains(hit) || el.matches(".swim-marker") && el.closest(".swim-track").contains(hit);
  })()`),
    "Uncovered " + selector + " at " + js({ x, y }));
  return { x, y };
}

async function inspectMark(selector, pattern) {
  const point = await center(selector);
  await move(point);
  await shown(TIP);
  assert.match(await text(TIP), pattern);
  assert.equal(await attr(selector, "title"), null);
  assert.equal(await attr(selector, "tabindex"), "-1");
  assert.equal(await attr(selector, "data-active"), "true");
  const tip = await rect(TIP);
  assert(tip.left >= 7 && tip.right <= await evaluate("innerWidth") - 7);
  assert(tip.top >= 0 && tip.bottom <= await evaluate("innerHeight"));
  assert(tip.bottom < point.y || tip.top > point.y, "Tooltip leaves its target exposed");
  return point;
}

async function inspectHistory(reopened, closed) {
  const selected = () => node(OPEN + "[aria-current]", "dataset.focus");
  const before = await selected();
  const instant = card(closed) + " .swim-marker[data-status=closed]";
  const bar = card(reopened) + " .swim-segment[data-current]";
  const point = await inspectMark(instant, /History ended here/);
  const cap = await rect(card(closed) + " .swim-cap[data-around-marker=true]");
  assert(Math.abs(cap.top + cap.height / 2 - point.y) < 1);
  const cursor = card(closed) + " .swim-crosshair";
  await move({ x: point.x + 7, y: point.y });
  assert(Math.abs((await rect(cursor)).left - point.x) < 2, "Diamond apron snaps the crosshair to the instant");
  await shown(".swim-readout");
  await mouseClick(cdp, point);
  await shown(PIN);
  await move(await center(title(reopened)));
  assert(!await visible(cursor) && !await visible(".swim-readout"));
  assert(await visible(PIN));
  await mouseClick(cdp, await center(bar));
  assert.match(await text(PIN), /Now \(live\)/i);
  await press("Escape");
  await gone(TIP);
  await move(await center(title(reopened)));
  const live = await inspectMark(bar, /In progress/i);
  await mouseClick(cdp, live);
  await shown(PIN);
  const track = await rect(card(closed) + " " + TRACK);
  const empty = { x: track.right - 20, y: track.top + track.height / 2 };
  assert(await evaluate(`document.elementFromPoint(${empty.x},${empty.y}).matches(".swim-track")`));
  await mouseClick(cdp, empty);
  await gone(TIP);
  assert(!await exists(DIALOG));
  assert.equal(await selected(), before, "Inspecting history never selects the task");

  await focus(title(closed));
  for (const status of ["planned", "in-progress", "paused", "closed"]) {
    await press("ArrowRight");
    assert(await active(card(closed) + " " + MARK + "[data-status=" + status + "]"));
    assert(await visible(TIP));
  }
  await press("ArrowLeft");
  assert(await active(".swim-marker[data-status=paused]"));
  await press("Escape");
  assert(await active(title(closed)));
  await gone(TIP);

  await press("ArrowRight");
  await frame();
  assert(await visible(TIP) && await active(card(closed) + " .swim-segment[data-status=planned]"));
  const axis = await rect(RULER);
  await cdp("Input.dispatchMouseEvent", { type: "mouseWheel", x: axis.right - 10, y: axis.top + 5, deltaX: 0, deltaY: -100 });
  await wait(() => exists(card(closed) + " .swim-segment[data-status=planned][hidden]"), "Clip the focused span");
  await frame();
  assert(await active(title(closed)) && !await visible(TIP) && !await visible(HINT));
  assert.equal(await selected(), before);
  await focus(RULER);
  await axisKey("0");
}

async function plotGestures(reopened, closed) {
  const [start, end] = await range();
  const axis = await rect(RULER);
  const plot = card(closed) + " .swim-plot";
  const padding = { x: (await rect(plot)).left + 4, y: (await center(plot)).y };
  const span = card(reopened) + " .swim-segment[data-current]";
  const live = await center(span);
  assert(await evaluate(`document.elementFromPoint(${padding.x},${padding.y}).matches(".swim-plot")`));
  await mouseClick(cdp, padding);
  assert(!await exists(DIALOG));
  const wheel = props => node(plot, `dispatchEvent(new WheelEvent("wheel", { bubbles:true, cancelable:true, ...${js(props)} }))`);
  await mouse("mousePressed", live.x, live.y, 1);
  await mouse("mouseMoved", live.x + 8, live.y, 1);
  assert(!await exists("[data-panning=true]"), "No grab when fitted");
  await mouse("mouseReleased", live.x + 8, live.y, 1);
  assert(!await exists(PIN) && !await exists(DIALOG));
  assert.deepEqual(await range(), [start, end]);
  const reset = async () => {
    await focus(RULER);
    await axisKey("0");
    assert.deepEqual(await range(), [start, end]);
    assert(!await visible(".swim-viewport"));
  };
  for (const [point, deltaY, modifiers, factor] of [[padding, -100, 0, 0.8], [live, -100, 0, 0.8], [live, -5, 2, Math.exp(-0.05)]]) {
    await cdp("Input.dispatchMouseEvent", { type: "mouseWheel", ...point, deltaX: 0, deltaY, modifiers });
    await shown(".swim-viewport");
    const [left, right] = await range();
    const fraction = Math.max(0, (point.x - axis.left) / axis.width);
    assert(Math.abs((right - left) - (end - start) * factor) < 3);
    assert(Math.abs((left - start) / (end - start) - fraction * (1 - factor)) * axis.width < 1);
    await reset();
  }
  const gesture = (type, scale) => node(span, `dispatchEvent(Object.assign(new Event("${type}",
    { bubbles:true, cancelable:true }), { scale:${scale}, clientX:${live.x}, clientY:${live.y} }))`);
  assert(!await gesture("gesturestart", 1));
  assert(!await gesture("gesturechange", 2));
  const [a, b] = await range();
  assert(Math.abs((b - a) * 2 - (end - start)) <= 2);
  for (const input of [{ ctrlKey: true, deltaY: -5 }, { deltaX: 24 }, { shiftKey: true, deltaY: 24 }]) {
    assert(!await wheel(input));
    assert.deepEqual(await range(), [a, b], "A competing wheel cannot change the pinch range: " + js(input));
  }
  assert(!await gesture("gestureend", 2));
  assert(!await wheel({ deltaX: 24 }));
  assert(Math.abs(((await range())[0] - a) * axis.width / (b - a) - 24) < 1);
  assert(!await wheel({ shiftKey: true, deltaY: -24 }));
  assert.deepEqual(await range(), [a, b]);
  const thumb = await rect(".swim-viewport > span");
  assert.equal(thumb.height, 3);
  assert.equal((await rect(".swim-viewport")).width, (await rect(".swim-axis-plot")).width);
  assert(Math.abs(thumb.width * 2 - (await rect(".swim-viewport")).width) < 2);
  await mouse("mousePressed", padding.x, padding.y, 1);
  await mouse("mouseMoved", padding.x + 25, padding.y, 1);
  assert(await exists("[data-panning=true]"));
  assert(!await visible(".swim-readout") && !await visible(TIP));
  const dragging = await range();
  assert(!await wheel({ deltaY: -100 }));
  assert.deepEqual(await range(), dragging);
  assert(await active(RULER));
  await axisKey("0");
  assert.deepEqual(await range(), dragging, "Ruler reset cannot interrupt a drag");
  await mouse("mouseReleased", padding.x + 25, padding.y, 1);
  assert(Math.abs((a - (await range())[0]) * axis.width / (b - a) - 25) < 1);
  assert(!await exists(DIALOG) && !await exists(PIN));
  for (const target of [span, card(closed) + " " + TRACK]) {
    const { x, y } = await center(target);
    for (const clicks of [1, 2]) {
      await mouse("mousePressed", x, y, clicks);
      await mouse("mouseReleased", x, y, clicks);
    }
    assert.equal(await visible(".swim-viewport"), target === span);
  }
  assert.deepEqual(await range(), [start, end]);
  await wait(() => wheel({ deltaY: 5 }), "Fitted plot resumes native page scroll after zoom momentum");
}

async function navigation(reopened, closed) {
  const [start, now] = await range();
  const axis = await rect(RULER);
  assert.equal(axis.height, (await rect(AXIS)).height);
  assert.match(await attr(RULER, "aria-label"), /zoom.*pan.*reset/);
  assert.match(await attr(RULER, "title"), /drag/i);
  const track = card(reopened) + " " + TRACK;
  const last = track + " [data-current]";
  const cap = card(closed) + " .swim-cap";
  const original = await attr(last, "aria-label");
  const route = await evaluate("location.href");
  const requests = await captureRequests(async () => {
    assert(await node(track, 'dispatchEvent(new WheelEvent("wheel", { bubbles:true, cancelable:true, deltaY:5 }))'),
      "A fitted plot passes downward scroll through at rest");
    await inspectHistory(reopened, closed);
    await plotGestures(reopened, closed);
    assert(await evaluate(`(() => {
      const wheel = (node, props) => node.dispatchEvent(new WheelEvent("wheel", {bubbles:true, cancelable:true, deltaY:-5, ...props}));
      const ticks = document.querySelector(".swim-ticks");
      return [{metaKey:true}, {altKey:true}, {shiftKey:true}, {deltaX:10}].every(props=>wheel(ticks, props))
        && [".swim-label", ".swim-lane-head"].every(s=>wheel(document.querySelector(s), {}));
    })()`), "Alt/Meta, fitted pan and wheel outside the plot stay native");
    assert.deepEqual(await range(), [start, now]);
    for (const [deltaMode, factor] of [[0, Math.exp(-5 * 0.0055)], [1, 0.8]]) {
      await node(RULER, `dispatchEvent(new WheelEvent("wheel", {deltaMode:${deltaMode}, deltaY:-5, bubbles:true, cancelable:true}))`);
      const [a, b] = await range();
      assert(Math.abs(b - a - (now - start) * factor) <= 2, "Continuous and line wheel scaling");
      await focus(RULER);
      await axisKey("0");
    }
    for (const fraction of [0.1, 0.9]) {
      await zoom(fraction);
      for (const count of [1, 2]) {
        for (const type of ["mousePressed", "mouseReleased"]) await mouse(type, axis.left + 10, axis.top + 5, count);
      }
      assert.deepEqual(await range(), [start, now]);
      assert(await active(RULER + "[data-pointer-focus=true]"));
    }
    await focus(title(reopened));
    const [a, b] = await zoom(0.5);
    assert(await active(title(reopened)));
    assert(!await exists(".swim-now"));
    assert(await visible(cap));
    const bar = await rect(last);
    assert(Math.abs(bar.right - axis.right) < 1, "A crossing span clips at the window end");
    assert.equal(await attr(last, "aria-label"), original, "Clipping preserves the recorded endpoints");
    const strip = await rect(track);
    const x = strip.left + strip.width / 2, y = strip.top + strip.height / 2;
    await mouse("mousePressed", x, y, 1);
    await mouse("mouseMoved", x + 3, y, 1);
    assert.deepEqual(await range(), [a, b]);
    await mouse("mouseMoved", x + 4, y, 1);
    assert(await exists("[data-panning=true]"));
    await mouse("mouseMoved", x + 5, y, 1);
    assert(Math.abs((a - (await range())[0]) / (b - a) * strip.width - 5) < 1);
    await mouse("mouseMoved", x + strip.width / 3, y, 1);
    assert.equal((await range())[0], start);
    await mouse("mouseMoved", x - strip.width / 3, y, 1);
    await mouse("mouseReleased", x - strip.width / 3, y, 1);
    assert.equal((await range())[1], now);
    assert(await visible(".swim-now"));
    assert(!await visible(cap));
    assert(!await visible(track + " [data-status=planned]"));
    assert(!await exists(DIALOG));
    assert(await active(title(reopened)));
    for (const cancel of ["blur", "pointercancel", "lostpointercapture"]) {
      await mouse("mousePressed", x, y, 1);
      await mouse("mouseMoved", x + 8, y, 1);
      assert(await exists("[data-panning]"));
      await evaluate(`window.dispatchEvent(new PointerEvent(${js(cancel)}, {pointerId:1}))`);
      assert(!await exists("[data-panning]"));
      const stopped = await range();
      await mouse("mouseMoved", x + 48, y, 1);
      await mouse("mouseReleased", x + 48, y, 1);
      assert.deepEqual(await range(), stopped);
      assert(!await exists(DIALOG));
    }
    await focus(RULER);
    await press("End");
    await axisKey("=");
    const [left, right] = await range();
    assert(Math.abs((b - a) / 1.5 - (right - left)) <= 2);
    assert(Math.abs(left + right - ((now - (b - a)) + now)) <= 3);
    await press("Home");
    assert.equal((await range())[0], start);
    const ruler = await rect(RULER);
    const middle = ruler.top + ruler.height / 2;
    await mouse("mousePressed", x, middle, 1);
    await mouse("mouseMoved", x - 20, middle, 1);
    await mouse("mouseReleased", x - 20, middle + 80, 1);
    assert(!await exists("[data-panning]"));
    assert(!await exists(DIALOG));
    assert((await range())[0] > start, "A ruler drag can end outside the ruler");
    await press("Home");
    await press("ArrowRight");
    await pressKey(cdp, "ArrowRight", 8);
    assert(Math.abs((await range())[0] - start - 0.7 * (right - left)) <= 2);
    await press("ArrowLeft");
    assert(Math.abs((await range())[0] - start - 0.5 * (right - left)) <= 2);
    await press("End");
    assert.equal((await range())[1], now);
    await axisKey("-");
    assert(Math.abs((await range())[1] - (await range())[0] - (b - a)) <= 2);
    await axisKey("0");
    assert.deepEqual(await range(), [start, now]);
    assert.match(await text(".swim-panel [aria-live=polite]"), /Showing.*Now/);
    await oneStop();
  });
  assert.deepEqual(requests.map(r => r.url), []);
  assert.equal(await evaluate("location.href"), route);
  const zoomed = await zoom(0.5);
  await viewport(1440, 520);
  await node(track, 'scrollIntoView({ block: "center" })');
  await frame();
  const strip = await rect(track);
  const scrollY = await evaluate("scrollY");
  await cdp("Input.dispatchMouseEvent", { type: "mouseWheel", x: strip.left - 40, y: strip.top + 10, deltaX: 0, deltaY: 60 });
  await wait(async () => await evaluate("scrollY") > scrollY, "Wheel on the legend scrolls the page");
  assert.deepEqual(await range(), zoomed);
  for (const action of ["collapse", "expand"]) {
    await click(".swim-lane-head .disc");
    assert.deepEqual(await range(), zoomed, action);
  }
  await viewport(320, 760);
  await frame();
  assert((await rect(RULER)).height >= 40);
  assert.deepEqual(await range(), zoomed);
  await viewport(1440, 900);
  await click(track);
  assert(!await exists(DIALOG));
  await click(card(reopened) + " .swim-label .chip");
  await openAndReturn(title(reopened), reopened);
  await focus(RULER);
  await axisKey("0");
}

async function refreshedRange(api, project, item) {
  const refresh = async titleText => {
    item.title = titleText;
    await api("task_update", { project, task: item.id, title: titleText, author: OWNER });
    await wait(async () => await text(title(item.id)) === titleText, "Refresh task on the current time scale");
    assert(await active(RULER));
  };
  await focus(RULER);
  await axisKey("+");
  const unpinned = await range();
  await refresh("Updated history");
  assert.deepEqual(await range(), unpinned);
  await press("End");
  const [from, to] = await range();
  await refresh("Another update");
  const [a, b] = await range();
  assert(b > to && a > from && b - a === to - from, "Only the pinned live endpoint follows Now");
  const fitted = async () => !await exists(".swim-board[data-zoomed]") && await visible(".swim-now");
  await focus(".tree-tools input");
  await cdp("Input.insertText", { text: "history" });
  await wait(fitted, "A search change resets the time range");
  assert(await active(".tree-tools input"));
  await focus(RULER);
  await axisKey("+");
  await click(card(item.id) + " .task-tag");
  await wait(fitted, "An inline tag resets the time range");
  await focus(RULER);
  await axisKey("+");
  await switchTo(TREE);
  await switchTo(BOARD);
  assert(await fitted(), "Changing representation resets the time range");
}

async function checkTracks(stacked) {
  await frame();
  assert.equal(await count(".swim-card > .swim-plot > .swim-track"), await count(".swim-card"));
  const result = await evaluate(`(()=>{
    const axis = document.querySelector(".swim-ticks").getBoundingClientRect();
    const ticks = [...document.querySelectorAll(".swim-axis .swim-tick")];
    const cards = document.querySelectorAll(".swim-card");
    if (!cards.length || axis.width <= 0) return "Empty timeline";
    for (const card of cards) {
      const label = card.querySelector(".swim-label").getBoundingClientRect();
      const plot = card.querySelector(".swim-plot").getBoundingClientRect();
      const track = card.querySelector(".swim-track").getBoundingClientRect();
      if (Math.abs(track.left - plot.left - 16) > 1 || Math.abs(plot.right - track.right - 16) > 1)
        return {plot:plot.toJSON(), track:track.toJSON()};
      const lines = [...card.querySelectorAll(".swim-gridlines i")];
      if (ticks.length !== lines.length || lines.some((line,i)=>line.style.left !== ticks[i].style.left))
        return {grid:lines.map(l=>l.style.left),ticks:ticks.map(t=>t.style.left)};
      const fits = ${stacked} ? label.bottom <= track.top + 1 : label.right <= track.left + 1;
      if (!fits || !track.height || Math.abs(track.left - axis.left) > 1 || Math.abs(track.right - axis.right) > 1)
        return {task:card.dataset.taskId, label:label.toJSON(), track:track.toJSON(), axis:axis.toJSON()};
    }
    return true;
  })()`);
  assert.equal(result, true, "Every loaded card aligns with the visible axis: " + js(result));
}

async function checkScale(start, renderedAfter) {
  const ticks = await evaluate(`[...document.querySelectorAll(${js(TICKS)})].filter(t=>t.checkVisibility())
    .map(t=>({at:Date.parse(t.dateTime), left:t.getBoundingClientRect().left, right:t.getBoundingClientRect().right}))`);
  assert(ticks.length >= 2);
  assert.equal(ticks[0].at, start);
  const now = ticks.at(-1).at;
  assert(now >= renderedAfter && now <= Date.now(), "Now is read during rendering");
  assert.match(await text(AXIS + " time.swim-now"), /Now/);
  for (let i = 1; i < ticks.length; i += 1) {
    assert(ticks[i].at > ticks[i - 1].at && ticks[i].left >= ticks[i - 1].right, "Ticks increase without overlap");
  }
  const { left, width } = await node(".swim-ticks", "getBoundingClientRect().toJSON()");
  const x = at => left + width * (at - start) / (now - start);
  for (const tick of ticks.slice(1, -1)) {
    assert(Math.abs((tick.left + tick.right) / 2 - x(tick.at)) < 1, "Interior tick follows elapsed time");
  }
  const spans = await evaluate(`[...document.querySelectorAll(".swim-segment")].map(e=>({
    start:Date.parse(e.dataset.start), end:Date.parse(e.dataset.end), label:e.ariaLabel, status:e.dataset.status,
    current:e.hasAttribute("data-current"), role:e.role, box:e.getBoundingClientRect().toJSON()
  }))`);
  for (const span of spans) {
    assert.equal(span.role, "img");
    assert(span.label.startsWith(span.status === "in-progress" ? "In progress" :
      span.status[0].toUpperCase() + span.status.slice(1)));
    assert(span.box.height && Math.abs(span.box.left - x(span.start)) < 1 && Math.abs(span.box.right - x(span.end)) < 1,
      "Span follows the same linear scale as the ticks: " + js(span));
    if (span.current) assert.equal(span.end, now);
  }
  const markers = await evaluate(`[...document.querySelectorAll(".swim-marker")].map(e=>({
    at:Date.parse(e.dataset.start), label:e.ariaLabel, box:e.getBoundingClientRect().toJSON()
  }))`);
  for (const { at, label, box } of markers) {
    assert(label && box.height && box.width && Math.abs(box.left + box.width / 2 - x(at)) < 1,
      "Instant markers align with their recorded times: " + js({ at, label, box }));
  }
}

async function interruptedDrag(track) {
  const strip = await rect(track);
  const x = Math.floor(strip.left + strip.width / 2), y = Math.floor(strip.top + strip.height / 2);
  await viewport(1440, y + 2);
  await frame();
  assert(await evaluate(`document.querySelector(${js(track)}).contains(document.elementFromPoint(${x}, ${y}))`));
  const before = await range();
  for (const middle of [true, false]) {
    await mouse("mousePressed", x, y, 1);
    await mouse("mouseMoved", x, y + 4, 1);
    if (middle) {
      await cdp("Input.dispatchMouseEvent", { type: "mousePressed", button: "middle", buttons: 5, x, y: y + 4, clickCount: 1 });
      await cdp("Input.dispatchMouseEvent", { type: "mouseReleased", button: "left", buttons: 4, x, y: y + 4, clickCount: 1 });
    }
    await cdp("Input.dispatchMouseEvent", { type: "mouseMoved", button: middle ? "middle" : "none",
      buttons: middle ? 4 : 0, x: x + 60, y: y - 6 });
    assert.deepEqual(await range(), before, middle ? "Middle button alone cannot pan" : "A missed mouseup ends the drag");
    assert(!await exists("[data-panning]"));
    if (middle) await cdp("Input.dispatchMouseEvent", { type: "mouseReleased", button: "middle", buttons: 0, x, y });
  }
  await viewport(1440, 900);
}

async function preciseTimes(page, change) {
  const [first, second, third] = page.items;
  const start = "2024-01-01T00:00:00.000Z";
  const blocked = "2024-01-01T00:00:00.000000001Z";
  const planned = "2024-01-01T00:00:00.000000002Z";
  const closed = "2024-01-01T00:00:00.001Z";
  const completed = (item, changes) => ({ ...item, status: "closed", statusHistory: { changes, current: false, truncated: false } });
  const reload = async items => {
    page.items = items;
    await session.reload();
    await shown(row(items[0].id));
    await switchTo(BOARD);
  };
  const checkYears = async live => {
    await frame();
    const ticks = await evaluate(`[...document.querySelectorAll(${js(TICKS)})].filter(t=>t.checkVisibility())
      .map(t=>({label:t.innerText, year:new Date(t.dateTime).getFullYear(), day:new Date(t.dateTime).toDateString(), now:t.matches(".swim-now"),
        left:t.getBoundingClientRect().left, right:t.getBoundingClientRect().right}))`);
    assert(ticks.length >= 2);
    assert.equal(ticks.at(-1).now, live);
    assert.notEqual(ticks[0].year, ticks.at(-1).year);
    for (const [index, tick] of ticks.entries()) {
      if (!tick.now && (!index || tick.day !== ticks[index - 1].day))
        assert(tick.label.includes(String(tick.year)), "Missing local year in " + js(tick));
      if (index) assert(tick.left >= ticks[index - 1].right, "Overlapping year labels: " + js(ticks));
    }
  };
  // One part in 360 crosses a pixel as the timeline expands from phone to desktop.
  const end = new Date(Date.parse(start) + (Date.now() - Date.parse(start)) / 360).toISOString();
  await reload([
    { ...first, statusHistory: { changes: [change("planned", start)], current: true, truncated: false } },
    completed(second, [change("blocked", blocked), change("planned", planned), change("closed", closed)]),
    completed(third, [change("planned", start), change("closed", end)]),
  ]);
  await checkYears(true);
  const tiny = card(second.id) + " .swim-marker.swim-subpixel";
  assert.equal(await count(tiny), 2);
  const label = await attr(tiny, "aria-label");
  assert.equal(await attr(tiny, "title"), null);
  assert.match(label, /\.000000001.*\.000000002.*\b1 ns\b.*< 1px at current scale/);
  const marks = await evaluate(`[...document.querySelectorAll(${js(card(second.id) + " .swim-marker")})]
    .map(e=>({start:e.dataset.start,box:e.getBoundingClientRect().toJSON(),fill:getComputedStyle(e).backgroundColor}))`);
  assert.deepEqual(marks.map(m => m.start), [blocked, planned, closed]);
  assert.notEqual(marks[0].fill, marks[2].fill, "Positive spans are distinct from true instants");
  const left = await node(card(second.id) + " .swim-track", "getBoundingClientRect().left");
  for (const { box } of marks) assert(box.width > 1 && box.height > 1 && Math.abs(box.left + box.width / 2 - left) < 1);
  assert.equal(new Set(marks.map(m => m.box.top)).size, 3, "Markers at the same pixel remain distinguishable");
  assert.equal(await count(card(second.id) + " .swim-segment"), 0);
  await node(tiny, 'scrollIntoView({ block: "center" })');
  await frame();
  const hit = await inspectMark(tiny, /1 ns/);
  assert.match(await text(TIP), /1 px.*Zoom in/i);
  await mouseClick(cdp, hit);
  await shown(PIN);
  await shown(card(third.id) + " .swim-subpixel");
  await focus(RULER);
  await axisKey("+");
  await gone(TIP);
  await press("Home");
  await shown(card(third.id) + " .swim-segment");
  await axisKey("0");
  await shown(card(third.id) + " .swim-subpixel");
  await viewport(1440, 900);
  await shown(card(third.id) + " .swim-segment");
  await checkYears(true);
  assert(await node(card(third.id) + " .swim-segment", "getBoundingClientRect().width") >= 1);
  assert.equal(await count(card(third.id) + " .swim-subpixel"), 0);

  const edge = "2024-01-01T00:00:01.000500000Z";
  const stop = "2024-01-01T00:00:06.003Z";
  await reload([
    completed(first, [change("planned", start), change("blocked", "2024-01-01T00:00:01.000Z"),
      change("paused", "2024-01-01T00:00:01.001Z"), change("closed", stop)]),
    completed(second, [change("planned", start), change("closed", stop)]),
    completed(third, [change("closed", edge)]),
  ]);
  await shown(card(first.id) + " .swim-subpixel");
  await focus(RULER);
  await axisKey("=");
  assert.equal(await attr(TICKS, "datetime"), edge);
  await interruptedDrag(card(first.id) + " " + TRACK);
  assert(!await visible(card(first.id) + " .swim-subpixel"), "A hollow diamond stays at its exact start outside the window");
  const axis = await rect(RULER);
  const crossing = await rect(card(second.id) + " .swim-segment");
  assert(Math.abs(crossing.left - axis.left) < 1 && Math.abs(crossing.right - axis.right) < 1);
  const instant = await rect(card(third.id) + " .swim-marker");
  assert(Math.abs(instant.left + instant.width / 2 - axis.left) < 1, "An instant exactly on the edge stays visible");

  for (const [duration, precision] of [[120000, /:\d\d:\d\d$/], [5000, /:\d\d:\d\d\.\d$/], [200, /:\d\d:\d\d\.\d{3}$/]]) {
    const stop = new Date(Date.parse(start) + duration).toISOString();
    await reload([completed(first, [change("planned", start), change("closed", stop)])]);
    assert.match(await text(TICKS), precision);
    await focus(RULER);
    for (let n = 0; n < 14; n++) await axisKey("+");
    const [a, b] = await range();
    assert.equal(b - a, duration >= 1000 ? 1000 : 1, "Minimum zoom duration");
    assert.equal(await count(".swim-marker:not([hidden]),.swim-cap:not([hidden])"), 0);
    await press("End");
    const thumb = await rect(".swim-viewport > span");
    assert(thumb.width >= 12 && Math.abs(thumb.right - (await rect(".swim-viewport")).right) < 1);
  }
  await reload([completed(first, [change("planned", blocked), change("closed", planned)])]);
  assert.equal(await attr(RULER, "tabindex"), null);
  assert.notEqual(await text(TICKS), await text(TICKS + ":last-child"));

  await reload([completed(first, [change("closed", blocked)])]);
  assert.equal(await count(TICKS), 1);
  assert.equal(await attr(TICKS, "datetime"), blocked);
  assert.equal(await attr(RULER, "tabindex"), null);
  const ruler = await rect(RULER);
  for (const selector of [TICKS, ".swim-marker"]) {
    const box = await rect(selector);
    assert(Math.abs(box.left + box.width / 2 - ruler.left - ruler.width / 2) < 1, "Single instant is centered");
  }

  await cdp("Emulation.setTimezoneOverride", { timezoneId: "America/New_York" });
  try {
    const from = "2024-03-06T17:00:00Z", to = "2024-03-14T16:00:00Z";
    await reload([completed(first, [change("planned", from), change("closed", to)])]);
    const ticks = await evaluate(`[...document.querySelectorAll(${js(TICKS)})].slice(1,-1).map(t=>new Date(t.dateTime).getHours())`);
    assert(ticks.length > 1 && ticks.every(hour => hour === 0), "Daily ticks stay on local midnight across DST: " + js(ticks));
    const axis = await rect(RULER);
    await move({ x: axis.left + 4, y: axis.top + 5 });
    await shown(".swim-readout");
    assert.match(await text(".swim-readout"), /\d\d:\d\d/);
    assert(await exists(TICKS + "[data-occluded=true]"));
    assert.equal(await count(".swim-gridlines i"), await count(TICKS));
    await move(await center(title(first.id)));
    assert(!await exists(TICKS + "[data-occluded=true]"));

    const visibleTicks = () => evaluate(`[...document.querySelectorAll(${js(TICKS)})].filter(t=>t.checkVisibility()).map(t=>t.dateTime)`);
    const desktop = await visibleTicks();
    await viewport(320, 760);
    await frame();
    const narrow = await visibleTicks();
    for (const scale of [desktop, narrow]) assert.deepEqual([scale[0], scale.at(-1)], [from, to]);
    assert(narrow.length < desktop.length, "A narrow axis uses fewer ticks");
    await viewport(1440, 900);
    await frame();

    await reload([completed(first, [change("planned", "2025-11-02T05:50:00.000001000Z"),
      change("closed", "2025-11-02T06:10:00.000002000Z")])]);
    const labels = await evaluate(`[...document.querySelectorAll(${js(TICKS)})].map(t=>t.textContent).join(" ")`);
    assert.deepEqual(labels.match(/UTC-\d/g), ["UTC-4", "UTC-5"]);
    await inspectMark(".swim-segment", /01:50.*UTC-4.*01:10.*UTC-5/s);
    await move({ x: axis.right - 10, y: axis.top + 5 });
    assert.match(await text(".swim-readout"), /UTC-5/);

    await reload([completed(first, [change("planned", "2025-11-03T04:00:00Z"),
      change("blocked", "2025-11-03T04:56:00Z"), change("closed", "2025-11-03T05:00:00Z")])]);
    const short = ".swim-segment[data-status=blocked]";
    await mouseClick(cdp, await inspectMark(short, /Blocked/));
    await shown(PIN);
    assert.doesNotMatch(await text(PIN), /UTC[+-]/);
    await viewport(320, 900);
    await frame();
    assert(await visible(PIN));
    const tip = await rect(PIN), bar = await rect(short);
    assert(tip.left >= 7 && tip.right <= 313 && (tip.bottom <= bar.top - 7 || tip.top >= bar.bottom + 7));
    await press("Escape");
    const y = bar.top + bar.height / 2;
    await move({ x: bar.left + 3, y });
    assert.match(await text(TIP), /Blocked/);
    await move({ x: bar.right, y });
    assert.match(await text(TIP), /Closed/);
    await viewport(1440, 900);
  } finally {
    await cdp("Emulation.setTimezoneOverride", { timezoneId: "" });
  }

  const leap = "2016-12-31T23:59:60.000000000Z";
  const midnight = "2017-01-01T00:00:00.000Z";
  // Put the leap second at local midnight regardless of the test host's zone.
  await cdp("Emulation.setTimezoneOverride", { timezoneId: "UTC" });
  try {
    await reload([completed(first, [change("planned", "2016-12-31T23:59:59.000Z"), change("blocked", leap),
      change("paused", midnight), change("closed", "2017-01-01T01:00:00.000Z")])]);
    await viewport(320, 760);
    await checkYears(false);
  } finally {
    await cdp("Emulation.setTimezoneOverride", { timezoneId: "" });
  }
  const note = ".swim-note.swim-leap";
  assert.equal(await count(note), 1);
  assert((await text(note)).includes(leap));
  assert((await attr(note, "title")).includes(leap));
  assert.match(await attr(note, "title"), /browser/i);
  assert.equal(await count(".swim-segment"), 1, "Neither span touching a leap second can be plotted");
  assert.equal(await attr(".swim-segment[data-status=paused]", "data-start"), midnight);
  assert(!await exists(".swim-marker[data-status=blocked]"));
  const tokens = await evaluate(`[...document.querySelectorAll(".swim-leap .swim-iso")].map(token=>{
    const range=document.createRange();
    range.selectNodeContents(token);
    const rects=[...range.getClientRects()];
    return {text:token.innerText, lines:rects.length, width:rects.reduce((sum,r)=>sum+r.width,0),
      available:token.parentElement.getBoundingClientRect().width};
  })`);
  assert(tokens.some(token => token.text === leap));
  for (const token of tokens) if (token.width <= token.available) assert.equal(token.lines, 1, "Keep " + token.text + " together");
}

async function history(base, api, project) {
  const names = ["No date", "Later", "Earlier", "Tie", "Reopened", "Closed", "Gap"];
  for (const title of names) await api("task_add", { project, type: "task", title, author: OWNER });
  const page = await api.wire("task_list", { project, view: "all", exclude_decisions: true, include_status_history: true, limit: 256 });
  const [missing, later, earlier, tie, reopened, closed, gap] = page.items.map(item => item.id);
  page.items[4].tags = ["history"];
  assert.equal(page.items.length, names.length);
  const hour = 60 * 60 * 1000;
  const start = Math.floor(Date.now() / hour) * hour - 8 * hour;
  const stamp = hours => new Date(start + hours * hour).toISOString();
  const change = (status, recordedAt) => ({ status, recordedAt });
  const first = stamp(2).replace(".000Z", ".000000001Z");
  const at = stamp(1);
  const histories = [
    [change("planned", null)],
    [change("blocked", stamp(2).replace(".000Z", ".000000002Z"))],
    [change("in-progress", first)],
    [change("paused", first)],
    [change("planned", stamp(0)), change("closed", at), change("in-progress", stamp(3))],
    [change("planned", stamp(0)), change("in-progress", at), change("paused", at.replace(".000Z", "Z")), change("closed", at)],
    [change("planned", at), change("blocked", null), change("paused", stamp(6))],
  ];
  for (const [index, item] of page.items.entries()) {
    const changes = histories[index];
    item.status = changes.at(-1).status;
    item.statusHistory = { changes, truncated: item.id === later, current: item.id !== closed };
  }
  const replay = await session.interceptRequests("*" + methodPath("task_list"), ({ postData }) => {
    const request = readRequest(postData);
    if ((request.project === project || request.all) && request.include_status_history)
      return { fulfill: { status: 200, headers: { "Content-Type": "application/json" }, body: js(page) } };
  });
  try {
    await viewport(1440, 900);
    await navigate(route(base, project) + "&filter=all");
    await shown(row(missing));
    const renderedAfter = Date.now();
    await switchTo(BOARD);
    const order = [reopened, closed, gap, earlier, tie, later, missing];
    assert.deepEqual(await evaluate("[...document.querySelectorAll('.swim-card')].map(e=>e.dataset.taskId)"), order);
    const marks = (id, kind) => evaluate(`[...document.querySelectorAll(${js(card(id) + " .swim-" + kind)})].map(e=>e.dataset.status)`);
    const intervals = await evaluate(`[...document.querySelectorAll(${js(card(reopened) + " .swim-segment")})]
      .map(e=>[e.dataset.status,Date.parse(e.dataset.start),Date.parse(e.dataset.end)])`);
    const now = Date.parse(await attr(AXIS + " time.swim-now", "datetime"));
    assert.deepEqual(intervals, [
      ["planned", start, start + hour], ["closed", start + hour, start + 3 * hour], ["in-progress", start + 3 * hour, now],
    ]);
    assert.deepEqual(await marks(closed, "segment"), ["planned"]);
    assert.deepEqual(await marks(closed, "marker"), ["in-progress", "paused", "closed"]);
    assert.equal(await count(card(closed) + " .swim-marker[role=img][aria-label]"), 3);
    const points = await evaluate(`[...document.querySelectorAll(${js(card(closed) + " .swim-marker")})]
      .map(e=>[Date.parse(e.dataset.start),e.getBoundingClientRect().top])`);
    assert(points.every(([instant]) => instant === start + hour));
    assert.equal(new Set(points.map(([, top]) => top)).size, 3, "Coincident changes remain distinguishable");
    assert.equal(await count(card(closed) + " [data-current]"), 0);
    assert.equal(await count(".swim-segment[data-current]"), 5);
    assert.deepEqual(await marks(gap, "segment"), ["paused"], "No spans across an undated transition");
    assert.match(await text(card(gap)), /Missing timestamps/);
    assert.match(await text(card(later)), /History truncated/);
    assert.match(await text(card(missing)), /No timestamps/);
    assert.equal(await count(card(missing) + " :is(.swim-segment,.swim-marker)"), 0);
    await checkScale(start, renderedAfter);
    await navigation(reopened, closed);
    const undatedTrack = card(missing) + " .swim-undated";
    await click(undatedTrack);
    assert(!await exists(DIALOG));
    await cdp("Input.dispatchMouseEvent", { type: "mouseWheel", ...await center(undatedTrack), deltaX: 0, deltaY: -100 });
    await shown(".swim-viewport");
    await focus(RULER);
    await axisKey("0");
    await viewport(320, 760);
    await checkTracks(true);
    await checkScale(start, renderedAfter);
    await focus(title(reopened));
    for (const id of order.slice(1)) {
      await press("j");
      assert(await active(title(id)));
      await assertHit();
    }
    await press("k");
    assert(await active(title(later)));
    await viewport(1440, 900);
    await refreshedRange(api, project, page.items[4]);
    await viewport(320, 760);
    const undated = page.items[0];
    await preciseTimes(page, change);
    page.items = [undated];
    await session.reload();
    await shown(row(missing));
    assert.equal(await attr(TREE, "aria-pressed"), "true");
    await shown("#view .timeline-mini-meta time");
    await switchTo(BOARD);
    assert.equal(await count(TICKS), 0);
    assert.equal(await attr(RULER, "tabindex"), null);
    assert.equal(await count(".swim-panel time"), 0);
    assert.match(await text(TRACK), /No timestamps/);
    assert.equal(await count(ZONE), 1, "Recent changes still shows a time outside the undated lane");

    await navigate(route(base, null));
    await shown(row(missing));
    await switchTo(BOARD);
    assert.equal(await count(TICKS), 0);
    assert(!await evaluate(`[...document.querySelectorAll(":is(#top,#sidebar,#main) time")]
      .some(t => t.checkVisibility({visibilityProperty:true}))`));
    assert.equal(await count(ZONE), 0);
    assert.match(await text(TRACK), /No timestamps/);
  } finally {
    await replay.remove();
  }
}

async function assertHit() {
  await frame();
  const result = await evaluate(`(() => {
    const active = document.activeElement, card = active.closest(".swim-card");
    if (!card) return active.outerHTML.slice(0, 150);
    const rect = active.getBoundingClientRect(), box = card.getBoundingClientRect();
    const hit = document.elementFromPoint(rect.left + rect.width / 2, rect.top + rect.height / 2);
    const sc = card.closest(".swim-scroll"), port = sc.getBoundingClientRect();
    const top = Math.max(document.querySelector(".top").getBoundingClientRect().bottom,
      document.querySelector(".swim-axis").getBoundingClientRect().bottom,
      card.closest(".swim-lane").querySelector(".swim-lane-head").getBoundingClientRect().bottom);
    const bottom = Math.min(innerHeight, port.top + sc.clientHeight);
    const whole = box.height <= bottom - top + 0.5 ? box : rect;
    if (active.contains(hit) && whole.top >= top - 1 && whole.bottom <= bottom + 1 &&
      box.left >= port.left - 1 && box.right <= port.left + sc.clientWidth + 1) return true;
    return { active:active.textContent, hit:hit?.className, top,bottom, box:box.toJSON(),port:port.toJSON() };
  })()`);
  assert.equal(result, true, "Card clears sticky headers and remains clickable: " + js(result));
}

async function openAndReturn(trigger, id) {
  await shown(DIALOG);
  await shown(DIALOG + " [data-dialog=task][data-task=" + js(id) + "]");
  await press("Escape");
  await gone(DIALOG);
  await wait(() => active(trigger), "Return to " + trigger);
  await oneStop();
}

async function resizeFocusedCard(base, archived) {
  await viewport(834, 470);
  await navigate(route(base, null) + "&wfilter=archived");
  await shown(row(archived));
  await switchTo(BOARD);
  await shown(AXIS);
  assert(!await exists(card(archived) + " [data-current]"));
  await shown(card(archived) + " .swim-cap");
  await checkTracks(true);
  await focus(".swim-lane .workspace-open-project");
  await press("Tab");
  assert(await active(title(archived) + ":focus-visible"));
  await assertHit();
  await viewport(835, 470);
  await frame();
  await checkTracks(false);
  assert(await active(title(archived) + ":focus-visible"));
  await assertHit();
}

async function returnToAncestor(ancestor, child) {
  await switchTo(TREE);
  assert.equal(await attr(row(ancestor), "aria-expanded"), "false", "Board leaves expansion intact");
  assert(await active(row(ancestor)), "A hidden child returns to its nearest visible ancestor");
  assert.equal(await attr(row(ancestor), "aria-selected"), "true");
  assert.equal(await attr(row(ancestor), "tabindex"), "0");
  assert.equal(await attr(row(child), "aria-selected"), "false");
  assert(!await visible(row(child)));
  await switchTo(BOARD);
  assert.equal(await attr(title(ancestor), "aria-current"), "true");
  await oneStop();
}

async function scope(base, project, ids) {
  await viewport(1440, 900);
  await navigate(route(base, project));
  await shown(row(ids.root));
  assert.equal(await attr(TREE, "aria-pressed"), "true");
  const before = await evaluate(`[...document.querySelectorAll('[role=treeitem]')].map(e=>e.dataset.focus).sort()`);
  if (await attr(row(ids.root), "aria-expanded") === "true") await click(row(ids.root) + " .disc");
  assert(!await visible(row(ids.pass_child)));
  await switchTo(BOARD);
  await oneStop();
  const after = await evaluate(`[...document.querySelectorAll('.swim-card-open')].map(e=>e.dataset.focus.replace(/^swim:/,'tree:')).sort()`);
  assert.deepEqual(after, before, "Every task appears once with its project, including descendants of folded rows");
  assert(!await exists(".swim-col-head,.swim-narrow-bar"));
  assert.equal(await count(TRACK), before.length);
  assert.equal(await count(".swim-card .chip[data-status]"), before.length);
  assert.equal(await count(ZONE), 1);
  assert.equal(await text(ZONE), await evaluate("Intl.DateTimeFormat().resolvedOptions().timeZone"));
  assert.equal(await evaluate("getComputedStyle(document.querySelector('.swim-axis')).position"), "sticky");
  const lane = ".swim-lane:has(" + card(ids.root) + ")";
  assert.equal(await attr(lane, "aria-label"), project ? ids.root + " Release the harbour beacon" : "BCN");
  const collapse = lane + " .disc";
  const heads = await text(AXIS);
  const tally = lane + (project ? " .swim-root-count" : " .workspace-group-count");
  const total = await text(tally);
  assert.equal(total, await count(lane + " " + TRACK) + " tasks");
  await click(collapse);
  assert(!await visible(title(ids.root)));
  assert.equal(await text(AXIS), heads, "Collapsing a lane preserves the shared time scale");
  assert.equal(await text(tally), total, "Collapsed lanes still count toward loaded totals");
  await oneStop();
  await focus(STOP);
  for (const key of ["End", "Home", "j", "k"]) {
    await press(key);
    assert(await active(STOP));
    assert(!await active(lane + " " + OPEN), "Traversal skips collapsed groups");
    await assertHit();
  }
  await click(collapse);
  assert(await visible(title(ids.root)));
  assert.equal(await count(".swim-card button button"), 0);
  assert.equal(await count(".swim-card[data-task-id='ATL-T-1']"), project ? 0 : 2);
  assert.equal(await count(card(ids.pass_child) + " button.task-tag"), 2);
  assert.equal(await text(card(ids.pass_child) + " .task-tag-more"), "+1");
  assert(await exists(card(ids.defect) + " .sev .sr"));
  const head = project ? ".swim-root-link" : ".workspace-group-head";
  await shown(head);
  const link = card(ids.pass_child) + " .swim-parent-btn";
  await focus(title(ids.pass_child));
  await press(" ");
  await shown(HINT);
  assert(!await exists(DIALOG));
  await assertHit();
  await press("Tab");
  assert(await active(link));
  await press("Enter");
  await openAndReturn(link, ids.milestone);
  assert.equal(await attr(title(ids.milestone), "aria-current"), "true");
  await click(card(ids.pass_child) + " .flow-info");
  await shown(HINT);
  assert(!await exists(DIALOG));
  await press("Escape");
  await gone(HINT);
  await click(title(ids.pass_child));
  await openAndReturn(title(ids.pass_child), ids.pass_child);
  await returnToAncestor(ids.root, ids.pass_child);
  await switchTo(TREE);
  await click(row(ids.root) + " .disc");
  if (await attr(row(ids.milestone), "aria-expanded") === "true") await click(row(ids.milestone) + " .disc");
  await switchTo(BOARD);
  await focus(title(ids.pass_child));
  await press(" ");
  await shown(HINT);
  assert.equal(await attr(title(ids.pass_child), "aria-current"), "true");
  await press("Escape");
  await gone(HINT);
  await returnToAncestor(ids.milestone, ids.pass_child);
  if (project) {
    const root = '.swim-root-link[data-focus$="#' + ids.root + ':root"]';
    await click(root);
    await openAndReturn(root, ids.root);
    await focus(title(ids.root));
    await press("ArrowRight");
    assert(await active(card(ids.root) + " " + MARK));
    await shown(TIP);
    await press("ArrowUp");
    await gone(TIP);
    assert(await active(title(ids.root)));
    await press("ArrowDown");
    assert(await active(title(ids.milestone)));
  }
  for (const [width, height] of [[1440, 900], [project ? 1240 : 1040, 550], [520, 760], [320, 680], [390, 680]]) {
    await viewport(width, height);
    await frame();
    assert.equal(await evaluate("document.documentElement.scrollWidth"), width);
    await checkTracks(width <= 520);
    await focus(title(ids.root));
    for (const key of ["End", "ArrowUp", "Home", "ArrowDown"]) {
      await press(key);
      await assertHit();
    }
  }
  assert.equal(await count(card(ids.pass_child) + " button.task-tag"), 0);
  assert.match(await text(card(ids.defect) + " .chip[data-status=blocked]"), /Blocked/);
  for (const control of [collapse, title(ids.pass_child), link, card(ids.pass_child) + " .flow-info"]) {
    assert(await node(control, "getBoundingClientRect().height") >= 40, "Touch height for " + control);
  }
  await click(".bulk-select");
  const box = card(ids.pass_child) + " .bulk-check input";
  assert.equal(await count(".swim-card .bulk-check input"), before.length);
  await focus(box);
  await press(" ");
  assert(await exists(box + ":checked"));
  await focus(title(ids.pass_child));
  await press("ArrowRight");
  await shown(TIP);
  await press("Escape");
  await gone(TIP);
  assert(await exists(box + ":checked") && await active(title(ids.pass_child)));
  await press(" ");
  await shown(HINT);
  await press("Escape");
  await gone(HINT);
  assert(await exists(box + ":checked"));
  await press("Enter");
  await openAndReturn(title(ids.pass_child), ids.pass_child);
  assert(await exists(box + ":checked"));
  await oneStop();
  await click("[data-bulk=done]");
  await viewport(1440, 900);
  await shown(title(ids.root));
  await shown(card(ids.pass_child) + " button.task-tag");
  await click(card(ids.pass_child) + ' button[data-task-tag="lens"]');
  await wait(async () => await count(OPEN) === 1, "Filter matches one card");
  assert(await visible(title(ids.pass_child)));
  assert(!await exists(DIALOG));
  if (project) {
    await shown(".swim-context-pill");
    assert.equal(await text(".swim-root-link .id"), ids.root);
    assert.equal(await count(".swim-parent-btn"), 1);
  }
  await switchTo(TREE);
  await shown(row(ids.pass_child));
  assert(await exists(row(ids.root) + ".context"));
  await switchTo(BOARD);
  assert.equal(await count(OPEN), 1);
  await click(FILTERS + "[aria-expanded=false]");
  await click(".tree-subfilters .tag-filter");
  await shown(".tag-popover:popover-open");
  await press("Escape");
  await gone(".tag-popover:popover-open");
  assert.deepEqual(session.errors, []);
}

async function liveReturn(base, api, project) {
  const add = async (title, fields) => (await api("task_add", { project, type: "task", title, author: OWNER, ...fields })).id;
  const root = await add("Inspect mooring ropes", { status: "in-progress" });
  const first = await add("Inspect the fore line", { parent: root });
  const second = await add("Inspect the aft line", { parent: root });
  await viewport(1440, 900);
  await navigate(route(base, project));
  await shown(row(first));
  await switchTo(BOARD);
  await focus(title(first));
  await press("Enter");
  await shown(DIALOG + " [data-dialog=task][data-task=" + js(first) + "]");
  await api("task_update", { project, task: first, status: "closed", disposition: "completed", reason: "Inspected", author: OWNER });
  await gone(title(first));
  assert(await exists(DIALOG));
  await press("Escape");
  await gone(DIALOG);
  await frame();
  assert(await active(title(second)), "Removed card returns to its next sibling. Focus reached " + await evaluate("document.activeElement.outerHTML.slice(0,140)"));
  await oneStop();
  await click(title(second));
  await shown(DIALOG + " [data-dialog=task][data-task=" + js(second) + "]");
  await api("task_update", { project, task: second, status: "paused", author: OWNER });
  await shown(title(second) + '[data-status="paused"]');
  const track = card(second) + " " + TRACK;
  const paused = track + " [data-status=paused][data-current][data-end]";
  await shown(paused);
  assert.equal(await count(paused), 1);
  const [start, now] = await range();
  const from = Date.parse(await attr(paused, "data-start"));
  assert(start <= from && from < now);
  assert.equal(await attr(paused, "data-end"), await attr(AXIS + " time.swim-now", "datetime"));
  const pixels = (now - from) * (await rect(track)).width / (now - start);
  assert(await visible(paused + (pixels < 1 ? ".swim-marker.swim-subpixel" : ".swim-segment")), "Paused span: " + pixels + "px");
  await press("Escape");
  await gone(DIALOG);
  await frame();
  assert(await active(title(second)), "A moved task keeps its opener");
  await oneStop();
}

async function unreadable(base, projects, ids) {
  await viewport(1040, 650);
  await withParkedProjects([projects.ATL2], async () => {
    await navigate(route(base, null));
    await shown(row(ids.root));
    await switchTo(BOARD);
    await shown(ALERT + " button");
    assert.match(await text(".swim-lane:has(.workspace-read-error)"), /Unreadable/);
    assert.equal(await node(".swim-scroll", "scrollWidth"), await node(".swim-scroll", "clientWidth"));
    assert.equal(await count(ALERT), 1);
  });
  await click(ALERT + " button");
  await gone(ALERT);
  await withParkedProjects([projects.ATL, projects.ATL2], async () => {
    await navigate(route(base, null));
    await shown(row(ids.root));
    await switchTo(BOARD);
    await shown(".tree-read-errors .readerr-toggle");
    assert.match(await text(".tree-read-errors"), /Unavailable projects: 2/);
    assert.equal(await count(ALERT), 0);
  });
}

async function contextPage(base, api, projects) {
  const add = async (title, fields) => (await api("task_add", { project: projects.HRB, type: "task", title, author: OWNER, ...fields })).id;
  let parent = await add("Ancestor 1", {});
  for (let n = 2; n <= 50; n += 1) parent = await add("Ancestor " + n, { parent });
  const leaf = await add("MatchedLeaf", { parent });
  await withParkedProjects([projects.ATL2], async () => {
    await viewport(1440, 900);
    await navigate(route(base, null) + "&wq=MatchedLeaf");
    await shown("[role=treeitem].context");
    assert.equal(await count("[role=treeitem].context"), 50);
    assert.equal(await count("[role=treeitem]:not(.context)"), 0);
    await switchTo(BOARD);
    await shown(ALERT + " button");
    assert.equal(await count(".swim-lane:not(:has(.workspace-read-error)),.swim-lane button.disc,.swim-axis,.swim-card"), 0);
    assert.match(await text(".swim-panel .empty-tree"), /No matching tasks in loaded rows\./);
    assert.match(await text(".more-row"), /0\+ shown/);
    await click(LOAD);
    await shown(title(leaf));
    assert.equal(await count(OPEN), 1);
    assert.equal(await text(card(leaf) + " .swim-parent-btn .id"), parent);
    assert(await visible(ALERT + " button"));
    assert(!await exists(LOAD));
    await oneStop();
  });
}

async function paged(base, api, project) {

  await registerProject(api, project, "BAY");
  const add = async (title, fields) => (await api("task_add", { project, type: "task", title, author: OWNER, ...fields })).id;
  for (let n = 1; n <= 257; n += 1) await add("Inspect berth " + n, n <= 51 ? { tags: ["dock"] } : {});
  const scope = { project, view: "current", limit: 256, exclude_decisions: true, include_status_history: true };
  const progress = pageProgress();
  const pages = [];
  let page = await api("task_list", scope);
  // The byte limit can split the list across several pages. Put the child on the final page.
  while (page.next_cursor) {
    progress([page.next_cursor]);
    pages.push(page);
    page = await api("task_list", { ...scope, cursor: page.next_cursor });
  }
  assert(pages.length);
  const root = pages.at(-1).items.at(-1).id;
  const child = await add("First matching child", { parent: root });
  let updated = await api("task_list", scope);
  for (const expected of pages) {
    assert.deepEqual(updated.items.map(item => item.id), expected.items.map(item => item.id));
    assert(updated.next_cursor);
    updated = await api("task_list", { ...scope, cursor: updated.next_cursor });
  }
  assert.equal(updated.items[0].id, child);
  assert.equal(updated.next_cursor, null);
  await viewport(1280, 800);
  const request = await captureRequests(async () => {
    await navigate(route(base, project));
    await shown(row(pages[0].items[0].id));
  });
  assert(calls(request, "task_list").some(call => call.limit === 256 && call.exclude_decisions && call.include_status_history));
  await switchTo(BOARD);
  let size = pages[0].items.length;
  assert.equal(await count(OPEN), size);
  for (const expected of pages.slice(1)) {
    size += expected.items.length;
    await click(LOAD);
    await wait(async () => await count(OPEN) === size, "Load " + size + " tasks");
    assert(await active(LOAD));
  }
  assert.equal(await count(".swim-lane"), 1);
  assert.equal(await count(".swim-root-link"), 0);
  assert.equal(await node(card(root), 'closest(".swim-lane").querySelector("b").textContent'), "Standalone tasks");
  assert.equal(await attr(".swim-lane", "aria-label"), "Standalone tasks");
  assert((await text(".more-row")).includes(size + "+ shown"));
  assert.equal(await text(".swim-root-count"), size + "+ shown");
  assert((await text(".swim-lane-head")).includes(size + " loaded, more pages available"));
  assert(!await exists(".swim-scroll " + LOAD));
  const select = title(root);
  await click(card(root) + " .flow-info");
  assert.equal(await attr(select, "aria-current"), "true");
  await click(LOAD);
  await shown(title(child));
  assert.equal(await count(OPEN), 258);
  assert.equal(await count(".swim-root-link"), 1);
  assert.equal(await node(card(root), 'closest(".swim-lane").querySelector(".swim-root-link .id").textContent'), root);
  assert.equal(await attr(select, "aria-current"), "true");
  assert(await active(title(child)), "The disappearing continuation focuses the new card");
  await assertHit();
  assert(!await exists(LOAD));
  assert.match(await text(".more-row"), /258 shown, all loaded/);
  assert.equal(await count(TRACK), 258);
  const beforeMove = await node(card(child), "getBoundingClientRect().top");
  const update = (task, changes) => api("task_update", { project, task, author: OWNER, ...changes });
  await update(child, { status: "blocked", reason: "Waiting for a berth" });
  await shown(title(child) + '[data-status="blocked"]');
  assert(await active(title(child)));
  await assertHit();
  assert(Math.abs(await node(card(child), "getBoundingClientRect().top") - beforeMove) <= 1, "The promoted card stays below the headings");
  await focus(".tree-tools input");
  await evaluate("scrollTo(0,1250)");
  await update(child, { title: "Second inspection" });
  await wait(async () => await text(title(child)) === "Second inspection", "Live title update");
  assert(await active(".tree-tools input"), "A live update leaves the input focused");
  assert.equal(await evaluate("scrollY"), 1250);
  assert.equal(await evaluate("document.documentElement.scrollWidth"), 1280);
  await switchTo(TREE);
  assert.equal(await count("[role=treeitem]"), 258);
  await switchTo(BOARD);
  await click('[data-focus="tree-filter:all"]');
  await shown(LOAD);
  const loading = pageProgress();
  while (await exists(LOAD)) {
    const before = await count(OPEN);
    loading([before]);
    await click(LOAD);
    await wait(async () => await count(OPEN) > before, "Load more history in All");
  }
  await shown(title(child));
  await update(root, { status: "closed", disposition: "rejected", reason: "Superseded" });
  await shown(card(root) + " .chip[data-status=rejected]");
  assert.equal(await attr(title(root), "data-status"), "closed");
  for (const task of [root, child]) {
    await shown(card(task) + " .swim-cap");
    assert(!await exists(card(task) + " [data-current]"), "Closed branches stop at their last recorded change");
  }
  await click('[data-focus="tree-filter:open"]');
  await gone(title(root));
  await click(FILTERS);
  await click('[data-focus="tree-subfilter:proot"]');
  await wait(async () => await text(".swim-root-head b") === "Top-level tasks", "Top-level only grouping");
  assert.equal(await attr(".swim-lane", "aria-label"), "Top-level tasks");
  assert.equal(await count(".swim-root-link"), 0);

  const workspace = await captureRequests(async () => {
    await navigate(route(base, null));
    await shown("[role=treeitem]");
  });
  const list = calls(workspace, "task_list").find(call => call.all && call.limit === 50 && call.exclude_decisions && call.include_status_history);
  assert(list);
  const firstPage = await api("task_list", list);
  const secondPage = await api("task_list", { ...list, cursor: firstPage.next_cursor });
  const earliest = item => Math.min(...item.status_history.changes.filter(change => change.recorded_at)
    .map(change => Date.parse(change.recorded_at)));
  const chronological = items => [...Map.groupBy(items, item => item.project).values()].flatMap(group =>
    group.toSorted((a, b) => earliest(a) - earliest(b)).map(item => "swim:" + item.project + "#" + item.id));
  const identities = () => evaluate("[...document.querySelectorAll('.swim-card-open')].map(e=>e.dataset.focus)");
  await switchTo(BOARD);
  assert.equal(await count(OPEN), 50);
  assert.equal(await count(TRACK), 50);
  assert.match(await text(".more-row"), /50\+ shown/);
  await viewport(390, 720);
  await checkTracks(true);
  const first = await identities();
  assert.deepEqual(first, chronological(firstPage.items));
  await oneStop();
  const stop = await node(STOP, "dataset.focus");
  await focus(RULER);
  await axisKey("+");
  const zoomed = await range();
  assert(await exists(".swim-board[data-zoomed]"));
  await focus(LOAD);
  await press("Enter");
  await wait(async () => await count(OPEN) === 100, "Second workspace page");
  assert.deepEqual(await range(), zoomed, "Paging preserves the unpinned window");
  assert(await active(LOAD));
  const both = await identities();
  assert.deepEqual(both, chronological([...firstPage.items, ...secondPage.items]));
  assert.deepEqual(both.filter(id => first.includes(id)), first, "Earlier arrivals preserve the order of loaded tasks");
  await oneStop();
  assert.equal(await node(STOP, "dataset.focus"), stop);
  await switchTo(TREE);
  assert.equal(await count("[role=treeitem]"), 100);
  await switchTo(BOARD);
  assert.equal(await count(OPEN), 100);
  assert.deepEqual(await identities(), both);

  // All includes the closed parent if the byte boundary fell on one of the 51 tagged tasks.
  await navigate(route(base, null) + "&wfilter=all&wtag=dock");
  await shown("[role=treeitem]");
  await switchTo(BOARD);
  assert.equal(await attr('[data-focus="workspace:wfilter:all"]', "aria-pressed"), "true");
  const group = ".swim-lane .workspace-group-count";
  assert.equal(await text(group), "50+ shown");
  assert((await text(".swim-lane-head")).includes("50 loaded, more pages available"));
  await click(".swim-lane .disc");
  assert(!await visible(OPEN));
  const status = ".swim-panel [role=status]";
  const before = await node(status, "textContent");
  await focus(LOAD);
  await press("Enter");
  await gone(LOAD);
  assert(await active(BOARD));
  assert.equal(await count(STOP), 0);
  assert.equal(await count(OPEN), 51);
  assert.equal(await text(group), "51 matching");
  assert(!await visible(OPEN));
  assert.equal(before, "", "An empty status is mounted before loading");
  assert.match(await text(status), /All 51 tasks loaded\. 0 tasks visible\./);
  await click(".swim-lane .disc");
  await oneStop();
  assert.equal(await count(TRACK), 51);
  assert.equal(await node(status, "textContent"), "");
  assert.deepEqual(session.errors, []);
}

let seeded;
let failure;
try {
  seeded = await startFixture(binary, await realpath(await mkdtemp(join(directory, "fixture-"))), []);
  const { projects, ids, port } = seeded.fixture;
  const base = "http://127.0.0.1:" + port + "/";
  const api = adminApi(port);
  await api("task_update", { project: projects.BCN, task: ids.BCN.pass_child, tags: ["safety", "lens", "review"], author: OWNER });
  await session.start();
  await resizeFocusedCard(base, ids.BCN.archived);
  await scope(base, projects.BCN, ids.BCN);
  await scope(base, null, ids.BCN);
  await unreadable(base, projects, ids.BCN);
  await liveReturn(base, api, projects.BCN);
  await paged(base, api, join(directory, "BAY"));
  await history(base, api, projects.HRB);
  await contextPage(base, api, projects);
  assert.deepEqual(session.errors, []);
  console.log("Swimlanes and Tree verified across both Tasks views.");
} catch (error) {
  failure = error;
  throw error;
} finally {
  await finishSuite(session, failure, [() => seeded?.stop(), () => rm(directory, { recursive: true, force: true })]);
}
