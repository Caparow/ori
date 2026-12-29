import { el } from "/admin/dom.js";
import { createExport } from "/admin/export.js";

export function emptySelection() {
  return { active: false, picks: new Map() };
}

/** Row selection for batch actions is independent of the task chosen for inspection. */
export function createSelection(ui, root, state, files) {
  const { picks } = state;
  const doc = root.ownerDocument;
  const entries = new WeakMap();
  const owners = new Map();
  const isFile = files !== null;
  const count = el("strong", { class: "bulk-count" });
  const project = el("span", { class: "bulk-project" });
  const hint = el("span", { class: "bulk-hint" });
  const info = el("div", { class: "bulk-info", role: "status", "aria-live": "polite", "aria-atomic": "true" }, count, project, hint);
  let disposed = false;
  let onLeave = null;
  let unsubscribe = null;
  let loading = false;
  let visible = new Map();
  let stale = [];
  let archived = [];
  const action = (name, text, run, style) => el("button", { type: "button", class: style,
    "data-bulk": name, "data-focus": "bulk:" + name, onClick: run }, text);
  const select = el("button", { type: "button", class: "btn bulk-select", "data-focus": "bulk:select",
    onClick: () => start(false) }, "Select");
  const add = action("visible", "Select visible", () => {
    if (add.disabled) return;
    const locked = firstProject();
    for (const [key, row] of visible) {
      if ((!locked || row.project === locked) && !picks.has(key)) picks.set(key, row);
    }
    sync();
  }, "btn small");
  add.title = "Select loaded, expanded matches in visible columns of one project.";
  const drop = action("drop", "Drop hidden/stale", () => remove(stale), "btn small");
  const exclude = action("archived", "Deselect archived", () => remove(archived), "btn small");
  const edit = action("edit", isFile ? "Rename" : "Edit", () => open(false), "btn small");
  const erase = action("delete", "Delete", () => open(true), "btn small danger");
  edit.dataset.write = erase.dataset.write = "";
  const clear = action("clear", "Clear", () => remove([...picks.keys()]), "btn small");
  const done = action("done", "Done", finish, "btn small");
  const bar = el("div", { class: "bulk-bar", role: "group", "aria-label": isFile ? "File selection" : "Task selection" });
  const exporter = isFile ? null : createExport(ui, {
    sync, drop, done,
    request(format) {
      const items = Array.from(picks.values(), row => ({ task: row.id, if_revision: row.revision }));
      return { project: firstProject(), format, items };
    },
  });
  const controls = [info, add, drop, exclude, edit, ...(isFile ? [] : [exporter.trigger, exporter.panel]), erase, clear, done];
  const drawer = isFile && files.drawer;
  const resize = new doc.defaultView.ResizeObserver(() => {
    if (state.active && !disposed) {
      const port = drawer ? root.closest(".dlg-body") : doc.documentElement;
      if (port) port.style.setProperty("--bulk-height", bar.offsetHeight + "px");
    }
  });

  function firstProject() {
    return picks.values().next().value?.project;
  }

  function open(deleting) {
    sync();
    if (disposed || !bar.isConnected || !state.active || (deleting ? erase : edit).disabled) return;
    if (!isFile) exporter.close(false);
    ui.dialogs.openBulk({
      deleting, isFile, retired: isFile && files.retired(), project: firstProject(), rows: [...picks.values()],
      current: () => !disposed && state.active,
      onLeave(listener) {
        onLeave = listener;
        return () => { onLeave = null; };
      },
      completed() {
        if (disposed) return;
        picks.clear();
        sync();
        done.focus({ preventScroll: true });
      },
    });
  }

  function remove(keys) {
    for (const key of keys) picks.delete(key);
    sync();
    done.focus({ preventScroll: true });
  }

  function start(retired) {
    state.active = true;
    mount();
    if (isFile && retired !== files.retired()) files.switchScope(retired);
    sync();
    (bar.querySelector("input:checked") ?? (add.disabled ? done : add)).focus({ preventScroll: true });
  }

  function mount() {
    select.hidden = true;
    bar.parentElement.classList.add("selecting");
    bar.replaceChildren(...(isFile ? [files.switcher] : []), ...controls);
    if (!isFile) {
      unsubscribe = ui.live.onStatus(sync);
      exporter.mount();
    }
    doc.addEventListener("keydown", escape);
    resize.observe(bar);
  }

  function leave() {
    onLeave?.();
    if (unsubscribe) {
      unsubscribe();
      unsubscribe = null;
      exporter.dispose();
    }
    doc.removeEventListener("keydown", escape);
    resize.disconnect();
    const port = drawer ? root.closest(".dlg-body") : doc.documentElement;
    if (port) port.style.removeProperty("--bulk-height");
    bar.parentElement?.classList.remove("selecting");
  }

  function finish() {
    picks.clear();
    owners.clear();
    state.active = false;
    leave();
    bar.replaceChildren();
    for (const label of root.querySelectorAll(".bulk-check")) label.replaceChildren();
    select.hidden = false;
    if (isFile && files.retired()) files.switchScope(false);
    sync();
    select.focus();
  }

  function escape(event) {
    if (!state.active || event.defaultPrevented || event.isComposing || event.key !== "Escape" ||
      doc.querySelector(".flow-hint:popover-open, .tag-popover:popover-open, .swim-tip:popover-open, [data-sheet=open]")) return;
    const layer = doc.querySelector("dialog[open]");
    if (!bar.isConnected || (layer && !layer.contains(bar))) return;
    event.preventDefault();
    if (event.repeat) return;
    if (!isFile && exporter.escape()) {
      event.stopPropagation();
      return;
    }
    if (picks.size) remove([...picks.keys()]);
    else finish();
  }

  function identity(row) {
    return JSON.stringify(isFile ? [row.project, row.task_id, row.name] : [row.project, row.id]);
  }

  function input({ row, key }) {
    const name = isFile ? (row.task_id ?? "Project") + " · " + row.name : ui.projects.name(row.project) + " · " + row.id;
    return el("input", { type: "checkbox", "aria-label": "Select " + name, "data-focus": "pick:" + key,
      onChange: event => {
        if (event.target.checked) picks.set(key, row);
        else picks.delete(key);
        sync();
      } });
  }

  function check(row) {
    if (row.context) return null;
    const item = { row, key: identity(row) };
    const label = el("label", { class: "bulk-check", onClick: event => event.stopPropagation() },
      state.active ? input(item) : null);
    entries.set(label, item);
    return label;
  }

  async function checkOwner(project, task) {
    const request = {};
    owners.set(task, request);
    let result;
    try {
      result = (await ui.api.call("task_show", { project, task })).archived ? "archived" : "editable";
    } catch (error) {
      if (!ui.api.isError(error, null)) throw error;
      result = "unavailable";
    }
    if (disposed || owners.get(task) !== request) return;
    owners.set(task, result);
    sync();
  }

  function sync() {
    if (!state.active || disposed) return;
    if (!bar.firstChild) mount();
    const busy = !isFile && exporter.busy();
    const locked = firstProject();
    const retired = isFile && files.retired();
    const projects = new Set();
    visible = new Map();
    for (const label of root.querySelectorAll(".bulk-check")) {
      const item = entries.get(label);
      const { row, key } = item;
      if (!label.firstChild) label.append(input(item));
      const box = label.firstChild;
      box.checked = picks.has(key);
      box.disabled = busy || loading || Boolean(locked && locked !== row.project);
      label.title = busy ? "Cancel the export to change the selection." :
        box.disabled && !loading ? "Clear the selection to choose another project." : "";
      box.setAttribute("aria-description", label.title);
      if (label.checkVisibility()) {
        projects.add(row.project);
        visible.set(key, row);
      }
    }
    archived = [];
    stale = [];
    let missing = 0;
    let checking = false;
    let unknown = false;
    const selectedOwners = new Set();
    for (const [key, row] of picks) {
      const latest = visible.get(key);
      if (!latest) missing += 1;
      if (!latest || latest.revision !== row.revision || latest.version_count !== row.version_count ||
          !isFile && (!Number.isSafeInteger(row.revision) || row.revision < 1)) stale.push(key);
      if (!isFile && row.archived) archived.push(key);
      if (isFile && !retired && row.task_id !== null) {
        selectedOwners.add(row.task_id);
        if (!owners.has(row.task_id)) checkOwner(row.project, row.task_id);
        const permission = owners.get(row.task_id);
        if (permission === "archived") archived.push(key);
        if (permission === "unavailable") unknown = true;
        if (typeof permission !== "string") checking = true;
      }
    }
    for (const task of owners.keys()) if (!selectedOwners.has(task)) owners.delete(task);
    const ambiguous = !locked && projects.size > 1;
    const notices = [];
    if (ambiguous) notices.push("Pick one task to choose a project.");
    if (locked && [...projects].some(path => path !== locked)) notices.push("Clear to change project.");
    if (missing) notices.push(missing + " hidden.");
    if (stale.length > missing) notices.push((stale.length - missing) + " stale.");
    if (archived.length) notices.push(isFile ? "Files on archived tasks cannot be renamed." : "Archived tasks cannot be edited.");
    if (checking) notices.push("Checking file owners…");
    if (unknown) notices.push("Owner unavailable. Clear and select again to retry.");
    if (retired) notices.push("Retired history only. External files stay untouched.");
    const size = picks.size;
    count.textContent = size + " selected";
    project.textContent = locked ? ui.projects.name(locked) : "";
    project.title = locked ?? "";
    hint.textContent = notices.join(" ");
    add.disabled = busy || loading || ambiguous || ![...visible].some(([key, row]) => (!locked || row.project === locked) && !picks.has(key));
    clear.disabled = busy || !size;
    drop.disabled = exclude.disabled = busy;
    drop.hidden = !stale.length;
    exclude.hidden = !archived.length;
    erase.disabled = busy || loading || !size || stale.length > 0;
    edit.disabled = erase.disabled || retired || checking || unknown || archived.length > 0;
    edit.title = edit.disabled ? hint.textContent : "";
    if (!isFile) {
      const reason = !ui.live.online() ? "Daemon is offline. Reconnect to export." :
        loading ? "Wait for the task list to load." :
        !size ? "Select one or more tasks to export." :
        stale.length ? "Resolve hidden or stale selections before exporting." : "";
      exporter.update(reason, size, archived.length, project.textContent);
    }
  }

  return {
    select, bar, start, check, sync,
    loading(value) {
      loading = value;
      sync();
    },
    refresh() {
      loading = false;
      owners.clear();
      sync();
    },
    dispose() {
      disposed = true;
      if (state.active) leave();
    },
  };
}
