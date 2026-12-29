// The table and both boards use the same project-qualified task actions and roving tab stop.
import { el, flowHints, flowIndicator, flowTooltip, taskFlow } from "/admin/dom.js";

export function taskKey(row) {
  return row.project + "#" + row.id;
}

export function parentRows(rows) {
  const byKey = new Map(rows.map(row => [taskKey(row), row]));
  return row => row.parent ? byKey.get(taskKey({ project: row.project, id: row.parent })) ??
    { project: row.project, id: row.parent, title: "" } : null;
}

export function taskButtons(vocabulary, row, above, projectName, key, titleProps, linkProps) {
  const flow = taskFlow(row);
  const { marker, label } = flowIndicator(vocabulary.flows, flow);
  const description = flowTooltip(vocabulary.flows, flow, label);
  const dot = el("button", { type: "button", class: "flow-info", tabindex: "-1", "aria-label": description,
    "data-focus": key + ":flow" }, marker);
  const title = el("button", { type: "button", ...titleProps, tabindex: "-1", "data-focus": key,
    "data-status": row.status, "aria-description": description,
    "aria-label": (projectName ? projectName + " · " : "") + row.id + ": " + row.title },
    el("span", { class: "task-title" }, row.title));
  const link = above ? el("button", { type: "button", ...linkProps, tabindex: "-1",
    "data-focus": key + ":parent", title: "Open parent " + above.id + " " + above.title },
    el("span", { "aria-hidden": "true" }, "↳"), el("span", { class: "id" }, above.id),
    el("span", { class: "task-parent-title" }, above.title)) : null;
  return { title, dot, link };
}

export function createTaskItems(root, panel, load, { activate, onTagClick, tagFilterOpen }, layout) {
  let items = new Map();
  let stop = null;
  const itemAt = node => items.get(node.closest(layout.item));
  const visible = () => [...items.values()].filter(item => item.title.checkVisibility());
  const fallback = () => stop?.title ?? root.querySelector('[data-task-view][aria-pressed="true"]');

  function rove(next) {
    if (next === stop) return;
    for (const item of [stop, next]) {
      if (!item) continue;
      item.title.tabIndex = item === next ? 0 : -1;
      if (item.link) item.link.tabIndex = item.title.tabIndex;
    }
    stop = next;
  }

  function syncStop() {
    const shown = visible();
    rove(shown.includes(stop) ? stop : shown.find(item => item.title.hasAttribute("aria-current")) ?? shown[0]);
  }

  function mark(selection) {
    const key = selection && taskKey(selection);
    for (const { article, title, row } of items.values()) {
      const selected = taskKey(row) === key;
      article.dataset.selected = String(selected);
      if (selected) title.setAttribute("aria-current", "true");
      else title.removeAttribute("aria-current");
    }
  }

  function select(row) {
    activate(row, "select");
    mark(row);
  }

  panel.addEventListener("focusin", event => {
    const target = event.target;
    const item = itemAt(target);
    if (item) rove(item);
    if (target.matches(":focus-visible")) layout.reveal(target);
  });
  const { describe, hint, hide } = flowHints(panel, layout.item, layout.title, tagFilterOpen);

  function refocus(target) {
    const alreadyFocused = target === panel.ownerDocument.activeElement;
    target.focus({ preventScroll: true });
    if (itemAt(target) && (alreadyFocused || !target.matches(":focus-visible"))) layout.reveal(target);
  }

  panel.addEventListener("click", event => {
    const target = event.target;
    const item = itemAt(target);
    if (!item || hint.contains(target)) return;
    const area = layout.openArea && item.article.querySelector(layout.openArea);
    if (area && !area.contains(target)) return;
    const tag = target.closest("button.task-tag");
    if (tag) return onTagClick(tag.dataset.taskTag);
    if (area && !target.closest("button") && panel.ownerDocument.getSelection().toString()) return;
    const link = item.link?.contains(target);
    const row = link ? item.above : item.row;
    (link ? item.link : item.title).focus({ preventScroll: true });
    select(row);
    if (target.closest(".flow-info")) describe(item.article, false);
    else activate(row, "open");
  });
  panel.addEventListener("keydown", event => {
    if (event.altKey || event.metaKey || event.ctrlKey || !event.target.matches(layout.title)) return;
    const item = itemAt(event.target);
    if (event.key === "ArrowRight" && layout.inspect?.(item)) {
      event.preventDefault();
      return;
    }
    if (event.key === " ") {
      event.preventDefault();
      select(item.row);
      describe(item.article, false);
      return;
    }
    if (event.key === "PageUp" || event.key === "PageDown") {
      if (hint.matches(":popover-open") && hint.scrollHeight > hint.clientHeight) {
        event.preventDefault();
        hint.scrollTop += (event.key === "PageDown" ? 1 : -1) * hint.clientHeight;
      }
      return;
    }
    if (event.key === "Enter" || event.key === "Tab") return;
    const target = layout.navigate(visible().map(entry => entry.title), item.title, event.key);
    if (!target) return;
    event.preventDefault();
    target.focus({ preventScroll: true });
  });

  // Save visible order before replacing the nodes. A removed opener can disappear while the drawer owns focus.
  function beforeRender() {
    const focused = panel.ownerDocument.activeElement;
    const restore = panel.contains(focused) ? focused.dataset.focus ?? itemAt(focused)?.title.dataset.focus : null;
    const y = restore && itemAt(focused) ? focused.getBoundingClientRect().top : null;
    const order = visible();
    const index = order.indexOf(stop);
    const neighbors = index < 0 ? [] : [...order.slice(index), ...order.slice(0, index).reverse()];
    const previous = focused === load ? new Set([...items.values()].map(item => taskKey(item.row))) : null;
    return { restore, y, neighbors, previous };
  }

  function render(entries, selection, more, { restore, y, neighbors, previous }) {
    items = new Map(entries.map(item => [item.article, item]));
    mark(selection);
    const byKey = new Map(visible().map(item => [taskKey(item.row), item]));
    rove(neighbors.map(item => byKey.get(taskKey(item.row))).find(Boolean));
    syncStop();
    if (previous) {
      const next = more ? load : [...byKey.values()].find(item => !previous.has(taskKey(item.row)))?.title;
      refocus(next ?? fallback());
    } else if (restore) {
      const same = [...panel.querySelectorAll("[data-focus]")].find(node => node.dataset.focus === restore && node.checkVisibility());
      if (same && y !== null) layout.anchor(same.getBoundingClientRect().top - y);
      refocus(same ?? fallback());
    }
  }

  function restoreFocus(key, target) {
    if (!panel.isConnected || !key.startsWith(layout.prefix)) return false;
    refocus(target ?? fallback());
    return true;
  }

  function reset() {
    items.clear();
    stop = null;
  }
  return { beforeRender, render, select, syncStop, restoreFocus, reset, hideHint: hide, hasStop: () => Boolean(stop) };
}
