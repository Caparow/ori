import { createRefresh } from "/admin/refresh.js";
import { el, focusableControls, focusControl, ico, LAYER } from "/admin/dom.js";

const STORAGE_KEY = "ori.portal";
const TOAST_LIFETIME = 5000;
const DISCARD_QUESTION = "Discard your unsaved changes?";

export function focusHeading(doc) {
  if (doc.activeElement !== doc.body) return;
  const heading = doc.querySelector("#view h1");
  if (heading === null) return;
  heading.setAttribute("tabindex", "-1");
  heading.focus({ preventScroll: true });
}

/** The redrawn Retry replaces the focused one; focus goes to it, else to the collapsed line or the next banner, else to the view's heading. */
export function refocusReadErrors(doc, key) {
  const view = doc.querySelector("#view");
  if (focusControl(view, key)) return;
  const target = view.querySelector(".readerr-toggle, .readerr button");
  if (target) target.focus({ preventScroll: true });
  else focusHeading(doc);
}

/**
 * The one modal host over a native <dialog>, holding a stack of layers. Each layer is {root, size, opener, origin, onAttach}; only the
 * top layer is interactive. A retained drawer behind a form is inert. showModal opens the first layer; Esc
 * arrives through `cancel`, the backdrop by a target check; closing a layer focuses that layer's opener.
 * onDismiss(handler): handler() -> Promise<boolean>, whether the top layer closed.
 */
export function createModalHost(dialog, toasts) {
  const doc = dialog.ownerDocument;
  const view = doc.defaultView;
  const layout = new view.ResizeObserver(entries => {
    for (const { target, borderBoxSize: [box] } of entries) {
      if (target === dialog) {
        dialog.style.setProperty("--dialog-height", box.blockSize + "px");
      } else {
        // Clearance changes the observed dialog height. Apply it outside the resize delivery.
        view.requestAnimationFrame(() => {
          const style = view.getComputedStyle(toasts);
          dialog.style.setProperty("--notice-width", (box.inlineSize ? box.inlineSize + parseFloat(style.right) : 0) + "px");
          dialog.style.setProperty("--notice-height", (box.blockSize ? box.blockSize + parseFloat(style.bottom) : 0) + "px");
        });
      }
    }
  });
  layout.observe(toasts);
  layout.observe(dialog, { box: "border-box" });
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
    if (layer.root.dataset.dialog === "bulk-delete") dialog.setAttribute("role", "alertdialog");
    else dialog.removeAttribute("role");
    // Keep the live region outside the inert background and attached across layer changes.
    if (toasts.parentNode !== dialog) dialog.append(toasts);
    dialog.querySelector(":scope > [data-layer]")?.remove();
    retainDrawer();
    if (layer.root.matches(".task-dialog")) layer.root.querySelector("h2").id = "modal-title";
    dialog.prepend(layer.root);
    if (!dialog.open) dialog.showModal();
    layer.onAttach?.();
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
    /** Start a layer over the current one; its opener is the control focused now.
     * show(root, {size, onAttach}) calls the optional onAttach each time this root enters the foreground. */
    open() {
      const control = doc.activeElement;
      const layer = { root: null, size: null, opener: control, origin: control.closest(LAYER) };
      state.layers.push(layer);
      return {
        show(root, { size, onAttach }) {
          if (!state.layers.includes(layer)) return;
          if (!root.querySelector("#modal-title")) throw new Error("A modal root needs a heading with id modal-title");
          root.dataset.layer = "";
          layer.root = root;
          layer.size = size;
          layer.onAttach = onAttach;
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
    close(returning) {
      const layer = state.layers.pop();
      if (layer === undefined) throw new Error("No modal layer to close");
      const below = topLayer();
      const original = returning && below?.root && layer.origin === below.root;
      const reopening = original && !dialog.open;
      if (below?.root) {
        attach(below);
      } else {
        retainDrawer();
        dialog.removeAttribute("role");
        dialog.before(toasts);
        dialog.replaceChildren();
        if (below === null && dialog.open) dialog.close();
      }
      // After a native close, showModal itself focuses the parent's autofocus target.
      if (doc.activeElement !== doc.body && doc.activeElement !== dialog &&
        !(reopening && doc.activeElement === below.root.querySelector("[autofocus]"))) return;
      if (layer.opener.isConnected) layer.opener.focus();
      if (!original || doc.activeElement === layer.opener) return;
      const key = layer.opener.dataset.returnFocus ?? layer.opener.dataset.focus;
      if (key && focusControl(below.root, key) && below.root.contains(doc.activeElement)) {
        doc.activeElement.scrollIntoView({ block: "nearest", inline: "nearest" });
      }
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
      return { markDirty, clear: settle, discard: settle, retained: () => roots().includes(form.closest(LAYER)) };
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

export function createRefreshQueue(window, operations) {
  return createRefresh({
    cancel: (timer) => window.clearTimeout(timer),
    schedule: (retry, delay) => window.setTimeout(retry, delay),
  }, operations);
}
