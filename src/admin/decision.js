import { actor, arrangeChildren, disclosure, el, ico, renderMarkdown, LAYER, operationError, projectReadErrors, unavailableMark,
  bindSubmitShortcut, statusChip, submissionKey, time, zoneLabel } from "/admin/dom.js";

const OPEN = "open";
const ANSWERED = "answered";
const ALL = "all";
const SCOPES = Object.freeze({ open: "Open", answered: "Answered", all: "All" });
const PAGE_SIZE = 12;
const OPTION_LIMIT = 20;
const OPTION_PREVIEW_CHARS = 512;
const TEXT_LIMIT = 512;
const WRITTEN = 0;
const DESC_FIELD = "/desc";
const OPTIONS_FIELD = "/options";
const SHOW_TASK = "task_show";
const ANSWER = "task_answer";
const ANSWER_ATTEMPTS = 3;
const DECISION = "decision";
const CONFLICT = "conflict";
const LIST = "task_decisions";
const CURSOR_STALE = "cursor_stale";
const STALE_RESTARTS = 3;

const FOCUSABLE = "button, a[href], textarea, input, [tabindex]:not([tabindex='-1'])";

/** The key of a decision across projects, shared by the pages that keep its card. */
export function decisionKey(row) {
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

function when(value, ui) {
  return value === null ? null : time(value, ui.clock, { format: "relative" });
}

function taskArgs(row) {
  return { project: row.project, task: row.id };
}

async function fullField(ui, row, detail, field) {
  const part = detail.continuations.find((item) => item.field === field);
  const value = detail[field.slice(1)];
  if (part === undefined) return value;
  let cursor = part.cursor;
  let suffix = "";
  while (cursor !== null) {
    const page = await ui.api.call("task_read", { ...taskArgs(row), cursor });
    suffix += page.text;
    cursor = page.next_cursor;
  }
  return part.encoding === "json" ? JSON.parse(suffix) : value + suffix;
}

async function readDecision(ui, ref) {
  const args = taskArgs(ref);
  const task = await ui.api.call(SHOW_TASK, args);
  return decisionDetail(ui, ref, task, null);
}

export async function decisionDetail(ui, ref, task, preview) {
  if (task.type !== DECISION) throw ui.api.notFound("No decision " + ref.id);
  const args = taskArgs(ref);
  const row = { ...task, project: ref.project, asker: task.author, options_total: task.options.length, answered_at: null };
  const optionsCut = task.continuations.some((item) => item.field === OPTIONS_FIELD);
  if (optionsCut || task.resolution === ANSWERED) {
    // The list projection has the total option count and the latest answer's recorded time.
    let cursor = null;
    while (!preview) {
      const page = await ui.api.call(LIST, { ...args, direct: true, state: "any", limit: PAGE_SIZE,
        ...cursor === null ? {} : { cursor } });
      preview = page.items.find((item) => item.id === ref.id);
      cursor = page.next_cursor;
      if (cursor === null) break;
    }
    if (!preview) throw ui.api.notFound("No decision " + ref.id);
    if (preview.revision !== task.revision) return { row: preview, ancestors: task.ancestors, omitted: task.ancestors_omitted };
    if (optionsCut) row.options = preview.options;
    row.options_total = preview.options_total;
    row.answered_at = preview.answered_at;
  }
  return { row, ancestors: task.ancestors, omitted: task.ancestors_omitted };
}

function contextLine(ui, row, withProject) {
  if (row.parent === null) return withProject ? el("p", { class: "ctx" }, ui.projects.name(row.project)) : null;
  const owner = () => ui.dialogs.openTask({ project: row.project, id: row.parent });
  return el("p", { class: "ctx" }, withProject ? ui.projects.name(row.project) + " / " : "For ",
    el("button", { type: "button", "data-focus": "decision-parent:" + decisionKey(row), onClick: owner },
      row.parent + " " + row.parent_title));
}

function answerLine(ui, row, lost) {
  const type = row.chosen_option === null ? "written answer" : "option " + row.chosen_option + " of " + row.options_total;
  return [
    lost === null ? null : el("div", { class: "refusal decision-conflict", role: "alert", tabindex: "-1",
      "data-answer-conflict": true, "data-focus": "decision-conflict:" + decisionKey(row) },
      lost.pressed ? el("b", {}, "Your answer was not recorded.") : null,
      el("span", {}, actor(row.answerer), " answered this decision ", when(row.answered_at, ui),
        lost.pressed ? ", before you pressed Record answer. You chose " + lost.choice + "." : " while you were typing. ",
        lost.pressed ? null : el("b", {}, "Your answer was not recorded.")),
      lost.choice === "" && !lost.reason ? null : el("div", { class: "decision-unsent", "data-unsent": true },
        lost.choice === "" ? null : el("p", {}, lost.choice), lost.reason ? el("p", { class: "muted" }, lost.reason) : null)),
    el("div", { class: "answer-line" }, el("span", {}, "Answer"),
      el("span", { class: typeof row.answer === "string" && row.answer.includes("\n") ? "ans ans-multi" : "ans" }, row.answer),
      el("span", { class: "muted" }, type), el("span", { class: "muted" }, "by"), actor(row.answerer),
      el("span", { class: "muted" }, when(row.answered_at, ui))),
    row.reason ? el("div", { class: "answer-line why" }, "“", row.reason, "”") : null,
    answeredOptions(row),
  ];
}

function answeredOptions(row) {
  const labels = row.options.map((label, index) => [index + 1, label]);
  if (row.chosen_option !== null && row.chosen_option > labels.length) labels.push([row.chosen_option, row.answer]);
  if (!labels.length) return null;
  return el("ol", { class: "answer-options" }, labels.map(([number, label]) => el("li", { "data-option-number": number },
    el("span", { class: "option-label" }, label), number === row.chosen_option ? el("span", { class: "chosen" }, "Chosen") : null)));
}

function createDecisionCard(ui, initial, { context, open, onConflict, retain }) {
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
  let expandedDesc = null;
  let expandedOptions = null;
  let lost = null;
  let busy = false;
  let missed = null;
  let kept = false;
  let reopening = null;

  const showDialog = () => ui.dialogs.openDecision({ project: row.project, id: row.id });
  const report = (error) => {
    if (!ui.api.isError(error, null)) throw error;
    return operationError("Ori did not read " + row.id + ".", error);
  };

  async function expand(button, field, apply) {
    button.disabled = true;
    const start = row;
    try {
      const detail = await ui.api.call(SHOW_TASK, taskArgs(start));
      const value = await fullField(ui, start, detail, field);
      if (row === start) apply(value);
    } catch (error) {
      if (row === start) button.after(report(error));
    } finally {
      button.disabled = false;
    }
  }

  function renderHead() {
    const id = el("span", { class: "id" }, row.id);
    const desc = row.desc ? Array.from(row.desc) : [];
    const cut = expandedDesc === null && (desc.length > TEXT_LIMIT || open && desc.length === TEXT_LIMIT);
    const expandContext = (event) => expand(event.currentTarget, DESC_FIELD, (value) => {
      expandedDesc = value;
      renderHead();
      head.querySelector(".dd").focus();
    });
    head.replaceChildren(el("div", { class: "who-line" },
      open ? el("button", { type: "button", class: "decision-open", "aria-label": "Open decision " + row.id,
        "data-focus": "decision:" + JSON.stringify([row.project, row.id]), onClick: showDialog }, id) : id,
      contextLine(ui, row, context)),
    el("div", { class: "decision-state" }, statusChip(ui.vocabulary, row, { fit: true }),
      open ? el("button", { type: "button", class: "btn small", "data-focus": "decision-inspect:" + decisionKey(row),
        onClick: showDialog }, "Inspect") : null),
    el("div", { class: "decision-asked" }, "Asked by ", actor(row.asker), " · ", when(row.created_at, ui)),
    el("h3", { id: titleId }, row.title));
    if (desc.length || expandedDesc !== null) {
      const prose = renderMarkdown(expandedDesc ?? desc.slice(0, TEXT_LIMIT).join(""));
      if (cut) {
        const tail = prose.lastElementChild;
        (tail?.matches("p") ? tail : prose).append("… ",
          el("button", { type: "button", class: "link-btn", "data-focus": "decision-context:" + decisionKey(row),
            onClick: expandContext }, "Show the full context"));
      }
      head.append(el("div", { class: "dd", tabindex: "-1" }, prose));
    }
  }

  function closeReopenReview() {
    if (panel.contains(card.ownerDocument.activeElement)) actions.querySelector("[data-focus^='decision-reopen:']")?.focus();
    if (reopening.form.closest(LAYER) !== null) reopening.draft.discard();
    reopening.form.remove();
    reopening = null;
  }

  function reopenReview() {
    if (reopening !== null) {
      reopening.reason.focus();
      return;
    }
    const reason = el("textarea", { rows: 1, name: "reason", "aria-label": "Reason (optional, recorded in history)",
      placeholder: "Optional reason (recorded in history)" });
    const errors = el("div", { class: "decision-errors" });
    const submit = el("button", { type: "submit", class: "btn you", "data-write": true }, "Reopen decision");
    const cancel = el("button", { type: "button", class: "btn", "data-panel-cancel": "", onClick: closeReopenReview }, "Cancel");
    const form = el("form", { class: "decision-form confirm", "data-reopen-review": true },
      el("b", { role: "status" }, "Reopen " + row.id + "? The recorded answer stays in the history."),
      reason, errors, el("div", { class: "row-btns" }, submit, cancel));
    bindSubmitShortcut(form);
    const key = submissionKey(form);
    reopening = { form, reason, draft: ui.drafts.track(form) };
    form.addEventListener("submit", async (event) => {
      event.preventDefault();
      if (await reopenDecision(ui, row, submit, errors, key, reason.value.trim()) && reopening?.form === form) closeReopenReview();
    });
    panel.append(form);
    reason.focus();
  }

  function customAnswer() {
    return el("button", { type: "button", class: "btn", "data-write": true, "data-option": WRITTEN,
      onClick: (event) => pick(WRITTEN, "", event.currentTarget) }, "Write custom answer");
  }

  function renderActions() {
    if (selected === null && row.resolution === ANSWERED) {
      panel.querySelector("[data-options-changed]")?.remove();
      const reopen = el("button", { class: "btn small", type: "button", "data-write": true,
        "data-focus": "decision-reopen:" + decisionKey(row), onClick: reopenReview }, "Reopen decision");
      actions.replaceChildren(el("div", {}, el("div", { class: "decision-answer" }, answerLine(ui, row, lost)),
        !open || row.archived || row.ancestor_historical ? null : reopen,
        !kept ? null : el("button", { type: "button", class: "btn small", "data-focus": "decision-dismiss:" + decisionKey(row), onClick: () => {
          kept = false;
          ui.live.reloadView();
        } }, "Dismiss card")));
      return;
    }
    if (selected === null && (row.archived || row.ancestor_historical)) {
      actions.replaceChildren();
      return;
    }
    if (row.options_total === 0) {
      actions.replaceChildren();
      if (selected === null) pick(WRITTEN, "", null);
      return;
    }
    const available = expandedOptions ?? row.options.slice(0, OPTION_LIMIT);
    const extra = expandedOptions === null ? row.options_total - available.length : 0;
    const expandOptions = (event) => expand(event.currentTarget, OPTIONS_FIELD, (value) => {
      expandedOptions = value;
      renderActions();
      actions.querySelector('[data-option="' + (available.length + 1) + '"]').focus();
    });
    function option(index, label, detail, className) {
      return el("button", { type: "button", class: className, "data-write": true, "data-option": index,
        "aria-pressed": String(selected?.index === index), onClick: (event) => pick(index, label, event.currentTarget) },
        label, detail, el("span", { class: "opt-state" }, "Selected"));
    }
    actions.replaceChildren(el("div", { class: "opts", role: "group", "aria-label": "Answer options for " + row.id },
      available.map((label, index) => option(index + 1, label,
        index === 0 ? el("span", { class: "rec", title: "Recommended", "aria-label": "Recommended" }, el("span", {}, "Recommended")) : null, "opt")),
      extra > 0 ? el("button", { type: "button", class: "opt write", "data-focus": "decision-options:" + decisionKey(row),
        onClick: expandOptions },
        "Show " + extra + " more options") : null,
      selected !== null ? null : el("div", { class: "decision-entry" },
        el("button", { type: "button", class: "btn you", disabled: true }, "Record answer"),
        customAnswer())));
  }

  function pick(index, label, button) {
    if (busy || selected?.index === index) return;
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
    const cancel = el("button", { type: "button", class: "btn", "data-panel-cancel": "", onClick: () => {
      if (busy) return;
      selected.draft.discard();
      removePanel();
      renderActions();
      const control = actions.querySelector('[data-option="' + index + '"]');
      if (control !== null) control.focus();
    } }, "Cancel");
    const entry = el("label", {}, "Your answer", answerBox);
    const toggle = el("button", { type: "button", class: "btn", "data-toggle-written": "", onClick: () => {
      if (busy) return;
      entry.hidden = !entry.hidden;
      answerBox.disabled = entry.hidden;
      submit.disabled = entry.hidden || !answerBox.value.trim();
      toggle.textContent = entry.hidden ? "Write custom answer" : "Back to options";
      if (entry.hidden) actions.querySelector("[data-option]").focus();
      else answerBox.focus();
    } }, "Back to options");
    const truncated = Array.from(label).length === OPTION_PREVIEW_CHARS;
    const confirmation = el("b", { role: "status", class: truncated ? null : "sr" }, label);
    const form = el("form", { class: button === null ? "decision-form" : "decision-form confirm" },
      written ? entry : truncated ? el("div", {}, confirmation, " will be recorded as your answer.") : confirmation,
      reason, errors,
      el("div", { class: "row-btns" }, submit, written ? (row.options_total ? toggle : null) : customAnswer(), button === null ? null : cancel));
    if (written) {
      submit.disabled = !answerBox.value.trim();
      answerBox.addEventListener("input", () => { submit.disabled = !answerBox.value.trim(); });
    }
    bindSubmitShortcut(form);
    selected = { index, label, answerBox, reason, confirmation, written, submit, errors, text: () => answerBox.value.trim(),
      why: () => reason.value.trim(), draft: ui.drafts.track(form) };
    if (dirty) selected.draft.markDirty();
    actions.querySelector(".decision-entry")?.remove();
    panel.replaceChildren(form);
    for (const option of actions.querySelectorAll("[data-option]")) {
      option.setAttribute("aria-pressed", String(option === button));
    }
    if (button !== null) (written ? answerBox : reason).focus();
    if (!written) {
      selected.options = expandedOptions ?? optionValues(row);
      checkOptions(selected, row, selected.options);
    }
    const key = submissionKey(form);

    form.addEventListener("submit", async (event) => {
      event.preventDefault();
      if (busy || submit.disabled || !panel.contains(form)) return;
      const answer = written ? answerBox.value.trim() : index;
      if (answer === "") {
        answerBox.focus();
        return;
      }
      const why = reason.value.trim();
      const args = { ...taskArgs(row), answer, author: { kind: "owner" } };
      if (why) args.reason = why;
      args.request_key = key.forRequest(ANSWER, args);
      busy = true;
      form.setAttribute("aria-busy", "true");
      submit.setAttribute("aria-disabled", "true");
      answerBox.readOnly = true;
      reason.readOnly = true;
      try {
        let result;
        try {
          if (written) result = await ui.api.call(ANSWER, args);
          else {
            const original = await selected.options;
            let conflict = null;
            for (let attempt = 1; ; attempt += 1) {
              const detail = await ui.api.call(SHOW_TASK, taskArgs(row));
              if (conflict && (detail.resolution === ANSWERED || detail.archived || detail.ancestor_historical)) throw conflict;
              const current = await fullField(ui, row, detail, OPTIONS_FIELD);
              if (!card.isConnected || !validateOptions(selected, original, current)) return;
              if (attempt > ANSWER_ATTEMPTS) throw conflict;
              try {
                result = await ui.api.call(ANSWER, { ...args, if_revision: detail.revision });
                break;
              } catch (error) {
                if (!ui.api.isError(error, CONFLICT) || error.detail?.current_revision === undefined) throw error;
                conflict = error;
              }
            }
          }
        } catch (error) {
          if (!ui.api.isError(error, CONFLICT)) throw error;
          missed = null;
          const current = await readDecision(ui, row);
          if (!card.isConnected) return;
          if (current.row.resolution !== ANSWERED) throw error;
          const recorded = current.row;
          const committed = ownAnswer(recorded, selected);
          settleAnswered(recorded, committed ? null : { choice: pendingChoice(), reason: selected.why(), pressed: true });
          if (committed) ui.toast('Recorded "' + recorded.answer + '" for ' + row.id + ".");
          if (onConflict !== null) onConflict(recorded);
          return;
        }
        missed = null;
        kept = Boolean(retain);
        const inLayer = form.closest(LAYER) !== null;
        if (inLayer) {
          selected.draft.clear();
          removePanel();
        }
        ui.toast('Recorded "' + result.answer + '" for ' + row.id + ".");
        if (inLayer) {
          try {
            const recorded = (await readDecision(ui, row)).row;
            update(recorded);
            if (onConflict !== null) onConflict(recorded);
          } catch (error) {
            if (!ui.api.isError(error, null)) throw error;
            actions.replaceChildren();
            panel.replaceChildren(report(error));
          }
        }
      } catch (error) {
        if (!ui.api.isError(error, null)) throw error;
        errors.replaceChildren(operationError("Ori did not record an answer for " + row.id + ".", error));
      } finally {
        busy = false;
        if (missed !== null) {
          const next = missed;
          missed = null;
          update(next);
        }
        form.removeAttribute("aria-busy");
        submit.removeAttribute("aria-disabled");
        reason.readOnly = false;
        answerBox.readOnly = false;
      }
    });
  }

  /** True when the recorded answer is the owner's own choice: the option index, or the written text. */
  function ownAnswer(recorded, pending) {
    return recorded.answerer.kind === "owner" && (pending.written
      ? recorded.chosen_option === null && recorded.answer === pending.text()
      : recorded.chosen_option === pending.index);
  }

  function pendingChoice() {
    if (!selected.written) return "option " + selected.index + " “" + selected.label + "”";
    const text = selected.text();
    return text ? "“" + text + "”" : "";
  }

  /** The answered row replaces the selection; `choice` is the owner's lost answer when another answer won. */
  function settleAnswered(recorded, choice) {
    lost = choice;
    selected.draft.discard();
    removePanel();
    update(recorded);
    if (choice !== null) card.querySelector("[data-answer-conflict]").focus();
  }

  function removePanel() {
    if (panel.contains(card.ownerDocument.activeElement)) {
      const target = card.querySelector(".decision-open") ?? card;
      if (target === card) card.setAttribute("tabindex", "-1");
      target.focus();
    }
    selected = null;
    panel.replaceChildren();
    for (const option of actions.querySelectorAll("[data-option]")) option.setAttribute("aria-pressed", "false");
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

  function optionValues(source) {
    if (source.options.length === source.options_total &&
        source.options.every(label => Array.from(label).length < OPTION_PREVIEW_CHARS)) return source.options;
    return fullOptions(source);
  }

  function fullOptions(source) {
    return ui.api.call(SHOW_TASK, taskArgs(source)).then(detail => fullField(ui, source, detail, OPTIONS_FIELD));
  }

  async function checkOptions(choice, source, values) {
    choice.submit.disabled = true;
    let original, current;
    try {
      [original, current] = await Promise.all([choice.options, values]);
    } catch (error) {
      if (selected === choice && row === source) choice.errors.replaceChildren(report(error));
      return;
    }
    if (selected !== choice || row !== source) return;
    if (validateOptions(choice, original, current)) {
      choice.label = original[choice.index - 1];
      choice.confirmation.textContent = choice.label;
      choice.submit.disabled = false;
    }
  }

  function validateOptions(choice, original, current) {
    const label = original[choice.index - 1];
    const matches = label === choice.label || (Array.from(choice.label).length === OPTION_PREVIEW_CHARS &&
      label !== undefined && label.startsWith(choice.label));
    if (matches && original.length === current.length &&
        original.every((value, index) => value === current[index])) return true;
    const reason = choice.why();
    choice.draft.discard();
    removePanel();
    expandedOptions = current;
    renderActions();
    const notice = el("div", { class: "refusal decision-conflict", role: "alert", tabindex: "-1",
      "data-options-changed": true }, "The options changed. Choose an answer again.");
    if (reason) notice.append(el("div", {}, reason));
    panel.prepend(notice);
    notice.focus();
    return false;
  }

  function update(next) {
    // An answered row never shows beside a live confirm panel (2.1).
    if (next.resolution === ANSWERED && row.resolution !== ANSWERED && selected !== null) {
      if (busy) missed = next;
      else if (ui.drafts.dirty(panel) && !ownAnswer(next, selected)) {
        settleAnswered(next, { choice: pendingChoice(), reason: selected.why(), pressed: false });
      } else settleAnswered(next, null);
      return;
    }
    if (busy && selected !== null) {
      missed = next;
      return;
    }
    const control = card.contains(card.ownerDocument.activeElement) ? card.ownerDocument.activeElement : null;
    const focused = focusedControl(control);
    if (row.revision !== next.revision) {
      expandedDesc = null;
      expandedOptions = null;
    }
    if (next.resolution !== ANSWERED) { lost = null; kept = false; }
    if (selected?.written && !row.options_total && (next.options_total || next.archived || next.ancestor_historical) && !ui.drafts.dirty(panel)) {
      selected.draft.discard();
      removePanel();
    }
    row = next;
    if (reopening !== null && next.resolution !== ANSWERED) closeReopenReview();
    renderHead();
    if (selected === null || selected.written) renderActions();
    else checkOptions(selected, row, optionValues(row));
    if (control !== null && !control.isConnected) {
      const same = focused === null ? undefined
        : [...card.querySelectorAll("[" + focused.name + "]")].find((item) => item.getAttribute(focused.name) === focused.value);
      const target = same ?? card.querySelector(".decision-open") ?? card;
      if (target === card) card.setAttribute("tabindex", "-1");
      target.focus({ preventScroll: true });
    }
  }

  update(initial);
  return { el: card, key: decisionKey(initial), update, reopen: reopenReview, dirty: () => ui.drafts.dirty(card), kept: () => kept || (retain && busy), conflict: () => lost !== null };
}

async function reopenDecision(ui, row, button, errors, key, why) {
  if (button.ariaBusy === "true") return false;
  button.ariaBusy = "true";
  button.ariaDisabled = "true";
  errors.replaceChildren();
  const request = { ...taskArgs(row), author: { kind: "owner" }, if_revision: row.revision, ...why ? { reason: why } : {} };
  try {
    await ui.api.call("task_reopen", { ...request, request_key: key.forRequest("task_reopen", request) });
    key.clear();
    ui.toast("Reopened " + row.id + ".");
    await ui.live.refresh();
    return true;
  } catch (error) {
    if (!ui.api.isError(error, null)) throw error;
    errors.replaceChildren(operationError("Ori did not reopen " + row.id + ".", error));
    return false;
  } finally {
    button.removeAttribute("aria-busy");
    button.removeAttribute("aria-disabled");
  }
}

export function decisionCard(ui, row, options) {
  return createDecisionCard(ui, row, options);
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

export function mountDecisions(ui, root, route) {
  const project = route.project;
  const view = el("section", { class: "decisions-view", "data-view": project === null ? "decisions" : null });
  const errors = el("div", { class: "decision-read-errors" });
  const unavailable = el("div", { class: "decision-unavailable" });
  const list = el("div", { class: "decision-list" });
  const more = el("div", { class: "decision-more" });
  let currentScope = scopeOf(route);
  let pages = 1;
  let restore = true;
  let sequence = 0;
  let disposed = false;
  let projects = [];
  const groups = new Map();
  const choose = (scope, button) => {
    if (scope === currentScope) return;
    const current = ui.router.route();
    if (ui.router.go({ ...current, filters: { ...current.filters, scope } }, { replace: false })) {
      const next = root.querySelector('[data-scope="' + scope + '"]');
      if (next !== button) next.focus();
    }
  };
  const filter = el("input", { type: "search", class: "ctrl-input", placeholder: "Filter decision ID or question",
    "aria-label": "Filter decisions", onInput: () => {
      clear.hidden = !filter.value && currentScope === OPEN;
      pages = 1;
      sequence += 1;
      ui.live.reloadView();
    } });
  const counts = new Map(Object.keys(SCOPES).map((key) => [key, el("span", { class: "tabcount", hidden: true })]));
  function showCount(scope, count, partial) {
    const badge = counts.get(scope);
    badge.hidden = count === null;
    badge.textContent = count === null ? "" : String(count) + (partial ? "+" : "");
    badge.title = partial ? count + " loaded, more available" : "";
  }
  const buttons = Object.entries(SCOPES).map(([scope, label]) => el("button", { type: "button",
    "data-scope": scope, "data-focus": "decision-scope:" + scope, "aria-pressed": String(scope === currentScope),
    onClick: (event) => choose(scope, event.currentTarget) }, label, counts.get(scope)));
  const clear = el("button", { type: "button", "data-clear-filters": true, hidden: currentScope === OPEN, class: "link-btn",
    onClick: () => {
      filter.value = "";
      if (currentScope !== OPEN) choose(OPEN, clear);
      else {
        filter.dispatchEvent(new filter.ownerDocument.defaultView.Event("input", { bubbles: true }));
        filter.focus();
      }
    } }, "Clear filters");
  const load = el("button", { type: "button", class: "btn", "data-focus": "decision-load-more", onClick: () => {
    if (load.getAttribute("aria-disabled") === "true") return;
    load.setAttribute("aria-disabled", "true");
    pages += 1;
    ui.router.remember({ pages });
    ui.live.reloadView().finally(() => load.removeAttribute("aria-disabled"));
  } }, "Load more");
  more.hidden = true;
  more.append(load);
  if (project === null) {
    view.append(el("div", { class: "page-head" }, el("div", {}, el("h1", {}, "Decisions"),
      el("div", { class: "sub" }, el("span", {}, "Answer agent questions inline or reopen past decisions"),
        zoneLabel(ui.clock)))), errors);
  }
  view.append(el("div", { class: "decision-tools" }, el("div", { class: "seg decision-segments", role: "group", "aria-label": "Show" }, buttons), filter, clear), unavailable, list, more);
  root.replaceChildren(view);

  function scopeOf(next) {
    return Object.hasOwn(SCOPES, next.filters.scope) ? next.filters.scope : OPEN;
  }

  return {
    update(next) {
      const scope = scopeOf(next);
      if (scope === currentScope) return true;
      currentScope = scope;
      clear.hidden = !filter.value && currentScope === OPEN;
      restore = true;
      sequence += 1;
      for (const key of [ANSWERED, ALL]) counts.get(key).hidden = true;
      groups.clear();
      list.replaceChildren();
      more.hidden = true;
      for (const button of buttons) button.setAttribute("aria-pressed", String(button.dataset.scope === scope));
      ui.live.reloadView();
      return true;
    },
    async refresh(change) {
      if (restore) {
        pages = ui.router.memory()?.pages ?? 1;
        restore = false;
      }
      const version = sequence;
      const args = { ...(project === null ? { all: true } : { project }), state: currentScope === ALL ? "any" : currentScope,
        limit: PAGE_SIZE, ...filter.value.trim() ? { text: filter.value.trim() } : {} };
      const rows = [];
      let cursor = null;
      // A change between two pages makes the cursor stale: the load restarts from the first page.
      for (let restart = 0, read = 0; ; restart += 1) {
        rows.length = 0;
        cursor = null;
        read = 0;
        try {
          do {
            const page = await ui.api.call(LIST, cursor === null ? args : { ...args, cursor });
            rows.push(...page.items);
            cursor = page.next_cursor;
            read += 1;
          } while (cursor !== null && read < pages && version === sequence && !disposed);
          break;
        } catch (error) {
          if (!ui.api.isError(error, CURSOR_STALE) || restart === STALE_RESTARTS) throw error;
        }
      }
      if (disposed || version !== sequence || !change.canApply()) return;
      projects = change.overview.status.projects;
      const projectEntry = project === null ? null : projects.find((entry) => entry.project === project);
      const totalOpen = project === null ? change.overview.status.counts.open_decisions
        : projectEntry && !projectEntry.error && typeof projectEntry.open_decisions === "number"
          ? projectEntry.open_decisions : null;
      const filtered = Boolean(filter.value.trim());
      const loaded = (state) => rows.filter((row) => row.resolution === state).length;
      const morePages = cursor !== null;
      const all = currentScope === ALL;
      const open = filtered ? loaded(OPEN) : totalOpen;
      showCount(OPEN, filtered && currentScope === ANSWERED ? null : open, filtered && morePages);
      if (all || currentScope === ANSWERED) showCount(ANSWERED, loaded(ANSWERED), morePages);
      if (all) showCount(ALL, rows.length, morePages);
      else if (!filtered && open !== null) {
        if (currentScope === OPEN) {
          const page = await ui.api.call(LIST, { ...args, state: ANSWERED });
          if (disposed || version !== sequence || !change.canApply()) return;
          showCount(ANSWERED, page.items.length, page.next_cursor !== null);
          showCount(ALL, open + page.items.length, page.next_cursor !== null);
        } else showCount(ALL, open + rows.length, morePages);
      } else {
        showCount(ALL, null, false);
        if (currentScope === OPEN) showCount(ANSWERED, null, false);
      }
      const paths = project === null ? projects.map((row) => row.project) : [project];
      for (const path of groups.keys()) if (!paths.includes(path)) paths.push(path);
      const sections = [];
      for (const path of paths) {
        const mine = rows.filter((row) => row.project === path);
        let group = groups.get(path);
        if (group === undefined) {
          if (!mine.length) continue;
          const panel = el("div", { class: "panel", "data-list": "items" });
          group = { panel, handles: new Map(),
            section: el("section", { class: "decision-group", "data-project": path }, panel) };
          groups.set(path, group);
        }
        group.handles = keepCards(group.panel, group.handles, mine,
          (row) => decisionCard(ui, row, { context: project === null, open: true, onConflict: null }));
        if (group.handles.size === 0) {
          groups.delete(path);
          continue;
        }
        const entry = projects.find((item) => item.project === path);
        const name = ui.projects.name(path);
        group.section.setAttribute("aria-label", currentScope === OPEN && entry && !entry.error
          ? name + " · " + entry.open_decisions + " open decisions" : name);
        sections.push(group.section);
      }
      if (project === null) {
        errors.replaceChildren(...projectReadErrors(ui, projects, () => projects));
        unavailable.replaceChildren(...unavailableMark(projects));
      }
      arrangeChildren(list, sections.length ? sections : [el("p", { class: "muted decision-empty" }, filter.value ? "No matching decisions." : currentScope === ANSWERED
        ? "No answered decisions yet." : "No open decisions. Agents ask here when they need you.")]);
      more.hidden = cursor === null;
    },
    dispose() {
      disposed = true;
      root.replaceChildren();
    },
  };
}

export function decisionInspector(ui, initial, changed) {
  const errors = el("div", { class: "decision-errors" });
  const entries = el("ul", { class: "decision-history" });
  const historyDetails = disclosure([ico("chevronRight"), "History"], entries);
  historyDetails.className = "decision-disclosure";
  const card = createDecisionCard(ui, initial, { context: false, open: false, onConflict(row) {
    renderHistory(row);
    changed(row);
  } });
  let current = initial;
  function renderHistory(row) {
    current = row;
    const entry = (by, at, text) => el("li", {}, actor(by), when(at, ui), el("span", { class: "what" }, text));
    entries.replaceChildren(entry(row.asker, row.created_at, "Asked with " + (row.options_total || "no") + " options"));
    if (row.resolution === ANSWERED) entries.append(entry(row.answerer, row.answered_at, "Answered " + row.answer));
  }
  renderHistory(initial);
  return {
    error: errors, el: card.el, history: historyDetails,
    update(row) {
      if (current.revision === row.revision) return;
      card.update(row);
      renderHistory(row);
    },
    reopen: card.reopen,
    write() {
      const field = card.el.querySelector('[name="answer"]');
      if (field?.disabled) card.el.querySelector("[data-toggle-written]").click();
      else if (field !== null) field.focus();
      else card.el.querySelector('[data-option="0"]').click();
    },
  };
}
