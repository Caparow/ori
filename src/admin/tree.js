// Project task tree: rows with fixed marker columns, expansion, selection, keyboard, filter and paging.
import { formatTagPill, tagPicker, toggleTag, routeTags } from "/admin/tags.js";
import { button, childProgress, el, flowHints, flowIndicator, flowTooltip, focusControl, INPUT_DEBOUNCE_MS, inputWithClear, needsInput, statusChip, statusOptions, taskFlow, taskTags } from "/admin/dom.js";
import { listPaging, readListPages } from "/admin/paging.js";
import { createSwimlanes, projectLanes } from "/admin/swimlanes.js";
import { createTaskTable } from "/admin/task_table.js";
import { createSelection, emptySelection } from "/admin/selection.js";

export const PROJECT_TASK_FILTERS = Object.freeze({ prefix: "p", segment: "filter", search: "q" });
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

function needs(row) {
  return row.type !== DECISION && row.needs_input === true;
}

export function maxIdWidth(rows) {
  return rows.length ? Math.max(...rows.map((row) => row.id.length)) + "ch" : null;
}

/** Successive pages can repeat an ancestor as context. Keep its first position and matched data. */
export function taskRows(items) {
  const rows = new Map();
  for (const row of items) {
    const key = row.project + "\n" + row.id;
    if (!rows.has(key) || !row.context) rows.set(key, row);
  }
  return [...rows.values()];
}

/** nodes are the Tag chip and its popover; sync shows a changed selection without closing the popover. */
function treeTagFilter(ui, scope, selected, focus, choose) {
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
    picker = tagPicker({ api: ui.api }, { ...scope, exclude_decisions: true }, selected, choose);
    panel.replaceChildren(picker.el);
  });
  return { nodes: [chip, panel], sync, isOpen: () => panel.matches(":popover-open") };
}

const PHONE_TAGS = "(max-width: 520px)";
function treePill(tag, phone) {
  return formatTagPill(tag, phone ? null : { tabindex: "-1" });
}

function inlineTags(row, phone) {
  return [
    row.tags.slice(0, 2).map(tag => treePill(tag, phone)),
    row.tags.length > 2 ? el("span", { class: "task-tag-more", title: row.tags.map(tag => "#" + tag).join(" ") },
      "+" + (row.tags.length - 2)) : null,
  ];
}

export function phoneTags(win) {
  return win.matchMedia(PHONE_TAGS);
}

function watchTreeTags(root) {
  const media = phoneTags(root.ownerDocument.defaultView);
  const sync = () => {
    for (const node of root.querySelectorAll(".tree-rows .task-tag, .swim-card .task-tag, .task-table .task-tag")) {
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
export function treeRows(ui, rows, { project, expanded, selection, returningToTree, phone, tagFilterOpen, onActivate, onTagClick, bulk }) {
  const depths = new Map();
  const branches = new Map();
  const items = new Map();
  const parents = new Map();
  for (const row of rows) {
    const above = depths.get(row.parent);
    const depth = above === undefined ? 0 : above + 1;
    depths.set(row.id, depth);
    if (above !== undefined) parents.set(row.id, row.parent);
    items.set(row.id, rowItem(ui, row, depth, project, phone, bulk.check(row)));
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
  const { hint, describe } = flowHints(group, ".row", ".row", tagFilterOpen);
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
    bulk.sync();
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
    if (event.altKey || event.metaKey || event.ctrlKey || event.target.closest("a, button.task-tag, .bulk-check")) return;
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
  if (returningToTree && state.selection !== null && items.get(state.selection).hidden) {
    let id = parents.get(state.selection);
    while (items.get(id).hidden) id = parents.get(id);
    select(items.get(id), false);
  } else mark();
  return group;
}

function rowItem(ui, row, depth, project, phone, check) {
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
  check, el("span", { class: "cell" }, disc,
    el("span", { class: "rowmain" },
      el("span", { class: "row-key" }, el("span", { class: "id" }, row.id),
        el("button", { class: "flow-info", type: "button", tabindex: "-1", "aria-label": stateText }, marker)),
      el("span", { class: "title", title: row.title }, row.title))),
  el("span", { class: "row-secondary" },
    el("span", { class: "meta" },
      inlineTags(row, phone),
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

export function taskFilterKeys({ prefix, segment, search }) {
  return [segment, search, ...["type", "status", "flow", "tag", "root"].map(key => prefix + key)];
}

/** The tree toolbar, route changes and lifetime of a page request. */
export function taskTreeControls(ui, root, route, config) {
  const { scope, limit, prefix, segment, search, textFocus, segmentFocus, focus, target } = config;
  const win = root.ownerDocument.defaultView;
  const unwatchTags = watchTreeTags(root);
  const paging = listPaging({ api: ui.api, reloadView: ui.live.reloadView, remember: ui.router.remember }, config.errorTitle, { catchInitial: false });
  const types = Object.fromEntries(Object.entries(ui.vocabulary.kinds).filter(([key]) => key !== DECISION));
  const flows = Object.fromEntries(Object.entries(ui.vocabulary.flows).filter(([key]) => key !== NO_FLOW));
  function filtersOf({ filters }) {
    const option = (key, labels) => Object.hasOwn(labels, filters[prefix + key]) ? filters[prefix + key] : "";
    return {
      filter: Object.hasOwn(FILTER_VIEWS, filters[segment]) ? filters[segment] : DEFAULT_FILTER,
      text: filters[search] ?? "",
      type: option("type", types),
      status: option("status", ui.vocabulary.status),
      flow: option("flow", flows),
      tags: routeTags(filters[prefix + "tag"]),
      roots: filters[prefix + "root"] === "1",
    };
  }
  const query = filtersOf(route);
  const bulk = createSelection(ui, root, ui.taskView.selection ??= emptySelection(), null);
  let pages = 1;
  let first = true;
  let disposed = false;
  let typing = false;
  let generation = 0;
  let timer = 0;

  function cancelDebounce() {
    if (timer) win.clearTimeout(timer);
    timer = 0;
  }
  function invalidate() {
    paging.reset();
    cancelDebounce();
    generation += 1;
  }
  function change(key, value, replace) {
    const current = config.currentRoute(route);
    const filters = { ...current.filters };
    if (value) filters[key] = value;
    else delete filters[key];
    if (!typing) invalidate();
    return ui.router.go({ ...current, filters }, { replace });
  }
  function chooseFilter(key) {
    if (key === query.filter) return;
    if (change(segment, key === DEFAULT_FILTER ? "" : key, false) && (config.focusWithTagsOpen || !tagFilter.isOpen())) {
      focusControl(target, segmentFocus + key);
    }
  }
  function subfilter(key, value) {
    if (change(prefix + key, value, false) && !tagFilter.isOpen()) {
      focusControl(target, subfilters.hidden ? disclosure.dataset.focus : focus(prefix + key));
    }
  }
  function clearAllFilters() {
    const current = config.currentRoute(route);
    const filters = { ...current.filters };
    for (const key of taskFilterKeys(config)) delete filters[key];
    if (config.skipEmptyClear && Object.keys(filters).length === Object.keys(current.filters).length) return;
    invalidate();
    if (ui.router.go({ ...current, filters }, { replace: false })) focusControl(target, textFocus);
  }
  const clearText = () => change(search, "", true);
  const input = el("input", {
    type: "text", value: query.text, autocomplete: "off", placeholder: "Filter tasks…",
    "aria-description": FILTER_PLACEHOLDER, "aria-label": config.filterLabel,
    "data-focus": textFocus,
    onInput: () => {
      typing = true;
      try {
        change(search, input.value, true);
      } finally {
        typing = false;
      }
    },
  });
  const inputWrap = inputWithClear(input, clearText, { searchIcon: true });
  const show = el("div", { class: "seg", role: "group", "aria-label": "Show" }, Object.keys(FILTER_VIEWS).map(key =>
    el("button", { type: "button", "aria-pressed": String(key === query.filter),
      "data-focus": segmentFocus + key, onClick: () => chooseFilter(key) }, FILTER_LABELS[key])));
  function select(label, key, any, labels) {
    const control = el("select", { class: "ctrl-select", "data-focus": focus(prefix + key),
      onChange: () => subfilter(key, control.value) },
    Object.entries({ "": any, ...labels }).map(([value, text]) => el("option", { value, selected: value === query[key] }, text)));
    return el("label", {}, el("span", { class: "sr" }, label), control);
  }
  const clearButton = (focusKey) => el("button", { type: "button", class: "link-btn", "data-clear-filters": true,
    "data-focus": focusKey, onClick: clearAllFilters }, config.clearLabel);
  const clear = clearButton(config.clearFocus);
  const tagFilter = treeTagFilter(ui, { ...scope, view: FILTER_VIEWS[query.filter] }, query.tags,
    focus(prefix + "tag"), tags => subfilter("tag", tags.join(",")));
  const subfilters = el("div", { id: "task-subfilters", hidden: !ui.taskView.filtersOpen,
    class: scope.all ? "tree-subfilters workspace-task-filters" : "tree-subfilters",
    role: "group", "aria-label": "Task filters" },
    select("Status", "status", "All statuses", Object.fromEntries(statusOptions(ui.vocabulary))),
    select("Type", "type", "All types", types),
    select("Flow", "flow", "Any flow", flows), tagFilter.nodes,
    el("button", { type: "button", class: "filter-chip", "data-focus": focus(prefix + "root"),
      "aria-pressed": String(query.roots), onClick: () => subfilter("root", query.roots ? "" : "1") }, "Top-level only"));
  const disclosure = el("button", { type: "button", class: "btn", "data-task-filters": true,
    "data-focus": focus(prefix + "filters"), "aria-controls": subfilters.id, "aria-expanded": String(!subfilters.hidden),
    onClick() {
      ui.taskView.filtersOpen = subfilters.hidden;
      subfilters.hidden = !ui.taskView.filtersOpen;
      disclosure.setAttribute("aria-expanded", String(ui.taskView.filtersOpen));
    },
  });
  const onTagClick = tag => subfilter("tag", toggleTag(query.tags, tag).join(","));
  const options = {
    query, paging, bulk, onTagClick, tagFilterOpen: tagFilter.isOpen, workspace: scope.all === true,
    tags: row => inlineTags(row, phoneTags(win).matches),
    activate: config.activate, render: config.render,
  };
  const board = createSwimlanes(ui, root, options);
  let table = null;
  function renderFlat(container, footer, rows, selection, more, emptyText) {
    if (ui.taskView.mode === "table") {
      table ??= createTaskTable(ui, root, options);
      table.render(container, footer, rows, selection, more, emptyText);
    } else board.render(container, footer, [{ rows }], selection, more, emptyText);
  }
  let loadedOnce = false;
  function switchView(mode) {
    if (ui.taskView.mode === mode) return;
    ui.taskView.mode = mode;
    for (const choice of picker.children) choice.setAttribute("aria-pressed", String(choice.dataset.taskView === mode));
    board.reset();
    table?.reset();
    if (loadedOnce) {
      config.render(mode === "tree");
      bulk.sync();
      if (mode === "tree") {
        const selected = root.querySelector('[role="treeitem"][aria-selected="true"]');
        if (selected?.checkVisibility()) selected.focus();
      }
    }
  }
  const picker = el("div", { class: "seg task-view", role: "group", "aria-label": "Task view" },
    Object.entries({ tree: "Tree", table: "Table", kanban: "Kanban", swimlanes: "Swimlanes" }).map(([mode, label]) => el("button", {
      type: "button", "data-task-view": mode, "data-focus": "task-view:" + mode,
      "aria-pressed": String(ui.taskView.mode === mode), onClick: () => switchView(mode),
    }, label)));
  const actions = el("div", { class: "tree-actions" }, clear, bulk.select);
  const toolbar = el("div", { class: "tree-tools" }, inputWrap.wrap, show, disclosure,
    el("div", { class: "tree-end" }, actions, picker));
  function updateFilters() {
    const count = [query.status, query.type, query.flow, query.tags.length, query.roots].filter(Boolean).length;
    disclosure.textContent = count ? "Filters (" + count + ")" : "Filters";
    clear.hidden = !(query.filter !== DEFAULT_FILTER || query.text || count);
  }
  updateFilters();

  function load(count) {
    const text = query.text.trim();
    const args = {
      ...scope, view: FILTER_VIEWS[query.filter], exclude_decisions: true, include_status_history: true, limit,
      ...text ? { text } : {},
      ...query.type ? { type: query.type } : {},
      ...query.status ? { status: query.status } : {},
      ...query.flow ? { flow_state: query.flow } : {},
      ...query.tags.length ? { tag: query.tags } : {},
      ...query.roots ? { root: true } : {},
      ...!query.roots && forcedOpen(query) ? { tree_context: true } : {},
    };
    return readListPages(ui.api, "task_list", args, count, () => true);
  }

  function view(restore, apply) {
    function restoreMemory() {
      const memory = ui.router.memory();
      pages = typing ? 1 : memory?.pages ?? 1;
      restore(memory, typing);
      if (typing) ui.router.remember({ pages });
    }
    return {
      restoreFocus(key, target) {
        return board.restoreFocus(key, target) || table?.restoreFocus(key, target);
      },
      shortcut(key) {
        if (key !== "x") return false;
        if (!clear.hidden) clearAllFilters();
        return true;
      },
      update(next) {
        const incoming = filtersOf(next);
        if (incoming.filter !== query.filter || incoming.type !== query.type || incoming.status !== query.status ||
          incoming.flow !== query.flow || incoming.roots !== query.roots) {
          invalidate();
          return false;
        }
        route = next;
        if (incoming.text === query.text && incoming.tags.join() === query.tags.join()) return true;
        Object.assign(query, incoming);
        bulk.loading(true);
        tagFilter.sync(query.tags);
        if (input.value !== query.text) {
          input.value = query.text;
          inputWrap.sync();
        }
        restoreMemory();
        updateFilters();
        invalidate();
        if (typing) {
          timer = win.setTimeout(() => {
            timer = 0;
            if (!disposed) ui.live.reloadView();
          }, INPUT_DEBOUNCE_MS);
        } else ui.live.reloadView();
        return true;
      },
      async refresh(change) {
        if (first) {
          first = false;
          restoreMemory();
        }
        cancelDebounce();
        const gen = generation;
        const loaded = await paging.read(change, pages, load);
        if (disposed || gen !== generation || !change.canApply() || !paging.accept(loaded)) return;
        pages = loaded.pages;
        loadedOnce = true;
        apply(loaded, change);
        bulk.refresh();
        if (loaded.more && loaded.cursor === null && board.isConnected()) board.announceCompletion();
      },
      dispose() {
        disposed = true;
        bulk.dispose();
        unwatchTags();
        board.reset();
        table?.reset();
        invalidate();
        root.replaceChildren();
      },
    };
  }
  return { toolbar, subfilters, bulk, query, paging, view, clearText, clearButton, clearAllFilters, chooseFilter,
    tagFilterOpen: tagFilter.isOpen, onTagClick, board, renderFlat };
}

export function forcedOpen(query) {
  return Boolean(query.text.trim() || (!query.roots && (query.type || query.status || query.flow || query.tags.length)));
}

/** A history snapshot sets the loaded parents once. Filtered toggles never use the unfiltered defaults. */
export function expandedBranches(rows, project, query, { remembered, overrides, saved }) {
  const parents = rows.filter((row) => row.has_children);
  const filtered = forcedOpen(query);
  if (!filtered && remembered !== null) {
    const ids = new Set(remembered.filter((ref) => ref.project === project).map((ref) => ref.id));
    for (const row of parents) overrides.set(row.id, ids.has(row.id));
  }
  if (query.roots) return new Set();
  return new Set(parents.filter((row) =>
    overrides.get(row.id) ?? (filtered || (saved[row.id] ?? row.status !== CLOSED))).map((row) => row.id));
}

/**
 * The project's Tasks tab: filter, subfilters, Open/All/Archived, the tree and its paging footer. Requests per
 * refresh: one task_list per loaded page.
 */
export function mountTree(ui, root, route) {
  const project = route.project;
  const controls = taskTreeControls(ui, root, route, {
    render, activate: onActivate,
    scope: { project }, limit: PAGE_LIMIT,
    ...PROJECT_TASK_FILTERS, currentRoute: current => current, skipEmptyClear: false,
    target: root.ownerDocument, textFocus: "tree-text", segmentFocus: FILTER_FOCUS, focusWithTagsOpen: true,
    focus: key => SUBFILTER_FOCUS + key, clearFocus: SUBFILTER_FOCUS + "clear",
    filterLabel: "Filter tasks", clearLabel: "Clear", errorTitle: "Ori did not read the task tree.",
  });
  const { paging, clearText, clearAllFilters, chooseFilter } = controls;
  const doc = root.ownerDocument;
  const win = doc.defaultView;
  const state = {
    query: controls.query,
    rows: [],
    cursor: null,
    overrides: new Map(),
    sessionOverrides: new Map(),
    expanded: new Set(),
    selection: null,
    memoryExpanded: null,
  };

  const expandAllBtn = el("button", {
    type: "button",
    class: "link-btn",
    "data-focus": SUBFILTER_FOCUS + "expand-all",
    hidden: true,
    onClick: () => toggleAllBranches(),
  }, "Collapse all");
  const tree = el("div", { class: "tree", role: "tree", "aria-label": ui.projects.name(project) + " tasks" });
  const contents = el("div", {}, tree);
  const foot = el("div", { class: "more-row" });
  root.replaceChildren(el("div", { class: "tree-panel", "data-component": "tree", "data-project": project },
    controls.toolbar, controls.subfilters, controls.bulk.bar,
    el("div", { class: "panel" }, contents, paging.failure, foot),
    el("div", { class: "subfilters-end" }, expandAllBtn)));

  function updateExpandAllButton() {
    const parents = state.query.roots ? [] : state.rows.filter((row) => row.has_children);
    expandAllBtn.hidden = parents.length === 0;
    const anyCollapsed = parents.some((row) => !state.expanded.has(row.id));
    expandAllBtn.textContent = anyCollapsed ? "Expand all" : "Collapse all";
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
    render(false);
    controls.bulk.sync();
    expandAllBtn.focus({ preventScroll: true });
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
      state.memoryExpanded = memory.expanded;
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
      ui.dialogs.openTask({ project, id: row.id, type: row.type });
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
    const parts = more ? [button("Load more", paging.loadMore, "btn small")] : [];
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

  function render(returningToTree) {
    const focused = tree.contains(doc.activeElement) ? doc.activeElement : null;
    state.expanded = expandedBranches(state.rows, project, state.query, {
      remembered: state.memoryExpanded,
      overrides: forcedOpen(state.query) ? state.sessionOverrides : state.overrides,
      saved: {},
    });
    state.memoryExpanded = null;
    if (!state.rows.some((row) => row.id === state.selection)) state.selection = null;
    if (ui.taskView.mode !== "tree") {
      expandAllBtn.hidden = true;
      const selection = { project, id: state.selection };
      if (ui.taskView.mode === "swimlanes") {
        controls.board.render(contents, foot, projectLanes(state.rows), selection, state.cursor !== null, emptyText);
      } else controls.renderFlat(contents, foot, state.rows, selection, state.cursor !== null, emptyText);
      return;
    }
    if (!tree.isConnected) contents.replaceChildren(tree);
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
        returningToTree,
        phone: phoneTags(win).matches,
        bulk: controls.bulk,
        tagFilterOpen: controls.tagFilterOpen,
        onActivate,
        onTagClick: controls.onTagClick,
      }));
    } else {
      tree.replaceChildren(el("div", { class: "empty-tree" }, emptyText()));
    }
    updateExpandAllButton();
    renderFoot();
    if (focused === null) return;
    if (!focusControl(tree, focused.dataset.focus)) tree.querySelector('[role=treeitem][tabindex="0"]')?.focus();
  }

  return controls.view((memory, typing) => {
    restoreExpansion(memory);
    if (!typing) restoreSelection(memory);
  }, loaded => {
    state.rows = taskRows(loaded.items);
    state.cursor = loaded.cursor;
    render(false);
  });
}
