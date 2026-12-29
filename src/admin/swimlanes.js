// Both scopes keep their existing query, selection and continuation.
import { childProgress, dayKey, el, severityTag, statusChip, statusOptions, time } from "/admin/dom.js";
import { createTaskItems, parentRows, taskButtons, taskKey } from "/admin/task_items.js";

const TITLE = ".swim-card-open";
const STATUS = ".swim-narrow-btn";
const FOCUS = "swim:";
const GAP = 8;
const MARKER_PITCH = 14;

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

function instant(clock, iso) {
  if (/T\d\d:\d\d:60/.test(iso)) return null;
  // Keep the fractional digits below the millisecond precision of the shared clock.
  const fraction = /\.(\d+)/.exec(iso);
  const nanos = fraction ? fraction[1].slice(3).padEnd(6, "0") : "0";
  return { iso, at: BigInt(clock.date(iso).getTime()) * 1000000n + BigInt(nanos), fraction: fraction ? fraction[0] : "" };
}

function leapNote(changes, index) {
  const raw = changes[index].recorded_at;
  const before = changes[index - 1]?.recorded_at;
  const after = changes[index + 1]?.recorded_at;
  const prefix = before || after ? "Span not plotted (leap second): " : "Unplotted leap second: ";
  const stamps = [before, raw, after].filter(Boolean);
  const reason = ". Browser Date cannot place leap seconds on the time axis.";
  return el("span", { class: "swim-note swim-leap", title: prefix + stamps.join(" – ") + reason },
    prefix, stamps.map((iso, i) => [i ? " – " : null, el("span", { class: "swim-iso" }, iso)]),
    el("span", { class: "sr" }, reason));
}

function createTimeline({ clock, vocabulary }, groups, axis) {
  const now = instant(clock, clock.date(clock.now()).toISOString());
  const records = new Map();
  let start = null;
  let end = null;
  for (const { matches } of groups) {
    for (const row of matches) {
      const { changes, current } = row.status_history;
      const points = changes.map(change => change.recorded_at ? instant(clock, change.recorded_at) : null);
      let first = null;
      for (const point of points) {
        if (!point) continue;
        if (!first || point.at < first.at) first = point;
        if (!start || point.at < start.at) start = point;
        if (!end || point.at > end.at) end = point;
      }
      const last = points.at(-1);
      const live = current && last && last.at <= now.at;
      if (live && end.at <= now.at) end = now;
      records.set(row, { points, first, live });
    }
    matches.sort((a, b) => {
      const left = records.get(a).first;
      const right = records.get(b).first;
      return left && right ? Number(left.at - right.at) : Number(Boolean(right)) - Number(Boolean(left));
    });
  }

  function position(point) {
    return end.at === start.at ? 0 : 100 * Number(point.at - start.at) / Number(end.at - start.at);
  }
  const ticks = el("div", { class: "swim-ticks" });
  const localYear = point => clock.date(point.iso).toLocaleDateString(clock.locale, { year: "numeric", timeZone: clock.zone });
  const localDay = point => dayKey(clock.date(point.iso), clock.zone);
  function tick(point, format, year) {
    const sameDay = year && format === "datetime" && point.at !== start.at && localDay(point) === localDay(start);
    const label = time(point.iso, clock, { format: sameDay ? "clock" : format, year });
    label.className = "swim-tick";
    label.style.left = position(point) + "%";
    if (point === now) {
      label.classList.add("swim-now");
      label.textContent = "Now";
    }
    ticks.append(label);
  }
  if (start) {
    const currentYear = localYear(now);
    const year = localYear(start) !== currentYear || localYear(end) !== currentYear ? "numeric" : undefined;
    const span = end.at - start.at;
    const minutes = Number(span) / 60000000000;
    const format = minutes >= 4 * 24 * 60 ? "date" : "datetime";
    if (span) {
      tick(start, format, year);
      if (minutes >= 4) {
        const intervals = year ? 2n : 4n;
        for (let index = 1n; index < intervals; index++) {
          const at = start.at + span * index / intervals;
          tick({ at, iso: clock.date(Number(at / 1000000n)).toISOString() }, format, year);
        }
      }
    }
    tick(end, format, year);
  } else ticks.textContent = "Status history";
  axis.replaceChildren(el("span", { class: "swim-axis-title" }, "Task"), ticks);

  const local = new axis.ownerDocument.defaultView.Intl.DateTimeFormat(clock.locale, {
    timeZone: clock.zone, dateStyle: "medium", timeStyle: "long", hourCycle: "h23",
  });
  function stamp(point) {
    point.label ??= local.formatToParts(clock.date(point.iso))
      .map(part => part.type === "second" ? part.value + point.fraction : part.value).join("");
    return point === now ? "Now (" + point.label + ")" : point.label;
  }
  const tracks = new Map();
  function track(row, label) {
    const { changes, truncated } = row.status_history;
    const { points, first, live } = records.get(row);
    const strip = el("div", { class: "swim-track", role: "group", "aria-label": "Status history" });
    if (truncated) label.append(el("span", { class: "swim-note" }, "History truncated"));
    points.forEach((point, index) => {
      if (!point && changes[index].recorded_at) label.append(leapNote(changes, index));
    });
    if (!first) {
      strip.classList.add("swim-undated");
      if (!changes.some(change => change.recorded_at)) strip.append(el("span", {}, "No timestamps"));
      return strip;
    }
    if (changes.some(change => !change.recorded_at)) label.append(el("span", { class: "swim-note" }, "Missing timestamps"));
    const marks = [];
    tracks.set(strip, marks);
    points.forEach((point, index) => {
      if (!point) return;
      const next = index === points.length - 1 && live ? now : points[index + 1];
      if (!next && changes[index + 1]?.recorded_at) return;
      const span = next && next.at > point.at;
      const { status } = changes[index];
      const text = vocabulary.status[status] + ", " + stamp(point) + (span ? " – " + stamp(next) : "");
      const mark = el("span", { class: span ? "swim-segment" : "swim-marker", role: "img",
        "data-status": status, "data-start": point.iso, "data-end": span && next.iso, "data-current": next === now,
        "aria-label": text, title: text });
      const left = position(point);
      const duration = span ? next.at - point.at : 0n;
      const extent = span ? Number(duration) / Number(end.at - start.at) : 0;
      mark.style.left = left + "%";
      if (span) mark.style.setProperty("--extent", extent * 100 + "%");
      marks.push({ mark, left, duration, extent, text });
      strip.append(mark);
    });
    if (!live && (points.at(-1) || !changes.at(-1).recorded_at)) {
      const cap = el("span", { class: "swim-cap", "aria-hidden": "true" });
      cap.style.left = position(points.findLast(Boolean)) + "%";
      strip.append(cap);
    }
    return strip;
  }

  // Stack colliding diamonds without shifting their time coordinate or widening a short span.
  function resize() {
    const width = ticks.getBoundingClientRect().width;
    for (const [strip, marks] of tracks) {
      const levels = [];
      for (const { mark, left, duration, extent, text } of marks) {
        if (duration) {
          const tiny = extent * width < 1;
          if (tiny !== mark.classList.contains("swim-subpixel")) {
            mark.className = tiny ? "swim-marker swim-subpixel" : "swim-segment";
            mark.title = tiny ? text + ", " + duration + " ns, < 1px at current scale" : text;
            mark.setAttribute("aria-label", mark.title);
          }
          if (!tiny) continue;
        }
        const x = left * width / 100;
        const slot = levels.findIndex(previous => x - previous >= MARKER_PITCH);
        const level = slot < 0 ? levels.length : slot;
        levels[level] = x;
        mark.style.setProperty("--offset", level * MARKER_PITCH + "px");
      }
      strip.style.setProperty("--extra", Math.max(0, levels.length - 1) * MARKER_PITCH + "px");
    }
  }
  return { track, resize };
}

function navigate(cards, current, key, stacked, kanban) {
  if (key === "Home") return cards[0];
  if (key === "End") return cards.at(-1);
  const { status, lane } = current.dataset;
  if (key === "ArrowLeft" || key === "ArrowRight") {
    if (!kanban) return current;
    const first = new Map();
    for (const card of cards) {
      if (card.dataset.lane === lane && !first.has(card.dataset.status)) first.set(card.dataset.status, card);
    }
    const index = [...first.keys()].indexOf(status);
    return [...first.values()][index + (key === "ArrowRight" ? 1 : -1)] ?? current;
  }
  if (!["ArrowDown", "ArrowUp", "j", "k"].includes(key)) return null;
  const column = !kanban || stacked ? cards : cards.filter(card => card.dataset.status === status);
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

function cardNode(vocabulary, row, above, lane, tags, projectName, check, track) {
  const { title, dot, link } = taskButtons(vocabulary, row, above, projectName, FOCUS + taskKey(row),
    { class: "swim-card-open", "data-lane": lane }, { class: "swim-parent-btn" });
  title.firstElementChild.className = "swim-card-title";
  if (link) link.lastElementChild.className = "swim-parent-title";
  const rejected = row.status === "closed" && row.disposition === "rejected";
  const progress = childProgress(row);
  const severity = row.severity ? severityTag(row.severity) : null;
  if (severity) severity.prepend(el("span", { class: "sr" }, "Severity: "));
  const content = [
    projectName ? el("span", { class: "swim-card-project" }, projectName) : null,
    el("div", { class: "swim-card-top" }, check,
      el("span", { class: "swim-card-id" }, el("span", { class: "id" }, row.id), dot),
      track || rejected ? el("span", { class: "swim-top-end" }, statusChip(vocabulary, row)) : null),
    title, link,
    progress || severity || row.tags.length ? el("div", { class: "swim-card-foot" }, progress, severity, tags(row)) : null,
  ];
  const label = track ? el("div", { class: "swim-label" }, content) : null;
  const article = el("article", { class: "swim-card", "data-task-id": row.id, "data-project": row.project },
    track ? [label, track(row, label)] : content);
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
  const axis = el("div", { class: "swim-axis" });
  const board = el("div", { class: "swim-board" });
  const load = el("button", { type: "button", class: "btn small swim-load", "data-focus": FOCUS + "load",
    onClick: paging.loadMore }, "Load more");
  const loadStatus = el("div", { class: "sr", role: "status", "aria-atomic": "true" });
  panel.append(scroll, loadStatus);
  scroll.append(board);
  let pill = "";
  let narrowLayout = false;
  let kanban = false;
  let timeline = null;
  let count = 0;
  const bar = () => kanban ? narrowLayout ? narrow : headings : axis;
  const cards = createTaskItems(root, panel, load, options, {
    item: ".swim-card", title: TITLE, prefix: FOCUS,
    navigate: (titles, current, key) => navigate(titles, current, key, narrowLayout, kanban),
    reveal(target) {
      if (!narrow.contains(target)) reveal(target, scroll, bar());
    },
    anchor(delta) {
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
    for (const cell of board.querySelectorAll(".swim-cell")) {
      const show = (!pill || cell.dataset.status === pill) && cell.hasAttribute("data-populated");
      cell.classList.toggle("swim-narrow-hide", !show);
      cell.querySelector(".swim-cell-subhead").classList.toggle("is-shown", !pill);
      if (show) found = true;
    }
    const empty = board.querySelector(".swim-narrow-empty");
    if (empty) {
      empty.classList.toggle("is-shown", Boolean(pill) && !found);
      empty.textContent = pill ? "No " + vocabulary.status[pill].toLowerCase() + " tasks in loaded rows. Choose another status or All." : "";
    }
    cards.syncStop();
  }

  function resize() {
    if (kanban) {
      narrowLayout = narrow.checkVisibility();
      if (!narrowLayout) pill = "";
      showPill();
    } else if (count) timeline.resize();
    options.bulk.sync();
    if (cards.hasStop()) loadStatus.textContent = "";
    const target = doc.activeElement;
    if (target && panel.contains(target) && target.closest(".swim-card") && target.matches(":focus-visible") && target.checkVisibility()) {
      reveal(target, scroll, bar());
    }
  }
  const observer = new doc.defaultView.ResizeObserver(resize);
  narrow.addEventListener("click", event => {
    const option = event.target.closest(STATUS);
    if (!option) return;
    loadStatus.textContent = "";
    pill = option.dataset.status;
    showPill();
    options.bulk.sync();
  });

  panel.addEventListener("click", event => {
    if (!event.target.closest(".swim-lane-head .disc")) return;
    cards.syncStop();
    if (cards.hasStop()) loadStatus.textContent = "";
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
    kanban = ui.taskView.mode === "kanban";
    panel.classList.toggle("kanban", kanban);
    panel.classList.toggle("swim-timeline", !kanban);
    const { scrollLeft, scrollTop } = scroll;
    const statuses = kanban ? statusOptions(vocabulary).filter(([key]) => query.filter !== "open" || key !== "closed") : [];
    const totals = new Map(statuses.map(([key]) => [key, 0]));
    const countText = count => count + (more ? "+" : "");
    const partial = count => el("span", { class: "sr" }, " " + count + " loaded, more pages available");
    const filtered = query.type || query.status || query.flow || query.tags.length || query.roots;
    const label = count => more || query.text.trim() ? countText(count) + " shown" :
      filtered ? count + " matching" : count + (count === 1 ? " task" : " tasks");
    const statusName = key => [el("span", { "aria-hidden": "true" }, vocabulary.statusGlyphs[key]), vocabulary.status[key]];
    const entries = [];
    const groups = lanes.map(lane => ({ lane, above: parentRows(lane.rows), matches: lane.rows.filter(row => !row.context) }))
      .filter(({ lane, matches }) => kanban || matches.length || lane.warning);
    timeline = kanban ? null : createTimeline(ui, groups, axis);
    const track = kanban ? null : timeline.track;
    const sections = groups.map(({ lane, above, matches }, index) => {
      const grid = el("div", { class: "swim-grid", id: "swim-grid-" + index });
      function appendCard(container, row) {
        const projectName = kanban && workspace ? ui.projects.name(row.project) : null;
        const card = cardNode(vocabulary, row, above(row), index, tags, projectName, options.bulk.check(row), track);
        entries.push(card);
        container.append(card.article);
      }
      if (kanban) {
        if (!matches.length) return grid;
        for (const [key] of statuses) {
          const column = matches.filter(row => row.status === key);
          totals.set(key, totals.get(key) + column.length);
          const cell = el("div", { class: "swim-cell", "data-status": key, "data-populated": column.length > 0,
            role: "group", "aria-label": vocabulary.status[key] + ", " + column.length + (column.length === 1 ? " task" : " tasks") },
            el("div", { class: "swim-cell-subhead", "data-status": key },
              el("span", { class: "swim-col-label" }, statusName(key)), el("span", {}, column.length)));
          for (const row of column) appendCard(cell, row);
          grid.append(cell);
        }
        return grid;
      }
      if (lane.rows.length && !matches.length) return lane.warning;
      for (const row of matches) appendCard(grid, row);
      const count = label(matches.length);
      const name = lane.header ? lane.name : lane.root ? lane.root.id + " " + lane.root.title :
        query.roots ? "Top-level tasks" : "Standalone tasks";
      const head = lane.header ? lane.header(grid, count) : familyHeader(lane.root, grid, count, name);
      head.classList.add("swim-lane-head");
      if (more && matches.length) head.append(partial(matches.length));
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
    if (kanban) {
      narrow.replaceChildren(statusButton("", "All", count),
        ...statuses.map(([key]) => statusButton(key, statusName(key), totals.get(key))));
      headings.replaceChildren(...statuses.map(([key]) => el("div", {
        class: "swim-col-head", "data-status": key, "data-zero": totals.get(key) === 0,
      }, el("span", { class: "swim-col-label" }, statusName(key)), tally(totals.get(key), "swim-col-count"))));
      scroll.dataset.cols = statuses.length;
      board.style.setProperty("--swim-cols", statuses.length);
      board.replaceChildren(narrow, headings, ...sections);
      if (count) board.append(el("div", { class: "empty-tree swim-narrow-empty" }));
    } else board.replaceChildren(...(count ? [axis] : []), ...sections);
    if (!count) board.append(el("div", { class: more && !kanban ? "empty-tree swim-empty" : "empty-tree" },
      more ? "No matching tasks in loaded rows." : emptyText()));
    if (!panel.isConnected) container.replaceChildren(panel);
    observer.observe(panel);
    footer.hidden = !count && !more;
    footer.replaceChildren(...(more ? [load] : []), el("span", {}, countText(count) + " shown" + (more ? "." : ", all loaded."),
      more && !kanban ? partial(count) : null,
      el("span", { class: "kbd-hint" }, " Use " + (kanban ? "↑ ↓ ← →" : "↑ ↓") + " to move, Space for flow, Enter to open.")));
    resize();
    scroll.scrollTo(scrollLeft, scrollTop);
    cards.render(entries, selection, more, previous);
  }

  function reset() {
    observer.disconnect();
    folded.clear();
    cards.reset();
    pill = "";
    timeline = null;
    narrowLayout = false;
    delete scroll.dataset.cols;
    board.style.removeProperty("--swim-cols");
    board.replaceChildren();
    axis.replaceChildren();
  }
  return { render, reset, restoreFocus: cards.restoreFocus, announceCompletion, isConnected: () => panel.isConnected };
}
