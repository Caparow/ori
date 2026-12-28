// Forms opened in the modal host.
import { parseTagList, formatTagPill } from "/admin/tags.js";
import { bindShortcut, blockShortcuts, listKeys, ACTIVE_STATES, actor, arrangeChildren, bindSubmitShortcut, button, copyText, plural, dialogHead, el, operationError, OWNER_AUTHOR, revealFocus, statusChip, submissionKey } from "/admin/dom.js";
import { completeFields, readPages } from "/admin/paging.js";

/** Every form kind of plan 2.1 "Dialogs and flows"; the router accepts form= only from this list. */
export const FORM_KINDS = Object.freeze(["register", "new-task", "subtask", "edit", "move", "archive", "link",
  "unlink", "restore"]);
const KEY_LENGTH = 6;

function lockFields(form, submit) {
  form.setAttribute("aria-busy", "true");
  submit.setAttribute("aria-disabled", "true");
  const fields = [...form.querySelectorAll("input:not([type=radio]), textarea")].filter(field => !field.readOnly);
  const choices = [...form.querySelectorAll("input[type=radio], select, button[type=button]:enabled")];
  for (const field of fields) field.readOnly = true;
  // Keep selected values in FormData while the request is pending.
  for (const control of choices) control.inert = true;
  return () => {
    for (const control of choices) control.inert = false;
    for (const field of fields) field.readOnly = false;
    form.removeAttribute("aria-busy");
    submit.removeAttribute("aria-disabled");
  };
}

function frame(ui, kind, title, body, submit) {
  const close = () => ui.dialogs.close();
  const form = el("form", { "data-form": kind, class: "dlg-frame", novalidate: true },
    dialogHead(title, null, close),
    el("div", { class: "dlg-body", onFocusIn: revealFocus }, body),
    el("div", { class: "dlg-foot" },
      button("Cancel", close, "btn"),
      submit));
  bindSubmitShortcut(form);
  return form;
}

/**
 * context: {project, task, path}; register reads path. After a successful submit: resolve with the result, close the
 * layer, toast, refresh the overview so the new project is registered, then open its page.
 */
function register(ui, host, context) {
  const errors = el("div", { class: "form-errors" });
  const path = el("input", { name: "project", placeholder: "/path/to/project", autocomplete: "off",
    value: context.path, autofocus: true });
  const key = el("input", { name: "key", placeholder: "NEW", maxlength: String(KEY_LENGTH), autocomplete: "off",
    "aria-describedby": "register-key-hint" });
  key.addEventListener("input", () => {
    const caret = key.selectionStart;
    key.value = key.value.toUpperCase();
    key.setSelectionRange(caret, caret);
  });
  const submit = el("button", { type: "submit", class: "btn you", "data-write": true }, "Register");
  const form = frame(ui, "register", "Register project", [
    errors,
    el("div", { class: "form-grid" },
      el("label", { class: "field wide" }, el("span", {}, "Directory"), path),
      el("label", { class: "field" }, el("span", {}, "Key (optional)"), key,
        el("small", { id: "register-key-hint" }, "Prefix for task IDs, like NEW-T-1. Keys may repeat across projects.")),
      el("p", { class: "wide form-note" }, "Ori creates ", el("span", { class: "id" }, ".ori/ledger.db"),
        " in that directory and adds .ori/ to .gitignore. Existing files are not imported.")),
  ], submit);
  const draft = ui.drafts.track(form);
  host.show(form, { size: "narrow" });
  return new Promise((resolve) => {
    form.addEventListener("submit", async (event) => {
      event.preventDefault();
      if (submit.disabled || form.getAttribute("aria-busy") === "true") return;
      const unlock = lockFields(form, submit);
      const args = { project: path.value.trim() };
      if (key.value.trim()) args.key = key.value.trim();
      let result;
      try {
        result = await ui.api.call("project_add", args);
      } catch (error) {
        if (!ui.api.isError(error, null)) throw error;
        errors.replaceChildren(operationError("Ori did not register this directory.", error));
        return;
      } finally {
        unlock();
      }
      draft.clear();
      resolve(result);
      await ui.dialogs.close();
      ui.toast("Registered " + result.project + ".");
      if (!await ui.live.refresh() || !ui.projects.all().includes(result.project)) return;
      ui.router.go(ui.router.projectPage(result.project), { replace: false });
    });
  });
}

const TASK_SHOW = "task_show";
const TASK_LIST = "task_list";
const TASK_UPDATE = "task_update";
const BRANCH_LIMIT = 256;
const CONFLICT = "conflict";
const TASK_TYPES = Object.freeze(["task", "milestone", "pull_request", "sub_task", "defect", "backlog_item", "decision"]);
const FINDING_TYPES = Object.freeze(["defect", "backlog_item"]);
const NULLABLE_FIELDS = Object.freeze(["next", "assignee", "position", "pr_url"]);
const RELATION_KEYS = Object.freeze(["block", "duplicate", "relate"]);

function field(label, input, wide) {
  return el("label", { class: wide ? "field wide" : "field" }, el("span", {}, label), input);
}

function select(name, options) {
  return el("select", { name, class: "ctrl-select" }, options.map(([value, label]) => el("option", { value }, label)));
}

function scopeOf(context) {
  return context.task === null ? { project: context.project } : { project: context.project, task: context.task };
}

function branch(ui, scope) {
  return readPages(ui.api, TASK_LIST, { ...scope, view: "all", limit: BRANCH_LIMIT });
}

function descendants(count) {
  return count ? " and its " + count + plural(count, " descendant", " descendants") : "";
}

function formData(form) {
  return new form.ownerDocument.defaultView.FormData(form);
}

async function readEditable(ui, scope) {
  const task = await ui.api.call(TASK_SHOW, scope);
  await completeFields(ui.api, scope, task, ["/title", "/desc", "/options", "/next", "/assignee", "/acceptance", "/evidence",
    "/position", "/working_revision", "/pr_url"]);
  return task;
}

function tagEditor(ui, project, selector = null) {
  const list = el("datalist", { id: "project-tags" });
  const input = el("input", { "aria-label": "Tags", list: list.id, autocomplete: "off", placeholder: "Add a tag" });
  const chips = el("div", { class: "tag-input" }, input);
  const control = el("div", { class: "field wide" }, el("span", {}, "Tags"), chips, list);
  let committed = [];
  const values = () => parseTagList([...committed, input.value].join(","), true);
  const validate = () => {
    try {
      values();
      input.setCustomValidity("");
    } catch (error) {
      if (!(error instanceof RangeError)) throw error;
      input.setCustomValidity(error.message);
    }
  };
  function populate(tags) {
    committed = tags;
    input.value = "";
    input.setCustomValidity("");
    chips.replaceChildren(...tags.map(tag => formatTagPill(tag, {
      "aria-label": "Remove #" + tag, onClick: () => remove(tag),
    }, " ×")), input);
  }
  function remove(tag) {
    const pending = input.value;
    populate(committed.filter(value => value !== tag));
    input.value = pending;
    input.dispatchEvent(new input.ownerDocument.defaultView.Event("input", { bubbles: true }));
    input.focus();
  }
  function commit() {
    validate();
    if (!input.reportValidity()) return;
    populate(values());
    input.focus();
  }
  input.addEventListener("input", event => {
    validate();
    if (!event.isComposing && /[,\s]/.test(input.value)) commit();
  });
  input.addEventListener("keydown", event => {
    if (event.isComposing || event.metaKey || event.ctrlKey || input.readOnly) return;
    if (["Enter", ",", " "].includes(event.key)) {
      event.preventDefault();
      commit();
    } else if (event.key === "Backspace" && !input.value && committed.length) {
      event.preventDefault();
      remove(committed.at(-1));
    }
  });
  async function suggest() {
    const path = selector?.value ?? project;
    list.replaceChildren();
    if (!path) return;
    try {
      const { items } = await ui.api.call("task_tags", { project: path, view: "all" });
      if (path === (selector?.value ?? project)) list.replaceChildren(...items.map(({ tag }) => el("option", { value: tag })));
    } catch (error) {
      if (!ui.api.isError(error, null)) throw error;
      ui.toast("Ori could not load tag suggestions. You can still enter tags.");
    }
  }
  selector?.addEventListener("change", suggest);
  suggest();
  return { el: control, values, populate };
}

function createTask(ui, scope, task) {
  const type = select("type", TASK_TYPES.map((key) => [key, ui.vocabulary.kinds[key]]));
  if (task !== null) type.value = "sub_task";
  const status = select("status", ACTIVE_STATES.map((key) => [key, ui.vocabulary.status[key]]));
  const project = task === null ? select("project", ui.projects.paths().map((path) => [path, ui.projects.name(path)])) : null;
  if (project && scope.project) project.value = scope.project;
  const tags = tagEditor(ui, scope.project, project);
  const options = optionEditor();
  options.el.hidden = true;
  const title = field("Title", el("input", { name: "title", placeholder: "What needs to happen", required: true, autofocus: true }), true);
  type.addEventListener("change", () => {
    const decision = type.value === "decision";
    status.disabled = decision;
    title.firstElementChild.textContent = decision ? "Question" : "Title";
    options.el.hidden = !decision;
    for (const input of options.el.querySelectorAll("textarea")) input.disabled = !decision;
  });
  return {
    title: task === null ? "New task" : "Add a subtask to " + task.id,
    submit: task === null ? "Create task" : "Add subtask",
    refusal: task === null ? "Ori did not create the task." : "Ori did not add a subtask to " + task.id + ".",
    body: el("div", { class: "form-grid" },
      project ? field("Project", project, true) : el("p", { class: "wide muted" }, "Under " + task.title),
      title,
      field("Type", type, false), field("Status", status, false), options.el,
      field("Description", el("textarea", { name: "desc", rows: 3 }), true), tags.el,
      el("p", { class: "wide form-note" },
        "Recorded as created by you. Agents add their name and session when they create tasks over MCP.")),
    save(data, write) {
      const desc = data.get("desc");
      const labels = tags.values();
      return write("task_add", { project: project === null ? scope.project : data.get("project"), title: data.get("title").trim(), type: data.get("type"),
        ...(labels.length ? { tags: labels } : {}),
        ...status.disabled ? { options: options.values() } : { status: data.get("status") }, ...(desc ? { desc } : {}), ...(task === null ? {} : { parent: task.id }) });
    },
  };
}

function optionEditor() {
  const list = el("ol", { class: "option-list" });
  const changed = () => list.dispatchEvent(new list.ownerDocument.defaultView.Event("input", { bubbles: true }));
  function append(value) {
    const input = el("textarea", { rows: 1, "aria-label": "Option", required: true }, value);
    const row = el("li", { class: "option-row" }, input, button("Remove", () => {
      row.remove();
      changed();
      add.focus();
    }, "btn small"));
    list.append(row);
    return input;
  }
  const add = button("Add option", () => {
    append("").focus();
    changed();
  }, "btn small");
  return {
    el: el("div", { class: "field wide" }, el("span", {}, "Options"), list, add),
    populate(options) {
      list.replaceChildren();
      options.forEach(append);
    },
    values() {
      return [...list.querySelectorAll("textarea")].map((input) =>
        input.value === input.defaultValue.replace(/\r\n?/g, "\n") ? input.defaultValue : input.value);
    },
  };
}

function edit(ui, scope, task) {
  const conflict = el("div", {});
  const input = (name, placeholder) => el("input", { name, placeholder });
  const title = input("title", null);
  title.required = true;
  title.autofocus = true;
  const type = el("div", { class: "field" }, el("span", {}, "Type"), el("output", { class: "form-read-only" },
    ui.vocabulary.kinds[task.type]), el("small", {}, "Set when the task was created"));
  const finding = FINDING_TYPES.includes(task.type);
  const options = task.type === "decision" ? optionEditor() : null;
  const tags = tagEditor(ui, scope.project);
  const body = el("div", { class: "form-grid" },
    field(options ? "Question" : "Title", title, true),
    field(options ? "Context" : "Description", el("textarea", { name: "desc", rows: 4 }), true),
    options ? [options.el, tags.el] : [
      field("Next step", input("next", "What should happen next"), true), field("Assignee", input("assignee", null), false), type,
      tags.el,
      field("Acceptance", input("acceptance", "How we know it is done"), true),
      finding ? [
        field("Severity", select("severity", [["", "Unspecified"],
          ...ui.vocabulary.findingSeverities.map((key) => [key, key[0].toUpperCase() + key.slice(1)])]), false),
        field("Blocks its parent", select("blocking", [["true", "Yes"], ["false", "No"]]), false),
        field("Evidence", input("evidence", null), true),
      ] : null,
      el("details", { class: "wide form-more" }, el("summary", {}, "More fields"),
        el("div", { class: "form-grid" }, field("Position in plan", input("position", null), false),
          field("Working revision", input("working_revision", "git commit"), false),
          field("Pull request URL", input("pr_url", null), true)))]);
  const revision = el("span", { class: "id" });
  let baseline = task;
  let pending = null;
  let useMine = false;
  let retry = null;
  let loaded = new Map();
  function populate(source) {
    baseline = source;
    revision.textContent = "r" + baseline.revision;
    if (options) options.populate(source.options);
    tags.populate(source.tags);
    retry = null;
    loaded = new Map();
    for (const control of body.querySelectorAll("[name]")) {
      control.value = control.name === "blocking" ? String(Boolean(source.blocking)) : source[control.name] ?? "";
      loaded.set(control.name, control.value);
    }
  }
  populate(task);
  return {
    title: ["Edit " + task.id + " ", revision], body: [conflict, body], submit: "Save changes",
    refusal: "Ori did not save changes to " + task.id + ".",
    async save(data, write, form, draft) {
      const patch = {};
      const labels = tags.values();
      if (labels.join() !== baseline.tags.join()) patch.tags = labels;
      for (const [key, value] of data) {
        if (value === loaded.get(key) || (key === "severity" && value === "")) continue;
        if (key === "evidence" && !value.trim()) continue;
        patch[key] = key === "blocking" ? value === "true" : NULLABLE_FIELDS.includes(key) ? value || null : value;
      }
      if (options) {
        const values = options.values();
        if (JSON.stringify(values) !== JSON.stringify(baseline.options)) patch.options = values;
      }
      if (!Object.keys(patch).length) {
        if (useMine) conflict.replaceChildren();
        useMine = false;
        return { cancelled: true };
      }
      const overwrite = useMine;
      const content = JSON.stringify(patch);
      let revision = overwrite ? pending.revision :
        retry !== null && retry.content === content ? retry.revision : baseline.revision;
      useMine = false;
      for (;;) {
        try {
          retry = { content, revision };
          const result = await write(TASK_UPDATE, { ...scope, ...patch, if_revision: revision });
          return { result, toast: overwrite ? "Saved over the newer version. Both versions are in history." : "Changes saved." };
        } catch (error) {
          if (!ui.api.isError(error, CONFLICT) || !Number.isInteger(error.detail?.current_revision)) throw error;
          const latest = await readEditable(ui, scope);
          const display = (value) => Array.isArray(value) ? JSON.stringify(value) : value;
          const comparison = (key, value) => key === "tags" ? value.join(", ") || "—" : String(display(value) ?? "—");
          const overlaps = Object.keys(patch).filter((key) => {
            const saved = display(latest[key] ?? "");
            return saved !== display(baseline[key] ?? "") && saved !== display(patch[key] ?? "") &&
              (!overwrite || saved !== display(pending[key] ?? ""));
          });
          if (!overlaps.length) {
            revision = latest.revision;
            continue;
          }
          const { events } = await ui.api.call("task_history", { ...scope, limit: 1 });
          pending = latest;
          conflict.replaceChildren(el("div", { class: "form-conflict", role: "alert" },
            el("b", {}, actor(events[0]?.author), " changed this task while you were editing."),
            el("table", { class: "form-comparison" }, el("thead", {}, el("tr", {}, ["Field", "Yours", "Now saved"].map((name) => el("th", { scope: "col" }, name)))),
              el("tbody", {}, overlaps.map((key) => el("tr", {},
                el("td", {}, key === "tags" ? "Tags" : key === "options" ? "Options" : body.querySelector('[name="' + key + '"]').labels[0].firstElementChild.textContent),
                el("td", {}, comparison(key, patch[key])), el("td", {}, comparison(key, latest[key])))))),
            el("div", { class: "form-buttons" },
              button("Use saved (Ctrl+R)", () => {
                if (form.getAttribute("aria-busy") === "true") return;
                populate(pending);
                pending = null;
                draft.discard();
                conflict.replaceChildren();
                title.focus();
                ui.toast("Loaded the saved version. Your draft was discarded.");
              }, "btn small"),
              el("button", { type: "button", class: "btn small you", "data-write": true,
                onClick: () => { useMine = true; form.requestSubmit(); } }, "Save mine (Ctrl+O)"))));
          conflict.querySelector("button").focus();
          return { cancelled: true };
        }
      }
    },
  };
}

async function move(ui, scope, task) {
  const members = await branch(ui, scope);
  const excluded = new Set(members.map((row) => row.id));
  const destination = select("to_project", ui.projects.paths().map((path) => [path, ui.projects.name(path)]));
  destination.value = scope.project;
  const newParent = select("parent", []);
  const warning = el("p", { class: "wide form-callout" });
  const errors = el("div", { class: "wide form-parents-error" });
  const size = members.length;
  const taskCount = size + plural(size, " task", " tasks");
  let pending = null;
  async function parents(path) {
    const candidates = await readPages(ui.api, TASK_LIST, { project: path, view: "current", limit: BRANCH_LIMIT });
    if (destination.value !== path) return;
    newParent.replaceChildren(el("option", { value: "" }, "Top level"),
      ...candidates.filter((row) => row.type !== "decision" && (path !== scope.project || !excluded.has(row.id)))
        .map((row) => el("option", { value: row.id }, row.id + " " + row.title)));
    if (path === scope.project) newParent.value = task.parent ?? "";
  }
  await parents(scope.project);
  function showWarning() {
    const cross = destination.value !== scope.project;
    warning.dataset.cross = String(cross);
    warning.replaceChildren(
      cross ? el("b", {}, taskCount + plural(size, " gets a new ID in ", " get new IDs in ") +
        ui.projects.name(destination.value) + ".") :
        "Moving to another project gives every moved task a new ID in that project.",
      " Ori shows the old-to-new list after the move; links from other places to the old IDs are not redirected.");
  }
  showWarning();
  destination.addEventListener("change", () => {
    const path = destination.value;
    showWarning();
    newParent.disabled = true;
    errors.replaceChildren();
    pending = parents(path).then(() => {
      if (destination.value !== path) return;
      newParent.disabled = false;
      pending = null;
    }, (error) => {
      if (!ui.api.isError(error, null)) throw error;
      if (destination.value !== path) return;
      errors.replaceChildren(operationError("Ori did not read the possible parents.", error));
      pending = null;
    });
  });
  return {
    title: "Move " + task.id, submit: "Move " + taskCount, refusal: "Ori did not move " + task.id + ".",
    body: [
      el("p", { class: "form-intro muted" }, "Moves " + task.id + " " + task.title + descendants(size - 1) +
        " with their history, notes, decisions and files."),
      el("div", { class: "form-grid" }, field("Project", destination, false), field("New parent", newParent, false), errors, warning),
    ],
    async save(data, write) {
      if (pending !== null) await pending;
      if (newParent.disabled || data.get("to_project") !== destination.value) return { cancelled: true };
      const to = destination.value;
      const cross = to !== scope.project;
      const result = await write("task_move", { ...scope,
        ...(newParent.value ? { parent: newParent.value } : { root: true }),
        ...(cross ? { to_project: to } : {}), if_revision: task.revision });
      return cross ? { result, mapping: { to, members } } : { result, toast: task.id + " moved." };
    },
  };
}

async function archive(ui, scope, task) {
  const [members, passes] = await Promise.all([
    branch(ui, scope),
    ui.api.call("flow_pass_assert_idle", scope).then(() => null, (error) => {
      if (!ui.api.isError(error, "open_passes")) throw error;
      return error.detail;
    }),
  ]);
  const open = members.filter(row => row.flow_state !== null && row.flow_state !== "closed");
  const blocked = passes !== null || open.length !== 0;
  const dispositions = select("archive_disposition",
    ui.vocabulary.archiveDispositions.map((value) => [value, value[0].toUpperCase() + value.slice(1)]));
  return {
    title: "Archive " + task.id, submit: "Archive branch", danger: true, disabled: blocked, refusal: "Ori did not archive " + task.id + ".",
    body: [
      el("p", { class: "form-intro muted" }, "Archiving hides this branch (" + members.length + plural(members.length, " task", " tasks") + ") from active views and makes it read-only. Everything is kept and can be restored."),
      blocked ? el("div", { class: "form-archive-blockers", role: "alert" },
        passes === null ? null : el("div", {}, el("b", {}, "A pass is still in progress."), " Finish ",
          passes.passes.map((pass) => pass.key + " on " + pass.task_id).join(", "),
          passes.total > passes.passes.length ? " and the other passes" : null, " before archiving."),
        open.length ? el("div", {}, el("b", {}, "Flows in this branch are not closed:"), " ",
          open.map((row) => row.id + " (" + row.flow_state + ")").join(", "),
          ". The agents running them close them over MCP or the CLI.") : null) :
        el("p", { class: "form-note form-intro" }, "No passes in progress and no open flows in this branch."),
      el("div", { class: "form-grid" }, field("Archive disposition", dispositions, true),
        field("Reason (optional)", el("textarea", { name: "reason", rows: 2 }), true)),
    ],
    async save(data, write) {
      const disposition = data.get("archive_disposition");
      const reason = data.get("reason").trim();
      const result = await write("task_archive", { ...scope, archive_disposition: disposition, ...(reason ? { reason } : {}) });
      return { result, toast: task.id + " archived as " + disposition + "." };
    },
  };
}

function restore(ui, scope, task) {
  const { archive: archived, branch_counts: { tasks } } = task;
  if (!archived) throw ui.api.notFound("Only archived roots can be restored.");
  return {
    title: "Restore " + task.id, submit: "Restore branch", refusal: "Ori did not restore " + task.id + ".",
    body: [
      el("p", { class: "form-intro" }, task.title + descendants(tasks - 1) +
        plural(tasks, " returns to active views. ", " return to active views. "),
        task.id + " goes back to ", statusChip(ui.vocabulary, { status: archived.previous_status, type: task.type }, { fit: true }),
        ", the status it had when it was archived as " + archived.disposition + ". The archive stays in the history."),
      field("Reason (optional, recorded in history)", el("textarea", { name: "reason", rows: 2 }), false),
    ],
    async save(data, write) {
      const reason = data.get("reason").trim();
      const result = await write("task_reopen", { ...scope, ...(reason ? { reason } : {}) });
      return { result, toast: task.id + " restored." };
    },
  };
}

export function composer(ui, operation, refusal, onSuccess) {
  const errors = el("div", { class: "task-errors" });
  const form = el("form", { class: "task-form" }, errors);
  bindSubmitShortcut(form);
  const draft = ui.drafts.track(form);
  const key = submissionKey(form);
  let submit;
  const write = async (event, args) => {
    event.preventDefault();
    if (submit.disabled || form.getAttribute("aria-busy") === "true") return;
    const unlock = lockFields(form, submit);
    errors.replaceChildren();
    let receipt;
    try {
      receipt = await ui.api.call(operation, { ...args, author: OWNER_AUTHOR,
        request_key: key.forRequest(operation, args) });
    } catch (error) {
      if (!ui.api.isError(error, null)) throw error;
      errors.replaceChildren(operationError(refusal, error));
      return;
    } finally {
      unlock();
    }
    if (!draft.retained()) return;
    key.clear();
    draft.clear();
    onSuccess(receipt);
  };
  return {
    form, draft,
    connect(control, args) {
      submit = control;
      form.addEventListener("submit", (event) => {
        const values = args();
        if (values !== null) return write(event, values);
        event.preventDefault();
      });
    },
  };
}

function relationOf(relations, id, edge) {
  if (edge.target === id && edge.relation === "block") return "Blocked by";
  if (edge.target === id && edge.relation === "duplicate") return "Duplicated by";
  return relations[edge.relation];
}

export function readLinks(ui, scope) {
  return readPages(ui.api, "task_links", scope);
}

export function linkKey(project, edge) {
  return JSON.stringify([project, edge.source, edge.relation, edge.target]);
}

export function linkSection(ui, ref, add, blocked, onUnlink) {
  const count = el("small", {});
  const heading = el("h3", { tabindex: "-1", "data-focus": "links-heading" }, "Links", count);
  const items = el("ul", { class: "task-links", "data-list": "edges" });
  const root = el("section", { class: "task-section", "data-links": true }, el("div", { class: "task-section-head" }, heading, add), items);
  listKeys(items, ".link-btn", "li");
  bindShortcut(root, "x", () => {});
  let readOnly;
  let confirming = null;
  const busy = () => confirming !== null && confirming.form.getAttribute("aria-busy") === "true";

  function removed(key, links, locked) {
    if (confirming !== null) {
      if (confirming.row.dataset.edge !== key) {
        confirming.pending = { links, locked };
        [...items.children].find(row => row.dataset.edge === key)?.remove();
        count.textContent = items.childElementCount;
        return;
      }
      confirming.draft.discard();
      confirming = null;
    }
    paint(links, locked);
  }

  function linkRow({ edge, peer }) {
    const relation = relationOf(ui.vocabulary.relations, ref.id, edge);
    const open = () => ui.dialogs.openTask({ project: ref.project, id: peer.id, type: peer.type });
    const key = linkKey(ref.project, edge);
    const row = el("li", { "data-task-id": peer.id, "data-edge": key },
      el("span", { class: "task-relation" }, relation),
      button([el("span", { class: "id" }, peer.id), " ", peer.title], open, "link-btn"),
      statusChip(ui.vocabulary, peer));
    row.querySelector("button").dataset.focus = "peer:" + key;
    if (readOnly || peer.archived || peer.ancestor_historical) return row;
    const remove = button("Remove", () => {
      if (blocked() || busy()) return;
      if (confirming !== null) confirming.cancel();
      // Cancelling another prompt can apply a newer page and replace this row.
      const target = row.isConnected ? row : [...items.children].find(item => item.dataset.edge === key);
      const removeButton = target?.querySelector(".task-remove");
      if (!removeButton) return;
      const controls = [...target.children];
      const removeText = relation.toLowerCase() + " " + peer.id;
      const panel = composer(ui, "task_unlink", "Ori did not remove the link from " + ref.id + ".", receipt => {
        confirming = null;
        onUnlink(receipt);
        heading.focus();
        ui.toast("Removed the link " + removeText + " from " + ref.id + ".");
      });
      const cancel = () => {
        panel.draft.discard();
        target.replaceChildren(...controls);
        removeButton.focus();
        const { pending } = confirming;
        confirming = null;
        if (pending !== null) paint(pending.links, pending.locked);
      };
      confirming = { cancel, form: panel.form, draft: panel.draft, row: target, pending: null };
      const submit = el("button", { type: "submit", class: "btn small danger", "data-write": true,
        "data-return-focus": heading.dataset.focus }, "Remove link");
      panel.form.dataset.unlinkPanel = "";
      panel.form.addEventListener("keydown", blockShortcuts);
      const cancelButton = button("Cancel", cancel, "btn small");
      cancelButton.dataset.panelCancel = "";
      panel.form.append(el("span", {}, "Remove the link ", el("b", {}, relation.toLowerCase() + " " + peer.id),
        "? " + peer.id + " itself is not changed."),
      cancelButton, submit);
      panel.connect(submit, () => blocked() ? null :
        { project: ref.project, task: edge.source, relation: edge.relation, targets: [edge.target] });
      target.replaceChildren(panel.form);
      panel.form.dispatchEvent(new target.ownerDocument.defaultView.Event("input", { bubbles: true }));
      panel.form.querySelector("button").focus();
    }, "task-remove");
    remove.dataset.focus = "remove:" + key;
    remove.dataset.write = "true";
    remove.setAttribute("aria-label", "Remove link " + relation.toLowerCase() + " " + peer.id);
    bindShortcut(row, "x", () => remove.click());
    row.append(remove);
    return row;
  }

  function paint(links, locked) {
    if (confirming !== null) {
      confirming.pending = { links, locked };
      return;
    }
    readOnly = locked;
    if (add) add.hidden = locked;
    root.hidden = !links.length && (!add || locked);
    count.textContent = links.length;
    const focused = items.contains(root.ownerDocument.activeElement);
    const previous = new Map([...items.children].map(row => [row.dataset.edge, row]));
    arrangeChildren(items, links.map(link => {
      const row = linkRow(link);
      const old = previous.get(row.dataset.edge);
      return old?.isEqualNode(row) ? old : row;
    }));
    if (focused && !items.contains(root.ownerDocument.activeElement)) heading.focus();
  }
  return { root, paint, busy, removed };
}

function link(ui, scope, task) {
  const relations = RELATION_KEYS.map((key) => [key, ui.vocabulary.relations[key]]);
  return {
    title: "Link " + task.id, submit: "Add link", refusal: "Ori did not link " + task.id + ".",
    body: el("div", { class: "form-grid" }, field("Relation", select("relation", relations), false),
      field("Target tasks", el("input", { name: "targets", required: true, placeholder: "BCN-M-3, BCN-T-1" }), false)),
    save(data, write) {
      return write("task_link", { ...scope, relation: data.get("relation"), targets: data.get("targets").split(/[\s,]+/).filter(Boolean) });
    },
  };
}

async function unlink(ui, scope, task) {
  const links = await readLinks(ui, scope);
  return {
    title: "Remove a link from " + task.id, submit: "Remove link", danger: true, disabled: !links.length,
    refusal: "Ori did not remove the link from " + task.id + ".",
    body: el("fieldset", { class: "form-choices" }, el("legend", {}, "Link to remove"),
      links.length ? links.map(({ edge, peer }, i) => el("label", {},
        el("input", { type: "radio", name: "link", value: i, checked: i === 0 }),
        el("span", { class: "muted" }, relationOf(ui.vocabulary.relations, task.id, edge)),
        el("span", { class: "id" }, peer.id), peer.title)) : el("p", { class: "muted" }, "No links.")),
    async save(data, write) {
      const { edge, peer } = links[Number(data.get("link"))];
      const result = await write("task_unlink", { project: scope.project, task: edge.source, relation: edge.relation, targets: [edge.target] });
      const relation = relationOf(ui.vocabulary.relations, task.id, edge);
      return { result, toast: "Removed the link " + relation.toLowerCase() + " " + peer.id + " from " + task.id + "." };
    },
  };
}

function moveResult(ui, form, result, { to, members }) {
  const name = ui.projects.name(to);
  const rows = result.mapping;
  const sources = new Map(members.map((row) => [row.id, row]));
  const done = async () => {
    const moved = ui.router.route().dialog;
    if (!await ui.dialogs.close()) return;
    const current = ui.router.route().dialog;
    if (["task", "decision"].includes(moved?.kind) && current?.kind === moved.kind && current.project === moved.project && current.id === moved.id) {
      return ui.dialogs.close();
    }
    return true;
  };
  const heading = dialogHead("Moved " + rows.length + plural(rows.length, " task", " tasks") + " to " + name, null, done);
  const copy = async () => {
    await copyText(form.ownerDocument.defaultView,
      rows.map((row) => row.source_id + ", " + row.destination_id).join("\n"), ui.toast,
      "Copied " + rows.length + " " + plural(rows.length, "line", "lines") + ": old ID, new ID.");
  };
  const open = async (row) => {
    if (!await done()) return;
    ui.dialogs.openTask({ project: to, id: row.destination_id, type: sources.get(row.source_id).type });
  };
  form.replaceChildren(heading, el("div", { class: "dlg-body" },
    el("p", { class: "form-intro muted" }, "Every moved task has a new ID in " + name +
      ". Links elsewhere that use the old IDs are not redirected."),
    el("table", { class: "form-mapping" },
      el("thead", {}, el("tr", {}, el("th", {}, "Old ID"), el("th", { "aria-hidden": "true" }),
        el("th", {}, "New ID"), el("th", {}, "Title"))),
      el("tbody", {}, rows.map((row) => el("tr", {}, el("td", { class: "id" }, row.source_id),
        el("td", { class: "faint", "aria-hidden": "true" }, "→"),
        el("td", {}, button(row.destination_id, () => open(row), "id link-btn")),
        el("td", {}, sources.get(row.source_id).title)))))),
  el("div", { class: "dlg-foot form-mapping-foot" }, button("Copy the list", copy, "btn"), button("Done", done, "btn you")));
  form.querySelector(".form-mapping-foot .you").focus();
}

async function taskForm(ui, host, kind, context) {
  const scope = scopeOf(context);
  let spec;
  try {
    if (context.task === null && kind !== "new-task") throw ui.api.notFound("Open a task to use this form.");
    const task = context.task === null ? null : kind === "edit" ? await readEditable(ui, scope) : await ui.api.call(TASK_SHOW, scope);
    if (task !== null && task.type === "decision" && (kind === "archive" || kind === "restore" || kind === "edit" && task.resolution === "answered")) {
      throw ui.api.notFound("This form is not available for decisions.");
    }
    switch (kind) {
      case "new-task":
      case "subtask": spec = createTask(ui, scope, task); break;
      case "edit": spec = edit(ui, scope, task); break;
      case "move": spec = await move(ui, scope, task); break;
      case "archive": spec = await archive(ui, scope, task); break;
      case "restore": spec = restore(ui, scope, task); break;
      case "link": spec = link(ui, scope, task); break;
      case "unlink": spec = await unlink(ui, scope, task); break;
      default: throw new RangeError("Unknown task form: " + kind);
    }
  } catch (error) {
    if (!ui.api.isError(error, null)) throw error;
    const title = "Ori did not open the form.";
    host.show(frame(ui, kind, title, operationError(null, error), null), { size: "narrow" });
    return null;
  }
  const errors = el("div", { class: "form-errors" });
  const submit = el("button", { type: "submit", class: "btn " + (spec.danger ? "danger" : "you"),
    "data-write": true, disabled: spec.disabled }, spec.submit);
  const form = frame(ui, kind, spec.title, [errors, spec.body], submit);
  if (kind === "edit") form.addEventListener("keydown", (event) => {
    if (!event.ctrlKey || event.altKey || event.metaKey || event.shiftKey || event.repeat || event.isComposing) return;
    const button = event.key === "o" ? ".you" : event.key === "r" ? "button:not(.you)" : null;
    if (!button) return;
    const action = form.querySelector(".form-conflict " + button);
    if (action) {
      event.preventDefault();
      action.click();
    }
  });
  const initial = form.querySelector("[autofocus]") ?? form.querySelector("input, select, textarea") ?? submit;
  initial.autofocus = true;
  form.noValidate = false;
  const draft = ui.drafts.track(form);
  host.show(form, { size: "narrow" });
  return new Promise((resolve) => {
    const key = submissionKey(form);
    let completed = false;
    form.addEventListener("submit", async (event) => {
      event.preventDefault();
      if (completed || submit.disabled || form.getAttribute("aria-busy") === "true") return;
      const unlock = lockFields(form, submit);
      errors.replaceChildren();
      const write = (operation, args) => ui.api.call(operation, { ...args, author: OWNER_AUTHOR,
        request_key: key.forRequest(operation, args) });
      let outcome;
      try {
        outcome = await spec.save(formData(form), write, form, draft);
      } catch (error) {
        if (!ui.api.isError(error, null)) throw error;
        if (form.isConnected) errors.replaceChildren(operationError(spec.refusal, error));
        else if (kind === "unlink") resolve({ dismissed: true, receipt: null,
          notice: spec.refusal + " " + error.message + (error.fix ? " " + error.fix : "") });
        return;
      } finally {
        unlock();
      }
      if (outcome.cancelled) return;
      if (!form.isConnected) {
        if (kind === "unlink") resolve({ dismissed: true, receipt: outcome.result, notice: outcome.toast });
        return;
      }
      completed = true;
      draft.clear();
      const result = outcome.result ?? outcome;
      resolve(result);
      if (outcome.mapping !== undefined) {
        moveResult(ui, form, result, outcome.mapping);
        return;
      }
      await ui.dialogs.close();
      if (outcome.toast !== undefined) ui.toast(outcome.toast);
    });
  });
}

export function openForm(ui, host, kind, context) {
  return kind === "register" ? register(ui, host, context) : taskForm(ui, host, kind, context);
}
