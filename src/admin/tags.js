import { button, el, operationError } from "/admin/dom.js";
import { unavailableProjects } from "/admin/read_errors.js";

const TAG_FIX = "Use lowercase letters, digits, '.', '_' or '-' (1–48 chars), starting with a letter or digit.";

function normalizeTag(value) {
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
  return tags.length ? el("div", { class: "task-tags" }, tags.map(tag =>
    formatTagPill(tag, { onClick: () => choose(tag) }))) : null;
}

/** Load only when the picker opens. A superseded request only owns its detached element. */
export function tagPicker({ api }, scope, selected, choose, search = false) {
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
  api.call("task_tags", scope).then(({ items, unavailable }) => {
    partial = unavailable.length > 0;
    if (partial) picker.append(...unavailableProjects(unavailable, { prefix: "Partial tag counts · ", className: "hint" }));
    input.hidden = !search && items.length <= 8 && !input.value && input !== input.ownerDocument.activeElement;
    loaded = true;
    for (const { tag, count } of items) add(tag, count);
    update(selected);
  }, error => {
    if (!api.isError(error, null)) throw error;
    options.append(operationError("Ori could not list tags.", error));
  });
  return { el: picker, update };
}
