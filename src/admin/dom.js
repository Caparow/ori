// Shared components. This module imports nothing: the vocabulary and the clock arrive as parameters.

/** The title of each top-level view, as the heading, the palette and the links to it spell it. */
export const VIEW_TITLES = Object.freeze({
  needs: "Needs you",
  decisions: "Decisions",
  timeline: "Timeline",
  tasks: "All tasks",
  flows: "All flows",
  projects: "All projects",
});
/** The author of a write the owner makes from the portal. */
export const OWNER_AUTHOR = Object.freeze({ kind: "owner" });

/** The default tab of a task dialog, the first of TASK_TABS in task.js. */
export const WORK_TAB = "work";
/** The delay between the last keystroke in a filter field and the reload it triggers. */
export const INPUT_DEBOUNCE_MS = 150;

const MINUTE = 60000;
const HOUR_MINUTES = 60;
const DAY_HOURS = 24;
const BYTES_PER_UNIT = 1000;
const SIZE_UNITS = Object.freeze(["B", "KB", "MB"]);
const TENTHS = 10;
/** The book's word for a flow state (S7); `words` is the served `flows` vocabulary. */
export function flowStateWord(words, state) {
  if (!Object.hasOwn(words, state)) throw new RangeError("Unknown flow state: " + state);
  return words[state];
}
const FOCUSABLE = "button:not([disabled]),a[href],input:not([disabled]),select:not([disabled]),textarea:not([disabled]),[tabindex='0']";
const DATE_ONLY = /^(\d{4})-(\d\d)-(\d\d)$/;
// Builds YYYY-MM-DD day keys only; every displayed text uses clock.locale.
const DAY_KEY_LOCALE = "en-CA";
const CLOCK_CYCLE = "h23";
const SVG_NS = "http://www.w3.org/2000/svg";
const ICONS = Object.freeze({
  search: "c 6.2 6.2 4.3|p M9.6 9.6l2.8 2.8",
  menu: "p M2 3.5h10M2 7h10M2 10.5h10",
  plus: "p M7 2.5v9M2.5 7h9",
  close: "p M3.2 3.2l7.6 7.6M10.8 3.2l-7.6 7.6",
  chevronRight: "p M5.2 3.2L9 7l-3.8 3.8",
  external: "p M5.5 3h5.5v5.5M11 3L5 9",
  more: "f 3 7 1|f 7 7 1|f 11 7 1",
  help: "p M5.2 5.2a1.9 1.9 0 0 1 3.6.7c0 1.2-1.8 1.5-1.8 2.4M7 10.6v.2",
  sun: "c 7 7 2.6|p M7 1.5v1.3M7 11.2v1.3M1.5 7h1.3M11.2 7h1.3M3.1 3.1l.9.9M10 10l.9.9M10.9 3.1l-.9.9M4 10l-.9.9",
  moon: "p M11.4 8.5A4.8 4.8 0 0 1 5.5 2.6a5 5 0 1 0 5.9 5.9Z",
  monitor: "r 1.8 2.3 10.4 7.2 1.2|p M5 12h4M7 9.5V12",
  tlStatus: "p M2.5 5h9m-2-2.2L11.5 5l-2 2.2M11.5 9.2h-9m2-2.2l-2 2.2 2 2.2",
  tlNote: "p M9.5 2.5l2 2-6.5 6.5H3v-2l6.5-6.5z",
  tlLog: "p M2.5 3.5h9M2.5 7h7M2.5 10.5h9",
  tlDecision: "c 7 7 5.2|p M5.4 5.3a1.7 1.7 0 0 1 3.2.6c0 1.1-1.6 1.4-1.6 2.2M7 10.2v.2",
  tlArtifact: "p M3.5 1.8h4.5l2.5 2.5v7.9h-7V1.8z|p M8 1.8v2.5h2.5",
  tlFlow: "p M11.4 5.2A4.6 4.6 0 0 0 2.9 4.1M2.6 8.8a4.6 4.6 0 0 0 8.5 1.1M2.7 1.9v2.4h2.4M11.3 12.1V9.7H8.9",
  tlStructure: "r 2.2 2.2 9.6 9.6 1.8|p M7 4.7v4.6M4.7 7h4.6",
});
/** Selector of a layer root: the page view and each modal layer (3.3 Drafts notification). */
export const LAYER = "[data-layer]";

/**
 * Build an element. props: attributes, `class`, `style` (custom properties), `onEvent` listeners. Null, undefined and
 * false props and children are dropped. The one function that reads the global `document` and `Node` (3.4).
 */
export function el(tag, props, ...children) {
  const node = document.createElement(tag);
  for (const [key, value] of Object.entries(props ?? {})) {
    if (value === null || value === undefined || value === false) continue;
    if (key === "style") {
      for (const [property, setting] of Object.entries(value)) node.style.setProperty(property, setting);
    } else if (key.startsWith("on") && typeof value === "function") {
      node.addEventListener(key.slice(2).toLowerCase(), value);
    } else if (key === "class") {
      node.className = value;
    } else {
      node.setAttribute(key, value === true ? "" : String(value));
    }
  }
  for (const child of children.flat(Infinity)) {
    if (child === null || child === undefined || child === false) continue;
    node.append(child instanceof Node ? child : document.createTextNode(String(child)));
  }
  return node;
}

function shortcutKey(event) {
  if (event.defaultPrevented || event.isComposing || event.repeat || event.altKey || event.ctrlKey || event.metaKey ||
      event.target.isContentEditable || ["INPUT", "TEXTAREA", "SELECT"].includes(event.target.tagName)) return null;
  return event.key;
}

export function bindShortcut(root, key, run) {
  root.addEventListener("keydown", (event) => {
    if (shortcutKey(event) === key && run(event) !== false) event.preventDefault();
  });
}

export function blockShortcuts(event) {
  if (shortcutKey(event)?.length === 1) event.stopPropagation();
}

export function listKeys(list, target, row) {
  function move(event, delta) {
    if (event.shiftKey) return false;
    const items = [...list.querySelectorAll(target)].filter((item) => item.checkVisibility());
    const index = items.findIndex((item) => item.contains(event.target) ||
      (row !== null && item.closest(row)?.contains(event.target)));
    if (index < 0) return false;
    items[index + delta]?.focus();
    return true;
  }
  bindShortcut(list, "j", (event) => move(event, 1));
  bindShortcut(list, "k", (event) => move(event, -1));
  bindShortcut(list, "ArrowDown", (event) => move(event, 1));
  bindShortcut(list, "ArrowUp", (event) => move(event, -1));
  return list;
}

/** A plain button: its label (text or nodes), its click handler and its class name. */
export function button(label, onClick, className) {
  return el("button", { type: "button", class: className, onClick }, label);
}

/** The heading band of a page: title with its subtitle node, and the actions node or null. */
export function pageHead(title, sub, actions) {
  return el("div", { class: "page-head" }, el("div", {}, el("h1", {}, title), sub), actions);
}

const MARKDOWN_URL = /^(?:https?:\/\/|mailto:)[^\s<>"'`\x00-\x1f\x7f-\x9f]+$/i;

function inlineMarkdown(line) {
  const result = [];
  const tokens = [];
  // Index closing delimiters once so failed openers never rescan a suffix.
  let tick = -1;
  let bracket = -1;
  let end = -1;
  for (let i = line.length - 1; i >= 0; i -= 1) {
    if (line[i] === "`") {
      tokens[i] = tick;
      tick = i;
    } else if (line[i] === ")") end = i;
    else if (line[i] === "]") bracket = i;
    else if (line[i] === "[") {
      if (bracket > i && line[bracket + 1] === "(" && end > bracket && (tick < 0 || tick > end)) {
        tokens[i] = { bracket, end };
      }
      bracket = -1;
    }
  }
  const open = new Map();
  let start = 0;
  for (let i = 0; i < line.length; i += 1) {
    const char = line[i];
    if (char !== "*" && tokens[i] === undefined) continue;
    if (i > start) result.push(line.slice(start, i));
    if (char === "`" && tokens[i] > i) {
      result.push({ tag: "code", children: [line.slice(i + 1, tokens[i])] });
      i = tokens[i];
    } else if (char === "[") {
      const { bracket, end } = tokens[i];
      const href = line.slice(bracket + 2, end);
      result.push(MARKDOWN_URL.test(href)
        ? { tag: "a", href, children: [line.slice(i + 1, bracket)] } : line.slice(i, end + 1));
      i = end;
    } else if (char === "*") {
      const mark = line[i + 1] === "*" ? "**" : "*";
      const pos = open.get(mark);
      if (pos === undefined) {
        open.set(mark, result.length);
        result.push(mark);
      } else {
        const children = result.splice(pos + 1);
        result[pos] = children.length ? { tag: mark === "*" ? "em" : "strong", children } : mark + mark;
        for (const [key, index] of open) if (index >= pos) open.delete(key);
      }
      i += mark.length - 1;
    } else result.push(char);
    start = i + 1;
  }
  if (start < line.length) result.push(line.slice(start));
  return result;
}

export function parseMarkdown(text) {
  const blocks = [];
  const lines = text.split(/\r?\n/);
  let block = null;
  for (let i = 0; i < lines.length; i += 1) {
    const line = lines[i];
    if (line.startsWith("```")) {
      const start = ++i;
      while (i < lines.length && !lines[i].startsWith("```")) i += 1;
      blocks.push({ tag: "pre", children: [{ tag: "code", children: [lines.slice(start, i).join("\n")] }] });
      block = null;
    } else if (!line.trim()) block = null;
    else {
      const marker = /^(?:([-*])|\d+\.) +/.exec(line);
      const tag = !marker ? "p" : marker[1] ? "ul" : "ol";
      if (block === null || block.tag !== tag) {
        block = { tag, children: [] };
        blocks.push(block);
      }
      if (marker) block.children.push({ tag: "li", children: inlineMarkdown(line.slice(marker[0].length)) });
      else {
        if (block.children.length) block.children.push({ tag: "br", children: [] });
        for (const part of inlineMarkdown(line)) block.children.push(part);
      }
    }
  }
  return blocks;
}

export function renderMarkdown(text, { allowLinks = true } = {}) {
  function render(node) {
    if (typeof node === "string") return node;
    const children = node.children.map(render);
    if (node.tag !== "a") return el(node.tag, {}, children);
    return allowLinks ? el("a", { href: node.href, target: "_blank", rel: "noopener noreferrer" }, children) : children;
  }
  return el("div", { class: "md-prose" }, parseMarkdown(text).map(render));
}

export function ico(name, extraClass) {
  if (!Object.hasOwn(ICONS, name)) throw new RangeError("Unknown icon: " + name);
  const doc = el("span").ownerDocument;
  const svg = doc.createElementNS(SVG_NS, "svg");
  const attrs = {
    class: extraClass ? "ico " + extraClass : "ico",
    viewBox: "0 0 14 14",
    width: "14",
    height: "14",
    fill: "none",
    stroke: "currentColor",
    "stroke-width": "1.5",
    "stroke-linecap": "round",
    "stroke-linejoin": "round",
    "aria-hidden": "true",
  };
  for (const [key, value] of Object.entries(attrs)) svg.setAttribute(key, value);
  for (const part of ICONS[name].split("|")) {
    const kind = part[0];
    const rest = part.slice(2);
    let shape;
    if (kind === "p") {
      shape = doc.createElementNS(SVG_NS, "path");
      shape.setAttribute("d", rest);
    } else if (kind === "c" || kind === "f") {
      const [cx, cy, r] = rest.split(" ");
      shape = doc.createElementNS(SVG_NS, "circle");
      shape.setAttribute("cx", cx);
      shape.setAttribute("cy", cy);
      shape.setAttribute("r", r);
      if (kind === "f") {
        shape.setAttribute("fill", "currentColor");
        shape.setAttribute("stroke", "none");
      }
    } else {
      const [x, y, width, height, rx] = rest.split(" ");
      shape = doc.createElementNS(SVG_NS, "rect");
      shape.setAttribute("x", x);
      shape.setAttribute("y", y);
      shape.setAttribute("width", width);
      shape.setAttribute("height", height);
      shape.setAttribute("rx", rx);
    }
    svg.append(shape);
  }
  return svg;
}

export function inputWithClear(input, onClear, { searchIcon = false, extraClass = null } = {}) {
  const label = input.getAttribute("aria-label");
  const clear = el("button", {
    type: "button",
    class: "input-clear",
    "aria-label": label ? "Clear " + label : "Clear",
    hidden: true,
    onClick() {
      input.value = "";
      sync();
      onClear();
      input.focus();
    },
  }, ico("close"));
  const classes = ["input-wrap"];
  if (searchIcon) classes.push("has-ico");
  if (extraClass) classes.push(extraClass);
  const wrap = el("span", { class: classes.join(" ") },
    searchIcon ? el("span", { class: "input-ico" }, ico("search")) : null,
    input,
    clear);
  function sync() {
    const has = input.value !== "";
    wrap.classList.toggle("has-value", has);
    clear.hidden = !has;
  }
  input.addEventListener("input", sync);
  sync();
  return { wrap, clear, sync };
}

export async function copyText(win, text, onToast, copiedMessage = "Copied: " + text) {
  try {
    await win.navigator.clipboard.writeText(text);
  } catch (error) {
    onToast(el("span", {}, "Could not copy (" + error.message + "). Copy it by hand: ",
      el("code", { class: "copy-by-hand" }, text)));
    return false;
  }
  onToast(copiedMessage);
  return true;
}

export function dayKey(value, zone) {
  return value.toLocaleDateString(DAY_KEY_LOCALE, { timeZone: zone });
}

function relative(value, now) {
  const minutes = (now - value) / MINUTE;
  const ahead = minutes < 0;
  const span = Math.floor(Math.abs(minutes));
  if (span < 1) return "just now";
  const hours = Math.round(span / HOUR_MINUTES);
  const text = span < HOUR_MINUTES ? span + " min" : hours < DAY_HOURS ? hours + " h" : Math.round(hours / DAY_HOURS) + " d";
  return ahead ? "in " + text : text + " ago";
}

function dayLabel(value, clock) {
  const today = clock.date(clock.now());
  const yesterday = clock.date(clock.now());
  yesterday.setDate(yesterday.getDate() - 1);
  const key = dayKey(value, clock.zone);
  if (key === dayKey(today, clock.zone)) return "Today";
  if (key === dayKey(yesterday, clock.zone)) return "Yesterday";
  return value.toLocaleDateString(clock.locale, { weekday: "long", day: "numeric", month: "long", timeZone: clock.zone });
}

/**
 * The only way a date or time is rendered: `<time datetime title>` with local text.
 * Formats: relative ("5 min ago"), clock ("14:05"), date ("16 Dec"), day ("Today", "Yesterday", "Tuesday 15 December"),
 * datetime ("16 Dec, 14:05"). Date and datetime accept a year style for ranges outside the current year.
 */
export function time(iso, clock, { format, year }) {
  const value = clock.date(iso);
  const zone = clock.zone;
  const locale = clock.locale;
  let text;
  switch (format) {
    case "relative":
      text = relative(value, clock.now());
      break;
    case "clock":
      text = value.toLocaleTimeString(locale, { hour: "2-digit", minute: "2-digit", hourCycle: CLOCK_CYCLE, timeZone: zone });
      break;
    case "date":
      text = value.toLocaleDateString(locale, { day: "numeric", month: "short", year, timeZone: zone });
      break;
    case "day":
      text = dayLabel(value, clock);
      break;
    case "datetime":
      text = value.toLocaleString(locale, { day: "numeric", month: "short", year, hour: "2-digit", minute: "2-digit", hourCycle: CLOCK_CYCLE, timeZone: zone });
      break;
    default:
      throw new RangeError("Unknown time format: " + format);
  }
  const exact = DATE_ONLY.test(iso)
    ? value.toLocaleDateString(locale, { dateStyle: "full" })
    : value.toLocaleString(locale, { dateStyle: "full", timeStyle: "long", timeZone: zone });
  return el("time", { datetime: iso, title: exact }, text);
}

/** The relative `time` of a recorded timestamp, or null when the record carries none (null, undefined or empty). */
export function relativeTime(clock, value) {
  return value ? time(value, clock, { format: "relative" }) : null;
}

export function zoneLabel(clock) {
  return el("span", { class: "zone", "data-zone": true, title: "Times in " + clock.zone }, clock.zone);
}

export function statusChip(vocabulary, row, { fit } = { fit: false }) {
  const key = vocabulary.displayStatus(row);
  const words = row.type === "decision" ? vocabulary.decisions
    : Object.hasOwn(vocabulary.closures, key) ? vocabulary.closures : vocabulary.status;
  const label = words[key];
  const glyph = vocabulary.statusGlyphs[key];
  if (label === undefined || glyph === undefined) throw new RangeError("Unknown status: " + key);
  return el("span", { class: fit ? "chip chip-fit" : "chip", "data-status": key },
    el("span", { class: "chip-glyph", "aria-hidden": "true" }, glyph), el("span", { class: "chip-label" }, label));
}

export function needsInput(label) {
  return el("span", { class: "need" }, label ?? "Needs input");
}

export function severityTag(severity, label) {
  const text = label ?? severity;
  return el("span", { class: "sev", "data-severity": severity }, text ? text[0].toUpperCase() + text.slice(1) : "");
}

export const ACTIVE_STATES = Object.freeze(["planned", "in-progress", "blocked", "paused"]);

export function waitLabel(wait, formatKey) {
  if (wait.key === null) return "Waiting for a reply";
  return formatKey ? ["Waiting for ", el("span", { class: "id wait-key" }, wait.key)] : "Waiting for " + wait.key;
}

export function plural(count, singular, multiple) {
  return count === 1 ? singular : multiple;
}

export function fileSize(bytes, locale) {
  const rounded = unit => Math.round(bytes * TENTHS / BYTES_PER_UNIT ** unit) / TENTHS;
  let unit = 0;
  let amount = rounded(unit);
  while (amount >= BYTES_PER_UNIT && unit < SIZE_UNITS.length - 1) {
    unit += 1;
    amount = rounded(unit);
  }
  const display = amount + " " + SIZE_UNITS[unit];
  return { display, title: bytes.toLocaleString(locale) + " bytes" };
}

export function statusOptions(vocabulary) {
  return [...ACTIVE_STATES, "closed"].map((key) => [key, vocabulary.status[key]]);
}

export function stateCounts(vocabulary, states) {
  return ACTIVE_STATES.filter((key) => (states[key] ?? 0) > 0)
    .map((key) => states[key] + " " + vocabulary.status[key].toLocaleLowerCase()).join(", ");
}

/** Severity, Blocks and the assignee initial of a task_list row. */
export function taskTags(vocabulary, row) {
  const tags = [];
  if (vocabulary.findingSeverities.includes(row.severity)) {
    tags.push(severityTag(row.severity));
  }
  if (row.blocking === true) {
    const count = row.blocks_count;
    const extra = count - row.blocks.length;
    const text = count === 0
      ? vocabulary.relations.block + " parent"
      : vocabulary.relations.block + " " + row.blocks.join(", ") + (extra > 0 ? " +" + extra : "");
    const title = count === 0
      ? "Blocks completion of its parent; no block links"
      : "Blocks " + row.blocks.join(", ") + (extra > 0 ? " and " + extra + " more" : "");
    tags.push(el("span", { class: "tag", "data-tag": "blocks", title }, text));
  }
  if (row.assignee) {
    tags.push(el("span", { class: "who", title: "Assigned to " + row.assignee }, row.assignee[0].toUpperCase()));
  }
  return tags;
}

export function childProgress({ child_done: done, child_total: total }) {
  if (total === 0) return null;
  const label = done + "/" + total;
  return el("span", { class: "child-progress", "data-complete": String(done === total),
    title: label + " direct subtasks closed" },
    el("progress", { value: done, max: total, "aria-label": "Closed subtasks" }), label);
}

export function flowHints(group, itemSelector, focusSelector, tagFilterOpen) {
  const hint = el("div", { class: "flow-hint", popover: "auto", role: "tooltip" });
  const hide = () => { if (hint.matches(":popover-open")) hint.hidePopover(); };
  let hovering = false;
  function describe(item, hover) {
    hovering = hover;
    const button = item.querySelector(".flow-info");
    hide();
    hint.textContent = button.getAttribute("aria-label");
    button.after(hint);
    hint.showPopover({ source: button });
    positionFlowHint(hint, false);
    hint.scrollTop = 0;
  }
  group.addEventListener("focusin", (event) => {
    if (event.target.matches(focusSelector + ":focus-visible") && !tagFilterOpen()) describe(event.target.closest(itemSelector), false);
  });
  group.addEventListener("focusout", hide);
  group.addEventListener("pointerover", (event) => {
    const button = event.target.closest(".flow-info");
    if (event.pointerType === "mouse" && button && !button.contains(event.relatedTarget) && !tagFilterOpen() &&
      !(button === hint.previousElementSibling && hint.matches(":popover-open"))) describe(button.closest(itemSelector), true);
  });
  group.addEventListener("pointerout", (event) => {
    if (event.pointerType !== "mouse" || !hovering || !hint.matches(":popover-open")) return;
    const button = hint.previousElementSibling;
    const inside = target => hint.contains(target) || button.contains(target);
    if (inside(event.target) && !inside(event.relatedTarget)) hide();
  });
  hint.addEventListener("mousedown", event => event.preventDefault());
  return { hint, describe, hide };
}

function placeCardHint(hint, card) {
  const viewport = hint.ownerDocument.documentElement;
  const box = card.getBoundingClientRect();
  const margin = 8;
  const room = viewport.clientHeight - margin;
  const right = viewport.clientWidth - margin;
  hint.style.maxHeight = "";
  hint.style.maxWidth = "";
  const below = room - box.bottom;
  const above = box.top - margin;
  const horizontal = Math.max(box.left - margin, right - box.right);
  let left = Math.min(box.left, right - hint.offsetWidth);
  let y;
  if (Math.max(above, below) < hint.offsetHeight && horizontal >= hint.offsetWidth) {
    left = right - box.right >= hint.offsetWidth ? box.right : box.left - hint.offsetWidth;
    hint.style.maxHeight = Math.max(0, room - margin) + "px";
    y = Math.min(box.top, room - hint.offsetHeight);
  } else {
    const anchor = Math.max(above, below) < hint.offsetHeight ? card.querySelector(".swim-card-open,.task-table-open").getBoundingClientRect() : box;
    const space = room - anchor.bottom;
    const up = space < hint.offsetHeight && anchor.top - margin > space;
    hint.style.maxHeight = Math.max(0, up ? anchor.top - margin : space) + "px";
    y = up ? anchor.top - hint.offsetHeight : anchor.bottom;
  }
  hint.style.left = Math.max(margin, left) + "px";
  hint.style.top = Math.max(margin, y) + "px";
}

export function positionFlowHint(hint, scrolling) {
  const button = hint.previousElementSibling;
  const bounds = button.getBoundingClientRect();
  const doc = hint.ownerDocument;
  // A pending scroll event can arrive after focus has already placed the hint.
  const anchor = bounds.left + "," + bounds.top;
  if (scrolling && hint.dataset.anchor !== anchor) {
    hint.hidePopover();
    return;
  }
  hint.dataset.anchor = anchor;
  const card = button.closest(".swim-card,.task-table-main");
  if (card) return placeCardHint(hint, card);
  const margin = 8;
  const roomBelow = doc.documentElement.clientHeight - bounds.bottom;
  hint.style.maxHeight = Math.max(0, Math.max(roomBelow, bounds.top) - margin) + "px";
  const left = Math.min(bounds.left, doc.documentElement.clientWidth - hint.offsetWidth - margin);
  const above = roomBelow < hint.offsetHeight + margin && bounds.top > roomBelow;
  hint.style.left = Math.max(margin, left) + "px";
  hint.style.top = Math.max(margin, above ? bounds.top - hint.offsetHeight : bounds.bottom) + "px";
  const center = doc.elementFromPoint(bounds.left + bounds.width / 2, bounds.top + bounds.height / 2);
  if (!button.contains(center)) hint.hidePopover();
}

export function taskFlow(row) {
  return row.flow_state === null ? null : { state: row.flow_state, wait: { key: row.wait_key } };
}

export function flowIndicator(words, flow) {
  const state = flow ? flow.state : "inactive";
  return {
    marker: el("i", { class: "flow-dot", "aria-hidden": "true", "data-state": state }),
    label: !flow ? words.absent : state === "waiting" ? waitLabel(flow.wait, false) : flowStateWord(words, state),
  };
}

export function awaitText(key) {
  return "await: " + key;
}

export function flowTooltip(words, flow, label) {
  return flow && flow.state === "waiting"
    ? words.waiting + (flow.wait.key === null ? "" : " · " + awaitText(flow.wait.key)) : label;
}

/** The flow dot of a task row between its ID and its title; the state word and the wait key are its name and tooltip (W6). */
export function flowMark(words, flow) {
  const { marker, label } = flowIndicator(words, flow);
  const text = flowTooltip(words, flow, label);
  return el("span", { class: "flow-mark", role: "img", "aria-label": text, title: text }, marker);
}

export function actor(author) {
  if (!author) return el("span", { class: "actor unknown" }, "Unknown");
  if (author.kind === "owner") return el("span", { class: "actor" }, "You");
  return el("span", { class: "actor agent", title: "Session " + author.session }, author.agent);
}

export function flowPill(words, flow) {
  const { marker, label } = flowIndicator(words, flow);
  const text = flow.state === "waiting" && flow.wait.key ? awaitText(flow.wait.key) : label;
  return el("span", { class: "fstate", "data-state": flow.state, title: flow.state === "waiting" ? text : null },
    marker, el("span", {}, text));
}

/** A cap gives "used/cap rounds"; without one a denominator would read as a limit, so only the count shows. */
function budgetCount(budget) {
  return budget.cap === null ? budget.used + " " + plural(budget.used, "round", "rounds") : budget.used + "/" + budget.cap + " rounds";
}

function miniBudgetText(budget, clock) {
  return el("span", { class: "budget-text", title: fullBudgetText(budget, clock).textContent },
    budgetCount(budget));
}

/** Detail wording: "3 of 8 rounds used, 1 in progress"; without a cap "3 rounds used"; no second part when none is in progress. */
function budgetUsed(budget) {
  const finished = budget.used - budget.open;
  const used = budget.cap === null ? finished + " " + plural(finished, "round", "rounds") + " used" : finished + " of " + budget.cap + " rounds used";
  return budget.open > 0 ? used + ", " + budget.open + " in progress" : used;
}

export function fullBudgetText(budget, clock) {
  return el("span", { class: "budget-text" }, budgetUsed(budget),
    ". ", budget.cap === null ? "No round limit. " : null,
    budget.deadline ? el("span", { class: "budget-due" }, "Deadline ", time(budget.deadline, clock, { format: "datetime" })) : "No deadline");
}

/** Budget meter: finished rounds solid, rounds in progress hatched, both over the cap. */
export function budgetMeter(budget, clock, { size }) {
  if (!(budget.cap > 0)) throw new RangeError("Budget meter requires a positive cap: " + budget.cap);
  const finished = budget.used - budget.open;
  const share = (n) => (100 * n / budget.cap) + "%";
  const meter = el("span", {
    class: "meter",
    "data-size": size,
    "data-warn": String(budget.used / budget.cap >= .8),
    role: "img",
    "aria-label": finished + " of " + budget.cap + " rounds finished, " + budget.open + " in progress",
    style: { "--meter-done": share(finished), "--meter-open": share(budget.open) },
  }, el("i", { class: "done" }), el("i", { class: "open" }));
  let text;
  if (size === "mini") {
    text = miniBudgetText(budget, clock);
  } else if (size === "full") {
    text = fullBudgetText(budget, clock);
  } else {
    throw new RangeError("Unknown meter size: " + size);
  }
  return { meter, text };
}

export function budgetSummary({ budget, budget_root: root }, clock) {
  if (budget === null) return el("span", { class: "budget-text",
    title: root ? "Counts against the budget of " + root : "No budget" }, root ? "↳ " + root : "—");
  if (budget.cap === null || budget.cap === 0) return miniBudgetText(budget, clock);
  const { meter, text } = budgetMeter(budget, clock, { size: "mini" });
  return [text, meter];
}

/** A row that opens a task: queue groups (items) and rails (preview). */
export function queueRow({ project, id, title, chip, context, reason, side, list, onActivate, flow }) {
  return el("button", {
    type: "button",
    class: "qrow",
    "data-project": project,
    "data-task-id": id,
    "data-list": list,
    onClick: onActivate,
  },
  flow === null ? el("span", { class: "id" }, id) : el("span", { class: "qrow-key" }, el("span", { class: "id" }, id), flow),
  el("span", { class: "t" }, title),
  el("span", { class: "side-meta" }, side, chip),
  el("span", { class: "ctx" }, context),
  reason === null ? null : el("span", { class: "reason" }, reason));
}

/** Path of ancestors, root first; omitted counts the levels above the listed ones. */
export function ancestorPath(ancestors, omitted, onActivate) {
  const parts = [];
  if (omitted > 0) {
    parts.push(el("span", { class: "faint", title: omitted + " higher levels are not shown. Open the parent to walk up." },
      "… " + omitted + plural(omitted, " level", " levels")));
  }
  for (const ancestor of ancestors) {
    if (parts.length) parts.push(el("span", { class: "faint", "aria-hidden": "true" }, "/"));
    parts.push(el("button", { type: "button", "data-focus": "ancestor:" + ancestor.id, onClick: () => onActivate(ancestor) }, ancestor.title));
  }
  return el("nav", { class: "path", "aria-label": "Path" }, parts);
}

export function disclosure(summary, content) {
  return el("details", {}, el("summary", {}, summary), content);
}

/** Menu button. items: {key, label, onSelect, disabled: string|null}. Returns the wrapper. */
export function menu(button, items, title, subtitle) {
  const list = el("div", { class: "menu", role: "menu", "aria-label": title, hidden: true });
  const cover = el("div", { class: "menu-cover" }, list);
  const dismiss = el("button", { type: "button", class: "btn small", tabindex: "-1", onClick: () => close(true) }, "Esc");
  list.append(el("div", { class: "menu-heading" }, el("strong", {}, title), dismiss));
  cover.addEventListener("pointerdown", (event) => { if (event.target === cover) event.preventDefault(); });
  cover.addEventListener("click", (event) => { if (event.target === cover) close(true); });
  const description = el("div", { class: "menu-description" });
  const options = el("div", { class: "panel", role: "group" });
  list.append(description, options);
  const entries = [];
  for (const item of items) {
    const entry = el("button", {
      type: "button",
      role: "menuitem",
      tabindex: "-1",
      "aria-disabled": item.disabled === null ? null : "true",
      "data-key": item.key,
      "data-hint": item.key,
    }, item.label, item.disabled === null ? null : el("small", {}, item.disabled));
    entry.addEventListener("click", () => {
      if (item.disabled !== null) return;
      close(false);
      item.onSelect();
    });
    entries.push(entry);
    options.append(entry);
  }
  const wrap = el("div", { class: "menu-wrap" }, button, cover);
  button.setAttribute("aria-haspopup", "menu");
  button.setAttribute("aria-expanded", "false");
  function open() {
    description.textContent = subtitle();
    list.hidden = false;
    button.setAttribute("aria-expanded", "true");
    entries[0]?.focus();
  }
  function close(restore) {
    list.hidden = true;
    button.setAttribute("aria-expanded", "false");
    if (restore) button.focus();
  }
  button.addEventListener("click", () => list.hidden ? open() : close(true));
  wrap.addEventListener("keydown", (event) => {
    if (list.hidden) return;
    event.stopPropagation();
    const index = entries.indexOf(button.ownerDocument.activeElement);
    const moves = { j: index + 1, k: index - 1, ArrowDown: index + 1, ArrowUp: index - 1, g: 0, G: entries.length - 1, Home: 0, End: entries.length - 1 };
    if (event.key === "Escape") {
      event.preventDefault();
      event.stopPropagation();
      close(true);
    } else if (event.key === "Tab") {
      event.preventDefault();
      entries[(index + (event.shiftKey ? -1 : 1) + entries.length) % entries.length].focus();
    } else if (Object.hasOwn(moves, event.key)) {
      event.preventDefault();
      entries[(moves[event.key] + entries.length) % entries.length].focus();
    } else if (!event.ctrlKey && !event.metaKey && !event.altKey && !event.repeat) {
      const action = entries.find((entry) => entry.dataset.key === event.key);
      if (action) {
        event.preventDefault();
        action.click();
      }
    }
  });
  wrap.addEventListener("focusout", (event) => {
    if (!list.hidden && !wrap.contains(event.relatedTarget)) close(false);
  });
  return wrap;
}

export function tabVisibility(view) {
  let strip = null;
  let previous = null;
  function overflow() {
    strip.parentElement.toggleAttribute("data-earlier", strip.scrollLeft > 1);
    strip.parentElement.toggleAttribute("data-later", strip.scrollWidth - strip.clientWidth - strip.scrollLeft > 1);
  }
  /** Brings the tab into the area free of fade: the fade width counts on each side that stays cut. */
  function revealTab(box, edge, limit) {
    const fade = parseFloat(view.getComputedStyle(strip).getPropertyValue("--tab-fade"));
    if (box.left < edge.left + fade) {
      strip.scrollLeft = Math.max(0, strip.scrollLeft - Math.ceil(edge.left + fade - box.left));
    } else if (box.right > edge.right - fade) {
      strip.scrollLeft = Math.min(limit, strip.scrollLeft + Math.ceil(box.right - edge.right + fade));
    }
  }
  function update(mode) {
    if (!strip?.isConnected) return;
    const edge = strip.getBoundingClientRect();
    if (!edge.width) return;
    const limit = strip.scrollWidth - strip.clientWidth;
    const selected = strip.querySelector('[aria-selected="true"]');
    const active = strip.ownerDocument.activeElement;
    const focused = active !== selected && strip.contains(active) && active.matches("[role=tab]");
    const selection = selected.getBoundingClientRect();
    const box = focused ? active.getBoundingClientRect() : selection;
    if (!box.width) return;
    // Compare positions in the strip's content so a delayed resize cannot undo a manual scroll.
    const bounds = rect => ({ start: rect.left - edge.left + strip.scrollLeft, width: rect.width });
    const next = { width: edge.width, limit, selected: bounds(selection), focused: focused ? bounds(box) : null };
    const target = next.focused ?? next.selected;
    const prior = focused ? previous?.focused : previous?.selected;
    const changed = !prior || previous.width !== next.width || previous.limit !== limit ||
      prior.start !== target.start || prior.width !== target.width;
    if (mode === "reveal" || mode === "resize" && changed) revealTab(box, edge, limit);
    previous = next;
    overflow();
  }
  const reveal = () => update("reveal");
  const focus = (event) => {
    const tab = event.target.closest("[role=tab]");
    // Record the pressed tab's bounds without moving it out from under the pointer before click.
    if (tab) update(tab.matches(":active") ? "measure" : "reveal");
  };
  const click = (event) => {
    if (event.target.closest("[role=tab]")) reveal();
  };
  const size = new view.ResizeObserver(entries => {
    if (entries.some(({ target }) => strip?.contains(target))) update("resize");
  });
  function release() {
    previous = null;
    size.disconnect();
    strip?.removeEventListener("scroll", overflow);
    strip?.removeEventListener("focusin", focus);
    strip?.removeEventListener("click", click);
  }
  return {
    reveal,
    observe(container) {
      release();
      strip = container.querySelector(".tabs");
      strip.addEventListener("scroll", overflow);
      strip.addEventListener("focusin", focus);
      strip.addEventListener("click", click);
      size.observe(strip);
      for (const tab of strip.children) size.observe(tab);
      reveal();
    },
    disconnect() { release(); strip = null; },
  };
}

export function factsGrid(entries) {
  return el("dl", { class: "facts-grid" }, entries.filter(([, value]) => Boolean(value))
    .map(([key, value]) => el("div", {}, el("dt", {}, key), el("dd", {}, value))));
}

/** Tab list. list: {key, label, count: number|null, controls: id of the panel}; tab ids are `{idPrefix}-tab-{key}`. */
export function tabs(idPrefix, list, selected, onSelect) {
  const buttons = list.map((tab) => el("button", {
    type: "button",
    role: "tab",
    id: idPrefix + "-tab-" + tab.key,
    "data-tab": tab.key,
    "aria-selected": String(tab.key === selected),
    "aria-controls": tab.controls,
    tabindex: tab.key === selected ? "0" : "-1",
    onClick: () => onSelect(tab.key),
  }, tab.label, tab.count === null ? null : el("span", { class: "tabcount" }, String(tab.count))));
  const bar = el("div", { class: "tabs", role: "tablist" }, buttons);
  bar.addEventListener("keydown", (event) => {
    const index = buttons.indexOf(bar.ownerDocument.activeElement);
    const moves = { ArrowRight: index + 1, ArrowLeft: index - 1, Home: 0, End: buttons.length - 1 };
    if (index < 0 || !Object.hasOwn(moves, event.key)) return;
    event.preventDefault();
    const next = buttons[(moves[event.key] + buttons.length) % buttons.length];
    next.focus();
    onSelect(next.dataset.tab);
  });
  return bar;
}

/** Daemon refusal block: what was refused (null when the dialog head already says it), the message and fix; the code under Details. */
export function operationError(title, error) {
  return el("div", { class: "refusal", role: "alert" },
    title === null ? null : el("b", {}, title),
    el("span", {}, error.message),
    error.fix ? el("span", {}, el("span", { class: "muted" }, "Fix:"), " ", error.fix) : null,
    disclosure("Details", el("span", { class: "id" }, error.code)));
}

export function bindSubmitShortcut(form) {
  form.addEventListener("keydown", (event) => {
    if (event.defaultPrevented || event.isComposing || event.repeat || event.altKey || event.shiftKey ||
        event.metaKey === event.ctrlKey) return;
    const key = event.key.toLowerCase();
    if (key !== "s" && !(key === "enter" && (event.metaKey || event.target.matches("textarea")))) return;
    event.preventDefault();
    form.requestSubmit();
  });
}

/** Reuse a key after a lost reply until the payload changes or the submission succeeds. */
export function submissionKey(form) {
  let previous = null;
  return {
    forRequest(operation, { if_revision, ...fields }) {
      // Rebasing an unchanged edit after a revision conflict changes only its precondition.
      const content = JSON.stringify([operation, fields]);
      if (previous === null || previous.content !== content) {
        previous = { content, key: form.ownerDocument.defaultView.crypto.randomUUID() };
      }
      return previous.key;
    },
    clear() {
      previous = null;
    },
  };
}

export function focusableControls(root) {
  return [...root.querySelectorAll(FOCUSABLE)].filter((item) => item.checkVisibility());
}

export function revealFocus(event) {
  if (event.target.matches(":focus-visible:not(:active)")) {
    event.target.scrollIntoView({ block: "nearest", inline: "nearest", container: "nearest" });
  }
}

/** The number of flows not closed in a project_status reply or in one of its project rows. */
export function activeFlows({ flow_states: states }) {
  return Object.entries(states).reduce((sum, [state, count]) => state === "closed" ? sum : sum + count, 0);
}

/** Focus the control under root whose data-focus is key; false when there is none. */
export function focusControl(root, key) {
  const control = [...root.querySelectorAll("[data-focus]")].find((node) => node.dataset.focus === key);
  if (!control) return false;
  control.focus({ preventScroll: true });
  return true;
}

/**
 * Make container's children exactly `nodes`, in order. A node already in its place is not touched, so focus and
 * selection inside it survive. Replaced controls keep focus by their scoped action key.
 */
export function arrangeChildren(container, nodes) {
  const doc = container.ownerDocument;
  const active = doc.activeElement;
  const key = container.contains(active) ? active.dataset.focus : null;
  const wanted = new Set(nodes);
  for (const child of [...container.children]) if (!wanted.has(child)) child.remove();
  let expected = container.firstChild;
  for (const node of nodes) {
    if (node === expected) expected = expected.nextSibling;
    else container.insertBefore(node, expected);
  }
  if (active === doc.activeElement) return;
  if (container.contains(active)) active.focus({ preventScroll: true });
  else if (key) {
    focusControl(container, key);
  }
}

/**
 * Head of every modal root: the title (h2#modal-title, visually hidden with `hideTitle`), an optional sub-line node and
 * the × button.
 */
export function dialogHead(title, sub, onClose, { hideTitle = false, focusTitle = false } = {}) {
  return el("div", { class: "dlg-head" },
    el("div", { class: "dlg-title" },
      el("h2", { id: "modal-title", class: hideTitle ? "sr" : null, tabindex: focusTitle ? "-1" : null,
        autofocus: focusTitle || null }, title),
      el("button", { type: "button", class: "close-x", "aria-label": "Close", onClick: onClose }, ico("close"))),
    sub === null ? null : el("div", { class: "dlg-sub" }, sub));
}

/** {now, zone, locale, date(value)}: a YYYY-MM-DD string is local midnight; an invalid result throws. */
export function createClock(Intl, Date) {
  const options = new Intl.DateTimeFormat().resolvedOptions();
  return {
    now: () => Date.now(),
    zone: options.timeZone,
    locale: options.locale,
    date(value) {
      const day = typeof value === "string" ? DATE_ONLY.exec(value) : null;
      const result = day ? new Date(Number(day[1]), Number(day[2]) - 1, Number(day[3])) : new Date(value);
      if (Number.isNaN(result.getTime())) throw new RangeError("Invalid time: " + value);
      return result;
    },
  };
}
