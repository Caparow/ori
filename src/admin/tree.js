// Project task tree: rows with fixed marker columns, expansion, selection, keyboard, filter and paging.
import { formatTagPill, tagPicker, toggleTag, routeTags, positionFlowHint, button, childProgress, el, flowIndicator, flowTooltip, focusControl, INPUT_DEBOUNCE_MS, inputWithClear, needsInput, readLeadingPages, statusChip, statusOptions, taskFlow, taskTags } from "/admin/dom.js";

const PAGE_LIMIT = 256;
const FILTER_VIEWS = Object.freeze({ open: "current", all: "all", archived: "archived" });
const FILTER_LABELS = Object.freeze({ open: "Open", all: "All", archived: "Archived" });
const NO_FLOW = "absent";
const HINT_PAGE_FRACTION = 0.9;
const DEFAULT_FILTER = "open";
const EXPANDED_KEY = "tree.expanded";
const SELECTION_KEY = "tree.selection";
const ROW_FOCUS = "tree:";
const FILTER_FOCUS = "tree-filter:";
const SUBFILTER_FOCUS = "tree-subfilter:";
const FILTER_PLACEHOLDER = "Filter by ID, title, description, requirements, tags or notes";
const CLOSED = "closed";
const DECISION = "decision";
const ACTIONS = Object.freeze({ select: "select", toggle: "toggle", open: "open" });

/** The filter of a route: open, all or archived. */
function filterOf(route) {
  const value = route.filters.filter;
  return Object.hasOwn(FILTER_VIEWS, value) ? value : DEFAULT_FILTER;
}

function textOf(route) {
  return route.filters.q ?? "";
}

function subfiltersOf(ui, route) {
  const f = route.filters;
  return {
    filter: filterOf(route),
    text: textOf(route),
    type: f.ptype && f.ptype !== DECISION && Object.hasOwn(ui.vocabulary.kinds, f.ptype) ? f.ptype : "",
    status: f.pstatus && Object.hasOwn(ui.vocabulary.status, f.pstatus) ? f.pstatus : "",
    flow: f.pflow && f.pflow !== NO_FLOW && Object.hasOwn(ui.vocabulary.flows, f.pflow) ? f.pflow : "",
    tags: routeTags(f.ptag),
    roots: f.proot === "1",
  };
}

function needs(row) {
  return row.type !== DECISION && row.needs_input === true;
}

export function maxIdWidth(rows) {
  return rows.length ? Math.max(...rows.map((row) => row.id.length)) + "ch" : null;
}

/** nodes are the Tag chip and its popover; sync shows a changed selection without closing the popover. */
export function treeTagFilter(ui, scope, selected, focus, choose) {
  const panel = el("div", { class: "tag-popover", popover: "auto" });
  const chip = el("button", { type: "button", class: "filter-chip tag-filter", "data-focus": focus });
  let picker = null;
  function sync(tags) {
    selected = tags;
    const label = tags.length === 1 ? "#" + tags[0] : tags.length;
    chip.textContent = label ? "Tag: " + label : "Tag";
    chip.setAttribute("aria-pressed", String(tags.length > 0));
    picker?.update(tags);
  }
  sync(selected);
  chip.popoverTargetElement = panel;
  panel.addEventListener("beforetoggle", event => {
    if (event.newState !== "open") return;
    picker = tagPicker(ui, { ...scope, exclude_decisions: true }, selected, choose);
    panel.replaceChildren(picker.el);
  });
  return { nodes: [chip, panel], sync, isOpen: () => panel.matches(":popover-open") };
}

const PHONE_TAGS = "(max-width: 520px)";
function treePill(tag, phone) {
  return formatTagPill(tag, phone ? null : { tabindex: "-1" });
}

export function phoneTags(win) {
  return win.matchMedia(PHONE_TAGS);
}

export function watchTreeTags(root) {
  const media = phoneTags(root.ownerDocument.defaultView);
  const sync = () => {
    for (const node of root.querySelectorAll(".tree-rows .task-tag")) {
      node.replaceWith(treePill(node.dataset.taskTag, media.matches));
    }
  };
  media.addEventListener("change", sync);
  return () => media.removeEventListener("change", sync);
}

/**
 * Rows of one project's tree in task_list order (a parent before its children).
 * `expanded` is a Set of IDs that this function changes in place when a branch is toggled;
 * `selection` is the selected ID or null; `phone` selects the non-interactive tags of the narrow layout;
 * tagFilterOpen() reports an open Tag popover, which hovering must not close. onActivate(row, action) reports "select", "toggle" and "open".
 * Returns the `role=group` element holding the rows; collapsed branches stay in it, hidden. The last visible row
 * carries `data-last`, which removes its separator.
 */
export function treeRows(ui, rows, { project, expanded, selection, phone, tagFilterOpen, onActivate, onTagClick }) {
  const depths = new Map();
  const branches = new Map();
  const items = new Map();
  const parents = new Map();
  for (const row of rows) {
    const above = depths.get(row.parent);
    const depth = above === undefined ? 0 : above + 1;
    depths.set(row.id, depth);
    if (above !== undefined) parents.set(row.id, row.parent);
    items.set(row.id, rowItem(ui, row, depth, project, phone));
  }
  const group = el("div", {
    class: "tree-rows",
    role: "group",
    "data-component": "tree-rows",
    "data-project": project,
    "data-list": "items",
  });
  for (const row of rows) {
    const target = branches.get(row.parent) ?? group;
    const item = items.get(row.id);
    if (row.has_children) {
      const branch = el("div", { class: "tree-branch" }, item,
        el("span", { class: "guide", "aria-hidden": "true", style: { "--d": String(depths.get(row.id)) } }));
      branches.set(row.id, branch);
      target.append(branch);
    } else target.append(item);
  }
  const hint = el("div", { class: "flow-hint", popover: "auto", role: "tooltip" });
  const hide = () => { if (hint.matches(":popover-open")) hint.hidePopover(); };
  let hovering = false;
  function describe(item, hover) {
    hovering = hover;
    const button = item.querySelector(".flow-info");
    hide();
    hint.textContent = item.getAttribute("aria-description");
    button.after(hint);
    hint.showPopover({ source: button });
    positionFlowHint(hint);
    hint.scrollTop = 0;
  }
  group.addEventListener("focusin", (event) => {
    if (event.target.matches(".row:focus-visible")) describe(event.target, false);
  });
  group.addEventListener("focusout", hide);
  group.addEventListener("pointerover", (event) => {
    const button = event.target.closest(".flow-info");
    if (event.pointerType === "mouse" && button && !button.contains(event.relatedTarget) && !tagFilterOpen() &&
      !(button === hint.previousElementSibling && hint.matches(":popover-open"))) describe(button.closest(".row"), true);
  });
  group.addEventListener("pointerout", (event) => {
    if (event.pointerType !== "mouse" || !hovering || !hint.matches(":popover-open")) return;
    const button = hint.previousElementSibling;
    const inside = target => hint.contains(target) || button.contains(target);
    if (inside(event.target) && !inside(event.relatedTarget)) hide();
  });
  hint.addEventListener("mousedown", event => event.preventDefault());
  const state = { selection: items.has(selection) ? selection : null };
  const byItem = new Map(rows.map((row) => [items.get(row.id), row]));
  const shown = () => [...items.values()].filter((item) => !item.hidden);

  function layout() {
    let last = null;
    for (const row of rows) {
      const owner = parents.get(row.id);
      const item = items.get(row.id);
      item.hidden = owner !== undefined && (items.get(owner).hidden || !expanded.has(owner));
      item.toggleAttribute("data-last", false);
      if (!item.hidden) last = item;
      if (row.has_children) {
        const open = String(expanded.has(row.id));
        item.setAttribute("aria-expanded", open);
        const disc = item.querySelector(".disc");
        disc.setAttribute("aria-expanded", open);
        disc.textContent = expanded.has(row.id) ? "▾" : "▸";
        disc.setAttribute("aria-label", (expanded.has(row.id) ? "Collapse " : "Expand ") + row.id);
      }
    }
    last?.toggleAttribute("data-last", true);
  }

  /** Selection and the one visible tab stop. */
  function mark() {
    const visible = shown();
    const selected = state.selection === null ? null : items.get(state.selection);
    const focusable = selected !== null && !selected.hidden ? selected : visible[0] ?? null;
    for (const item of items.values()) {
      item.setAttribute("aria-selected", String(item === selected));
      item.setAttribute("tabindex", item === focusable ? "0" : "-1");
    }
  }

  function select(item, focus) {
    const row = byItem.get(item);
    if (state.selection !== row.id) {
      state.selection = row.id;
      mark();
      onActivate(row, ACTIONS.select);
    }
    if (focus) item.focus();
  }

  function toggle(row) {
    if (expanded.has(row.id)) expanded.delete(row.id);
    else expanded.add(row.id);
    layout();
    // A selection inside the collapsed branch moves to the branch's row.
    const selected = state.selection === null ? null : items.get(state.selection);
    if (selected !== null && selected.hidden) select(items.get(row.id), selected === group.ownerDocument.activeElement);
    mark();
    onActivate(row, ACTIONS.toggle);
  }

  group.addEventListener("click", (event) => {
    if (event.target.closest("a, .flow-hint")) return;
    const item = event.target.closest("[role=treeitem]");
    if (item === null || !items.has(item.dataset.taskId)) return;
    const row = byItem.get(item);
    if (event.target.closest(".flow-info")) {
      select(item, true);
      describe(item, false);
      return;
    }
    const tag = event.target.closest("button.task-tag");
    if (tag) return onTagClick(tag.dataset.taskTag);
    const disc = event.target.closest("button.disc") !== null;
    if (disc && row.has_children) toggle(row);
    select(item, true);
    if (disc) return;
    onActivate(row, ACTIONS.open);
  });
  group.addEventListener("keydown", (event) => {
    // Modified keys belong to the browser, for example Alt+← and Cmd+← for Back.
    if (event.altKey || event.metaKey || event.ctrlKey || event.target.closest("a, button.task-tag")) return;
    const item = event.target.closest("[role=treeitem]");
    if (item === null || !items.has(item.dataset.taskId)) return;
    const row = byItem.get(item);
    if ((event.key === "PageUp" || event.key === "PageDown") && item.contains(hint) &&
      hint.matches(":popover-open") && hint.scrollHeight > hint.clientHeight) {
      event.preventDefault();
      hint.scrollTop += (event.key === "PageUp" ? -1 : 1) * Math.floor(hint.clientHeight * HINT_PAGE_FRACTION);
      return;
    }
    const visible = shown();
    const index = visible.indexOf(item);
    const owner = parents.get(row.id);
    let target = null;
    switch (event.key) {
      case "ArrowDown":
      case "j":
        target = visible[index + 1] ?? null;
        break;
      case "ArrowUp":
      case "k":
        target = visible[index - 1] ?? null;
        break;
      case "Home":
        target = visible[0];
        break;
      case "End":
        target = visible.at(-1);
        break;
      case "ArrowRight":
        if (row.has_children && !expanded.has(row.id)) toggle(row);
        else if (row.has_children) target = visible[index + 1] ?? null;
        break;
      case "ArrowLeft":
        if (row.has_children && expanded.has(row.id)) toggle(row);
        else if (owner !== undefined) target = items.get(owner);
        break;
      case " ":
        select(item, true);
        break;
      case "Enter":
        onActivate(row, ACTIONS.open);
        break;
      default:
        return;
    }
    event.preventDefault();
    if (target !== null) select(target, true);
    if (target === item || event.key === " ") describe(item, false);
  });
  layout();
  mark();
  return group;
}

function rowItem(ui, row, depth, project, phone) {
  const flow = taskFlow(row);
  const { marker, label } = flowIndicator(ui.vocabulary.flows, flow);
  const stateText = flowTooltip(ui.vocabulary.flows, flow, label);
  const disc = row.has_children
    ? el("button", { type: "button", class: "disc", tabindex: "-1" })
    : el("span", { class: "disc leaf", "aria-hidden": "true" }, "·");
  return el("div", {
    class: "row" + (row.status === CLOSED ? " closed" : "") + (row.context ? " context" : ""),
    role: "treeitem",
    "aria-level": String(depth + 1),
    "aria-description": stateText,
    "data-task-id": row.id,
    "data-focus": ROW_FOCUS + project + "#" + row.id,
    style: { "--d": String(depth) },
  },
  el("span", { class: "cell" }, disc,
    el("span", { class: "rowmain" },
      el("span", { class: "row-key" }, el("span", { class: "id" }, row.id),
        el("button", { class: "flow-info", type: "button", tabindex: "-1", "aria-label": stateText }, marker)),
      el("span", { class: "title", title: row.title }, row.title))),
  el("span", { class: "row-secondary" },
    el("span", { class: "meta" },
      row.tags?.slice(0, 2).map(tag => treePill(tag, phone)),
      row.tags?.length > 2 ? el("span", { class: "task-tag-more", title: row.tags.map(tag => "#" + tag).join(" ") },
        "+" + (row.tags.length - 2)) : null,
      childProgress(row), taskTags(ui.vocabulary, row),
      needs(row) ? needsInput() : null),
    statusChip(ui.vocabulary, { status: row.status, type: row.type, resolution: null, disposition: row.disposition })));
}

function validMap(value, check) {
  return value !== null && typeof value === "object" && !Array.isArray(value) && Object.values(value).every(check);
}

export function readExpansion(storage) {
  const expanded = storage.read(EXPANDED_KEY);
  return validMap(expanded, (overrides) => validMap(overrides, (open) => typeof open === "boolean"))
    ? expanded : {};
}

export function writeExpansion(storage, project, overrides) {
  storage.write(EXPANDED_KEY, { ...readExpansion(storage), [project]: overrides });
}

function storedSelections(storage) {
  const selections = storage.read(SELECTION_KEY);
  const selected = validMap(selections, (id) => typeof id === "string") ? selections : {};
  return selected;
}

/**
 * The project's Tasks tab: filter, subfilters, Open/All/Archived, the tree and its paging footer. Requests per
 * refresh: one task_list per loaded page.
 */
export function mountTree(ui, root, route) {
  const project = route.project;
  const unwatchTags = watchTreeTags(root);
  const doc = root.ownerDocument;
  const win = doc.defaultView;
  const state = {
    route,
    query: subfiltersOf(ui, route),
    rows: [],
    cursor: null,
    pages: 1,
    overrides: new Map(),
    sessionOverrides: new Map(),
    expanded: new Set(),
    selection: null,
    memoryExpanded: null,
    first: true,
    disposed: false,
    requestGen: 0,
    debounceTimer: 0,
    typing: false,
  };

  function cancelDebounce() {
    if (state.debounceTimer) {
      win.clearTimeout(state.debounceTimer);
      state.debounceTimer = 0;
    }
  }

  function invalidate() {
    cancelDebounce();
    state.requestGen += 1;
  }

  function treeContext(query) {
    return !query.roots && Boolean(query.type || query.status || query.flow || query.tags.length);
  }

  function forcedOpen(query) {
    return Boolean(query.text.trim()) || treeContext(query);
  }

  const input = el("input", {
    type: "text",
    value: state.query.text,
    placeholder: "Filter tasks…",
    "aria-description": FILTER_PLACEHOLDER,
    "aria-label": "Filter tasks",
    "data-focus": "tree-text",
    autocomplete: "off",
    onInput: () => {
      const filters = { ...state.route.filters, q: input.value };
      if (!input.value) delete filters.q;
      state.typing = true;
      try {
        ui.router.go({ ...state.route, filters }, { replace: true });
      } finally {
        state.typing = false;
      }
    },
  });
  const inputWrap = inputWithClear(input, clearText, { searchIcon: true });

  const show = el("div", { class: "seg", role: "group", "aria-label": "Show" }, Object.keys(FILTER_VIEWS).map((key) =>
    el("button", {
      type: "button",
      "aria-pressed": String(key === state.query.filter),
      "data-focus": FILTER_FOCUS + key,
      onClick: () => chooseFilter(key),
    }, FILTER_LABELS[key])));

  const typeLabels = Object.fromEntries(Object.entries(ui.vocabulary.kinds).filter(([key]) => key !== DECISION));
  function subfilterSelect(label, key, any, labels, current) {
    const control = el("select", {
      class: "ctrl-select",
      "data-focus": SUBFILTER_FOCUS + key,
      onChange: () => changeSubfilter(key, control.value),
    }, Object.entries({ "": any, ...labels }).map(([value, text]) => el("option", { value, selected: value === current }, text)));
    return el("label", {}, el("span", { class: "sr" }, label), control);
  }
  const clearBtn = el("button", {
    type: "button",
    class: "link-btn",
    "data-focus": SUBFILTER_FOCUS + "clear", "data-clear-filters": true,
    onClick: () => clearAllFilters(),
  }, "Clear");
  const expandAllBtn = el("button", {
    type: "button",
    class: "link-btn",
    "data-focus": SUBFILTER_FOCUS + "expand-all",
    hidden: true,
    onClick: () => toggleAllBranches(),
  }, "Collapse all");
  const tagFilter = treeTagFilter(ui, { project, view: FILTER_VIEWS[state.query.filter] }, state.query.tags,
    SUBFILTER_FOCUS + "ptag", tags => changeSubfilter("ptag", tags.join(",")));
  const subfilters = el("div", { class: "tree-subfilters" },
    subfilterSelect("Status", "pstatus", "All statuses", Object.fromEntries(statusOptions(ui.vocabulary)), state.query.status),
    subfilterSelect("Type", "ptype", "All types", typeLabels, state.query.type),
    subfilterSelect("Flow", "pflow", "Any flow",
      Object.fromEntries(Object.entries(ui.vocabulary.flows).filter(([key]) => key !== NO_FLOW)), state.query.flow),
    tagFilter.nodes,
    el("button", {
      type: "button",
      class: "filter-chip",
      "data-focus": SUBFILTER_FOCUS + "proot",
      "aria-pressed": String(state.query.roots),
      onClick: () => changeSubfilter("proot", state.query.roots ? "" : "1"),
    }, "Top-level only"),
    clearBtn);

  const tree = el("div", { class: "tree", role: "tree", "aria-label": ui.projects.name(project) + " tasks" });
  const foot = el("div", { class: "more-row" });
  root.replaceChildren(el("div", { class: "tree-panel", "data-component": "tree", "data-project": project },
    el("div", { class: "tree-tools" }, inputWrap.wrap, show, subfilters),
    el("div", { class: "panel" }, tree, foot),
    el("div", { class: "subfilters-end" }, expandAllBtn)));
  updateClearButton();

  function updateClearButton() {
    const q = state.query;
    clearBtn.hidden = !(q.filter !== DEFAULT_FILTER || q.text || q.type || q.status || q.flow || q.tags.length || q.roots);
  }

  function updateExpandAllButton() {
    const parents = state.query.roots ? [] : state.rows.filter((row) => row.has_children);
    expandAllBtn.hidden = parents.length === 0;
    const anyCollapsed = parents.some((row) => !state.expanded.has(row.id));
    expandAllBtn.textContent = anyCollapsed ? "Expand all" : "Collapse all";
  }

  function chooseFilter(key) {
    if (key === state.query.filter) return;
    const filters = { ...state.route.filters, filter: key };
    if (key === DEFAULT_FILTER) delete filters.filter;
    invalidate();
    if (ui.router.go({ ...state.route, filters }, { replace: false })) focusControl(doc, FILTER_FOCUS + key);
  }

  function changeSubfilter(key, value) {
    const filters = { ...state.route.filters };
    if (value) filters[key] = value;
    else delete filters[key];
    invalidate();
    if (ui.router.go({ ...state.route, filters }, { replace: false }) && !tagFilter.isOpen()) {
      focusControl(doc, SUBFILTER_FOCUS + key);
    }
  }

  function clearText() {
    const filters = { ...state.route.filters };
    delete filters.q;
    invalidate();
    ui.router.go({ ...state.route, filters }, { replace: true });
  }

  function clearAllFilters() {
    const filters = { ...state.route.filters };
    for (const key of ["filter", "q", "ptype", "pstatus", "pflow", "ptag", "proot"]) delete filters[key];
    invalidate();
    if (ui.router.go({ ...state.route, filters }, { replace: false })) focusControl(doc, "tree-text");
  }

  function toggleAllBranches() {
    const parents = state.query.roots ? [] : state.rows.filter((row) => row.has_children);
    if (!parents.length) return;
    const target = parents.some((row) => !state.expanded.has(row.id));
    for (const row of parents) {
      if (target) state.expanded.add(row.id);
      else state.expanded.delete(row.id);
      if (forcedOpen(state.query)) state.sessionOverrides.set(row.id, target);
      else state.overrides.set(row.id, target);
    }
    if (!forcedOpen(state.query)) persistExpansion();
    render();
    expandAllBtn.focus({ preventScroll: true });
  }

  function request(cursor, query) {
    const text = query.text.trim();
    return ui.api.call("task_list", {
      project,
      view: FILTER_VIEWS[query.filter],
      exclude_decisions: true,
      limit: PAGE_LIMIT,
      ...text ? { text } : {},
      ...query.type ? { type: query.type } : {},
      ...query.status ? { status: query.status } : {},
      ...query.flow ? { flow_state: query.flow } : {},
      ...query.tags.length ? { tag: query.tags } : {},
      ...query.roots ? { root: true } : {},
      ...treeContext(query) ? { tree_context: true } : {},
      ...cursor === null ? {} : { cursor },
    });
  }

  /** Load count pages from the start; a cursor made stale by a change between pages restarts the load. */
  async function load(count, query) {
    const { items, cursor, pages } = await readLeadingPages(ui.api, (from) => request(from, query), count, () => true);
    return { rows: items, cursor, pages };
  }

  /** Expansion of the loaded rows: every branch while text or context filter is set, else override or open-by-default. */
  function expansion() {
    if (state.query.roots) return new Set();
    const parents = state.rows.filter((row) => row.has_children);
    if (forcedOpen(state.query)) {
      return new Set(parents.filter((row) => state.sessionOverrides.has(row.id)
        ? state.sessionOverrides.get(row.id) : true).map((row) => row.id));
    }
    return new Set(parents.filter((row) => state.overrides.has(row.id)
      ? state.overrides.get(row.id) : row.status !== CLOSED).map((row) => row.id));
  }

  /** Once after the mount, field by field: the entry's memory (Back/Forward, reload), else the project's stored state. */
  function restore() {
    const memory = ui.router.memory();
    restoreExpansion(memory);
    restoreSelection(memory);
    return memory === null || memory.pages === null ? 1 : memory.pages;
  }

  function restoreSelection(memory) {
    const selection = memory?.selection;
    state.selection = selection?.project === project ? selection.id : storedSelections(ui.storage)[project] ?? null;
  }

  function restoreExpansion(memory) {
    state.sessionOverrides.clear();
    state.memoryExpanded = null;
    if (forcedOpen(state.query)) return;
    if (memory?.expanded) {
      state.memoryExpanded = new Set(memory.expanded.filter((ref) => ref.project === project).map((ref) => ref.id));
    } else {
      state.overrides = new Map(Object.entries(readExpansion(ui.storage)[project] ?? {}));
    }
  }

  function remember(fields) {
    ui.router.remember(fields);
  }

  function rememberExpansion() {
    remember({ expanded: [...state.expanded].map((id) => ({ project, id })) });
  }

  function persistExpansion() {
    writeExpansion(ui.storage, project, Object.fromEntries(state.overrides));
    rememberExpansion();
  }

  function onActivate(row, action) {
    if (action === ACTIONS.select) {
      state.selection = row.id;
      ui.storage.write(SELECTION_KEY, { ...storedSelections(ui.storage), [project]: row.id });
      remember({ selection: { project, id: row.id } });
    } else if (action === ACTIONS.toggle) {
      if (forcedOpen(state.query)) {
        state.sessionOverrides.set(row.id, state.expanded.has(row.id));
      } else {
        state.overrides.set(row.id, state.expanded.has(row.id));
        persistExpansion();
      }
      updateExpandAllButton();
      renderFoot();
    } else {
      ui.dialogs.openTask({ project, id: row.id });
    }
  }

  function renderFoot() {
    const group = tree.querySelector(".tree-rows");
    if (group === null) {
      foot.replaceChildren();
      foot.hidden = true;
      return;
    }
    const count = group.querySelectorAll("[role=treeitem]:not([hidden])").length;
    const more = state.cursor !== null;
    foot.hidden = false;
    const parts = more ? [button("Load more", () => loadMore(), "btn small")] : [];
    foot.replaceChildren(...parts,
      el("span", {}, count + " shown" + (more ? "" : ", all loaded") + ".",
        el("span", { class: "kbd-hint" }, " Use ",
          el("span", { class: "kbd" }, "↑"), " ", el("span", { class: "kbd" }, "↓"), " to move, ",
          el("span", { class: "kbd" }, "←"), " ", el("span", { class: "kbd" }, "→"), " to collapse or expand, ",
          el("span", { class: "kbd" }, "Enter"), " to open.")));
  }

  function emptyText() {
    const name = ui.projects.name(project);
    if (state.query.text.trim()) {
      return ["Nothing in " + name + " matches “" + state.query.text.trim() + "”. ",
        button("Clear the filter", clearText, "link-btn")];
    }
    if (state.query.type || state.query.status || state.query.flow || state.query.tags.length || state.query.roots) {
      return ["No tasks in " + name + " match these filters. ",
        button("Clear filters", clearAllFilters, "link-btn")];
    }
    if (state.query.filter === "archived") return ["No archived tasks in " + name + "."];
    if (state.query.filter === DEFAULT_FILTER) {
      return ["No open tasks. ", button("Show all tasks", () => chooseFilter("all"), "link-btn")];
    }
    return ["No tasks in " + name + "."];
  }

  function render() {
    const focused = tree.contains(doc.activeElement) ? doc.activeElement.closest("[role=treeitem]") : null;
    if (state.memoryExpanded !== null) {
      for (const row of state.rows.filter((r) => r.has_children)) {
        state.overrides.set(row.id, state.memoryExpanded.has(row.id));
      }
      state.memoryExpanded = null;
    }
    state.expanded = expansion();
    if (!state.rows.some((row) => row.id === state.selection)) state.selection = null;
    const idCol = maxIdWidth(state.rows);
    if (idCol) tree.style.setProperty("--id-col", idCol);
    else tree.style.removeProperty("--id-col");
    const rows = state.rows.map((row) => ({
      ...row,
      has_children: !state.query.roots && row.has_children,
      parent: state.query.roots ? null : row.parent,
    }));
    if (rows.length) {
      tree.replaceChildren(treeRows(ui, rows, {
        project,
        expanded: state.expanded,
        selection: state.selection,
        phone: phoneTags(win).matches,
        tagFilterOpen: tagFilter.isOpen,
        onActivate,
        onTagClick: tag => changeSubfilter("ptag", toggleTag(state.query.tags, tag).join(",")),
      }));
    } else {
      tree.replaceChildren(el("div", { class: "empty-tree" }, emptyText()));
    }
    updateExpandAllButton();
    renderFoot();
    if (focused === null) return;
    const again = [...tree.querySelectorAll("[role=treeitem]")].find((item) => item.dataset.taskId === focused.dataset.taskId);
    if (again !== undefined) again.focus();
  }

  async function reload(change) {
    cancelDebounce();
    const gen = state.requestGen;
    const query = { ...state.query };
    const loaded = await load(state.pages, query);
    if (gen !== state.requestGen || state.disposed || !change.canApply()) return;
    state.rows = loaded.rows;
    state.cursor = loaded.cursor;
    state.pages = loaded.pages;
    render();
  }

  /** One more page: the shell's queue runs refresh, which loads every page from the start. */
  function loadMore() {
    state.pages += 1;
    remember({ pages: state.pages });
    ui.live.reloadView();
  }

  return {
    update(next) {
      const incoming = subfiltersOf(ui, next);
      if (incoming.filter !== state.query.filter || incoming.type !== state.query.type ||
        incoming.status !== state.query.status || incoming.flow !== state.query.flow ||
        incoming.roots !== state.query.roots) {
        invalidate();
        return false;
      }
      state.route = next;
      if (incoming.text === state.query.text && incoming.tags.join() === state.query.tags.join()) return true;
      state.query = incoming;
      tagFilter.sync(incoming.tags);
      const memory = ui.router.memory();
      restoreExpansion(memory);
      if (!state.typing) restoreSelection(memory);
      if (input.value !== incoming.text) {
        input.value = incoming.text;
        inputWrap.sync();
      }
      updateClearButton();
      state.pages = state.typing ? 1 : memory?.pages ?? 1;
      if (state.typing) remember({ pages: 1 });
      invalidate();
      if (state.typing) {
        state.debounceTimer = win.setTimeout(() => {
          state.debounceTimer = 0;
          if (!state.disposed) ui.live.reloadView();
        }, INPUT_DEBOUNCE_MS);
      } else {
        ui.live.reloadView();
      }
      return true;
    },
    async refresh(change) {
      if (state.first) {
        state.first = false;
        state.pages = restore();
      }
      await reload(change);
    },
    dispose() {
      unwatchTags();
      state.disposed = true;
      invalidate();
      root.replaceChildren();
    },
  };
}
