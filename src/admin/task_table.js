import { el, severityTag, statusChip, statusOptions } from "/admin/dom.js";
import { createTaskItems, parentRows, taskButtons, taskKey } from "/admin/task_items.js";

const FOCUS = "table:";
const WORKSPACE_WIDTH = 900;
const PROJECT_WIDTH = 768;
const COLUMNS = Object.freeze({ title: "Task", project: "Project", status: "Status", severity: "Severity", assignee: "Assignee" });

function navigate(titles, current, key) {
  switch (key) {
    case "Home": return titles[0];
    case "End": return titles.at(-1);
    case "ArrowUp":
    case "k": return titles[titles.indexOf(current) - 1] ?? current;
    case "ArrowDown":
    case "j": return titles[titles.indexOf(current) + 1] ?? current;
    default: return null;
  }
}

function tableRow(ui, row, above, { workspace, tags, bulk }) {
  const name = workspace ? ui.projects.name(row.project) : null;
  const { title, dot, link } = taskButtons(ui.vocabulary, row, above, name, FOCUS + taskKey(row),
    { class: "task-table-open" }, { class: "task-table-parent" });
  const task = el("td", { class: "task-table-main" },
    el("div", { class: "task-table-meta" }, bulk.check(row), el("span", { class: "id" }, row.id), dot, ui.vocabulary.kinds[row.type]),
    title, link);
  const cell = (label, value) => el("td", {}, el("span", { class: "task-table-label" }, label), value);
  const article = el("tr", { "data-task-id": row.id, "data-project": row.project },
    task, workspace ? cell("Project", name) : null,
    cell("Status", statusChip(ui.vocabulary, row, { fit: true })),
    cell("Severity", row.severity ? severityTag(row.severity) : "—"),
    cell("Assignee", row.assignee || "—"),
    cell("Tags", row.tags.length ? el("div", { class: "task-tags" }, tags(row)) : "—"));
  return { article, title, link, row, above };
}

export function createTaskTable(ui, root, options) {
  const { workspace, paging } = options;
  const doc = root.ownerDocument;
  const win = doc.defaultView;
  const collator = new win.Intl.Collator(ui.clock.locale, { sensitivity: "base", numeric: true });
  const statuses = statusOptions(ui.vocabulary).map(([key]) => key);
  const columns = Object.keys(COLUMNS).filter(key => workspace || key !== "project");
  const count = el("span", { class: "task-table-count" });
  const announcement = el("span", { class: "sr", role: "status" });
  const sort = el("select", { class: "ctrl-select task-table-sort", "aria-label": "Sort loaded tasks",
    onChange: () => changeSort(sort.value) }, el("option", { value: "" }, "Tree order"),
    columns.map(key => [el("option", { value: key + ":asc" }, COLUMNS[key] + " ascending"),
      el("option", { value: key + ":desc" }, COLUMNS[key] + " descending")]));
  const labels = el("div", { class: "task-table-tools" }, count, sort, announcement);
  const headers = columns.map(key => {
    const button = el("button", { type: "button", "data-sort": key,
      onClick: () => changeSort(sort.value === key + ":asc" ? key + ":desc" : sort.value === key + ":desc" ? "" : key + ":asc") },
      COLUMNS[key], el("span", { "aria-hidden": "true" }, "↕"));
    return el("th", { scope: "col", "data-column": key }, button);
  });
  const head = el("thead", {}, el("tr", {}, headers, el("th", { scope: "col", class: "task-column-tags" }, "Tags")));
  const body = el("tbody", {});
  const table = el("table", { class: "task-table", "aria-label": "Loaded tasks" }, head, body);
  const empty = el("div", { class: "empty-tree" });
  const panel = el("div", { class: "task-table-panel" }, labels, table, empty);
  const load = el("button", { type: "button", class: "btn small task-table-load", "data-focus": FOCUS + "load",
    onClick: paging.loadMore }, "Load more");
  function reveal(target) {
    const row = target.closest("tbody tr");
    const style = win.getComputedStyle(target);
    const inset = Math.max(0, parseFloat(style.outlineWidth) + parseFloat(style.outlineOffset));
    const start = parseFloat(win.getComputedStyle(doc.documentElement).scrollPaddingTop) + (row ? head.offsetHeight : 0) + inset;
    const end = doc.documentElement.clientHeight - inset - parseFloat(win.getComputedStyle(doc.documentElement).scrollPaddingBottom);
    const control = target.getBoundingClientRect();
    if (control.top >= start && control.bottom <= end) return;
    const box = row && row.offsetHeight <= end - start ? row.getBoundingClientRect() : control;
    if (box.top < start) win.scrollBy(0, Math.floor(box.top - start));
    else if (box.bottom > end) win.scrollBy(0, Math.ceil(box.bottom - end));
  }
  const items = createTaskItems(root, panel, load, options, {
    item: "tbody tr", title: ".task-table-open", prefix: FOCUS, navigate, reveal,
    anchor: delta => win.scrollBy(0, delta),
  });

  function changeSort(value) {
    sort.value = value;
    const [key, direction] = value.split(":");
    for (const header of headers) {
      const button = header.firstElementChild;
      const active = key === button.dataset.sort;
      if (active) header.setAttribute("aria-sort", direction === "asc" ? "ascending" : "descending");
      else header.removeAttribute("aria-sort");
      button.lastElementChild.textContent = !active ? "↕" : direction === "asc" ? "↑" : "↓";
    }
    options.render(false);
    announcement.textContent = "Loaded tasks · " + sort.selectedOptions[0].textContent;
  }

  function compare(key, direction) {
    const value = row => key === "project" ? ui.projects.name(row.project) : row[key];
    const rank = key === "status" ? statuses : key === "severity" ? ui.vocabulary.findingSeverities : null;
    return (a, b) => {
      const left = value(a), right = value(b);
      if (!left || !right) return Number(!left) - Number(!right);
      const order = rank ? rank.indexOf(left) - rank.indexOf(right) : collator.compare(left, right);
      return direction === "asc" ? order : -order;
    };
  }

  function resize() {
    const active = doc.activeElement;
    const compact = panel.getBoundingClientRect().width < (workspace ? WORKSPACE_WIDTH : PROJECT_WIDTH);
    items.hideHint();
    panel.classList.toggle("compact", compact);
    if (!panel.contains(active)) return;
    let target = active;
    if (compact && head.contains(active)) target = sort;
    if (!compact && active === sort) {
      const key = sort.value.split(":")[0] || "title";
      target = head.querySelector('[data-sort="' + key + '"]');
    }
    if (target !== active) target.focus({ preventScroll: true });
    if (target !== active || target.matches(":focus-visible")) reveal(target);
  }
  const observer = new win.ResizeObserver(resize);

  function render(container, footer, rows, selection, more, emptyText) {
    const previous = items.beforeRender();
    const above = parentRows(rows);
    const matches = rows.filter(row => !row.context);
    if (sort.value) matches.sort(compare(...sort.value.split(":")));
    const entries = matches.map(row => tableRow(ui, row, above(row), options));
    body.replaceChildren(...entries.map(item => item.article));
    count.replaceChildren(matches.length + (more ? "+" : "") + " loaded" + (more ? ", more pages available" : "") + " · Sort loaded tasks only");
    empty.hidden = matches.length > 0;
    if (!empty.hidden) empty.replaceChildren(...(more ? ["No matching tasks in loaded rows."] : emptyText()));
    if (!panel.isConnected) {
      container.replaceChildren(panel);
      resize();
      observer.observe(panel);
    }
    footer.hidden = !more;
    footer.replaceChildren(...(more ? [load] : []));
    items.render(entries, selection, more, previous);
    options.bulk.sync();
  }

  function reset() {
    observer.disconnect();
    items.reset();
    body.replaceChildren();
  }
  return { render, reset, restoreFocus: items.restoreFocus };
}
