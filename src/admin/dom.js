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
/** The error code of a list cursor that a change made between two pages has invalidated. */
export const CURSOR_STALE = "cursor_stale";
/** How many times a load restarts from the first page after a stale cursor before the error is rethrown. */
export const STALE_RESTARTS = 3;
/** The delay between the last keystroke in a filter field and the reload it triggers. */
export const INPUT_DEBOUNCE_MS = 150;

const MINUTE = 60000;
const HOUR_MINUTES = 60;
const DAY_HOURS = 24;
const STORAGE_KEY = "ori.portal";
const TOAST_LIFETIME = 5000;
const SHOWN_SEVERITIES = Object.freeze(["low", "medium", "high", "critical"]);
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
const DISCARD_QUESTION = "Discard your unsaved changes?";
const SVG_NS = "http://www.w3.org/2000/svg";
const ICONS = Object.freeze({
  needs: "c 7 7 5.5|p M7 4.2v3.2M7 9.8v.2",
  decisions: "c 7 7 5.5|p M5.2 5.2a1.9 1.9 0 0 1 3.6.7c0 1.2-1.8 1.5-1.8 2.4M7 10.4v.2",
  timeline: "c 7 7 5.5|p M7 4v3.2l2.2 1.3",
  tasks: "p M2 2.5h5.5M5.5 7h6.5M5.5 11.5h6.5M3.2 2.5v9h2.3M3.2 7h2.3",
  flows: "p M11.6 5.2A4.8 4.8 0 0 0 2.8 4M2.4 8.8a4.8 4.8 0 0 0 8.8 1.2M2.5 1.7v2.6h2.6M11.5 12.3V9.7H8.9",
  projects: "r 1.8 1.8 4.4 4.4 1|r 7.8 1.8 4.4 4.4 1|r 1.8 7.8 4.4 4.4 1|r 7.8 7.8 4.4 4.4 1",
  search: "c 6.2 6.2 4.3|p M9.6 9.6l2.8 2.8",
  menu: "p M2 3.5h10M2 7h10M2 10.5h10",
  plus: "p M7 2.5v9M2.5 7h9",
  close: "p M3.2 3.2l7.6 7.6M10.8 3.2l-7.6 7.6",
  chevronRight: "p M5.2 3.2L9 7l-3.8 3.8",
  chevronDown: "p M3.2 5.2L7 9l3.8-3.8",
  external: "p M5.5 3h5.5v5.5M11 3L5 9",
  edit: "p M9.5 2.5l2 2-6.5 6.5H3v-2l6.5-6.5z",
  reopen: "p M2.6 5.5A4.6 4.6 0 1 1 3.3 9.7M2.5 2.5v3.2h3.2",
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
 * datetime ("16 Dec, 14:05").
 */
export function time(iso, clock, { format }) {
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
      text = value.toLocaleDateString(locale, { day: "numeric", month: "short", timeZone: zone });
      break;
    case "day":
      text = dayLabel(value, clock);
      break;
    case "datetime":
      text = value.toLocaleString(locale, { day: "numeric", month: "short", hour: "2-digit", minute: "2-digit", hourCycle: CLOCK_CYCLE, timeZone: zone });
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
  if (SHOWN_SEVERITIES.includes(row.severity)) {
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

export function positionFlowHint(hint) {
  const button = hint.previousElementSibling;
  const bounds = button.getBoundingClientRect();
  const doc = hint.ownerDocument;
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

function awaitText(key) {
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
      "data-hint": item.key === "k" ? "↵" : item.key,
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

export function tabVisibility() {
  let strip = null;
  function overflow() {
    strip.parentElement.toggleAttribute("data-earlier", strip.scrollLeft > 1);
    strip.parentElement.toggleAttribute("data-later", strip.scrollWidth - strip.clientWidth - strip.scrollLeft > 1);
  }
  /** Brings the tab into the area free of fade: the fade width counts on each side that stays cut. */
  function reveal(tab) {
    if (!strip?.isConnected || !tab) return;
    const fade = parseFloat(getComputedStyle(strip).getPropertyValue("--tab-fade"));
    const box = tab.getBoundingClientRect();
    const edge = strip.getBoundingClientRect();
    const limit = strip.scrollWidth - strip.clientWidth;
    if (box.left < edge.left + fade) {
      strip.scrollLeft = Math.max(0, strip.scrollLeft - Math.ceil(edge.left + fade - box.left));
    } else if (box.right > edge.right - fade) {
      strip.scrollLeft = Math.min(limit, strip.scrollLeft + Math.ceil(box.right - edge.right + fade));
    }
    overflow();
  }
  const selected = () => strip?.querySelector('[aria-selected="true"]');
  const focus = (event) => reveal(event.target.closest("[role=tab]"));
  const size = new ResizeObserver(() => reveal(selected()));
  function release() {
    size.disconnect();
    strip?.removeEventListener("scroll", overflow);
    strip?.removeEventListener("focusin", focus);
  }
  return {
    observe(container) {
      release();
      strip = container.querySelector(".tabs");
      strip.addEventListener("scroll", overflow);
      strip.addEventListener("focusin", focus);
      size.observe(strip);
      for (const tab of strip.children) size.observe(tab);
      reveal(selected());
    },
    disconnect() { release(); strip = null; },
  };
}

const TAG_FIX = "Use lowercase letters, digits, '.', '_' or '-' (1–48 chars), starting with a letter or digit.";

export function normalizeTag(value) {
  const tag = value.trim().replace(/^#/, "").replace(/[A-Z]/g, letter => letter.toLowerCase());
  if (!/^[a-z0-9][a-z0-9._-]{0,47}$/.test(tag)) throw new RangeError(TAG_FIX);
  return tag;
}

export function parseTagList(value, limit = false) {
  const tags = [...new Set(value.split(/[,\s]+/).filter(Boolean).map(normalizeTag))].sort();
  if (limit && tags.length > 16) throw new RangeError("Use at most 16 tags per task.");
  return tags;
}

// Ignore malformed URL tokens without losing valid selections or depending on a vocabulary request.
export function routeTags(value = "") {
  if (!value) return [];
  const tags = [];
  for (const part of value.split(",")) {
    try { tags.push(normalizeTag(part)); } catch (error) { if (!(error instanceof RangeError)) throw error; }
  }
  return [...new Set(tags)].sort();
}

export function toggleTag(tags, tag) {
  return tags.includes(tag) ? tags.filter(value => value !== tag) : [...tags, tag].sort();
}

export function formatTagPill(tag, props = {}, suffix = "") {
  return el(props === null ? "span" : "button", { type: props === null ? null : "button", class: "task-tag",
    title: "#" + tag, "data-task-tag": tag, ...props },
    el("span", { class: "task-tag-name" }, el("span", { class: "tag-prefix" }, "#"), tag),
    suffix ? el("span", { class: "task-tag-suffix" }, suffix) : null);
}

export function tagButtons(tags, choose) {
  return tags?.length ? el("div", { class: "task-tags" }, tags.map(tag =>
    formatTagPill(tag, { onClick: () => choose(tag) }))) : null;
}

/** Load only when the picker opens. A superseded request only owns its detached element. */
export function tagPicker(ui, scope, selected, choose, search = false) {
  const options = el("div", { class: "task-tags" });
  const input = el("input", { type: "text", class: "ctrl-input", placeholder: "Filter or add a tag",
    "aria-label": "Filter or add a tag", "data-focus": search ? "search-tag-input" : "task-tag-input" });
  const clear = button("Clear", () => choose([]), "link-btn");
  clear.hidden = !selected.length;
  const picker = el("div", { class: "tag-picker" }, input, options,
    el("span", { class: "hint" }, "Matches all selected tags"), clear);
  const pills = new Map();
  let partial = false;
  let loaded = false;
  function add(tag, count) {
    const pill = formatTagPill(tag, {
      "data-focus": search ? "search-stag-" + tag : "task-tag-" + tag,
      onClick: () => choose(toggleTag(selected, tag)),
    }, count === null ? "" : " (" + count + ")");
    pills.set(tag, pill);
    options.append(pill);
  }
  function update(tags) {
    selected = tags;
    const cleared = !selected.length && clear === clear.ownerDocument.activeElement;
    clear.hidden = !selected.length;
    if (!loaded) {
      if (cleared) input.focus();
      return;
    }
    if (!pills.size) options.replaceChildren();
    for (const tag of selected) if (!pills.has(tag)) add(tag, partial ? null : 0);
    for (const [tag, pill] of pills) pill.setAttribute("aria-pressed", String(selected.includes(tag)));
    if (!partial && !pills.size) options.append("No tags in this view.");
    if (input.value) filterOptions();
    if (cleared) (input.hidden ? options.querySelector(".task-tag:not([hidden])") : input)?.focus();
  }
  function filterOptions() {
    input.setCustomValidity("");
    const filter = input.value.trim().replace(/^#/, "").toLowerCase();
    for (const item of options.querySelectorAll(".task-tag")) item.hidden = !item.dataset.taskTag.includes(filter);
  }
  input.addEventListener("input", filterOptions);
  input.addEventListener("keydown", event => {
    if (event.key !== "Enter" || event.isComposing) return;
    event.preventDefault();
    try {
      const tag = normalizeTag(input.value);
      if (!selected.includes(tag)) {
        input.value = "";
        choose([...selected, tag].sort());
        filterOptions();
      }
    } catch (error) {
      if (!(error instanceof RangeError)) throw error;
      input.setCustomValidity(error.message);
      input.reportValidity();
    }
  });
  ui.api.call("task_tags", scope).then(({ items, unavailable = [] }) => {
    partial = unavailable.length > 0;
    if (partial) picker.append(el("span", { class: "hint", role: "status" },
      "Partial tag counts · Unavailable projects: " + unavailable.length));
    input.hidden = !search && items.length <= 8 && !input.value && input !== input.ownerDocument.activeElement;
    loaded = true;
    for (const { tag, count } of items) add(tag, count);
    update(selected);
  }, error => {
    if (!ui.api.isError(error, null)) throw error;
    options.append(operationError("Ori could not list tags.", error));
  });
  return { el: picker, update };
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

export function focusHeading(doc) {
  if (doc.activeElement !== doc.body) return;
  const heading = doc.querySelector("#view h1");
  if (heading === null) return;
  heading.setAttribute("tabindex", "-1");
  heading.focus({ preventScroll: true });
}

/** Every page of a list operation, concatenated. */
export async function readPages(api, operation, args) {
  const items = [];
  let cursor = null;
  do {
    const page = await api.call(operation, cursor === null ? args : { ...args, cursor });
    items.push(...page.items);
    cursor = page.next_cursor;
  } while (cursor !== null);
  return items;
}

/** The text of a task_read continuation from a served cursor on; the cursor of a served continuation is always a string. */
export async function readContinuation(api, scope, cursor) {
  if (typeof cursor !== "string") throw new TypeError("A continuation starts from a string cursor");
  let text = "";
  do {
    const page = await api.call("task_read", { ...scope, cursor });
    if (typeof page.text !== "string" || page.next_cursor === cursor) throw new Error("Invalid task_read continuation");
    text += page.text;
    cursor = page.next_cursor;
  } while (cursor !== null);
  return text;
}

/** The first count pages, while more() holds after each; a cursor made stale by a change between pages restarts the load from the first page. */
export async function readLeadingPages(api, request, count, more) {
  for (let restart = 0; ; restart += 1) {
    try {
      const items = [];
      let cursor = null;
      let pages = 0;
      do {
        const page = await request(cursor);
        items.push(...page.items);
        cursor = page.next_cursor;
        pages += 1;
      } while (cursor !== null && pages < count && more());
      return { items, cursor, pages };
    } catch (error) {
      if (!api.isError(error, CURSOR_STALE) || restart === STALE_RESTARTS) throw error;
    }
  }
}

/** Retry reading a project: refresh everything, then toast when that project reads again (P24). */
export async function retryRead(ui, button, project, readable) {
  const doc = button.ownerDocument;
  const focused = doc.activeElement === button;
  await ui.live.refresh();
  if (focused && !button.isConnected) refocusReadErrors(doc, button.dataset.focus);
  if (readable()) ui.toast(ui.projects.name(project) + " is readable again.");
}

/** Focus the control under root whose data-focus is key; false when there is none. */
export function focusControl(root, key) {
  const control = [...root.querySelectorAll("[data-focus]")].find((node) => node.dataset.focus === key);
  if (!control) return false;
  control.focus({ preventScroll: true });
  return true;
}

/** The redrawn Retry replaces the focused one; focus goes to it, else to the collapsed line or the next banner, else to the view's heading. */
function refocusReadErrors(doc, key) {
  const view = doc.querySelector("#view");
  if (focusControl(view, key)) return;
  const target = view.querySelector(".readerr-toggle, .readerr button");
  if (target) target.focus({ preventScroll: true });
  else focusHeading(doc);
}

/** The "Unavailable projects: N" mark beside a total that omits the projects whose rows carry an error. */
export function unavailableProjects(projects) {
  const unavailable = projects.filter((row) => row.error).length;
  return unavailable > 0 ? [el("span", { class: "unavailable-projects", role: "status" }, "Unavailable projects: " + unavailable)] : [];
}

/** The mark for a view whose banners collapse: from COLLAPSE_FROM projects up, the collapsed line carries the count. */
export function unavailableMark(projects) {
  return collapsesReadErrors(projects) ? [] : unavailableProjects(projects);
}

const COLLAPSE_FROM = 2;
const BANNERS_EXPANDED_KEY = "unavailable.expanded";
const RETRY_FOCUS = "retry-read:";

function readErrorBanner(ui, row, currentProjects) {
  const name = ui.projects.name(row.project);
  const served = row.error.cause != null;
  const cause = row.error.cause ?? row.error.message;
  return el("div", { class: "readerr", role: "status" },
    el("span", {}, el("b", {}, name), served ? " could not be read: " : " could not be read. ", cause,
      served && !cause.endsWith(".") ? "." : "", " ", row.error.fix,
      " Its tasks and decisions are missing here."),
    el("button", { type: "button", class: "btn small", "aria-label": "Retry reading " + name, "data-focus": RETRY_FOCUS + row.project,
      onClick: (event) => retryRead(ui, event.currentTarget, row.project, () => currentProjects().some((item) => item.project === row.project && !item.error)) }, "Retry"));
}

/** Whether the unreadable projects collapse into one line in place of their banners. */
export function collapsesReadErrors(projects) {
  return projects.filter((row) => row.error).length >= COLLAPSE_FROM;
}

/** One unreadable project keeps its banner; several collapse into a line that expands in place to the banners. */
export function projectReadErrors(ui, projects, currentProjects) {
  const failed = projects.filter((row) => row.error);
  const banners = failed.map((row) => readErrorBanner(ui, row, currentProjects));
  if (failed.length < COLLAPSE_FROM) return banners;
  const group = el("div", { class: "readerr-group" });
  const draw = () => {
    const expanded = ui.storage.read(BANNERS_EXPANDED_KEY) === true;
    const toggle = el("button", { type: "button", class: "readerr readerr-toggle", "aria-expanded": String(expanded),
      "aria-controls": "readerr-list", "data-focus": "readerr-toggle",
      onClick: () => {
        ui.storage.write(BANNERS_EXPANDED_KEY, !expanded);
        draw();
        toggle.ownerDocument.querySelector('[data-focus="readerr-toggle"]').focus();
      } },
    el("span", { class: "readerr-disc", "aria-hidden": "true" }, expanded ? "▾" : "▸"),
    el("span", { class: "readerr-line" }, el("span", { class: "unavailable-projects" }, "Unavailable projects: " + failed.length),
      " · " + failed.map((row) => ui.projects.name(row.project)).join(", ")));
    group.replaceChildren(toggle, ...expanded ? [el("div", { class: "readerr-list", id: "readerr-list" }, banners)] : []);
  };
  draw();
  return [group];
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

/**
 * The one modal host over a native <dialog>, holding a stack of layers. Each layer is {root, size, opener}; only the
 * top layer is interactive. A retained drawer behind a form is inert. showModal opens the first layer; Esc
 * arrives through `cancel`, the backdrop by a target check; closing a layer focuses that layer's opener.
 * onDismiss(handler): handler() -> Promise<boolean>, whether the top layer closed.
 */
export function createModalHost(dialog, toasts) {
  const doc = dialog.ownerDocument;
  const state = { layers: [], dismiss: null, pressed: false };
  const topLayer = () => state.layers.at(-1) ?? null;
  const outside = (event) => {
    const r = dialog.getBoundingClientRect();
    return event.clientX < r.left || event.clientX >= r.right || event.clientY < r.top || event.clientY >= r.bottom;
  };
  const background = el("div", { class: "drawer-context", inert: true, "aria-hidden": "true" });
  function retainDrawer() {
    const below = state.layers.at(-2)?.root;
    if (!topLayer()?.root?.matches("[data-form]") || !below?.matches(".task-dialog")) {
      background.remove();
      background.replaceChildren();
      return;
    }
    below.querySelector("h2").removeAttribute("id");
    background.replaceChildren(below);
    dialog.before(background);
  }
  function attach(layer) {
    dialog.dataset.size = layer.size;
    // Keep the live region outside the inert background and attached across layer changes.
    if (toasts.parentNode !== dialog) dialog.append(toasts);
    dialog.querySelector(":scope > [data-layer]")?.remove();
    retainDrawer();
    if (layer.root.matches(".task-dialog")) layer.root.querySelector("h2").id = "modal-title";
    dialog.prepend(layer.root);
    if (!dialog.open) dialog.showModal();
  }
  async function dismiss() {
    const closed = await state.dismiss();
    // A declined dismissal after a forced close: the layer stays, so the native dialog opens again.
    if (!closed && topLayer()?.root && !dialog.open) dialog.showModal();
  }
  dialog.addEventListener("keydown", (event) => {
    if (event.key !== "Escape" || event.defaultPrevented) return;
    const cancel = event.target.closest("form")?.querySelector("[data-panel-cancel]") ??
      [...dialog.querySelectorAll("[data-panel-cancel]")].find((button) => button.checkVisibility());
    if (!cancel) return;
    event.preventDefault();
    event.stopPropagation();
    if (!cancel.inert) cancel.click();
  });
  dialog.addEventListener("cancel", (event) => {
    // A cancel that cannot be prevented (repeated Esc without user activation) is followed by close, which dismisses.
    if (!event.cancelable) return;
    event.preventDefault();
    dismiss();
  });
  dialog.addEventListener("close", () => {
    // Close events are queued: one that arrives after the host closed or reopened the dialog itself is stale.
    if (topLayer()?.root && !dialog.open && dialog.firstElementChild === topLayer().root) dismiss();
  });
  dialog.addEventListener("pointerdown", (event) => {
    state.pressed = event.target === dialog && outside(event);
  });
  dialog.addEventListener("click", (event) => {
    const backdrop = state.pressed && event.target === dialog && outside(event);
    state.pressed = false;
    if (backdrop) dismiss();
  });
  return {
    onDismiss(handler) {
      if (state.dismiss) throw new Error("The modal host already has a dismiss handler");
      state.dismiss = handler;
    },
    /** Start a layer over the current one; its opener is the control focused now. Returns {show(root, {size})}. */
    open() {
      const layer = { root: null, size: null, opener: doc.activeElement };
      state.layers.push(layer);
      return {
        show(root, { size }) {
          if (!state.layers.includes(layer)) return;
          if (!root.querySelector("#modal-title")) throw new Error("A modal root needs a heading with id modal-title");
          root.dataset.layer = "";
          layer.root = root;
          layer.size = size;
          if (topLayer() !== layer) return retainDrawer();
          // showModal focuses the new root itself; an already open dialog needs the focus moved.
          const wasOpen = dialog.open;
          attach(layer);
          if (wasOpen) (root.querySelector("[autofocus]") ?? focusableControls(root)[0])?.focus();
        },
        root: () => layer.root,
      };
    },
    /** Close the top layer: the layer below is attached again as it was, and the closed layer's opener is focused. */
    close() {
      const layer = state.layers.pop();
      if (layer === undefined) throw new Error("No modal layer to close");
      const below = topLayer();
      if (below?.root) {
        attach(below);
      } else {
        retainDrawer();
        dialog.before(toasts);
        dialog.replaceChildren();
        if (below === null && dialog.open) dialog.close();
      }
      if (layer.opener?.isConnected) layer.opener.focus();
    },
    root() {
      return dialog.open ? dialog.firstElementChild : null;
    },
  };
}

/** Toasts: one at a time, five seconds. Returns toast(message). */
export function createToasts(region) {
  const view = region.ownerDocument.defaultView;
  let dismiss = null;
  return (message) => {
    if (dismiss) dismiss();
    let timer = null;
    let remaining = TOAST_LIFETIME;
    let started;
    let hovered = false;
    let focused = false;
    function schedule() {
      if (dismiss !== close) return;
      if (hovered || focused) {
        if (timer === null) return;
        view.clearTimeout(timer);
        timer = null;
        remaining -= view.performance.now() - started;
      } else if (timer === null) {
        started = view.performance.now();
        timer = view.setTimeout(close, remaining);
      }
    }
    function close() {
      view.clearTimeout(timer);
      dismiss = null;
      toast.remove();
    }
    const toast = el("div", { class: "toast",
      onMouseEnter() { hovered = true; schedule(); },
      onMouseLeave() { hovered = false; schedule(); },
      onFocusIn() { focused = true; schedule(); },
      onFocusOut() { focused = false; schedule(); },
    }, message, el("button", { type: "button", class: "toast-close", "aria-label": "Dismiss notification",
      onClick: close }, ico("close")));
    dismiss = close;
    region.replaceChildren(toast);
    schedule();
  };
}

/**
 * Draft guard: a tracked form is dirty after its first input until it is cleared or discarded. Questions about a draft
 * are asked of one layer root, so a detached modal layer keeps its draft without making the layer above it dirty.
 */
export function createDrafts(window, onSettled, roots) {
  const forms = new WeakMap();
  const dirty = (root) => [root, ...root.querySelectorAll("form")].some((form) => forms.get(form)?.dirty === true);
  const anyDirty = () => roots().some(dirty);
  window.addEventListener("beforeunload", (event) => {
    if (anyDirty()) event.preventDefault();
  });
  return {
    track(form) {
      const entry = { dirty: false };
      forms.set(form, entry);
      const markDirty = () => { entry.dirty = true; };
      form.addEventListener("input", markDirty);
      function settle() {
        entry.dirty = false;
        const layer = form.closest(LAYER);
        if (layer === null) throw new Error("A draft must settle inside its layer");
        if (!dirty(layer)) onSettled(layer);
      }
      return { markDirty, clear: settle, discard: settle };
    },
    dirty,
    confirmAll() {
      return !anyDirty() || window.confirm(DISCARD_QUESTION);
    },
    confirmDiscard(root) {
      return !dirty(root) || window.confirm(DISCARD_QUESTION);
    },
  };
}

/** One sessionStorage entry holding a JSON object; an invalid or unavailable storage is handled cleanly. */
export function createStorage(sessionStorage) {
  function load() {
    if (sessionStorage === null || sessionStorage === undefined) return {};
    let text;
    try {
      text = sessionStorage.getItem(STORAGE_KEY);
    } catch {
      return null;
    }
    if (text === null) return {};
    let value;
    try {
      value = JSON.parse(text);
    } catch (error) {
      if (!(error instanceof SyntaxError)) throw error;
      value = null;
    }
    if (value === null || typeof value !== "object" || Array.isArray(value)) {
      try {
        sessionStorage.removeItem(STORAGE_KEY);
      } catch {}
      return {};
    }
    return value;
  }
  return {
    read(key) {
      const value = load();
      return value !== null && Object.hasOwn(value, key) ? value[key] : null;
    },
    write(key, value) {
      if (sessionStorage === null || sessionStorage === undefined) return;
      const record = load();
      if (record === null) return;
      try {
        sessionStorage.setItem(STORAGE_KEY, JSON.stringify({ ...record, [key]: value }));
      } catch {}
    },
    remove(key) {
      if (sessionStorage === null || sessionStorage === undefined) return;
      const value = load();
      if (value === null || !Object.hasOwn(value, key)) return;
      delete value[key];
      try {
        if (Object.keys(value).length) sessionStorage.setItem(STORAGE_KEY, JSON.stringify(value));
        else sessionStorage.removeItem(STORAGE_KEY);
      } catch {}
    },
  };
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
