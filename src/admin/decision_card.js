import { tagButtons } from "/admin/tags.js";
import { arrangeChildren, bindShortcut, blockShortcuts, listKeys, actor, disclosure, el, ico, plural, renderMarkdown, LAYER, operationError, bindSubmitShortcut, OWNER_AUTHOR, relativeTime, statusChip, submissionKey } from "/admin/dom.js";
import { completeFields } from "/admin/paging.js";

export const ANSWERED = "answered";
const OPTION_LIMIT = 20;
const TEXT_LIMIT = 512;
const WRITTEN = 0;
const DESC_FIELD = "/desc";
const OPTIONS_FIELD = "/options";
const ANSWER_FIELD = "/answer";
const SHOW_TASK = "task_show";
const ANSWER = "task_answer";
const ANSWER_ATTEMPTS = 3;
const OPTIONS_EQUAL = "equal";
const OPTIONS_CHANGED = "changed";
const OPTIONS_NOT_COMPARABLE = "not comparable";
const DECISION = "decision";
const CONFLICT = "conflict";

const FOCUSABLE = "button, a[href], textarea, input, [tabindex]:not([tabindex='-1'])";

/** The key of a decision across projects, shared by the pages that keep its card. */
function decisionKey(row) {
  return row.project + "\n" + row.id;
}

export function updateMoreDecisions(link, total, shown) {
  if (!total && link.ownerDocument.activeElement === link) {
    const heading = link.closest(LAYER).querySelector("h1");
    heading.setAttribute("tabindex", "-1");
    heading.focus();
  }
  link.dataset.more = Math.max(0, total - shown);
  link.textContent = "All decisions →";
}

function taskArgs(row) {
  return { project: row.project, task: row.id };
}

async function fullField(ui, row, detail, field) {
  const record = { ...detail };
  await completeFields(ui.api, taskArgs(row), record, [field]);
  return record[field.slice(1)];
}

async function readDecision(ui, ref) {
  const args = taskArgs(ref);
  const task = await ui.api.call(SHOW_TASK, args);
  return decisionDetail(ui, ref, task);
}

export async function decisionDetail(ui, ref, task) {
  if (task.type !== DECISION) throw ui.api.notFound("No decision " + ref.id);
  const detail = { ...task };
  await completeFields(ui.api, taskArgs(ref), detail, [OPTIONS_FIELD]);
  const { options, ...row } = detail;
  return { ...row, asker: task.author, option_previews: options.map(label => ({ label, truncated: false })),
    answer_truncated: Boolean(task.continuations?.some(part => part.field === ANSWER_FIELD)),
    desc_truncated: Array.from(task.desc ?? "").length > TEXT_LIMIT };
}

function contextLine(ui, row, withProject) {
  if (row.parent === null) return withProject ? el("p", { class: "ctx" }, ui.projects.name(row.project)) : null;
  const owner = () => ui.dialogs.openTask({ project: row.project, id: row.parent });
  return el("p", { class: "ctx" }, withProject ? ui.projects.name(row.project) + " / " : "For ",
    el("button", { type: "button", "data-focus": "decision-parent:" + decisionKey(row), onClick: owner },
      row.parent + " " + row.parent_title));
}

function lossNotice(ui, row, { option, text, reason }, pressed, closure) {
  const choice = option || text;
  return el("div", { class: "refusal decision-conflict", role: "alert", tabindex: "-1",
    "data-answer-conflict": true, "data-focus": "decision-conflict:" + decisionKey(row) },
    closure !== null ? el("b", {}, closure) : [
      pressed ? el("b", {}, "Your answer was not recorded.") : null,
      el("span", {}, actor(row.answerer), " answered this decision ", relativeTime(ui.clock, row.answered_at),
        pressed ? ", before you pressed Record answer. You chose " + choice + "." : " while you were typing. ",
        pressed ? null : el("b", {}, "Your answer was not recorded.")),
    ],
    choice === "" && !reason ? null : el("div", { class: "decision-unsent", "data-unsent": true },
      option ? el("p", {}, option) : null, text ? el("p", {}, text) : null,
      reason ? el("p", { class: "muted" }, reason) : null));
}

function optionText(label, truncated) {
  return truncated ? label + "…" : label;
}

function answerText(row) {
  return optionText(row.answer, row.answer_truncated);
}

function answerLine(ui, row) {
  const type = row.chosen_option === null ? "written answer" : "option " + row.chosen_option + " of " + row.options_total;
  const answer = answerText(row);
  return [
    el("div", { class: "answer-line" }, el("span", {}, "Answer"),
      el("span", { class: answer.includes("\n") ? "ans ans-multi" : "ans" }, answer),
      el("span", { class: "muted" }, type), el("span", { class: "muted" }, "by"), actor(row.answerer),
      el("span", { class: "muted" }, relativeTime(ui.clock, row.answered_at))),
    row.reason ? el("div", { class: "answer-line why" }, "“", row.reason, "”") : null,
    answeredOptions(row, answer),
  ];
}

function optionLabel(row, index, full) {
  if (full !== null) return full[index];
  const { label, truncated } = row.option_previews[index];
  return optionText(label, truncated);
}

function answeredOptions(row, answer) {
  const labels = row.option_previews.map(({ label, truncated }, index) => [index + 1, optionText(label, truncated)]);
  if (row.chosen_option !== null && row.chosen_option > labels.length) labels.push([row.chosen_option, answer]);
  const omitted = row.options_total - labels.length;
  if (!labels.length && !omitted) return null;
  return el("ol", { class: "answer-options" }, labels.map(([number, label]) => el("li", { "data-option-number": number },
    el("span", { class: "option-label" }, label), number === row.chosen_option ? el("span", { class: "chosen" }, "Chosen") : null)),
    omitted > 0 ? el("li", { class: "muted" }, "+" + omitted + plural(omitted, " more option", " more options")) : null);
}

export function decisionList() {
  return listKeys(el("div", { class: "panel", "data-list": "items" }), ".decision-open", ".dcard");
}

function createDecisionCard(ui, initial, { context, open, retain }, onRow) {
  const card = el("article", { class: "dcard", "data-component": "decision-card",
    "data-project": initial.project, "data-task-id": initial.id, "data-list": open ? null : "items" });
  const titleId = "decision-title-" + card.ownerDocument.defaultView.crypto.randomUUID();
  card.setAttribute("aria-labelledby", titleId);
  const head = el("div", { class: "decision-head" });
  const actions = el("div", {});
  const panel = el("div", {});
  card.append(head, actions, panel);
  let row = initial;
  let selected = null;
  let reads = { desc: null, options: null, row: null };
  let expanded = false;
  let lost = null;
  let submission = null;
  let recordedRevision = null;
  let reopening = null;
  let notice = null;

  function write() {
    if (!canAnswer(row) || submission !== null) return false;
    if (selected?.written) {
      if (selected.answerBox.disabled) selected.toggle.click();
      else selected.answerBox.focus();
    } else {
      const button = card.querySelector('[data-option="0"]');
      if (button === null) return false;
      button.click();
    }
    return true;
  }

  if (open) {
    bindShortcut(card, "R", reopenReview);
    bindShortcut(card, "w", write);
  }

  const showDialog = () => ui.dialogs.openTask({ project: row.project, id: row.id, type: DECISION });
  const report = (error) => {
    if (!ui.api.isError(error, null)) throw error;
    return operationError("Ori did not read " + row.id + ".", error);
  };

  async function read(name) {
    const entry = { value: null, error: null };
    reads[name] = entry;
    const source = row;
    let next = null;
    try {
      const detail = !open && name === "desc" ? source : await ui.api.call(SHOW_TASK, taskArgs(source));
      if (reads[name] !== entry) return;
      if (detail.revision < row.revision) {
        reads[name] = null;
        render();
        return;
      }
      if (detail.revision > row.revision || name === "row") {
        next = await decisionDetail(ui, source, detail);
        if (reads[name] !== entry) return;
      } else {
        const value = await fullField(ui, source, detail, name === "desc" ? DESC_FIELD : OPTIONS_FIELD);
        if (reads[name] !== entry) return;
        entry.value = value;
      }
    } catch (error) {
      if (reads[name] !== entry) return;
      if (!ui.api.isError(error, null)) throw error;
      entry.error = error;
    }
    if (next !== null) update(next);
    else if (name !== "row" || submission === null) {
      checkDraft();
      render();
    }
  }

  function readError(name) {
    const entry = reads[name];
    if (entry === null || entry.error === null) return null;
    return el("div", { class: "decision-errors" }, report(entry.error),
      el("button", { type: "button", class: "btn small", onClick: () => {
        if (reads[name] !== entry) return;
        read(name);
        render();
      } }, "Retry"));
  }

  function renderDraft() {
    if (selected === null) return;
    const choice = selected;
    if (choice.written) {
      choice.entry.hidden = !choice.showAnswer;
      choice.answerBox.disabled = !choice.showAnswer;
      const hasOptions = row.options_total > 0;
      if (hasOptions !== (choice.controls.childElementCount > 1)) {
        choice.controls.replaceChildren(choice.submit, ...hasOptions ? [choice.toggle, choice.cancelButton] : []);
        choice.form.className = hasOptions ? "decision-form confirm" : "decision-form";
      }
      choice.toggle.textContent = choice.showAnswer ? "Back to options" : "Write custom answer";
      choice.submit.disabled = !choice.showAnswer || !choice.text();
    } else {
      const ready = valid(choice);
      choice.submit.disabled = !ready;
      choice.summary.hidden = !ready;
      choice.confirmation.textContent = ready ? optionLabel(choice.source, choice.index - 1, choice.options) : "";
    }
  }

  function render() {
    const control = card.ownerDocument.activeElement;
    const inside = card.contains(control);
    const focused = focusedControl(control);
    const conflictNotice = notice ?? lost;
    const announce = conflictNotice !== null && !card.contains(conflictNotice) &&
      (inside || (!open && card.closest(".decision-dialog")?.contains(control)));
    renderHead();
    if (awaitingRow()) actions.replaceChildren();
    else renderActions();
    const error = readError("row");
    if (error !== null) actions.append(error);
    renderDraft();
    arrangeChildren(panel, [conflictNotice, selected?.form, reopening?.form].filter(Boolean));
    if (announce) conflictNotice.focus();
    else if (inside && !card.contains(control)) {
      let target = focused === null ? null :
        [...card.querySelectorAll("[" + focused.name + "]")].find(node => node.getAttribute(focused.name) === focused.value);
      if (!target && focused?.value === "decision-context:" + decisionKey(row)) target = head.querySelector(".dd");
      if (!target && focused?.value === "decision-options:" + decisionKey(row)) {
        target = actions.querySelector('[data-option="' + (OPTION_LIMIT + 1) + '"]');
      }
      target ??= selected?.written && selected.showAnswer ? selected.answerBox :
        selected?.reason ?? reopening?.reason ?? head.querySelector(".decision-open") ?? card;
      if (target === card) card.setAttribute("tabindex", "-1");
      target.focus({ preventScroll: true });
    }
  }

  function renderHead() {
    const id = el("span", { class: "id" }, row.id);
    const desc = row.desc ? Array.from(row.desc) : [];
    const full = reads.desc === null ? null : reads.desc.value;
    const cut = full === null && row.desc_truncated;
    const expandContext = () => {
      if (reads.desc === null) {
        read("desc");
        render();
      }
    };
    head.replaceChildren(...[el("div", { class: "who-line" },
      open ? el("button", { type: "button", class: "decision-open", "aria-label": "Open decision " + row.id,
        "data-focus": "decision:" + JSON.stringify([row.project, row.id]), onClick: showDialog }, id) : id,
      contextLine(ui, row, context)),
    el("div", { class: "decision-state" }, statusChip(ui.vocabulary, row, { fit: true }),
      open ? el("button", { type: "button", class: "btn small", "data-focus": "decision-inspect:" + decisionKey(row),
        onClick: showDialog }, "Inspect") : null),
    el("div", { class: "decision-asked" }, "Asked by ", actor(row.asker), " · ", relativeTime(ui.clock, row.created_at)),
    tagButtons(row.tags, tag => ui.router.go({ ...ui.router.projectPage(row.project),
      search: { sscope: "project", stag: tag, search: tag } }, { replace: false })),
    el("h3", { id: titleId }, row.title)].filter(Boolean));
    if (desc.length || full !== null) {
      const prose = renderMarkdown(full ?? desc.slice(0, TEXT_LIMIT).join(""));
      if (cut) {
        const tail = prose.lastElementChild;
        (tail?.matches("p") ? tail : prose).append("… ",
          el("button", { type: "button", class: "link-btn", "data-focus": "decision-context:" + decisionKey(row),
            "aria-disabled": String(reads.desc !== null), onClick: expandContext }, "Show the full context"));
      }
      head.append(el("div", { class: "dd", tabindex: "-1" }, prose, readError("desc")));
    }
  }

  function closeForm(saved) {
    const draft = selected ?? reopening;
    if (draft.form.closest(LAYER) !== null) {
      if (saved) draft.draft.clear();
      else draft.draft.discard();
    }
    selected = null;
    reopening = null;
  }

  function cancel() {
    if (submission !== null) return;
    const index = selected?.index;
    closeForm(false);
    if (reads.options === null || reads.options.value === null) expanded = false;
    render();
    const target = index === undefined ? actions.querySelector('[data-focus^="decision-reopen:"]')
      : actions.querySelector('[data-option="' + index + '"]');
    if (target !== null) target.focus();
  }

  function reopenReview() {
    if (!canReopen(row) || awaitingRow() || submission !== null) return;
    if (reopening !== null) {
      reopening.reason.focus();
      return;
    }
    const reason = el("textarea", { rows: 1, name: "reason", "aria-label": "Reason (optional, recorded in history)",
      placeholder: "Optional reason (recorded in history)" });
    const errors = el("div", { class: "decision-errors" });
    const submit = el("button", { type: "submit", class: "btn you", "data-write": true }, "Reopen decision");
    const cancelButton = el("button", { type: "button", class: "btn", "data-panel-cancel": "", onClick: cancel }, "Cancel");
    const form = el("form", { class: "decision-form confirm", "data-reopen-review": true },
      el("b", { role: "status" }, "Reopen " + row.id + "? The recorded answer stays in the history."),
      reason, errors, el("div", { class: "row-btns" }, submit, cancelButton));
    form.addEventListener("keydown", blockShortcuts);
    bindSubmitShortcut(form);
    const key = submissionKey(form);
    const review = { form, reason, submit, errors, draft: ui.drafts.track(form) };
    reopening = review;
    form.addEventListener("submit", event => {
      event.preventDefault();
      send(review, () => {
        const why = reason.value.trim();
        const request = { ...taskArgs(row), author: OWNER_AUTHOR, if_revision: row.revision, ...why ? { reason: why } : {} };
        return ui.api.call("task_reopen", { ...request, request_key: key.forRequest("task_reopen", request) });
      });
    });
    render();
    reason.focus();
  }

  function customAnswer() {
    return el("button", { type: "button", class: "btn", "data-write": true, "data-option": WRITTEN,
      onClick: () => pick(WRITTEN, "", false) }, "Write custom answer");
  }

  function isSelected(index) {
    return selected?.index === index && (selected.written || selected.source.revision === row.revision);
  }

  function awaitingRow() {
    return recordedRevision !== null && recordedRevision > row.revision;
  }

  function renderActions() {
    if (row.resolution === ANSWERED) {
      const reopenButton = el("button", { class: "btn small", type: "button", "data-write": true,
        "data-focus": "decision-reopen:" + decisionKey(row), onClick: reopenReview }, "Reopen decision");
      actions.replaceChildren(el("div", {}, el("div", { class: "decision-answer" }, answerLine(ui, row)),
        open && canReopen(row) ? reopenButton : null,
        !retain || recordedRevision === null ? null : el("button", { type: "button", class: "btn small", "data-focus": "decision-dismiss:" + decisionKey(row), onClick: () => {
          recordedRevision = null;
          ui.live.reloadView();
        } }, "Dismiss card")));
      return;
    }
    if (row.archived || row.ancestor_historical) {
      actions.replaceChildren();
      return;
    }
    if (row.options_total === 0) {
      actions.replaceChildren();
      return;
    }
    const full = expanded && reads.options !== null ? reads.options.value : null;
    const available = full ?? row.option_previews.slice(0, OPTION_LIMIT);
    const extra = full === null ? row.options_total - available.length : 0;
    const expandOptions = () => {
      expanded = true;
      if (reads.options === null) read("options");
      render();
    };
    function option(index, detail, className) {
      const label = optionLabel(row, index - 1, full);
      const truncated = full === null && row.option_previews[index - 1].truncated;
      return el("button", { type: "button", class: className, "data-write": true, "data-option": index,
        "aria-pressed": String(isSelected(index)),
        onClick: () => pick(index, label, truncated) },
        label, detail, el("span", { class: "opt-state" }, "Selected"));
    }
    actions.replaceChildren(el("div", { class: "opts", role: "group", "aria-label": "Answer options for " + row.id },
      available.map((_, index) => option(index + 1,
        index === 0 ? el("span", { class: "rec", title: "Recommended", "aria-label": "Recommended" }, el("span", {}, "Recommended")) : null, "opt")),
      extra > 0 ? el("button", { type: "button", class: "opt write", "data-focus": "decision-options:" + decisionKey(row),
        "aria-disabled": String(reads.options !== null && reads.options.value === null), onClick: expandOptions },
        "Show " + extra + " more options") : null, readError("options"),
      selected !== null ? null : el("div", { class: "decision-entry" },
        el("button", { type: "button", class: "btn you", disabled: true }, "Record answer"),
        customAnswer())));
  }

  function pick(index, label, truncated) {
    if (submission !== null || isSelected(index)) return;
    notice = null;
    openDraft(index, label, truncated);
    checkDraft();
    render();
    (selected.written ? selected.answerBox : selected.reason).focus();
  }

  function openDraft(index, label, truncated) {
    const previousAnswer = selected?.answerBox.value ?? "";
    const previousReason = selected?.reason.value ?? "";
    const dirty = ui.drafts.dirty(panel);
    const written = index === WRITTEN;
    const answerBox = el("textarea", { rows: 2, required: true, name: "answer",
      placeholder: "Type the answer the agent should act on" });
    const reason = el("textarea", { rows: 1, name: "reason", "aria-label": "Reason (optional, shown to the agent)",
      placeholder: "Optional reason (recorded in history)" });
    answerBox.value = previousAnswer;
    reason.value = previousReason;
    const errors = el("div", { class: "decision-errors" });
    const submit = el("button", { type: "submit", class: "btn you", "data-write": true }, "Record answer");
    const cancelButton = el("button", { type: "button", class: "btn", "data-panel-cancel": "", onClick: cancel }, "Cancel");
    const entry = el("label", {}, "Your answer", answerBox);
    const toggle = el("button", { type: "button", class: "btn", "data-toggle-written": "", onClick: () => {
      if (submission !== null) return;
      choice.showAnswer = !choice.showAnswer;
      renderDraft();
      if (entry.hidden) actions.querySelector('[data-option="1"]').focus();
      else answerBox.focus();
    } }, "Back to options");
    const confirmation = el("b", { role: "status", class: truncated ? null : "sr" }, label);
    const summary = truncated ? el("div", {}, confirmation, " will be recorded as your answer.") : confirmation;
    const controls = el("div", { class: "row-btns" }, submit, written ? null : [customAnswer(), cancelButton]);
    const form = el("form", { class: written ? "decision-form" : "decision-form confirm" },
      written ? entry : summary, reason, errors, controls);
    if (written) answerBox.addEventListener("input", renderDraft);
    form.addEventListener("keydown", event => { if (row.options_total) blockShortcuts(event); });
    bindSubmitShortcut(form);
    const choice = { form, controls, cancelButton, toggle, entry, showAnswer: true, index, answerBox, reason,
      confirmation, summary, written, submit, errors,
      source: row, options: null, text: () => answerBox.value.trim(),
      why: () => reason.value.trim(), draft: ui.drafts.track(form) };
    selected = choice;
    if (dirty) choice.draft.markDirty();
    const key = submissionKey(form);

    form.addEventListener("submit", event => {
      event.preventDefault();
      if (!valid(choice)) return;
      const answer = written ? choice.text() : index;
      if (answer === "") {
        answerBox.focus();
        return;
      }
      const why = choice.why();
      const args = { ...taskArgs(row), answer, author: OWNER_AUTHOR, ...why ? { reason: why } : {} };
      args.request_key = key.forRequest(ANSWER, args);
      send(choice, () => written
        ? ui.api.call(ANSWER, { ...args, if_revision: row.revision })
        : recordOption(choice, args));
    });
  }

  async function recordOption(choice, args) {
    for (let attempt = 1; ; attempt++) {
      const detail = await readDecision(ui, row);
      if (detail.revision < row.revision) return null;
      if (!canAnswer(detail) || compareOptions(choice, detail, completeOptions(detail)) === OPTIONS_CHANGED) {
        update(detail);
        return null;
      }
      if (!card.isConnected) return null;
      try {
        return await ui.api.call(ANSWER, { ...args, if_revision: detail.revision });
      } catch (error) {
        if (attempt >= ANSWER_ATTEMPTS || !ui.api.isError(error, CONFLICT) || error.detail?.current_revision === undefined) throw error;
      }
    }
  }

  async function send(draft, work) {
    const { form, submit, errors, reason } = draft;
    if (submission !== null || draft !== (selected ?? reopening) || submit.disabled) return;
    const answer = draft === selected;
    const fields = answer ? [reason, draft.answerBox] : [reason];
    submission = { queued: null };
    errors.replaceChildren();
    form.setAttribute("aria-busy", "true");
    submit.setAttribute("aria-disabled", "true");
    for (const field of fields) field.readOnly = true;
    try {
      const receipt = await work();
      if (receipt === null) return;
      recordedRevision = receipt.revision;
      ui.toast(answer ? 'Recorded "' + receipt.answer + '" for ' + row.id + "." : "Reopened " + row.id + ".");
      closeForm(true);
      await read("row");
    } catch (error) {
      if (!ui.api.isError(error, null)) throw error;
      if (ui.api.isError(error, CONFLICT)) await read("row");
      const title = answer ? "Ori did not record an answer for " : "Ori did not reopen ";
      errors.replaceChildren(operationError(title + row.id + ".", error));
    } finally {
      form.removeAttribute("aria-busy");
      submit.removeAttribute("aria-disabled");
      for (const field of fields) field.readOnly = false;
      const { queued } = submission;
      submission = null;
      if (queued === null) render();
      else applyRow(queued, true);
    }
  }

  function ownAnswer(next, pending, values) {
    if (next.answerer?.kind !== "owner") return false;
    if (pending.written) return next.chosen_option === null && next.answer === pending.text();
    return next.chosen_option === pending.index && compareOptions(pending, next, values) === OPTIONS_EQUAL;
  }

  function unsentDraft() {
    let option = "";
    if (selected !== null && !selected.written) {
      const index = selected.index - 1;
      const label = optionLabel(selected.source, index, selected.options);
      option = "option " + selected.index + " “" + label + "”";
    }
    const text = selected === null ? "" : selected.text();
    return { option, text: text ? "“" + text + "”" : "", reason: (selected ?? reopening).reason.value.trim() };
  }

  /** The attribute that identifies the focused control of the card across a re-render, or null. */
  function focusedControl(active) {
    if (!card.contains(active)) return null;
    for (const name of ["data-option", "data-focus"]) {
      const value = active.getAttribute(name);
      if (value !== null) return { name, value };
    }
    return null;
  }

  function valid(choice) {
    return choice.written || (choice.source.revision === row.revision && choice.options !== null);
  }

  function completeOptions(row) {
    if (row.option_previews.length !== row.options_total || row.option_previews.some(option => option.truncated)) return null;
    return row.option_previews.map(({ label }) => label);
  }

  // Detail rows carry full labels even when the other row only has summary previews.
  function previews(row) {
    return row.option_previews.slice(0, OPTION_LIMIT).map(option => {
      if (option.truncated || option.label.length <= TEXT_LIMIT) return option;
      const chars = Array.from(option.label);
      return { label: chars.slice(0, TEXT_LIMIT).join(""), truncated: chars.length > TEXT_LIMIT };
    });
  }

  function compareOptions(choice, next, values) {
    if (choice.source.options_total !== next.options_total) return OPTIONS_CHANGED;
    const original = choice.options ?? completeOptions(choice.source);
    if (original !== null && values !== null) {
      return original.every((value, index) => value === values[index]) ? OPTIONS_EQUAL : OPTIONS_CHANGED;
    }
    const before = previews(choice.source);
    const after = previews(next);
    for (let i = 0; i < Math.min(before.length, after.length); i++) {
      if (before[i].label !== after[i].label || before[i].truncated !== after[i].truncated) return OPTIONS_CHANGED;
    }
    return OPTIONS_NOT_COMPARABLE;
  }

  function checkDraft() {
    if (selected === null || valid(selected)) return;
    if (reads.options === null) {
      read("options");
      return;
    }
    const values = reads.options.value;
    if (values === null) return;
    if (compareOptions(selected, row, values) !== OPTIONS_CHANGED) {
      selected.source = row;
      selected.options = values;
      return;
    }
    const { text, reason } = unsentDraft();
    closeForm(false);
    expanded = true;
    notice = el("div", { class: "refusal decision-conflict", role: "alert", tabindex: "-1",
      "data-options-changed": true }, "The options changed. Choose an answer again.");
    if (text) notice.append(el("div", {}, text));
    if (reason) notice.append(el("div", {}, reason));
  }

  function canAnswer(next) {
    return next.resolution !== ANSWERED && !next.archived && !next.ancestor_historical;
  }

  function canReopen(next) {
    return next.resolution === ANSWERED && !next.archived && !next.ancestor_historical;
  }

  function update(next) {
    if (submission === null) applyRow(next, false);
    else if (submission.queued === null || next.revision >= submission.queued.revision) submission.queued = next;
  }

  function applyRow(next, submitted) {
    if (next.revision < row.revision || (recordedRevision !== null && next.revision < recordedRevision)) {
      if (submitted) render();
      return;
    }
    const changed = row.revision !== next.revision;
    const answered = next.resolution === ANSWERED;
    const values = completeOptions(next);
    if (changed || !canAnswer(next)) notice = null;
    if (canAnswer(next) || (!canReopen(row) && canReopen(next))) lost = null;
    if (!answered) recordedRevision = null;
    if ((selected !== null && !canAnswer(next)) || (reopening !== null && !canReopen(next))) {
      if (submitted || ui.drafts.dirty(panel)) {
        const closure = next.archived ? "This decision was archived. Your draft was not recorded." :
          next.ancestor_historical ? "An ancestor was closed. Your draft was not recorded." :
          reopening !== null ? "This decision was reopened. Your draft was not recorded." : null;
        if (closure !== null || !ownAnswer(next, selected, values)) {
          lost = lossNotice(ui, next, unsentDraft(), submitted, closure);
        } else if (submitted) ui.toast('Recorded "' + answerText(next) + '" for ' + next.id + ".");
      }
      closeForm(false);
    } else if (selected?.written && !row.options_total && next.options_total && !ui.drafts.dirty(panel)) {
      closeForm(false);
    }
    if (changed) {
      reads = { desc: null, options: null, row: null };
      if (selected === null) expanded = false;
    }
    if (values !== null) reads.options = { value: values, error: null };
    row = next;
    checkDraft();
    if (canAnswer(row) && row.options_total === 0) {
      if (selected === null) openDraft(WRITTEN, "", false);
      else selected.showAnswer = true;
    }
    render();
    if (onRow !== null) onRow(row);
  }

  update(initial);
  return { el: card, key: decisionKey(initial), update, reopen: reopenReview, write, dirty: () => ui.drafts.dirty(card),
    kept: () => retain && (recordedRevision !== null || submission !== null), conflict: () => lost !== null };
}

export function decisionCard(ui, row, options) {
  return createDecisionCard(ui, row, options, null);
}

/**
 * Keep the cards of a page across a refresh (2.1 Kept cards, 3.3). A card whose decision is still in `rows` stays
 * connected and gets update(row) unless it holds a dirty draft; a card holding focus or a draft never moves, and the
 * others are placed around it in row order. A card whose decision left the reply is removed unless it holds a draft
 * or shows an answer conflict. Returns the handles now in `container`, for the next call.
 */
export function keepCards(container, previous, rows, make) {
  const doc = container.ownerDocument;
  const next = new Map();
  for (const row of rows) {
    const key = decisionKey(row);
    let handle = previous.get(key);
    if (handle === undefined) handle = make(row);
    else if (!handle.dirty()) handle.update(row);
    next.set(key, handle);
  }
  const ordered = [...next.values()];
  let lostFocus = false;
  let successor = null;
  for (const [key, handle] of previous) {
    if (next.has(key)) continue;
    if (handle.dirty() || handle.conflict() || handle.kept()) {
      if (handle.kept()) ordered.splice([...container.children].indexOf(handle.el), 0, handle);
      next.set(key, handle);
      continue;
    }
    if (handle.el.contains(doc.activeElement)) {
      lostFocus = true;
      successor = handle.el.nextElementSibling;
      while (successor !== null && !ordered.some((item) => item.el === successor)) successor = successor.nextElementSibling;
    }
    handle.el.remove();
  }
  let after = null;
  for (const handle of ordered) {
    const pinned = handle.el.parentNode === container && (handle.el.contains(doc.activeElement) || handle.dirty());
    if (!pinned) {
      const place = after === null ? container.firstChild : after.nextSibling;
      if (handle.el !== place) container.insertBefore(handle.el, place);
    }
    after = handle.el;
  }
  if (lostFocus) {
    const target = successor === null ? container.closest(LAYER).querySelector("h1, h2") : successor.querySelector(FOCUSABLE);
    if (target.matches("h1, h2")) target.setAttribute("tabindex", "-1");
    target.focus();
  }
  return next;
}

export function decisionInspector(ui, initial, changed) {
  const entries = el("ul", { class: "decision-history" });
  const historyDetails = disclosure([ico("chevronRight"), "History"], entries);
  historyDetails.className = "decision-disclosure";
  const card = createDecisionCard(ui, initial, { context: false, open: false }, row => {
    changed(row);
    const entry = (by, at, text) => el("li", {}, actor(by), relativeTime(ui.clock, at), el("span", { class: "what" }, text));
    entries.replaceChildren(entry(row.asker, row.created_at, "Asked with " + (row.options_total || "no") + " options"));
    if (row.resolution === ANSWERED) entries.append(entry(row.answerer, row.answered_at, "Answered " + answerText(row)));
  });
  return {
    el: card.el, history: historyDetails, update: card.update,
    reopen: card.reopen,
    write: card.write,
  };
}
