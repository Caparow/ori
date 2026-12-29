// Both scopes keep their existing query, selection and continuation.
import { childProgress, dayKey, el, severityTag, statusChip, statusOptions, time } from "/admin/dom.js";
import { createTaskItems, parentRows, taskButtons, taskKey } from "/admin/task_items.js";

const TITLE = ".swim-card-open";
const STATUS = ".swim-narrow-btn";
const FOCUS = "swim:";
const GAP = 8;
const MARKER_PITCH = 16;
const DRAG_THRESHOLD = 4;
const WHEEL_STEP = 1.25;
const KEY_STEP = 1.5;
const PLOT = ".swim-axis-plot,.swim-plot";
const MARK = ".swim-marker,.swim-segment";
const ANNOUNCE_DELAY = 250;
const SCROLL_DELAY = 350;
const TIP_MIN_SPACE = 64;
const READOUT_GAP = 6;
const ENDPOINT_GAP = 64;
const NOW_GAP = 48;
const MIN_THUMB = 12;

/** Parents precede children. Recomputing families promotes a root when a later page brings its first match. */
export function projectLanes(rows) {
  const families = [];
  const byId = new Map();
  for (const row of rows) {
    let family = byId.get(row.parent);
    if (!family) {
      family = { root: row, rows: [] };
      families.push(family);
    }
    family.rows.push(row);
    byId.set(row.id, family);
  }
  const standalone = [];
  const lanes = [];
  for (const family of families) {
    if (family.rows.some(row => row !== family.root && !row.context)) lanes.push(family);
    else if (!family.root.context) standalone.push(family.root);
  }
  if (standalone.length) lanes.push({ root: null, rows: standalone });
  return lanes;
}

function leapNote(changes, index) {
  const raw = changes[index].recorded_at;
  const before = changes[index - 1]?.recorded_at;
  const after = changes[index + 1]?.recorded_at;
  const prefix = before || after ? "Span not plotted (leap second): " : "Unplotted leap second: ";
  const stamps = [before, raw, after].filter(Boolean);
  const reason = ". Browser Date cannot place leap seconds on the time axis.";
  return el("span", { class: "swim-note swim-leap", title: prefix + stamps.join(" – ") + reason },
    prefix, stamps.map((iso, i) => [i ? " – " : null, el("span", { class: "swim-iso" }, iso)]),
    el("span", { class: "sr" }, reason));
}

function clamp(value, low, high) {
  return value < low ? low : value > high ? high : value;
}

function portion(duration, fraction) {
  return fraction === 1 ? duration : BigInt(Math.round(Number(duration) * fraction));
}

function fractionAt(rect, x) {
  return clamp((x - rect.left) / rect.width, 0, 1);
}

function bindPlot(board, ticks, view, redraw, inspect, signal) {
  const win = board.ownerDocument.defaultView;
  const { start, end, minimum } = view;
  const full = end - start;
  const zoomable = full > minimum;
  const modified = event => event.altKey || event.metaKey;
  const options = { capture: true, passive: false, signal };
  let hitFullAt = -Infinity;
  let pinch = null;
  let finish = null;
  let dragged = null;
  function show(left, span, immediate) {
    const from = clamp(left, start, end - span);
    inspect.dismiss();
    if (view.span < full && span === full) hitFullAt = win.performance.now();
    if (view.from === from && view.span === span && !immediate) return;
    view.from = from;
    view.span = span;
    redraw(immediate);
  }
  function zoom(range, factor, anchor, immediate) {
    const span = clamp(portion(range.span, factor), minimum, full);
    if (factor > 1 && span * 1000n >= full * 995n) show(start, full, immediate);
    else show(range.from + portion(range.span - span, anchor), span, immediate);
  }
  if (zoomable) {
    ticks.tabIndex = 0;
    ticks.role = "group";
    ticks.dataset.focus = FOCUS + "axis";
    ticks.title = "Scroll or pinch to zoom, drag to pan, double-click to fit";
    ticks.ariaLabel = "Time axis. Scroll or use + and − to zoom. Drag or use Left and Right to pan. Double-click or press 0 to reset.";
  }
  board.addEventListener("wheel", event => {
    const plot = event.target.closest(PLOT);
    if (!plot || !zoomable || modified(event)) return;
    if (finish || pinch) return event.preventDefault();
    const { deltaMode, deltaX, deltaY, ctrlKey, shiftKey } = event;
    const rect = ticks.getBoundingClientRect();
    if (!ctrlKey) {
      if (shiftKey || Math.abs(deltaX) > Math.abs(deltaY)) {
        const distance = shiftKey && deltaY ? deltaY : deltaX;
        if (!distance || view.span === full) return;
        event.preventDefault();
        show(view.from + portion(view.span, distance / rect.width), view.span, false);
        return;
      }
      if (Math.abs(deltaX) === Math.abs(deltaY)) return;
      if (plot.matches(".swim-plot") && deltaY > 0 && view.span === full && win.performance.now() - hitFullAt > SCROLL_DELAY) return;
    }
    event.preventDefault();
    const factor = deltaMode === 1 || Math.abs(deltaY) >= 50 ? WHEEL_STEP ** Math.sign(deltaY) :
      Math.exp(clamp(deltaY, -120, 120) * (ctrlKey ? 0.01 : 0.0055));
    zoom(view, factor, fractionAt(rect, event.clientX), false);
  }, options);
  board.addEventListener("gesturestart", event => {
    if (!zoomable || modified(event) || !event.target.closest(PLOT) || win.matchMedia("(pointer: coarse)").matches) return;
    event.preventDefault();
    if (finish || pinch) return;
    inspect.dismiss();
    pinch = { from: view.from, span: view.span, anchor: fractionAt(ticks.getBoundingClientRect(), event.clientX) };
  }, options);
  board.addEventListener("gesturechange", event => {
    if (!pinch) return;
    event.preventDefault();
    if (event.scale > 0) zoom(pinch, 1 / event.scale, pinch.anchor, false);
  }, options);
  board.addEventListener("gestureend", event => {
    if (pinch) event.preventDefault();
    pinch = null;
  }, options);
  board.addEventListener("dblclick", event => {
    if (finish || pinch || !zoomable || modified(event) || event.ctrlKey || event.shiftKey || event.button || !event.target.closest(PLOT)) return;
    if (!inspect.markAt(event)) show(start, full, true);
  }, { signal });
  ticks.addEventListener("blur", () => { delete ticks.dataset.pointerFocus; }, { signal });
  ticks.addEventListener("keydown", event => {
    delete ticks.dataset.pointerFocus;
    if (!zoomable || modified(event) || event.ctrlKey || event.isComposing) return;
    const { key, shiftKey } = event;
    if (finish || pinch) {
      if (["+", "=", "-", "_", "0", "Home", "End", "ArrowLeft", "ArrowRight"].includes(key)) event.preventDefault();
      return;
    }
    const { from, span } = view;
    if (key === "+" || key === "=") zoom(view, 1 / KEY_STEP, 0.5, true);
    else if (key === "-" || key === "_") zoom(view, KEY_STEP, 0.5, true);
    else if (key === "0") show(start, full, true);
    else if (key === "Home") show(start, span, true);
    else if (key === "End") show(end - span, span, true);
    else if (key === "ArrowLeft" || key === "ArrowRight") {
      const distance = span / (shiftKey ? 2n : 5n);
      show(from + (key === "ArrowRight" ? distance : -distance), span, true);
    } else return;
    event.preventDefault();
  }, { signal });

  board.addEventListener("pointerdown", event => {
    dragged = null;
    if (pinch || event.pointerType !== "mouse" || event.button || modified(event) || event.ctrlKey || event.shiftKey) return;
    const target = event.target.closest(PLOT);
    if (!target) return;
    if (finish) finish();
    const { pointerId, clientX, clientY } = event;
    const { from, span } = view;
    const width = ticks.getBoundingClientRect().width;
    const gesture = new win.AbortController();
    const options = { signal: gesture.signal };
    finish = () => {
      gesture.abort();
      finish = null;
      board.removeAttribute("data-panning");
      if (target.hasPointerCapture(pointerId)) target.releasePointerCapture(pointerId);
    };
    win.addEventListener("pointermove", move => {
      if (move.pointerId !== pointerId) return;
      if (move.buttons !== 1) return finish();
      const dx = move.clientX - clientX;
      if (dragged === null) {
        if (Math.abs(dx) < DRAG_THRESHOLD || Math.abs(dx) < Math.abs(move.clientY - clientY)) return;
        target.setPointerCapture(pointerId);
        if (span < full) board.dataset.panning = "true";
        dragged = pointerId;
      }
      show(from - portion(span, dx / width), span, false);
    }, options);
    for (const name of ["pointerup", "pointercancel", "lostpointercapture"]) {
      win.addEventListener(name, end => {
        if (end.pointerId === pointerId) finish();
      }, options);
    }
  }, { signal });
  // Keep the current focus until a click, including while dragging across other cards.
  board.addEventListener("mousedown", event => {
    if (finish) event.preventDefault();
  }, { signal });
  board.addEventListener("click", event => {
    if (dragged !== null && event.pointerId === dragged) {
      dragged = null;
      event.stopPropagation();
      event.preventDefault();
      return;
    }
    const plot = event.target.closest(PLOT);
    if (!plot || pinch) return;
    if (plot.matches(".swim-axis-plot") && zoomable) {
      if (event.pointerType === "mouse") ticks.dataset.pointerFocus = "true";
      ticks.focus({ preventScroll: true });
    }
    inspect.pin(event);
  }, { capture: true, signal });
  function cancel() {
    if (finish) finish();
    pinch = null;
    inspect.dismiss();
  }
  win.addEventListener("blur", cancel, { signal });
  signal.addEventListener("abort", cancel);
}

function durationLabel(ns) {
  if (ns < 1000n) return { text: ns + " ns", rounded: false };
  if (ns < 60000000000n) {
    const [scale, unit] = ns < 1000000n ? [1000n, "µs"] : ns < 1000000000n ? [1000000n, "ms"] : [1000000000n, "s"];
    const step = scale / 100n;
    return { text: Number((ns + step / 2n) / step) / 100 + " " + unit, rounded: ns % step !== 0n };
  }
  const seconds = Number(ns / 1000000000n);
  const [unit, word, subunit, suffix] = seconds >= 86400 ? [86400, "d", 3600, "h"] :
    seconds >= 3600 ? [3600, "h", 60, "m"] : [60, "m", 1, "s"];
  const rest = Math.floor(seconds % unit / subunit);
  return { text: Math.floor(seconds / unit) + " " + word + (rest ? " " + rest + " " + suffix : ""), rounded: false };
}

function returnToTitle(mark) {
  const card = mark.closest(".swim-card");
  card.querySelector(TITLE).focus({ preventScroll: true });
  card.querySelector(".flow-hint:popover-open")?.hidePopover();
}

function bindInspection(board, axis, content, pointer, signal) {
  const doc = board.ownerDocument;
  const win = doc.defaultView;
  const tip = el("div", { class: "swim-tip", role: "tooltip", popover: "manual" });
  axis.append(tip);
  let active = null;
  let keyboard = false;
  let anchor = null;
  const touch = win.matchMedia("(pointer: coarse), (max-width: 520px)");
  const hover = win.matchMedia("(hover: hover)");

  // A visible bar takes priority over a neighboring diamond's invisible apron.
  function markAt(event) {
    const target = event.target;
    if (!target.matches(".swim-marker")) return target.closest(".swim-segment");
    const radius = touch.matches ? 18.5 : 11.5;
    let nearest = null;
    let body = null;
    let bar = null;
    let distance = Infinity;
    for (const mark of target.parentElement.querySelectorAll("[role=img]:not([hidden])")) {
      const rect = mark.getBoundingClientRect();
      const dy = Math.abs(event.clientY - rect.top - rect.height / 2);
      if (mark.matches(".swim-segment")) {
        if (event.clientX >= rect.left && event.clientX <= rect.right && dy <= 12) {
          if (dy <= 7) body = mark;
          bar = mark;
        }
        continue;
      }
      const dx = Math.abs(event.clientX - rect.left - rect.width / 2);
      if (dx > radius || dy > radius) continue;
      if (dx + dy <= 8) return mark;
      const d = dx * dx + dy * dy;
      if (d < distance) {
        nearest = mark;
        distance = d;
      }
    }
    return body ?? nearest ?? bar ?? target;
  }
  function hide() {
    if (!active) return;
    delete active.dataset.active;
    active = null;
    keyboard = false;
    delete tip.dataset.pinned;
    tip.hidePopover();
    tip.replaceChildren();
  }
  function dismiss() {
    hide();
    pointer(null);
  }
  function place(x) {
    const mark = active;
    const box = mark.getBoundingClientRect();
    const viewport = doc.documentElement;
    const heading = mark.closest(".swim-lane").querySelector(".swim-lane-head");
    const upper = Math.max(0, axis.getBoundingClientRect().bottom, heading.getBoundingClientRect().bottom) + GAP;
    const above = box.top - GAP - upper;
    const below = viewport.clientHeight - GAP - box.bottom - GAP;
    if (!mark.checkVisibility() || box.top < upper - GAP || box.bottom > viewport.clientHeight ||
        Math.max(above, below) < TIP_MIN_SPACE) {
      hide();
      if (doc.activeElement === mark) returnToTitle(mark);
      return;
    }
    anchor = box;
    tip.style.left = "";
    tip.style.top = "";
    tip.style.maxHeight = "";
    tip.replaceChildren(...content(mark));
    if (!tip.matches(":popover-open")) tip.showPopover();
    const height = tip.getBoundingClientRect().height;
    const up = height <= above || height > below && above >= below;
    const room = up ? above : below;
    if (height > room) tip.style.maxHeight = room + "px";
    const center = x !== null && mark.matches(".swim-segment") ? clamp(x, box.left, box.right) : box.left + box.width / 2;
    tip.style.left = clamp(center - tip.offsetWidth / 2, GAP, viewport.clientWidth - tip.offsetWidth - GAP) + "px";
    tip.style.top = (up ? box.top - GAP - Math.min(height, room) : box.bottom + GAP) + "px";
  }
  function show(mark, x, pinned) {
    if (active === mark && !pinned) return;
    hide();
    if (!mark || doc.querySelector(".tag-popover:popover-open")) return;
    board.querySelector(".flow-hint:popover-open")?.hidePopover();
    active = mark;
    keyboard = x === null;
    mark.dataset.active = "true";
    if (pinned) tip.dataset.pinned = "true";
    place(x);
  }
  function pin(event) {
    const mark = markAt(event);
    if (tip.dataset.pinned && active === mark) hide();
    else show(mark, event.clientX, true);
  }
  function move(event) {
    if (event.pointerType !== "mouse" || !hover.matches || board.hasAttribute("data-panning") || event.buttons) return;
    if (keyboard && event.type === "pointerover") return;
    keyboard = false;
    if (!event.target.closest(PLOT)) {
      pointer(null);
      if (!tip.dataset.pinned) hide();
      return;
    }
    const mark = markAt(event);
    pointer(event, mark);
    if (!tip.dataset.pinned) show(mark, event.clientX, false);
  }
  board.addEventListener("pointerover", move, { signal });
  board.addEventListener("pointermove", move, { signal });
  board.addEventListener("pointerleave", () => {
    pointer(null);
    if (!tip.dataset.pinned && !keyboard) hide();
  }, { signal });
  doc.addEventListener("pointerdown", event => {
    if (!tip.contains(event.target) && !event.target.closest(PLOT)) dismiss();
  }, { capture: true, signal });
  doc.addEventListener("beforetoggle", event => {
    if (event.newState === "open" && event.target.matches(".tag-popover,.flow-hint")) dismiss();
  }, { capture: true, signal });
  // Revealing a keyboard target can queue scroll and layout events before placement.
  function unchanged() {
    const box = active.getBoundingClientRect();
    return box.x === anchor.x && box.y === anchor.y && box.width === anchor.width && box.height === anchor.height;
  }
  win.addEventListener("scroll", event => {
    if (event.target === tip || active && unchanged()) return;
    dismiss();
  }, { capture: true, passive: true, signal });
  function resize() {
    pointer(null);
    if (tip.dataset.pinned) place(null);
    else if (active && (!keyboard || !unchanged())) hide();
  }
  win.addEventListener("resize", resize, { signal });
  function focus(mark) {
    pointer(null);
    mark.focus({ preventScroll: true });
    if (active === mark) hide();
    show(mark, null, false);
  }
  board.addEventListener("focusout", event => {
    if (event.target.matches(MARK) && !tip.dataset.pinned) hide();
  }, { signal });
  doc.addEventListener("keydown", event => {
    if (event.isComposing || event.altKey || event.metaKey || event.ctrlKey) return;
    const { key, target } = event;
    const inspecting = board.contains(target) && target.matches(MARK);
    if (key === "Escape" && (active || inspecting) || inspecting && (key === "ArrowUp" || key === "ArrowDown")) {
      event.preventDefault();
      dismiss();
      if (inspecting) returnToTitle(target);
    } else if (inspecting && (key === "ArrowLeft" || key === "ArrowRight")) {
      event.preventDefault();
      const marks = [...target.parentElement.querySelectorAll("[role=img]:not([hidden])")];
      focus(marks[marks.indexOf(target) + (key === "ArrowRight" ? 1 : -1)] ?? target);
    }
  }, { capture: true, signal });
  function enter(item) {
    const first = item.article.querySelector(".swim-track [role=img]:not([hidden])");
    if (!first) return false;
    focus(first);
    return true;
  }
  return { markAt, pin, dismiss, enter, resize };
}

function createTimeline({ clock, vocabulary }, groups, board, axis, query, previous) {
  const MILLISECOND = 1000000n;
  const SECOND = 1000n * MILLISECOND;
  const MINUTE = 60n * SECOND;
  const DAY = 24n * 60n * MINUTE;

  function instant(iso) {
    if (/T\d\d:\d\d:60/.test(iso)) return null;
    // Keep the fractional digits below the millisecond precision of the shared clock.
    const fraction = /\.(\d+)/.exec(iso);
    const nanos = fraction ? fraction[1].slice(3).padEnd(6, "0") : "0";
    return { iso, at: BigInt(clock.date(iso).getTime()) * MILLISECOND + BigInt(nanos), fraction: fraction ? fraction[0] : "" };
  }

  const now = instant(clock.date(clock.now()).toISOString());
  const records = new Map();
  let start = null;
  let end = null;
  for (const { matches } of groups) {
    for (const row of matches) {
      const { changes, current } = row.status_history;
      const points = changes.map(change => change.recorded_at ? instant(change.recorded_at) : null);
      let first = null;
      for (const point of points) {
        if (!point) continue;
        if (!first || point.at < first.at) first = point;
        if (!start || point.at < start.at) start = point;
        if (!end || point.at > end.at) end = point;
      }
      const last = points.at(-1);
      const live = current && last && last.at <= now.at;
      if (live && end.at <= now.at) end = now;
      records.set(row, { points, first, live });
    }
    matches.sort((a, b) => {
      const left = records.get(a).first;
      const right = records.get(b).first;
      return left && right ? Number(left.at - right.at) : Number(Boolean(right)) - Number(Boolean(left));
    });
  }

  const full = start ? end.at - start.at : 0n;
  const minimum = full >= SECOND ? SECOND : MILLISECOND;
  const view = { start: start?.at, end: end?.at, minimum, from: start?.at, span: full };
  if (previous && previous.query === query && previous.span >= minimum && previous.span < full) {
    view.span = previous.span;
    const latest = end.at - view.span;
    view.from = previous.pinned && end === now ? latest : clamp(previous.from, start.at, latest);
  }
  function position(at) {
    return view.span ? 100 * Number(at - view.from) / Number(view.span) : 50;
  }
  const win = board.ownerDocument.defaultView;
  const lifetime = new win.AbortController();
  const readout = el("span", { class: "swim-readout", "aria-hidden": "true", hidden: true });
  const ticks = el("div", { class: "swim-ticks" });
  const thumb = el("span");
  const viewport = el("div", { class: "swim-viewport", "aria-hidden": "true", hidden: true }, thumb);
  const axisPlot = el("div", { class: "swim-axis-plot" }, ticks, viewport);
  const announcement = el("span", { class: "sr", "aria-live": "polite", "aria-atomic": "true" });
  if (!start) ticks.textContent = "Status history";
  axis.replaceChildren(el("span", { class: "swim-axis-title" }, "Task"), axisPlot, announcement);
  function pointAt(at) {
    if (at === end.at) return end;
    if (at === start.at) return start;
    const nanos = (at % MILLISECOND + MILLISECOND) % MILLISECOND;
    const iso = clock.date(Number((at - nanos) / MILLISECOND)).toISOString();
    return instant(iso.replace("Z", String(nanos).padStart(6, "0") + "Z"));
  }
  const localYear = point => clock.date(point.iso).getFullYear();
  const localDay = point => dayKey(clock.date(point.iso), clock.zone);
  const offset = point => -clock.date(point.iso).getTimezoneOffset();
  function zone(point) {
    const minutes = offset(point);
    const rest = Math.abs(minutes) % 60;
    return "UTC" + (minutes < 0 ? "-" : "+") + Math.floor(Math.abs(minutes) / 60) +
      (rest ? ":" + String(rest).padStart(2, "0") : "");
  }
  // A repeated wall time also exists under the offset on the other side of the change.
  function repeated(point) {
    const at = clock.date(point.iso).getTime();
    const current = offset(point);
    return [-86400000, 86400000].some(delta => {
      const other = -clock.date(at + delta).getTimezoneOffset();
      return current !== other && -clock.date(at + (current - other) * 60000).getTimezoneOffset() === other;
    });
  }
  const ambiguous = (first, last) => offset(first) !== offset(last) || repeated(first) || repeated(last);
  let clockOffsets = false;

  // Advance calendar ticks in local time, including across short and long DST days.
  function tickTimes(width) {
    const { from, span } = view;
    if (!span) return [from];
    const to = from + span;
    const values = [from];
    const spacing = width < 380 ? 84 : 104;
    const desired = Number(span) * spacing / width / Number(MILLISECOND);
    function add(at) {
      const distance = delta => Number(delta) / Number(span) * width;
      const left = values.length === 1 ? ENDPOINT_GAP : spacing;
      const right = end === now && to === now.at ? NOW_GAP : ENDPOINT_GAP;
      if (distance(at - values.at(-1)) >= left && distance(to - at) >= right) values.push(at);
    }
    const step = [1, 5, 10, 50, 100, 250, 500, 1000, 5000, 10000, 15000, 30000, 60000, 300000, 900000, 1800000]
      .find(ms => ms >= desired);
    if (step) {
      const delta = BigInt(step) * MILLISECOND;
      for (let at = from - from % delta; at < to; at += delta) add(at);
    } else {
      const hours = [1, 3, 6, 12].find(size => size * 3600000 >= desired);
      const days = [1, 2, 3, 5, 7, 14].find(size => size * 86400000 >= desired);
      const months = [1, 3, 12].find(size => size * 30.4375 * 86400000 >= desired);
      if (months) {
        const date = clock.date(pointAt(from).iso);
        date.setHours(hours ? Math.floor(date.getHours() / hours) * hours : 0, 0, 0, 0);
        if (!hours && !days) date.setMonth(Math.floor(date.getMonth() / months) * months, 1);
        if (!hours && days >= 7) date.setDate(date.getDate() - (date.getDay() + 6) % 7);
        while (BigInt(date.getTime()) * MILLISECOND < to) {
          add(BigInt(date.getTime()) * MILLISECOND);
          if (hours) date.setHours((Math.floor(date.getHours() / hours) + 1) * hours);
          else {
            if (days) date.setDate(date.getDate() + days);
            else date.setMonth(date.getMonth() + months);
            date.setHours(0, 0, 0, 0);
          }
        }
      }
    }
    values.push(to);
    return values;
  }

  function tickLabel(point, prior, cursor) {
    const { span, from } = view;
    const currentYear = localYear(now);
    const year = localYear(pointAt(from)) !== currentYear || localYear(pointAt(from + span)) !== currentYear ? "numeric" : undefined;
    const format = span >= (cursor ? 60n : 4n) * DAY ? "date" :
      prior && localDay(point) === localDay(prior) ? "clock" : "datetime";
    const label = time(point.iso, clock, { format, year });
    if (point === now && span && !cursor) {
      label.textContent = "Now";
      return label;
    } else if (span < 4n * MINUTE) {
      const second = local.formatToParts(clock.date(point.iso)).find(part => part.type === "second");
      label.append(":" + second.value);
      const digits = span < MILLISECOND ? 9 : span < SECOND ? 3 : span < 10n * SECOND ? 1 : 0;
      if (digits) label.append("." + point.fraction.slice(1).padEnd(digits, "0").slice(0, digits));
    }
    if (clockOffsets && (!prior || offset(point) !== offset(prior))) label.append(" " + zone(point));
    return label;
  }

  function drawTicks(width) {
    const points = tickTimes(width).map(pointAt);
    clockOffsets = view.span < 4n * DAY && ambiguous(points[0], points.at(-1));
    let labels;
    // Thinning a tick can move the day or offset change to the next retained label.
    for (;;) {
      labels = points.map((point, index) => {
        const label = tickLabel(point, points[index - 1], false);
        label.className = point === now ? "swim-tick swim-now" : "swim-tick";
        label.style.left = position(point.at) + "%";
        label.title = stamp(point);
        return label;
      });
      ticks.replaceChildren(readout, ...labels);
      if (points.length <= 2) break;
      const boxes = labels.map(label => label.getBoundingClientRect());
      const collision = boxes.findIndex((box, i) => i && box.left < boxes[i - 1].right + GAP);
      if (collision < 0) break;
      points.splice(Math.min(collision, points.length - 2), 1);
    }
    const rules = labels.map(label =>
      el("i", { class: label.matches(".swim-now") ? "swim-now" : null, style: { left: label.style.left } }));
    for (const { grid, hair } of overlays) grid.replaceChildren(...rules.map(line => line.cloneNode()), hair);
  }

  const local = new axis.ownerDocument.defaultView.Intl.DateTimeFormat(clock.locale, {
    timeZone: clock.zone, dateStyle: "medium", timeStyle: "long", hourCycle: "h23",
  });
  function stamp(point) {
    point.label ??= local.formatToParts(clock.date(point.iso))
      .map(part => part.type === "second" ? part.value + point.fraction : part.value).join("");
    return point === now ? "Now (" + point.label + ")" : point.label;
  }
  const tracks = new Map();
  const overlays = [];
  const details = new WeakMap();
  function tipContent(mark) {
    const { point, next, duration, terminal, word, glyph } = details.get(mark);
    const { status, rejected } = mark.dataset;
    const tiny = mark.matches(".swim-subpixel");
    const length = duration ? durationLabel(duration) : { text: terminal ? "Ended" : "Instant", rounded: false };
    const last = duration && next !== now ? next : point;
    const showZone = clockOffsets || ambiguous(point, duration ? next : point);
    const suffix = value => showZone ? el("span", { class: "swim-offset" }, "\u00a0" + zone(value)) : null;
    const precision = value => value.fraction.slice(1).replace(/0+$/, "").length;
    const digits = Math.max(precision(point), precision(last), duration && duration < SECOND ? 3 : 0);
    const year = localYear(point) !== localYear(now) || localYear(last) !== localYear(now) ? "numeric" : undefined;
    function display(value, format) {
      const base = time(value.iso, clock, { format, year }).textContent;
      const second = local.formatToParts(clock.date(value.iso)).find(part => part.type === "second");
      const fraction = digits ? "." + value.fraction.slice(1).padEnd(9, "0").slice(0, Math.ceil(digits / 3) * 3) : "";
      return el("span", {}, base + ":" + second.value + fraction, suffix(value));
    }
    const times = el("div", { class: "swim-tip-time" }, display(point, "datetime"));
    if (duration) times.append(" → ", next === now ? el("span", { class: "swim-now" }, "Now (live)", suffix(now)) :
      display(next, localDay(next) === localDay(point) ? "clock" : "datetime"));
    const notes = [];
    if (tiny && duration < SECOND || length.rounded) notes.push(duration.toLocaleString(clock.locale) + " ns");
    if (tiny) notes.push("Narrower than 1 px at this scale · Zoom in to expand");
    if (terminal) notes.push("History ended here");
    const heading = el("div", { class: "swim-tip-head" },
      el("span", { class: "swim-tip-status", "data-status": status, "data-rejected": rejected }, glyph + " " + word),
      el("span", { class: "swim-tip-duration" }, length.text));
    return notes.length ? [heading, times, el("div", { class: "swim-tip-note" }, notes.join(" · "))] : [heading, times];
  }

  function pointer(event, mark) {
    if (!full) return;
    const hide = event === null;
    if (readout.hidden !== hide) {
      readout.hidden = hide;
      for (const { hair } of overlays) hair.hidden = hide;
      if (hide) for (const label of ticks.querySelectorAll("[data-occluded]")) delete label.dataset.occluded;
    }
    if (hide) return;
    const rect = ticks.getBoundingClientRect();
    const diamond = mark?.matches(".swim-marker");
    const at = diamond ? details.get(mark).point.at : view.from + portion(view.span, fractionAt(rect, event.clientX));
    const x = position(at);
    board.style.setProperty("--swim-pointer-x", x + "%");
    readout.textContent = tickLabel(pointAt(at), null, true).textContent;
    readout.style.left = clamp(x * rect.width / 100 - readout.offsetWidth / 2, 0, rect.width - readout.offsetWidth) + "px";
    const pill = readout.getBoundingClientRect();
    for (const label of ticks.querySelectorAll(".swim-tick")) {
      const box = label.getBoundingClientRect();
      if (box.right >= pill.left - READOUT_GAP && box.left <= pill.right + READOUT_GAP) label.dataset.occluded = "true";
      else delete label.dataset.occluded;
    }
  }

  function track(row, label) {
    const { changes, truncated } = row.status_history;
    const { points, first, live } = records.get(row);
    const strip = el("div", { class: "swim-track", role: "group", "aria-label": "Status history" });
    const hair = el("span", { class: "swim-crosshair", hidden: true });
    const grid = el("div", { class: "swim-gridlines", "aria-hidden": "true" }, hair);
    const plot = el("div", { class: "swim-plot" }, grid, strip);
    overlays.push({ grid, hair });
    if (truncated) label.append(el("span", { class: "swim-note" }, "History truncated"));
    points.forEach((point, index) => {
      if (!point && changes[index].recorded_at) label.append(leapNote(changes, index));
    });
    if (!first) {
      strip.classList.add("swim-undated");
      if (!changes.some(change => change.recorded_at)) strip.append(el("span", {}, "No timestamps"));
      return plot;
    }
    if (changes.some(change => !change.recorded_at)) label.append(el("span", { class: "swim-note" }, "Missing timestamps"));
    const marks = [];
    tracks.set(strip, marks);
    points.forEach((point, index) => {
      if (!point) return;
      const next = index === points.length - 1 && live ? now : points[index + 1];
      if (!next && changes[index + 1]?.recorded_at) return;
      const span = next && next.at > point.at;
      const terminal = !live && index === points.length - 1;
      const { status, disposition } = changes[index];
      const rejected = status === "closed" && (disposition ?? (terminal && row.disposition)) === "rejected";
      const word = rejected ? vocabulary.closures.rejected : vocabulary.status[status];
      const glyph = vocabulary.statusGlyphs[rejected ? "rejected" : status];
      const text = word + ", " + stamp(point) + (span ? " – " + stamp(next) : "");
      const mark = el("span", { class: span ? "swim-segment" : "swim-marker", role: "img",
        "data-status": status, "data-start": point.iso, "data-end": span && next.iso, "data-current": next === now,
        "data-rejected": rejected && "true", "aria-label": text, tabindex: "-1" });
      const duration = span ? next.at - point.at : 0n;
      details.set(mark, { point, next, duration, terminal, word, glyph });
      marks.push({ mark, at: point.at, duration, text });
      strip.append(mark);
    });
    if (!live && (points.at(-1) || !changes.at(-1).recorded_at)) {
      const cap = el("span", { class: "swim-cap", "aria-hidden": "true" });
      marks.push({ mark: cap, at: points.findLast(Boolean).at, duration: 0n });
      strip.append(cap);
    }
    return plot;
  }

  // Stack colliding diamonds without shifting their time coordinate or widening a short span.
  function draw() {
    if (!start) return;
    const focused = board.ownerDocument.activeElement;
    const width = ticks.getBoundingClientRect().width;
    drawTicks(width);
    board.toggleAttribute("data-zoomed", view.span < full);
    const { from, span } = view;
    const to = from + span;
    board.toggleAttribute("data-earlier", from > start.at);
    board.toggleAttribute("data-later", to < end.at);
    viewport.hidden = span === full;
    if (!viewport.hidden) {
      const fraction = Math.min(1, Math.max(MIN_THUMB / axisPlot.getBoundingClientRect().width, Number(span) / Number(full)));
      thumb.style.width = fraction * 100 + "%";
      thumb.style.left = (1 - fraction) * Number(from - start.at) / Number(full - span) * 100 + "%";
    }
    for (const [strip, marks] of tracks) {
      const levels = [];
      for (const { mark, at, duration, text } of marks) {
        const until = at + duration;
        const tiny = duration > 0n && Number(duration) / Number(span) * width < 1;
        mark.hidden = duration && !tiny ? until <= from || at >= to : at < from || at > to;
        if (mark.hidden) continue;
        const left = position(at < from ? from : at);
        mark.style.left = left + "%";
        if (mark.classList.contains("swim-cap")) {
          const last = mark.previousElementSibling;
          if (last && !last.hidden && last.matches(".swim-marker")) {
            mark.dataset.aroundMarker = "true";
            mark.style.setProperty("--offset", last.style.getPropertyValue("--offset"));
          } else delete mark.dataset.aroundMarker;
          continue;
        }
        if (duration) {
          if (tiny !== mark.classList.contains("swim-subpixel")) {
            mark.className = tiny ? "swim-marker swim-subpixel" : "swim-segment";
            mark.setAttribute("aria-label", tiny ? text + ", " + duration + " ns, < 1px at current scale" : text);
          }
          if (!tiny) {
            const right = position(until > to ? to : until);
            mark.style.setProperty("--extent", right - left + "%");
            mark.toggleAttribute("data-clip-left", at < from);
            mark.toggleAttribute("data-clip-right", until > to);
            continue;
          }
        }
        const x = left * width / 100;
        const slot = levels.findIndex(previous => x - previous >= MARKER_PITCH);
        const level = slot < 0 ? levels.length : slot;
        levels[level] = x;
        mark.style.setProperty("--offset", level * MARKER_PITCH + "px");
      }
      strip.style.setProperty("--extra", Math.max(0, levels.length - 1) * MARKER_PITCH + "px");
    }
    if (board.contains(focused) && focused.matches(MARK) && focused.hidden) returnToTitle(focused);
  }
  const inspect = bindInspection(board, axis, tipContent, pointer, lifetime.signal);
  let timer = null;
  function announce() {
    announcement.textContent = "Showing " + stamp(pointAt(view.from)) + " – " + stamp(pointAt(view.from + view.span));
  }
  if (start) bindPlot(board, ticks, view, immediate => {
    draw();
    win.clearTimeout(timer);
    if (immediate) announce();
    else timer = win.setTimeout(announce, ANNOUNCE_DELAY);
  }, inspect, lifetime.signal);
  function resize() {
    draw();
    inspect.resize();
  }
  function dispose() {
    lifetime.abort();
    win.clearTimeout(timer);
    board.removeAttribute("data-zoomed");
    board.removeAttribute("data-earlier");
    board.removeAttribute("data-later");
    board.style.removeProperty("--swim-pointer-x");
    if (view.span === full) return null;
    return { query, from: view.from, span: view.span, pinned: end === now && view.from + view.span === end.at };
  }
  return { track, resize, dispose, inspect: inspect.enter, zoomable: full > minimum };
}

function navigate(cards, current, key, stacked, kanban) {
  if (key === "Home") return cards[0];
  if (key === "End") return cards.at(-1);
  const { status, lane } = current.dataset;
  if (key === "ArrowLeft" || key === "ArrowRight") {
    if (!kanban) return current;
    const first = new Map();
    for (const card of cards) {
      if (card.dataset.lane === lane && !first.has(card.dataset.status)) first.set(card.dataset.status, card);
    }
    const index = [...first.keys()].indexOf(status);
    return [...first.values()][index + (key === "ArrowRight" ? 1 : -1)] ?? current;
  }
  if (!["ArrowDown", "ArrowUp", "j", "k"].includes(key)) return null;
  const column = !kanban || stacked ? cards : cards.filter(card => card.dataset.status === status);
  return column[column.indexOf(current) + (key === "ArrowDown" || key === "j" ? 1 : -1)] ?? current;
}

// Fit the whole card where possible, then its focused control. Spend only spare space on clearance.
function movement(start, end, low, high, control, card) {
  const bounds = card && card[high] - card[low] <= end - start + 0.5 ? card : control;
  const pad = Math.max(0, Math.min(GAP, (end - start - (bounds[high] - bounds[low])) / 2));
  if (bounds[low] < start + pad) return bounds[low] - start - pad;
  return Math.max(0, Math.min(bounds[high] - end + pad, bounds[low] - start - pad));
}

function reveal(target, scroll, bar) {
  const doc = target.ownerDocument;
  const viewport = doc.documentElement;
  const win = doc.defaultView;
  const pageStart = parseFloat(win.getComputedStyle(viewport).scrollPaddingTop);
  const lane = target.closest(".swim-lane");
  const heading = lane && !target.closest(".swim-lane-head") ? lane.querySelector(".swim-lane-head") : null;
  const clearance = bar.offsetHeight + (heading ? heading.offsetHeight : 0);
  const card = target.closest(".swim-card");
  const rect = () => card ? card.getBoundingClientRect() : null;
  const nested = win.getComputedStyle(scroll).overflowY === "auto";
  if (nested) {
    const port = scroll.getBoundingClientRect();
    if (card) scroll.scrollLeft += movement(port.left, port.left + scroll.clientWidth, "left", "right", target.getBoundingClientRect(), rect());
    scroll.scrollTop += movement(port.top + clearance, port.top + scroll.clientHeight, "top", "bottom", target.getBoundingClientRect(), rect());
  }
  const start = pageStart + (nested ? 0 : clearance);
  const end = viewport.clientHeight - parseFloat(win.getComputedStyle(viewport).scrollPaddingBottom);
  win.scrollBy(0, movement(start, end, "top", "bottom", target.getBoundingClientRect(), rect()));
  if (nested) {
    const clip = Math.ceil(pageStart - bar.getBoundingClientRect().top);
    const bounds = rect() ?? target.getBoundingClientRect();
    if (clip > 0 && bounds.bottom + clip <= end) win.scrollBy(0, -clip);
  }
}

function cardNode(vocabulary, row, above, lane, tags, projectName, check, track) {
  const { title, dot, link } = taskButtons(vocabulary, row, above, projectName, FOCUS + taskKey(row),
    { class: "swim-card-open", "data-lane": lane }, { class: "swim-parent-btn" });
  title.firstElementChild.className = "swim-card-title";
  if (link) link.lastElementChild.className = "swim-parent-title";
  const rejected = row.status === "closed" && row.disposition === "rejected";
  const progress = childProgress(row);
  const severity = row.severity ? severityTag(row.severity) : null;
  if (severity) severity.prepend(el("span", { class: "sr" }, "Severity: "));
  const content = [
    projectName ? el("span", { class: "swim-card-project" }, projectName) : null,
    el("div", { class: "swim-card-top" }, check,
      el("span", { class: "swim-card-id" }, el("span", { class: "id" }, row.id), dot),
      track || rejected ? el("span", { class: "swim-top-end" }, statusChip(vocabulary, row)) : null),
    title, link,
    progress || severity || row.tags.length ? el("div", { class: "swim-card-foot" }, progress, severity, tags(row)) : null,
  ];
  const label = track ? el("div", { class: "swim-label" }, content) : null;
  const article = el("article", { class: "swim-card", "data-task-id": row.id, "data-project": row.project },
    track ? [label, track(row, label)] : content);
  return { article, title, link, row, above };
}

export function createSwimlanes(ui, root, options) {
  const { query, paging, tags, workspace, activate } = options;
  const { vocabulary } = ui;
  const doc = root.ownerDocument;
  const folded = new Set();
  const panel = el("div", { class: "swim-panel" });
  const scroll = el("div", { class: "swim-scroll" });
  const narrow = el("div", { class: "swim-narrow-bar", role: "group", "aria-label": "Focus status" });
  const headings = el("div", { class: "swim-col-heads" });
  const axis = el("div", { class: "swim-axis" });
  const board = el("div", { class: "swim-board" });
  const load = el("button", { type: "button", class: "btn small swim-load", "data-focus": FOCUS + "load",
    onClick: paging.loadMore }, "Load more");
  const loadStatus = el("div", { class: "sr", role: "status", "aria-atomic": "true" });
  panel.append(scroll, loadStatus);
  scroll.append(board);
  let pill = "";
  let narrowLayout = false;
  let kanban = false;
  let timeline = null;
  let count = 0;
  const bar = () => kanban ? narrowLayout ? narrow : headings : axis;
  const cards = createTaskItems(root, panel, load, options, {
    item: ".swim-card", title: TITLE, prefix: FOCUS,
    openArea: ".swim-label",
    inspect: item => timeline?.inspect(item),
    navigate: (titles, current, key) => navigate(titles, current, key, narrowLayout, kanban),
    reveal(target) {
      if (!narrow.contains(target) && !axis.contains(target)) reveal(target, scroll, bar());
    },
    anchor(delta) {
      const win = doc.defaultView;
      if (win.getComputedStyle(scroll).overflowY === "auto") scroll.scrollTop += delta;
      else win.scrollBy(0, delta);
    },
  });

  function announceCompletion() {
    if (cards.hasStop()) return;
    const status = pill ? vocabulary.status[pill].toLowerCase() + " " : "";
    loadStatus.textContent = "All " + count + " tasks loaded. 0 " + status + "tasks visible.";
  }

  function showPill() {
    for (const option of narrow.children) {
      const pressed = option.dataset.status === pill;
      option.setAttribute("aria-pressed", String(pressed));
      if (pressed && narrowLayout) {
        const port = narrow.getBoundingClientRect();
        const bounds = option.getBoundingClientRect();
        narrow.scrollLeft += Math.min(0, bounds.left - port.left) + Math.max(0, bounds.right - port.right);
      }
    }
    let found = false;
    for (const cell of board.querySelectorAll(".swim-cell")) {
      const show = (!pill || cell.dataset.status === pill) && cell.hasAttribute("data-populated");
      cell.classList.toggle("swim-narrow-hide", !show);
      cell.querySelector(".swim-cell-subhead").classList.toggle("is-shown", !pill);
      if (show) found = true;
    }
    const empty = board.querySelector(".swim-narrow-empty");
    if (empty) {
      empty.classList.toggle("is-shown", Boolean(pill) && !found);
      empty.textContent = pill ? "No " + vocabulary.status[pill].toLowerCase() + " tasks in loaded rows. Choose another status or All." : "";
    }
    cards.syncStop();
  }

  function resize() {
    if (kanban) {
      narrowLayout = narrow.checkVisibility();
      if (!narrowLayout) pill = "";
      showPill();
    } else if (count) timeline.resize();
    options.bulk.sync();
    if (cards.hasStop()) loadStatus.textContent = "";
    const target = doc.activeElement;
    if (target && panel.contains(target) && target.closest(".swim-card") && target.matches(":focus-visible") && target.checkVisibility()) {
      reveal(target, scroll, bar());
    }
  }
  const observer = new doc.defaultView.ResizeObserver(resize);
  narrow.addEventListener("click", event => {
    const option = event.target.closest(STATUS);
    if (!option) return;
    loadStatus.textContent = "";
    pill = option.dataset.status;
    showPill();
    options.bulk.sync();
  });

  panel.addEventListener("click", event => {
    if (!event.target.closest(".swim-lane-head .disc")) return;
    cards.syncStop();
    if (cards.hasStop()) loadStatus.textContent = "";
  });

  function familyHeader(row, grid, label, name) {
    const key = row ? FOCUS + taskKey(row) : FOCUS + "standalone";
    const button = el("button", {
      type: "button", class: "disc", "aria-controls": grid.id, "data-focus": key + ":toggle",
      onClick: () => {
        if (grid.hidden) folded.delete(key);
        else folded.add(key);
        sync();
        options.bulk.sync();
      },
    });
    function sync() {
      grid.hidden = folded.has(key);
      button.textContent = grid.hidden ? "▸" : "▾";
      button.setAttribute("aria-expanded", String(!grid.hidden));
      button.setAttribute("aria-label", (grid.hidden ? "Expand " : "Collapse ") + (row ? row.id : name));
    }
    sync();
    const link = row ? el("button", {
      type: "button", class: "swim-root-link" + (row.context ? " context" : ""), "data-focus": key + ":root",
      title: "Open " + row.id + ": " + row.title,
      onClick: () => {
        cards.select(row);
        activate(row, "open");
      },
    }, el("span", { class: "id" }, row.id), el("span", { class: "swim-root-title" }, row.title)) : el("b", {}, name);
    return el("div", { class: "swim-root-head" }, button, link,
      row?.context ? el("span", { class: "swim-context-pill" }, "context") : null,
      el("span", { class: "swim-lane-meta" }, row ? childProgress(row) : null, el("span", { class: "swim-root-count" }, label)));
  }

  function render(container, footer, lanes, selection, more, emptyText) {
    loadStatus.textContent = "";
    const previous = cards.beforeRender();
    kanban = ui.taskView.mode === "kanban";
    panel.classList.toggle("kanban", kanban);
    panel.classList.toggle("swim-timeline", !kanban);
    const { scrollLeft, scrollTop } = scroll;
    const statuses = kanban ? statusOptions(vocabulary).filter(([key]) => query.filter !== "open" || key !== "closed") : [];
    const totals = new Map(statuses.map(([key]) => [key, 0]));
    const countText = count => count + (more ? "+" : "");
    const partial = count => el("span", { class: "sr" }, " " + count + " loaded, more pages available");
    const filtered = query.type || query.status || query.flow || query.tags.length || query.roots;
    const label = count => more || query.text.trim() ? countText(count) + " shown" :
      filtered ? count + " matching" : count + (count === 1 ? " task" : " tasks");
    const statusName = key => [el("span", { "aria-hidden": "true" }, vocabulary.statusGlyphs[key]), vocabulary.status[key]];
    const entries = [];
    const groups = lanes.map(lane => ({ lane, above: parentRows(lane.rows), matches: lane.rows.filter(row => !row.context) }))
      .filter(({ lane, matches }) => kanban || matches.length || lane.warning);
    const previousRange = timeline?.dispose();
    timeline = kanban ? null : createTimeline(ui, groups, board, axis, JSON.stringify(query), previousRange);
    const track = kanban ? null : timeline.track;
    const sections = groups.map(({ lane, above, matches }, index) => {
      const grid = el("div", { class: "swim-grid", id: "swim-grid-" + index });
      function appendCard(container, row) {
        const projectName = kanban && workspace ? ui.projects.name(row.project) : null;
        const card = cardNode(vocabulary, row, above(row), index, tags, projectName, options.bulk.check(row), track);
        entries.push(card);
        container.append(card.article);
      }
      if (kanban) {
        if (!matches.length) return grid;
        for (const [key] of statuses) {
          const column = matches.filter(row => row.status === key);
          totals.set(key, totals.get(key) + column.length);
          const cell = el("div", { class: "swim-cell", "data-status": key, "data-populated": column.length > 0,
            role: "group", "aria-label": vocabulary.status[key] + ", " + column.length + (column.length === 1 ? " task" : " tasks") },
            el("div", { class: "swim-cell-subhead", "data-status": key },
              el("span", { class: "swim-col-label" }, statusName(key)), el("span", {}, column.length)));
          for (const row of column) appendCard(cell, row);
          grid.append(cell);
        }
        return grid;
      }
      if (lane.rows.length && !matches.length) return lane.warning;
      for (const row of matches) appendCard(grid, row);
      const count = label(matches.length);
      const name = lane.header ? lane.name : lane.root ? lane.root.id + " " + lane.root.title :
        query.roots ? "Top-level tasks" : "Standalone tasks";
      const head = lane.header ? lane.header(grid, count) : familyHeader(lane.root, grid, count, name);
      head.classList.add("swim-lane-head");
      if (more && matches.length) head.append(partial(matches.length));
      return el("section", { class: "swim-lane", "data-project": lane.project ?? lane.rows[0].project,
        "aria-label": name }, head, lane.warning, matches.length ? grid : null);
    });

    function tally(count, className) {
      return el("span", { class: className, title: more ? count + " loaded, more pages available" : null },
        countText(count), el("span", { class: "sr" }, more ? " loaded, more pages available" : count === 1 ? " task" : " tasks"));
    }
    function statusButton(key, name, count) {
      return el("button", { type: "button", class: "swim-narrow-btn", "data-status": key,
        "data-focus": FOCUS + "status:" + key }, name, tally(count, "swim-pill-count"));
    }
    count = entries.length;
    if (kanban) {
      narrow.replaceChildren(statusButton("", "All", count),
        ...statuses.map(([key]) => statusButton(key, statusName(key), totals.get(key))));
      headings.replaceChildren(...statuses.map(([key]) => el("div", {
        class: "swim-col-head", "data-status": key, "data-zero": totals.get(key) === 0,
      }, el("span", { class: "swim-col-label" }, statusName(key)), tally(totals.get(key), "swim-col-count"))));
      scroll.dataset.cols = statuses.length;
      board.style.setProperty("--swim-cols", statuses.length);
      board.replaceChildren(narrow, headings, ...sections);
      if (count) board.append(el("div", { class: "empty-tree swim-narrow-empty" }));
    } else board.replaceChildren(...(count ? [axis] : []), ...sections);
    if (!count) board.append(el("div", { class: more && !kanban ? "empty-tree swim-empty" : "empty-tree" },
      more ? "No matching tasks in loaded rows." : emptyText()));
    if (!panel.isConnected) container.replaceChildren(panel);
    observer.observe(panel);
    footer.hidden = !count && !more;
    footer.replaceChildren(...(more ? [load] : []), el("span", {}, countText(count) + " shown" + (more ? "." : ", all loaded."),
      more && !kanban ? partial(count) : null,
      el("span", { class: "kbd-hint" }, kanban ? " Use ↑ ↓ ← → to move, Space for flow, Enter to open." :
        timeline.zoomable ? " Scroll or pinch lanes to zoom, drag to pan, double-click to fit. ↑ ↓ move, → inspect marks, Enter open." :
          " ↑ ↓ move, → inspect marks, Space for flow, Enter open.")));
    resize();
    scroll.scrollTo(scrollLeft, scrollTop);
    cards.render(entries, selection, more, previous);
  }

  function reset() {
    observer.disconnect();
    folded.clear();
    cards.reset();
    pill = "";
    timeline?.dispose();
    timeline = null;
    narrowLayout = false;
    delete scroll.dataset.cols;
    board.style.removeProperty("--swim-cols");
    board.replaceChildren();
    axis.replaceChildren();
  }
  return { render, reset, restoreFocus: cards.restoreFocus, announceCompletion, isConnected: () => panel.isConnected };
}
