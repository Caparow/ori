import { arrangeChildren, budgetSummary, el, flowBadge, plural, projectReadErrors, queueRow, routeLink, statusChip, time,
  waitLabel, zoneLabel } from "/admin/dom.js";
import { decisionCard, decisionKey, keepCards, updateMoreDecisions } from "/admin/decision.js";
import { recentList } from "/admin/timeline.js";

const WAITING = "waiting";
const CLOSED = "closed";
const FLOW_TAB = "flow";
const ITEM_LIST = "items";
const PREVIEW_LIST = "preview";
const RECENT_LIMIT = 6;
const DECISION_LIMIT = 6;
const DECISIONS_VIEW = "decisions";
const FLOWS = "Flows";
const RECENT = "Recent changes";

function refKey(project, id) {
  return decisionKey({ project, id });
}

function group(kind, title, note, rows) {
  if (!rows.length) return null;
  return el("section", { "data-group": kind }, el("h2", {}, title, el("small", {}, note)),
    el("div", { class: "panel", "data-list": ITEM_LIST }, rows));
}

function queueTask(ui, row, { reason, chip, side, tab }) {
  const item = queueRow({
    project: row.project, id: row.id, title: row.title, chip,
    context: [ui.projects.name(row.project), ...(row.ancestors ?? []).map((entry) => entry.title)].join(" / "),
    reason, side, list: ITEM_LIST,
    onActivate: () => ui.dialogs.openTask({ project: row.project, id: row.id }, tab),
  });
  item.dataset.focus = "needs-task:" + refKey(row.project, row.id);
  return item;
}

function railLink(ui, view, label) {
  const route = { view, project: null, tab: null, dialog: null, form: null, search: null, filters: {} };
  return el("a", { href: ui.router.href(route), class: "link-btn", "data-focus": "needs-rail:" + view }, label);
}

function rails(ui, status, flows) {
  const active = flows.filter((row) => row.state !== CLOSED);
  const budgets = active.filter((row) => row.budget !== null).map((row) => {
    const button = queueRow({
      project: row.project, id: row.task_id, title: row.title, chip: null,
      context: budgetSummary(row.budget, ui.clock), reason: null, side: flowBadge(row.state), list: PREVIEW_LIST,
      onActivate: () => ui.dialogs.openTask({ project: row.project, id: row.task_id }, FLOW_TAB),
    });
    button.dataset.preview = "task";
    button.dataset.focus = "needs-budget:" + refKey(row.project, row.task_id);
    return button;
  });
  return [
    el("section", { class: "rail-sec", "aria-label": RECENT },
      el("h3", {}, RECENT, railLink(ui, "timeline", "Timeline")),
      recentList(ui, status.recent.slice(0, RECENT_LIMIT))),
    el("section", { class: "rail-sec needs-flows", "aria-label": FLOWS }, el("h3", {}, FLOWS,
      el("small", {}, active.length + " active ", railLink(ui, "flows", "All flows"))), budgets),
  ];
}

export function mountNeeds(ui, root, route) {
  const counts = el("div", { class: "sub" }, zoneLabel(ui.clock));
  const errors = el("div", { class: "needs-read-errors" });
  const queue = el("div", { class: "queue" });
  const rail = el("aside", { class: "rail" });
  root.replaceChildren(el("section", { "data-view": "needs" },
    el("div", { class: "page-head" }, el("div", {}, el("h1", {}, "Needs you"), counts)), errors,
    el("div", { class: "cols" }, queue, rail)));
  let disposed = false;
  let projects = [];
  // The decisions group persists while it holds a kept card (2.1 Kept cards).
  const decisionsRoute = Object.freeze({
    view: DECISIONS_VIEW, project: null, tab: null, dialog: null, form: null, search: null, filters: Object.freeze({}),
  });
  const decisions = { note: el("small", {}), handles: new Map(),
    more: routeLink(ui, decisionsRoute, { class: "needs-more", "data-focus": "needs-more" }, "",
      () => {
        const heading = root.querySelector("h1");
        heading.setAttribute("tabindex", "-1");
        heading.focus();
      }),
    panel: el("div", { class: "panel", "data-list": ITEM_LIST }) };
  decisions.section = el("section", { "data-group": "decisions" }, el("h2", {}, "Decisions", decisions.note), decisions.panel);

  return {
    update() {
      return true;
    },
    async refresh(change) {
      const { status, flows } = change.overview;
      const items = [];
      const args = { all: true, root: true, status: "in-progress" };
      let cursor = null;
      do {
        const page = await ui.api.call("task_list", cursor === null ? args : { ...args, cursor });
        items.push(...page.items);
        cursor = page.next_cursor;
      } while (cursor !== null && !disposed);
      if (disposed || !change.canApply()) return;
      const flowByTask = new Map(flows.map((row) => [refKey(row.project, row.task_id), row]));
      const seen = new Set();
      const include = (project, id) => {
        const key = refKey(project, id);
        if (seen.has(key)) return false;
        seen.add(key);
        return true;
      };
      const inlineDecisions = [];
      for (const row of status.decisions_open) {
        if (inlineDecisions.length === DECISION_LIMIT) break;
        if (include(row.project, row.id)) inlineDecisions.push(row);
      }
      decisions.handles = keepCards(decisions.panel, decisions.handles,
        inlineDecisions,
        (row) => decisionCard(ui, row, { context: true, open: true, onConflict: null }));
      for (const key of decisions.handles.keys()) seen.add(key);
      const blocked = status.blocked.filter((row) => include(row.project, row.id)).map((row) => queueTask(ui, row, {
        reason: row.reason ? el("span", { class: "muted" }, "“", row.reason, "”") : null,
        chip: null, side: [statusChip(ui.vocabulary, row),
          row.recorded_at === null ? null : time(row.recorded_at, ui.clock, { format: "relative" })], tab: undefined,
      }));
      const waiting = flows.filter((row) => row.state === WAITING && include(row.project, row.task_id))
        .map((row) => queueTask(ui, { ...row, id: row.task_id }, { reason: row.wait.reason, chip: null,
          side: flowBadge(WAITING, waitLabel(row.wait, false)), tab: FLOW_TAB }));
      const inProgress = items.filter((row) => row.type !== "decision" && include(row.project, row.id)).map((row) => {
        const flow = flowByTask.get(refKey(row.project, row.id));
        return queueTask(ui, row, { reason: row.next ? [el("span", { class: "muted" }, "Next:"), " ", row.next] : null,
          chip: statusChip(ui.vocabulary, row), side: flow === undefined ? null : flowBadge(flow.state), tab: undefined });
      });
      const open = status.counts.open_decisions;
      decisions.note.textContent = open + " open, oldest first";
      updateMoreDecisions(decisions.panel, decisions.more, open, inlineDecisions.length);

      function countItem(kind, text, active) {
        if (!active) return el("span", { "data-count": kind }, text);
        return el("button", { type: "button", class: "needs-jump", "data-count": kind, onClick: () => {
          const section = queue.querySelector('[data-group="' + kind + '"]');
          if (section === null) return;
          section.scrollIntoView({ behavior: "auto", block: "start" });
          const heading = section.querySelector("h2");
          if (heading !== null) {
            heading.setAttribute("tabindex", "-1");
            heading.focus({ preventScroll: true });
          }
        } }, text);
      }
      const drawn = decisions.handles.size > 0;
      counts.replaceChildren(countItem("decisions", open + plural(open, " decision", " decisions"), drawn),
        countItem("blocked", blocked.length + " blocked", blocked.length > 0),
        countItem(WAITING, waiting.length + " waiting on a reply", waiting.length > 0), zoneLabel(ui.clock));
      projects = status.projects;
      errors.replaceChildren(...projectReadErrors(ui, projects, () => projects));
      const calm = open === 0 && !blocked.length && !waiting.length
        ? el("section", { "data-calm": true }, el("div", { class: "panel calm" },
          el("h3", {}, "Nothing needs you right now"),
          el("p", { class: "muted" }, "No open decisions, no blocked tasks and no flows waiting on a reply. New ones appear here as agents work.")))
        : null;
      const before = calm === null ? [] : [calm];
      const after = [
        group("blocked", "Blocked", "with the reason recorded at the change", blocked),
        group(WAITING, "Waiting on a reply", "flows awaiting a reply", waiting),
        group("in-progress", "In progress", "top-level tasks not listed above", inProgress),
      ].filter((section) => section !== null);
      // The decisions section is never removed or moved while it holds a kept card.
      arrangeChildren(queue, [...before, ...(drawn ? [decisions.section] : []), ...after]);
      rail.replaceChildren(...rails(ui, status, flows));
    },
    dispose() {
      disposed = true;
      root.replaceChildren();
    },
  };
}
