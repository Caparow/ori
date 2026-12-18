// Shared components. This module imports nothing: the vocabulary and the clock arrive as parameters.

const MINUTE = 60000;
const HOUR_MINUTES = 60;
const DAY_HOURS = 24;
const STORAGE_KEY = "ori.portal";
const TOAST_LIFETIME = 5000;
const SHOWN_SEVERITIES = Object.freeze(["medium", "high", "critical"]);
const FLOW_BADGES = Object.freeze({
  running: "Flow running",
  waiting: "Waiting",
  paused: "Flow paused",
  closed: "Flow closed",
});
const FOCUSABLE = "button:not([disabled]),a[href],input:not([disabled]),select:not([disabled]),textarea:not([disabled]),[tabindex='0']";
const DATE_ONLY = /^(\d{4})-(\d\d)-(\d\d)$/;
// Builds YYYY-MM-DD day keys only; every displayed text uses clock.locale.
const DAY_KEY_LOCALE = "en-CA";
const DISCARD_QUESTION = "Discard your unsaved changes?";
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

export function routeLink(ui, route, props, label, onNavigate) {
  return el("a", {
    ...props,
    href: ui.router.href(route),
    onClick(event) {
      if (event.defaultPrevented || event.button !== 0 || event.metaKey || event.ctrlKey || event.shiftKey ||
        event.altKey) return;
      event.preventDefault();
      if (ui.router.go(route, { replace: false })) onNavigate();
    },
  }, label);
}

export function dayKey(value, zone) {
  return value.toLocaleDateString(DAY_KEY_LOCALE, { timeZone: zone });
}

function relative(value, now) {
  const minutes = Math.round((now - value) / MINUTE);
  const ahead = minutes < 0;
  const span = Math.abs(minutes);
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
      text = value.toLocaleTimeString(locale, { hour: "2-digit", minute: "2-digit", timeZone: zone });
      break;
    case "date":
      text = value.toLocaleDateString(locale, { day: "numeric", month: "short", timeZone: zone });
      break;
    case "day":
      text = dayLabel(value, clock);
      break;
    case "datetime":
      text = value.toLocaleString(locale, { day: "numeric", month: "short", hour: "2-digit", minute: "2-digit", timeZone: zone });
      break;
    default:
      throw new RangeError("Unknown time format: " + format);
  }
  const exact = DATE_ONLY.test(iso)
    ? value.toLocaleDateString(locale, { dateStyle: "full" })
    : value.toLocaleString(locale, { dateStyle: "full", timeStyle: "long", timeZone: zone });
  return el("time", { datetime: iso, title: exact }, text);
}

export function zoneLabel(clock) {
  return el("span", { class: "zone", "data-zone": true }, "Times in " + clock.zone);
}

export function statusChip(vocabulary, { status, type, resolution }, { fit } = { fit: false }) {
  const decision = type === "decision";
  const key = decision ? resolution ?? (status === "closed" ? "answered" : "open") : status;
  const label = (decision ? vocabulary.decisions : vocabulary.status)[key];
  if (label === undefined) throw new RangeError("Unknown status: " + key);
  return el("span", { class: fit ? "chip chip-fit" : "chip", "data-status": key }, label);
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
  return formatKey ? ["Waiting for ", el("span", { class: "id" }, wait.key)] : "Waiting for " + wait.key;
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

/** Severity (medium and above), Blocks and the assignee initial of a task_list row. */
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

export function actor(author) {
  if (!author) return el("span", { class: "actor unknown" }, "Unknown");
  if (author.kind === "owner") return el("span", { class: "actor" }, "You");
  return el("span", { class: "actor agent", title: "Session " + author.session }, author.agent);
}

export function flowBadge(state, label) {
  if (!Object.hasOwn(FLOW_BADGES, state)) throw new RangeError("Unknown flow state: " + state);
  return el("span", { class: "fstate", "data-state": state }, label ?? FLOW_BADGES[state]);
}

function miniBudgetText(budget, clock) {
  return el("span", { class: "budget-text" }, budget.used - budget.open,
    budget.cap === null ? " rounds" : " of " + budget.cap + " rounds",
    budget.open ? ", " + budget.open + " in progress" : null,
    budget.deadline ? [", due ", time(budget.deadline, clock, { format: "date" })] : null);
}

export function fullBudgetText(budget, clock) {
  return el("span", { class: "budget-text" }, budget.used - budget.open,
    budget.cap === null ? " rounds used, " : " of " + budget.cap + " rounds used, ",
    budget.open, " in progress. ", budget.cap === null ? "No round limit. " : null,
    budget.deadline ? ["Deadline ", time(budget.deadline, clock, { format: "datetime" })] : "No deadline");
}

/** Budget meter: finished rounds solid, rounds in progress hatched, both over the cap. */
export function budgetMeter(budget, clock, { size }) {
  if (!(budget.cap > 0)) throw new RangeError("Budget meter requires a positive cap: " + budget.cap);
  const finished = budget.used - budget.open;
  const share = (n) => (100 * n / budget.cap) + "%";
  const meter = el("span", {
    class: "meter",
    "data-size": size,
    role: "img",
    "aria-label": finished + " of " + budget.cap + " rounds finished, " + budget.open + " in progress",
    style: { "--done": share(finished), "--open": share(budget.open) },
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

/** Compact budget text with a mini meter when the cap is positive. */
export function budgetSummary(budget, clock) {
  if (budget.cap > 0) {
    const { meter, text } = budgetMeter(budget, clock, { size: "mini" });
    return [meter, " ", text];
  }
  return [miniBudgetText(budget, clock)];
}

/** A row that opens a task: queue groups (items) and rails (preview). */
export function queueRow({ project, id, title, chip, context, reason, side, list, onActivate }) {
  return el("button", {
    type: "button",
    class: "qrow",
    "data-project": project,
    "data-task-id": id,
    "data-list": list,
    onClick: onActivate,
  },
  el("span", { class: "id" }, id),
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
    parts.push(el("button", { type: "button", onClick: () => onActivate(ancestor) }, ancestor.title));
  }
  return el("nav", { class: "path", "aria-label": "Path" }, parts);
}

export function disclosure(summary, content) {
  return el("details", {}, el("summary", {}, summary), content);
}

/** Menu button. items: {label, onSelect, disabled: string|null} or "separator". Returns the wrapper. */
export function menu(button, items) {
  const list = el("div", { class: "menu", role: "menu", hidden: true });
  const entries = [];
  for (const item of items) {
    if (item === "separator") {
      list.append(el("hr", { role: "separator" }));
      continue;
    }
    const entry = el("button", {
      type: "button",
      role: "menuitem",
      tabindex: "-1",
      "aria-disabled": item.disabled === null ? null : "true",
    }, item.label, item.disabled === null ? null : el("small", {}, item.disabled));
    entry.addEventListener("click", () => {
      if (item.disabled !== null) return;
      close(false);
      item.onSelect();
    });
    entries.push(entry);
    list.append(entry);
  }
  const wrap = el("div", { class: "menu-wrap" }, button, list);
  button.setAttribute("aria-haspopup", "menu");
  button.setAttribute("aria-expanded", "false");
  function open() {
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
    const index = entries.indexOf(button.ownerDocument.activeElement);
    const moves = { ArrowDown: index + 1, ArrowUp: index - 1, Home: 0, End: entries.length - 1 };
    if (event.key === "Escape") {
      event.preventDefault();
      event.stopPropagation();
      close(true);
    } else if (Object.hasOwn(moves, event.key)) {
      event.preventDefault();
      entries[(moves[event.key] + entries.length) % entries.length].focus();
    }
  });
  wrap.addEventListener("focusout", (event) => {
    if (!list.hidden && !wrap.contains(event.relatedTarget)) close(false);
  });
  return wrap;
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

/** Retry reading a project: refresh everything, then toast when that project reads again (P24). */
export async function retryRead(ui, button, project, readable) {
  await ui.live.refresh();
  if (readable()) {
    focusHeading(button.ownerDocument);
    ui.toast(ui.projects.name(project) + " is readable again.");
  }
}

export function projectReadErrors(ui, projects, currentProjects) {
  return projects.filter((row) => row.error).map((row) => {
    const name = ui.projects.name(row.project);
    return el("div", { class: "readerr", role: "status" },
      el("span", {}, el("b", {}, name), " could not be read. ", row.error.message, " ", row.error.fix,
        " Its tasks and decisions are missing here."),
      el("button", { type: "button", class: "btn small", "aria-label": "Retry reading " + name,
        onClick: (event) => retryRead(ui, event.currentTarget, row.project, () => currentProjects().some((item) => item.project === row.project && !item.error)) }, "Retry"));
  });
}

/**
 * Make container's children exactly `nodes`, in order. A node already in its place is not touched, so focus and
 * selection inside it survive; nodes not listed are removed.
 */
export function arrangeChildren(container, nodes) {
  const wanted = new Set(nodes);
  for (const child of [...container.children]) if (!wanted.has(child)) child.remove();
  let expected = container.firstChild;
  for (const node of nodes) {
    if (node === expected) expected = expected.nextSibling;
    else container.insertBefore(node, expected);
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
      el("button", { type: "button", class: "close-x", "aria-label": "Close", onClick: onClose }, "×")),
    sub === null ? null : el("div", { class: "dlg-sub" }, sub));
}

/**
 * The one modal host over a native <dialog>, holding a stack of layers. Each layer is {root, size, opener}; only the
 * top layer's root is attached, the others are detached and kept as they were. showModal opens the first layer; Esc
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
  function attach(layer) {
    dialog.dataset.size = layer.size;
    // Keep the live region outside the inert background and attached across layer changes.
    if (toasts.parentNode !== dialog) dialog.append(toasts);
    dialog.querySelector(":scope > [data-layer]")?.remove();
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
    cancel.click();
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
          if (topLayer() !== layer) return;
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
  const state = { timer: 0 };
  return (message) => {
    view.clearTimeout(state.timer);
    region.replaceChildren(el("div", { class: "toast" }, message));
    state.timer = view.setTimeout(() => region.replaceChildren(), TOAST_LIFETIME);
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
      form.addEventListener("input", () => {
        entry.dirty = true;
      });
      function settle() {
        entry.dirty = false;
        const layer = form.closest(LAYER);
        if (layer === null) throw new Error("A draft must settle inside its layer");
        if (!dirty(layer)) onSettled(layer);
      }
      return { clear: settle, discard: settle };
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

/** One sessionStorage entry holding a JSON object; an invalid value is discarded. */
export function createStorage(sessionStorage) {
  function load() {
    const text = sessionStorage.getItem(STORAGE_KEY);
    if (text === null) return {};
    let value;
    try {
      value = JSON.parse(text);
    } catch (error) {
      if (!(error instanceof SyntaxError)) throw error;
      value = null;
    }
    if (value === null || typeof value !== "object" || Array.isArray(value)) {
      sessionStorage.removeItem(STORAGE_KEY);
      return {};
    }
    return value;
  }
  return {
    read(key) {
      const value = load();
      return Object.hasOwn(value, key) ? value[key] : null;
    },
    write(key, value) {
      sessionStorage.setItem(STORAGE_KEY, JSON.stringify({ ...load(), [key]: value }));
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
