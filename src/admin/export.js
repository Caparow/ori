import { el, fileSize, operationError } from "/admin/dom.js";

const SHOW_PROGRESS_MS = 250;
const REVOKE_DELAY_MS = 60000;
const PANEL_GAP = 6;
const VIEWPORT_EDGE = 8;
const REFRESH_STATUSES = Object.freeze([404, 409]);

/** A mounted Tasks selection owns one disclosure and at most one download in progress. */
export function createExport(ui, { sync, request, drop, done }) {
  const doc = done.ownerDocument;
  const win = doc.defaultView;
  const phone = win.matchMedia("(max-width: 520px)");
  const downloads = new Map();
  let current = null;

  const trigger = el("button", { type: "button", class: "btn small bulk-export", "data-bulk": "export",
    "data-focus": "bulk:export", "aria-expanded": "false", "aria-controls": "bulk-export-panel",
    onClick: () => open() ? close(true) : show(),
    onKeydown(event) {
      if (event.key !== "ArrowDown") return;
      event.preventDefault();
      show();
    } }, "Export");
  const summary = el("span", { class: "bulk-export-summary" });
  const dismiss = el("button", { type: "button", class: "close-x", "data-export-close": true,
    "aria-label": "Close export options", onClick: () => close(true) }, "✕");
  const alertBox = el("div", { class: "bulk-export-error" });
  const options = [
    option("Summary", ".md", "Single Markdown handoff"),
    option("Handoff", ".zip", "Complete ZIP with linked files"),
    option("Snapshot", ".zip", "Ori import archive (unzip before ori project import)"),
  ];
  const progress = el("span", { role: "status", "aria-live": "polite" });
  const cancel = el("button", { type: "button", class: "btn small", "data-export-cancel": true,
    onClick: cancelExport, hidden: true }, "Cancel");
  const status = el("div", { class: "bulk-export-status", hidden: true }, progress, cancel);
  const panel = el("div", { class: "bulk-export-panel", id: "bulk-export-panel", popover: "manual",
    role: "region", "aria-label": "Export selected tasks", tabindex: "-1", onKeydown: navigate },
    el("div", { class: "bulk-export-head" }, summary, dismiss),
    el("div", { class: "bulk-export-scope muted" }, "Includes full subtrees and decisions, even if collapsed, filtered, or unloaded."),
    alertBox,
    el("div", { class: "bulk-export-options" }, options), status);
  const resize = new win.ResizeObserver(position);

  function option(name, extension, description) {
    const format = name.toLowerCase();
    return el("button", { type: "button", class: "bulk-export-opt", "data-export-format": format,
      onClick: event => start(event.currentTarget, name, format) },
      el("span", { class: "bulk-export-opt-head" }, el("strong", {}, name), el("span", { class: "id" }, extension)),
      el("span", { class: "muted" }, description));
  }

  function open() {
    return panel.matches(":popover-open");
  }

  function position() {
    if (!open()) return;
    if (phone.matches) {
      const bar = trigger.parentElement.getBoundingClientRect();
      panel.style.setProperty("--export-bottom", win.innerHeight - bar.top + "px");
      return;
    }
    const rect = trigger.getBoundingClientRect();
    const left = Math.min(rect.right - panel.offsetWidth, doc.documentElement.clientWidth - panel.offsetWidth - VIEWPORT_EDGE);
    const below = rect.bottom + PANEL_GAP;
    const limit = win.innerHeight - panel.offsetHeight - VIEWPORT_EDGE;
    const above = rect.top - PANEL_GAP - panel.offsetHeight;
    const y = below > limit && above >= VIEWPORT_EDGE ? above : Math.min(below, limit);
    panel.style.setProperty("--export-left", Math.max(VIEWPORT_EDGE, left) + "px");
    panel.style.setProperty("--export-top", Math.max(VIEWPORT_EDGE, y) + "px");
  }

  function hasNotice() {
    return alertBox.firstChild !== null || !status.hidden;
  }

  function outside(event) {
    if (event.type === "focusin" && hasNotice()) return;
    if (!trigger.contains(event.target) && !panel.contains(event.target)) close(false);
  }

  function show() {
    sync();
    if (trigger.disabled || !trigger.isConnected) return;
    panel.showPopover({ source: trigger });
    trigger.setAttribute("aria-expanded", "true");
    resize.observe(panel);
    resize.observe(trigger.parentElement);
    resize.observe(trigger.parentElement.parentElement);
    win.addEventListener("resize", position);
    doc.addEventListener("scroll", position, true);
    doc.addEventListener("pointerdown", outside, true);
    doc.addEventListener("focusin", outside);
    position();
    options[0].focus();
  }

  function close(restore) {
    if (current || !open()) return;
    doc.removeEventListener("focusin", outside);
    doc.removeEventListener("pointerdown", outside, true);
    doc.removeEventListener("scroll", position, true);
    win.removeEventListener("resize", position);
    resize.disconnect();
    panel.hidePopover();
    trigger.setAttribute("aria-expanded", "false");
    alertBox.replaceChildren();
    status.hidden = true;
    if (restore) restoreFocus();
  }

  function restoreFocus() {
    const fallback = drop.hidden ? done : drop;
    (trigger.disabled ? fallback : trigger).focus();
  }

  function focusClose() {
    panel.scrollTop = 0;
    dismiss.focus({ preventScroll: true });
  }

  function navigate(event) {
    if (current || event.altKey || event.ctrlKey || event.metaKey) return;
    if (event.key === "Tab" && event.shiftKey && event.target === dismiss && !trigger.disabled && !hasNotice()) {
      event.preventDefault();
      close(true);
      return;
    }
    const index = options.indexOf(event.target);
    if (index < 0) return;
    const next = { ArrowDown: (index + 1) % options.length, ArrowUp: (index + options.length - 1) % options.length,
      Home: 0, End: options.length - 1 };
    if (!Object.hasOwn(next, event.key)) return;
    event.preventDefault();
    options[next[event.key]].focus();
  }

  function update(reason, count, archived, project) {
    const busy = current !== null;
    const focused = panel.contains(doc.activeElement);
    const disablingFocusedOption = reason && options.includes(doc.activeElement);
    trigger.disabled = Boolean(reason || busy);
    trigger.setAttribute("aria-description", reason);
    trigger.title = reason;
    dismiss.disabled = busy;
    for (const button of options) button.disabled = trigger.disabled;
    if (busy) return position();
    summary.textContent = "Export " + count + " selected" + (archived ? " (" + archived + " archived)" : "") +
      (project ? " · " + project : "");
    if (!open()) return;
    if (!count || reason && !hasNotice()) {
      close(focused);
      return;
    }
    if (disablingFocusedOption) focusClose();
    position();
  }

  function download(blob, filename) {
    const url = win.URL.createObjectURL(blob);
    // A browser may begin consuming the URL after click() returns.
    downloads.set(url, win.setTimeout(() => {
      downloads.delete(url);
      win.URL.revokeObjectURL(url);
    }, REVOKE_DELAY_MS));
    el("a", { href: url, download: filename }).click();
  }

  function release() {
    win.clearTimeout(current.timer);
    current.button.removeAttribute("aria-busy");
    current = null;
    cancel.hidden = status.hidden = true;
  }

  function cancelExport() {
    const { controller, button } = current;
    release();
    controller.abort();
    status.hidden = false;
    progress.textContent = "Export cancelled.";
    sync();
    if (button.disabled) focusClose();
    else button.focus();
  }

  async function start(button, name, format) {
    sync();
    if (!open() || button.disabled || current) return;
    const data = request(format);
    const job = { button, controller: new win.AbortController(), filename: null, timer: 0 };
    current = job;
    alertBox.replaceChildren();
    status.hidden = true;
    progress.textContent = "Preparing " + name + "…";
    button.setAttribute("aria-busy", "true");
    panel.focus({ preventScroll: true });
    sync();
    job.timer = win.setTimeout(() => {
      if (current !== job) return;
      status.hidden = cancel.hidden = false;
      cancel.focus();
    }, SHOW_PROGRESS_MS);
    let blob;
    try {
      blob = await ui.api.exportTasks(data, job.controller.signal, (length, filename) => {
        if (current !== job) return;
        job.filename = filename;
        progress.textContent = "Downloading " + name + " (" + fileSize(length, ui.clock.locale).display + ")…";
      });
    } catch (error) {
      if (current !== job) return;
      if (error.name === "AbortError") return cancelExport();
      if (!ui.api.isError(error, null)) throw error;
      release();
      alertBox.replaceChildren(operationError("Ori could not export " + name + ".", error));
      const offline = ui.api.isUnreachable(error);
      if (offline) ui.live.offline();
      sync();
      focusClose();
      if (offline || REFRESH_STATUSES.includes(error.status)) await ui.live.refresh();
      return;
    }
    if (current !== job) return;
    download(blob, job.filename);
    release();
    close(false);
    sync();
    restoreFocus();
    ui.toast("Exported " + name + " for " + data.items.length + " selected (full subtrees included)." +
      (format === "snapshot" ? " Unzip before running ori project import." : ""));
  }

  function reset() {
    if (current) {
      const { controller } = current;
      release();
      controller.abort();
      sync();
    }
    close(false);
    for (const [url, timer] of downloads) {
      win.clearTimeout(timer);
      win.URL.revokeObjectURL(url);
    }
    downloads.clear();
  }

  return {
    trigger, panel, update, close, busy: () => current !== null,
    escape() {
      if (!open()) return false;
      if (current) cancelExport();
      else close(true);
      return true;
    },
    mount() {
      win.addEventListener("pagehide", reset);
    },
    dispose() {
      win.removeEventListener("pagehide", reset);
      reset();
    },
  };
}
