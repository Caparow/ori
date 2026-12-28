import { button, dialogHead, el, focusableControls, operationError, OWNER_AUTHOR, statusOptions, submissionKey } from "/admin/dom.js";
import { parseTagList } from "/admin/tags.js";
import { completeFields } from "/admin/paging.js";

function target(row) {
  const task = row.id ?? row.task_id;
  return { ...task ? { task } : {}, ...row.name ? { name: row.name } : {}, if_revision: row.revision };
}

function identity(row) {
  return row.id ?? (row.task_id ?? "Project") + " · " + row.name;
}

function quantity(n, noun) {
  return n + " " + noun + (n === 1 ? "" : "s");
}

function description(row) {
  return el("span", { class: "bulk-identity" }, identity(row), " · r" + row.revision);
}

function radio(name, value, label, checked) {
  return el("label", { class: "bulk-radio" }, el("input", { type: "radio", name, value, checked }), label);
}

function dialogTitle({ deleting, isFile, retired }) {
  if (!deleting) return isFile ? "Rename files" : "Edit tasks";
  return retired ? "Delete retired history" : isFile ? "Delete files" : "Delete tasks";
}

export function openBulkDialog(ui, host, context) {
  const { deleting, isFile, project } = context;
  let disposed = false;
  let busy = false;
  const close = () => ui.dialogs.close();
  const kind = deleting ? "delete" : isFile ? "rename" : "edit";
  const cancel = el("button", { type: "button", class: "btn", autofocus: true, onClick: close }, "Cancel");
  const submit = el("button", { type: "button", class: deleting ? "btn danger" : "btn you",
    "data-write": true, disabled: true }, deleting ? "Delete" : "Save");
  const problem = el("div", { class: "bulk-problem" });
  const content = el("div", { class: "bulk-content" });
  const body = el("div", { class: "dlg-body" }, problem, content);
  const extra = el("div", { class: "bulk-extra" });
  const root = el("div", { class: "dlg-frame bulk-dialog", "data-dialog": "bulk-" + kind, "data-form": "bulk-" + kind },
    dialogHead(dialogTitle(context), project, close), body, el("div", { class: "dlg-foot" }, extra, cancel, submit));
  const key = submissionKey(root);
  const attached = () => !disposed && root.isConnected && Boolean(root.closest("dialog[open]"));
  const active = () => attached() && context.current();
  root.addEventListener("keydown", event => {
    if (event.key === "Tab") {
      const controls = focusableControls(root).filter(control => !control.closest("[inert]"));
      if (event.target === (event.shiftKey ? controls[0] : controls.at(-1))) {
        event.preventDefault();
        (event.shiftKey ? controls.at(-1) : controls[0]).focus();
      }
    }
    if (event.key === "Enter" && (!event.target.matches("button") || event.ctrlKey || event.metaKey || event.repeat) ||
      (event.ctrlKey || event.metaKey) && event.key.toLowerCase() === "s") event.preventDefault();
  });
  function report(title, error) {
    if (!ui.api.isError(error, null)) throw error;
    problem.replaceChildren(operationError(title, error));
    body.scrollTop = 0;
  }
  function lock(value) {
    busy = value;
    root.setAttribute("aria-busy", String(value));
    content.inert = extra.inert = value;
    if (value) {
      problem.replaceChildren();
      submit.disabled = true;
      cancel.focus();
    }
  }
  async function save(method, fields, refused) {
    if (!active() || busy || submit.disabled || !ui.live.online()) return;
    lock(true);
    let receipt;
    try {
      receipt = await ui.api.call(method, { ...fields, request_key: key.forRequest(method, fields) });
      key.clear();
    } catch (error) {
      if (!ui.api.isError(error, null)) throw error;
      const lost = ui.api.isUnreachable(error);
      if (!lost) key.clear();
      if (attached()) {
        report(lost ? "Reply lost. Refresh and review the saved state before trying again." :
          deleting ? "Nothing was deleted." : "Nothing was saved.", error);
        if (lost) ui.live.refresh();
        if (context.current()) await refused();
        lock(false);
        if (!context.current()) unavailable();
      }
      return;
    }
    // The live update can replace the last list with an empty project before the receipt arrives.
    if (attached()) {
      await close();
      context.completed();
    }
    const n = deleting ? isFile ? receipt.versions : receipt.tasks : receipt.updated;
    const noun = !isFile ? "task" : deleting ? "revision" : "file";
    const verb = deleting ? "Deleted" : isFile ? "Renamed" : "Updated";
    ui.toast(verb + " " + quantity(n, noun) + "." + (receipt.cleanup_pending ? " Disk space release is still pending." : ""));
    await ui.live.refresh();
  }

  host.show(root, { size: "bulk" });
  const controls = { active, content, extra, submit, problem, save, report };
  const invalidate = deleting ? deletion(ui, context, controls) : null;
  if (!deleting) editor(ui, context, controls);
  function unavailable() {
    if (!attached() || busy) return;
    if (invalidate) invalidate();
    submit.disabled = true;
    extra.replaceChildren();
    content.inert = false;
    for (const field of content.querySelectorAll("input,select,button")) {
      if (field.type === "text") field.readOnly = true;
      else field.disabled = true;
    }
    problem.append(el("div", { class: "refusal", role: "alert" },
      "This selection is no longer available. Close this dialog and select again."));
    body.scrollTop = 0;
    cancel.focus();
  }
  const unsubscribe = context.onLeave(unavailable);
  return { update: () => true, dispose() { disposed = true; unsubscribe(); } };
}

function deletion(ui, { project, rows, isFile, retired }, { active, content, extra, submit, problem, save, report }) {
  const method = isFile ? "artifact_delete" : "task_delete";
  const items = rows.map(target);
  const choice = isFile && !retired && rows.some(row => row.version_count > 1);
  const result = el("div", { class: "bulk-preview", role: "status" });
  const retry = button("Refresh preview", preview, "btn small");
  const modes = el("div", { class: "bulk-options", role: "radiogroup", "aria-label": "File deletion",
    onChange: preview }, radio("keepCurrent", "true", "Keep current, delete older", true),
    radio("keepCurrent", "false", "Delete file and history", false));
  const policy = el("p", {});
  content.append(el("ul", { class: "bulk-items" }, rows.map(row => el("li", {}, description(row)))),
    choice ? modes : el("strong", {}, retired ? "Delete retired history" : isFile ? "Delete file and history" : "Include all descendants"),
    result, policy, el("p", {}, "Deletion is permanent. External files and URLs stay untouched."));
  extra.append(retry);
  let revision = 0;
  let approved = null;

  function invalidate() {
    approved = null;
    submit.disabled = true;
    submit.textContent = "Delete";
    result.replaceChildren();
    retry.hidden = false;
  }

  async function preview() {
    if (!active()) return;
    const request = ++revision;
    invalidate();
    problem.replaceChildren();
    retry.hidden = true;
    result.textContent = "Checking selection…";
    const keep = choice && modes.querySelector(":checked").value === "true";
    const args = { project, items, author: OWNER_AUTHOR, ...isFile ? { keep_current: keep } : { recursive: true } };
    policy.textContent = keep ? "Current and pinned revisions stay. Only older, unpinned revisions will be deleted." :
      "Pins in surviving records prevent deletion.";
    try {
      const data = await ui.api.call(method, { ...args, dry_run: true });
      if (!active() || request !== revision) return;
      const n = isFile ? data.versions : data.tasks;
      const tasks = isFile ? "" : quantity(data.tasks, "task") + " (" + quantity(data.tasks - rows.length, "additional descendant") + ") · ";
      result.textContent = tasks + quantity(data.artifacts, "file name") + " · " + quantity(data.versions, "revision");
      if (!n) {
        result.append(" · Nothing eligible to delete.");
        return;
      }
      if (!data.dry_run || data.project !== project || !data.snapshot) throw new Error("Invalid deletion preview");
      approved = { ...args, dry_run: false, snapshot: data.snapshot };
      submit.textContent = "Delete " + quantity(n, isFile ? "revision" : "task");
      submit.disabled = false;
    } catch (error) {
      if (!active() || request !== revision) return;
      invalidate();
      report("Ori could not preview deletion.", error);
    }
  }
  submit.addEventListener("click", () => {
    if (approved) save(method, approved, invalidate);
  });
  preview();
  return invalidate;
}

function taskFields(ui) {
  const select = (name, options) => el("select", { class: "ctrl-select", name },
    [["", "Unchanged"], ...options].map(([value, text]) => el("option", { value }, text)));
  const input = name => el("input", { name, class: "ctrl-input", type: "text" });
  const assignee = select("assignee", [["set", "Set"], ["clear", "Clear"]]);
  const value = input("value");
  const add = input("addTags");
  const remove = input("removeTags");
  const status = select("status", statusOptions(ui.vocabulary));
  const disposition = el("div", { class: "bulk-options", role: "radiogroup", "aria-label": "Close disposition" },
    radio("disposition", "completed", "Completed", false), radio("disposition", "rejected", "Rejected", false));
  const reason = input("reason");
  const field = (text, control) => el("label", { class: "bulk-field" }, text, control);
  const fields = el("div", { class: "bulk-fields" },
    field("Assignee", assignee), field("Name", value), field("Add tags", add), field("Remove tags", remove),
    field("Status", status), disposition, field("Reason (optional)", reason));
  status.addEventListener("input", () => {
    reason.value = "";
    for (const option of disposition.querySelectorAll("input")) option.checked = false;
  });
  function patch() {
    const changes = {};
    const closed = status.value === "closed";
    value.parentElement.hidden = assignee.value !== "set";
    disposition.hidden = !closed;
    reason.parentElement.hidden = !status.value;
    if (assignee.value === "set") {
      if (!value.value.trim()) return null;
      changes.assignee = value.value.trim();
    } else if (assignee.value === "clear") changes.assignee = null;
    const added = parseTagList(add.value, true);
    const removed = parseTagList(remove.value);
    if (added.some(tag => removed.includes(tag))) throw new RangeError("A tag cannot be both added and removed.");
    if (added.length) changes.add_tags = added;
    if (removed.length) changes.remove_tags = removed;
    if (status.value) {
      changes.status = status.value;
      if (reason.value.trim()) changes.reason = reason.value.trim();
      if (closed) {
        const option = disposition.querySelector(":checked");
        if (!option) return null;
        changes.disposition = option.value;
      }
    }
    return Object.keys(changes).length ? changes : null;
  }
  return { fields, patch };
}

async function readLatest(ui, project, entries, isFile) {
  const owners = new Map();
  const owner = task => {
    if (!owners.has(task)) owners.set(task, ui.api.call("task_show", { project, task }));
    return owners.get(task);
  };
  return Promise.all(entries.map(async ({ row }) => {
    try {
      if (!isFile) {
        const latest = await owner(row.id);
        await completeFields(ui.api, { project, task: row.id }, latest, ["/title", "/assignee"]);
        return latest;
      }
      const task = row.task_id;
      const file = await ui.api.call("artifact_show", { project, name: row.name, ...task ? { task } : {} });
      const archived = task !== null && (await owner(task)).archived;
      return { ...file, archived };
    } catch (error) {
      if (!ui.api.isNotFound(error)) throw error;
      return null;
    }
  }));
}

function savedValues(ui, row, isFile) {
  if (!row) return "Missing. Deselect to continue.";
  const saved = isFile ? row.sha256 ?? row.location :
    [row.title, ui.vocabulary.status[row.status], row.disposition, row.assignee || "Unassigned",
      row.tags.length ? row.tags.map(tag => "#" + tag).join(" ") : "No tags", row.reason].filter(Boolean).join(" · ");
  return "Saved r" + row.revision + " · " + saved + (row.archived ? " · Archived. Deselect to continue." : "");
}

function editor(ui, { project, rows, isFile }, { active, content, extra, submit, save, report }) {
  const method = isFile ? "artifact_update" : "task_update_bulk";
  const task = isFile ? null : taskFields(ui);
  const hint = el("p", { class: "bulk-validation", role: "status" });
  const refresh = button("Refresh", () => review(true), "btn small");
  refresh.title = "Read the same records again and use their latest revisions for the next save.";
  extra.append(refresh);
  const entries = rows.map(row => {
    const latest = el("div", { class: "bulk-latest" });
    const input = isFile ? el("input", { name: "newName", class: "ctrl-input", type: "text", value: row.name,
      "aria-label": "New name for " + identity(row) }) : null;
    const drop = button("Deselect", () => {
      entries.splice(entries.indexOf(entry), 1);
      line.remove();
      validate();
      refresh.focus();
    }, "btn small");
    const line = el("li", {}, el("div", { class: "bulk-record" }, description(row), drop), latest, input);
    const entry = { row, latest, line, drop, input, eligible: true };
    return entry;
  });
  content.append(isFile ? el("p", {}, "Each file keeps its owner. The old name and its history stay in Retired.") :
    el("p", {}, "Only fields you change apply to all selected tasks."),
  el("ul", { class: "bulk-items" }, entries.map(entry => entry.line)));
  if (task) content.append(task.fields);
  content.append(hint);

  let ready = true;
  let reading = false;
  function proposal() {
    if (!isFile) return task.patch();
    const items = entries.map(({ row, input }) => ({ ...target(row), new_name: input.value.trim() }));
    if (items.some(item => !item.new_name || item.new_name === item.name)) return null;
    return { items };
  }
  function validate() {
    for (const entry of entries) entry.drop.disabled = entries.length === 1;
    hint.textContent = "";
    let patch;
    try {
      patch = proposal();
    } catch (error) {
      if (!(error instanceof RangeError)) throw error;
      hint.textContent = error.message;
    }
    submit.disabled = !active() || !ready || !patch || entries.some(entry => !entry.eligible);
    return patch;
  }
  async function review(adopt) {
    if (!active() || reading) return;
    ready = false;
    reading = true;
    submit.disabled = refresh.disabled = true;
    content.inert = true;
    try {
      const current = await readLatest(ui, project, entries, isFile);
      if (!active()) return;
      for (const [index, entry] of entries.entries()) {
        const latest = current[index];
        entry.eligible = latest !== null && !latest.archived;
        const changed = !entry.eligible || latest.revision !== entry.row.revision;
        entry.latest.textContent = savedValues(ui, latest, isFile);
        entry.latest.classList.toggle("changed", changed);
        if (adopt && entry.eligible) entry.row = latest;
      }
      ready = adopt;
    } catch (error) {
      if (active()) report("Ori could not refresh the selected records.", error);
    } finally {
      reading = false;
      if (active()) {
        refresh.disabled = content.inert = false;
        validate();
        refresh.focus();
      }
    }
  }
  content.addEventListener("input", validate);
  submit.addEventListener("click", () => {
    const patch = validate();
    if (!submit.disabled) save(method, { project, author: OWNER_AUTHOR, items: entries.map(entry => target(entry.row)), ...patch },
      () => review(false));
  });
  validate();
}
