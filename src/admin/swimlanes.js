// Both scopes keep their existing query, selection and continuation.
import { childProgress, el, severityTag, statusChip, statusOptions } from "/admin/dom.js";
import { createTaskItems, parentRows, taskButtons, taskKey } from "/admin/task_items.js";

const TITLE = ".swim-card-open";
const STATUS = ".swim-narrow-btn";
const FOCUS = "swim:";
const GAP = 8;

/** Parents precede children. Recomputing families promotes a root when a later page brings its first match. */
export function projectLanes(rows) {
  const families = [];
  const byId = new Map();
  for (const row of rows) {
    let family = byId.get(row.parent);
    if (!family) {
      family = { root: row, rows: [] };
      families.push(family);
    }
    family.rows.push(row);
    byId.set(row.id, family);
  }
  const standalone = [];
  const lanes = [];
  for (const family of families) {
    if (family.rows.some(row => row !== family.root && !row.context)) lanes.push(family);
    else if (!family.root.context) standalone.push(family.root);
  }
  if (standalone.length) lanes.push({ root: null, rows: standalone });
  return lanes;
}

function navigate(cards, current, key, stacked) {
  if (key === "Home") return cards[0];
  if (key === "End") return cards.at(-1);
  const { status, lane } = current.dataset;
  if (key === "ArrowLeft" || key === "ArrowRight") {
    const first = new Map();
    for (const card of cards) {
      if (card.dataset.lane === lane && !first.has(card.dataset.status)) first.set(card.dataset.status, card);
    }
    const index = [...first.keys()].indexOf(status);
    return [...first.values()][index + (key === "ArrowRight" ? 1 : -1)] ?? current;
  }
  if (!["ArrowDown", "ArrowUp", "j", "k"].includes(key)) return null;
  const column = stacked ? cards : cards.filter(card => card.dataset.status === status);
  return column[column.indexOf(current) + (key === "ArrowDown" || key === "j" ? 1 : -1)] ?? current;
}

// Fit the whole card where possible, then its focused control. Spend only spare space on clearance.
function movement(start, end, low, high, control, card) {
  const bounds = card && card[high] - card[low] <= end - start + 0.5 ? card : control;
  const pad = Math.max(0, Math.min(GAP, (end - start - (bounds[high] - bounds[low])) / 2));
  if (bounds[low] < start + pad) return bounds[low] - start - pad;
  return Math.max(0, Math.min(bounds[high] - end + pad, bounds[low] - start - pad));
}

function reveal(target, scroll, bar) {
  const doc = target.ownerDocument;
  const viewport = doc.documentElement;
  const win = doc.defaultView;
  const pageStart = parseFloat(win.getComputedStyle(viewport).scrollPaddingTop);
  const lane = target.closest(".swim-lane");
  const heading = lane && !target.closest(".swim-lane-head") ? lane.querySelector(".swim-lane-head") : null;
  const clearance = bar.offsetHeight + (heading ? heading.offsetHeight : 0);
  const card = target.closest(".swim-card");
  const rect = () => card ? card.getBoundingClientRect() : null;
  const nested = win.getComputedStyle(scroll).overflowY === "auto";
  if (nested) {
    const port = scroll.getBoundingClientRect();
    if (card) scroll.scrollLeft += movement(port.left, port.left + scroll.clientWidth, "left", "right", target.getBoundingClientRect(), rect());
    scroll.scrollTop += movement(port.top + clearance, port.top + scroll.clientHeight, "top", "bottom", target.getBoundingClientRect(), rect());
  }
  const start = pageStart + (nested ? 0 : clearance);
  const end = viewport.clientHeight - parseFloat(win.getComputedStyle(viewport).scrollPaddingBottom);
  win.scrollBy(0, movement(start, end, "top", "bottom", target.getBoundingClientRect(), rect()));
  if (nested) {
    const clip = Math.ceil(pageStart - bar.getBoundingClientRect().top);
    const bounds = rect() ?? target.getBoundingClientRect();
    if (clip > 0 && bounds.bottom + clip <= end) win.scrollBy(0, -clip);
  }
}

function cardNode(vocabulary, row, above, lane, tags, projectName, check) {
  const { title, dot, link } = taskButtons(vocabulary, row, above, projectName, FOCUS + taskKey(row),
    { class: "swim-card-open", "data-lane": lane }, { class: "swim-parent-btn" });
  title.firstElementChild.className = "swim-card-title";
  if (link) link.lastElementChild.className = "swim-parent-title";
  const rejected = row.status === "closed" && row.disposition === "rejected";
  const progress = childProgress(row);
  const severity = row.severity ? severityTag(row.severity) : null;
  if (severity) severity.prepend(el("span", { class: "sr" }, "Severity: "));
  const article = el("article", { class: "swim-card", "data-task-id": row.id, "data-project": row.project },
    projectName ? el("span", { class: "swim-card-project" }, projectName) : null,
    el("div", { class: "swim-card-top" }, check,
      el("span", { class: "swim-card-id" }, el("span", { class: "id" }, row.id), dot),
      rejected ? el("span", { class: "swim-top-end" }, statusChip(vocabulary, row)) : null),
    title, link,
    progress || severity || row.tags.length ? el("div", { class: "swim-card-foot" }, progress, severity, tags(row)) : null);
  return { article, title, link, row, above };
}

export function createSwimlanes(ui, root, options) {
  const { query, paging, tags, workspace, activate } = options;
  const { vocabulary } = ui;
  const doc = root.ownerDocument;
  const folded = new Set();
  const panel = el("div", { class: "swim-panel" });
  const scroll = el("div", { class: "swim-scroll" });
  const narrow = el("div", { class: "swim-narrow-bar", role: "group", "aria-label": "Focus status" });
  const headings = el("div", { class: "swim-col-heads" });
  const board = el("div", { class: "swim-board" });
  const load = el("button", { type: "button", class: "btn small swim-load", "data-focus": FOCUS + "load",
    onClick: paging.loadMore }, "Load more");
  const loadStatus = el("div", { class: "sr", role: "status", "aria-atomic": "true" });
  panel.append(scroll, loadStatus);
  scroll.append(board);
  let pill = "";
  let narrowLayout = false;
  let count = 0;
  const cards = createTaskItems(root, panel, load, options, {
    item: ".swim-card", title: TITLE, prefix: FOCUS,
    navigate: (titles, current, key) => navigate(titles, current, key, narrowLayout),
    reveal(target) {
      if (!narrow.contains(target)) reveal(target, scroll, narrowLayout ? narrow : headings);
    },
    anchor(delta) {
      if (!panel.classList.contains("kanban")) return;
      const win = doc.defaultView;
      if (win.getComputedStyle(scroll).overflowY === "auto") scroll.scrollTop += delta;
      else win.scrollBy(0, delta);
    },
  });

  function announceCompletion() {
    if (cards.hasStop()) return;
    const status = pill ? vocabulary.status[pill].toLowerCase() + " " : "";
    loadStatus.textContent = "All " + count + " tasks loaded. 0 " + status + "tasks visible.";
  }

  function showPill() {
    for (const option of narrow.children) {
      const pressed = option.dataset.status === pill;
      option.setAttribute("aria-pressed", String(pressed));
      if (pressed && narrowLayout) {
        const port = narrow.getBoundingClientRect();
        const bounds = option.getBoundingClientRect();
        narrow.scrollLeft += Math.min(0, bounds.left - port.left) + Math.max(0, bounds.right - port.right);
      }
    }
    let found = false;
    for (const lane of board.querySelectorAll(".swim-lane, .swim-board > .swim-grid")) {
      const cells = lane.querySelectorAll(".swim-cell");
      let matching = false;
      for (const cell of cells) {
        const show = (!pill || cell.dataset.status === pill) && cell.hasAttribute("data-populated");
        cell.classList.toggle("swim-narrow-hide", !show);
        cell.querySelector(".swim-cell-subhead").classList.toggle("is-shown", !pill);
        if (show) matching = true;
      }
      lane.classList.toggle("swim-narrow-hide", cells.length > 0 && !matching);
      if (matching) found = true;
    }
    const empty = board.querySelector(".swim-narrow-empty");
    if (empty) {
      empty.classList.toggle("is-shown", Boolean(pill) && !found);
      empty.textContent = pill ? "No " + vocabulary.status[pill].toLowerCase() + " tasks in loaded rows. Choose another status or All." : "";
    }
    cards.syncStop();
    options.bulk.sync();
    if (cards.hasStop()) loadStatus.textContent = "";
  }

  function resize() {
    narrowLayout = narrow.checkVisibility();
    if (!narrowLayout) pill = "";
    showPill();
    const target = doc.activeElement;
    if (target && panel.contains(target) && target.closest(".swim-card") && target.matches(":focus-visible") && target.checkVisibility()) {
      reveal(target, scroll, narrowLayout ? narrow : headings);
    }
  }
  const observer = new doc.defaultView.ResizeObserver(resize);
  narrow.addEventListener("click", event => {
    const option = event.target.closest(STATUS);
    if (!option) return;
    loadStatus.textContent = "";
    pill = option.dataset.status;
    showPill();
  });

  panel.addEventListener("click", event => {
    if (event.target.closest(".swim-lane-head .disc")) cards.syncStop();
  });

  function familyHeader(row, grid, label, name) {
    const key = row ? FOCUS + taskKey(row) : FOCUS + "standalone";
    const button = el("button", {
      type: "button", class: "disc", "aria-controls": grid.id, "data-focus": key + ":toggle",
      onClick: () => {
        if (grid.hidden) folded.delete(key);
        else folded.add(key);
        sync();
        options.bulk.sync();
      },
    });
    function sync() {
      grid.hidden = folded.has(key);
      button.textContent = grid.hidden ? "▸" : "▾";
      button.setAttribute("aria-expanded", String(!grid.hidden));
      button.setAttribute("aria-label", (grid.hidden ? "Expand " : "Collapse ") + (row ? row.id : name));
    }
    sync();
    const link = row ? el("button", {
      type: "button", class: "swim-root-link" + (row.context ? " context" : ""), "data-focus": key + ":root",
      title: "Open " + row.id + ": " + row.title,
      onClick: () => {
        cards.select(row);
        activate(row, "open");
      },
    }, el("span", { class: "id" }, row.id), el("span", { class: "swim-root-title" }, row.title)) : el("b", {}, name);
    return el("div", { class: "swim-root-head" }, button, link,
      row?.context ? el("span", { class: "swim-context-pill" }, "context") : null,
      el("span", { class: "swim-lane-meta" }, row ? childProgress(row) : null, el("span", { class: "swim-root-count" }, label)));
  }

  function render(container, footer, lanes, selection, more, emptyText) {
    loadStatus.textContent = "";
    const previous = cards.beforeRender();
    const kanban = ui.taskView.mode === "kanban";
    panel.classList.toggle("kanban", kanban);
    const { scrollLeft, scrollTop } = scroll;
    const statuses = statusOptions(vocabulary).filter(([key]) => query.filter !== "open" || key !== "closed");
    const totals = new Map(statuses.map(([key]) => [key, 0]));
    const countText = count => count + (more ? "+" : "");
    const filtered = query.type || query.status || query.flow || query.tags.length || query.roots;
    const label = count => more || query.text.trim() ? countText(count) + " shown" :
      filtered ? count + " matching" : count + (count === 1 ? " task" : " tasks");
    const statusName = key => [el("span", { "aria-hidden": "true" }, vocabulary.statusGlyphs[key]), vocabulary.status[key]];
    const entries = [];
    const sections = lanes.map((lane, index) => {
      const above = parentRows(lane.rows);
      const matches = lane.rows.filter(row => !row.context);
      const grid = el("div", { class: "swim-grid", id: "swim-grid-" + index });
      if (matches.length) {
        for (const [key] of statuses) {
          const column = matches.filter(row => row.status === key);
          totals.set(key, totals.get(key) + column.length);
          const cell = el("div", { class: "swim-cell", "data-status": key, "data-populated": column.length > 0,
            role: "group", "aria-label": vocabulary.status[key] + ", " + column.length + (column.length === 1 ? " task" : " tasks") },
            el("div", { class: "swim-cell-subhead", "data-status": key },
              el("span", { class: "swim-col-label" }, statusName(key)), el("span", {}, column.length)));
          for (const row of column) {
            const projectName = kanban && workspace ? ui.projects.name(row.project) : null;
            const card = cardNode(vocabulary, row, above(row), index, tags, projectName, options.bulk.check(row));
            entries.push(card);
            cell.append(card.article);
          }
          grid.append(cell);
        }
      }
      if (kanban) return grid;
      const count = label(matches.length);
      const name = lane.header ? lane.name : lane.root ? lane.root.id + " " + lane.root.title :
        query.roots ? "Top-level tasks" : "Standalone tasks";
      const head = lane.header ? lane.header(grid, count) : familyHeader(lane.root, grid, count, name);
      head.classList.add("swim-lane-head");
      return el("section", { class: "swim-lane", "data-project": lane.project ?? lane.rows[0].project,
        "aria-label": name }, head, lane.warning, matches.length ? grid : null);
    });

    function tally(count, className) {
      return el("span", { class: className, title: more ? count + " loaded, more pages available" : null },
        countText(count), el("span", { class: "sr" }, more ? " loaded, more pages available" : count === 1 ? " task" : " tasks"));
    }
    function statusButton(key, name, count) {
      return el("button", { type: "button", class: "swim-narrow-btn", "data-status": key,
        "data-focus": FOCUS + "status:" + key }, name, tally(count, "swim-pill-count"));
    }
    count = entries.length;
    narrow.replaceChildren(statusButton("", "All", count),
      ...statuses.map(([key]) => statusButton(key, statusName(key), totals.get(key))));
    headings.replaceChildren(...statuses.map(([key]) => el("div", {
      class: "swim-col-head", "data-status": key, "data-zero": totals.get(key) === 0,
    }, el("span", { class: "swim-col-label" }, statusName(key)), tally(totals.get(key), "swim-col-count"))));
    scroll.dataset.cols = statuses.length;
    board.style.setProperty("--swim-cols", statuses.length);
    board.replaceChildren(narrow, headings, ...sections,
      count ? el("div", { class: "empty-tree swim-narrow-empty" }) :
        el("div", { class: "empty-tree" }, more ? "No matching tasks in loaded rows." : emptyText()));
    if (!panel.isConnected) container.replaceChildren(panel);
    observer.observe(panel);
    footer.hidden = !count && !more;
    footer.replaceChildren(...(more ? [load] : []), el("span", {}, countText(count) + " shown" + (more ? "." : ", all loaded."),
      el("span", { class: "kbd-hint" }, " Use ↑ ↓ ← → to move, Space for flow, Enter to open.")));
    resize();
    scroll.scrollTo(scrollLeft, scrollTop);
    cards.render(entries, selection, more, previous);
  }

  function reset() {
    observer.disconnect();
    folded.clear();
    cards.reset();
    pill = "";
    board.replaceChildren();
  }
  return { render, reset, restoreFocus: cards.restoreFocus, announceCompletion, isConnected: () => panel.isConnected };
}
