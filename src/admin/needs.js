import { arrangeChildren, childProgress, el, flowMark, flowPill, severityTag, projectReadErrors, queueRow, statusChip, taskFlow, time,
  unavailableMark, WORK_TAB, zoneLabel } from "/admin/dom.js";
import { decisionCard, decisionKey, keepCards, updateMoreDecisions } from "/admin/decision.js";
import { mountRail } from "/admin/rail.js";

const WAITING = "waiting";
const CLOSED = "closed";
const FLOW_TAB = "flow";
const ITEM_LIST = "items";
const DECISION_LIMIT = 6;
const DECISIONS_VIEW = "decisions";
function refKey(project, id) {
  return decisionKey({ project, id });
}

function group(kind, title, note, rows) {
  if (!rows.length) return null;
  return el("section", { "data-group": kind }, el("h2", {}, title, el("small", {}, note)),
    el("div", { class: "panel", "data-list": ITEM_LIST }, rows));
}

function queueTask(ui, row, { reason, chip, side, tab, flow }) {
  const item = queueRow({
    project: row.project, id: row.id, title: row.title, chip, flow,
    context: [ui.projects.name(row.project), ...(row.ancestors ?? []).map((entry) => entry.title)].join(" / "),
    reason, side, list: ITEM_LIST,
    onActivate: () => ui.dialogs.openTask({ project: row.project, id: row.id }, tab),
  });
  item.dataset.focus = "needs-task:" + JSON.stringify([row.project, row.id, tab ?? WORK_TAB]);
  return item;
}

export function mountNeeds(ui, root, route) {
  const counts = el("div", { class: "sub" }, el("span", {}, "Prioritized attention queue across readable projects"), zoneLabel(ui.clock));
  const metrics = el("div", { class: "metrics" });
  const unavailable = el("div", { class: "needs-unavailable" });
  const errors = el("div", { class: "needs-read-errors" });
  const queueErrors = el("div", { class: "needs-read-errors" });
  const queue = el("div", { class: "queue" });
  const rail = mountRail(ui, null);
  root.replaceChildren(el("section", { "data-view": "needs" },
    el("div", { class: "page-head" }, el("div", {}, el("h1", {}, "Needs you"), counts),
      el("div", { class: "needs-actions" },
        el("button", { class: "btn", type: "button", "data-write": true, onClick: () => ui.dialogs.openForm("register", { project: null, task: null, path: null }) }, "+ Register project"),
        el("button", { class: "btn you", type: "button", "data-write": true, onClick: () => ui.dialogs.openForm("new-task", { project: null, task: null, path: null }) }, "+ New task"))), errors, unavailable, metrics,
    el("div", { class: "cols" }, queue, rail.el)));
  let disposed = false;
  let projects = [];
  // The decisions group persists while it holds a kept card (2.1 Kept cards).
  const decisionsRoute = Object.freeze({
    view: DECISIONS_VIEW, project: null, tab: null, dialog: null, form: null, search: null, filters: Object.freeze({}),
  });
  const decisions = { note: el("small", {}), handles: new Map(),
    more: el("a", { class: "needs-more", "data-focus": "needs-more", href: ui.router.href(decisionsRoute) }),
    panel: el("div", { class: "panel", "data-list": ITEM_LIST }) };
  decisions.section = el("section", { "data-group": "decisions" }, el("h2", {}, "Decisions", decisions.note, decisions.more), decisions.panel);

  return {
    update() {
      return true;
    },
    async refresh(change) {
      const { status, flows, waiting: waitingFlows } = change.overview;
      const items = [];
      const args = { all: true, root: true, status: "in-progress" };
      let cursor = null;
      do {
        const page = await ui.api.call("task_list", cursor === null ? args : { ...args, cursor });
        items.push(...page.items);
        cursor = page.next_cursor;
      } while (cursor !== null && !disposed);
      if (disposed || !change.canApply()) return;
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
        (row) => decisionCard(ui, row, { context: true, open: true, onConflict: null, retain: true }));
      for (const key of decisions.handles.keys()) seen.add(key);
      const blocked = status.blocked.filter((row) => include(row.project, row.id)).map((row) => queueTask(ui, row, {
        reason: row.reason ? el("span", { class: "muted" }, "“", row.reason, "”") : null,
        chip: null, flow: flowMark(ui.vocabulary.flows, taskFlow(row)),
        side: [row.severity ? severityTag(row.severity) : null, statusChip(ui.vocabulary, row),
          row.recorded_at === null ? null : time(row.recorded_at, ui.clock, { format: "relative" })], tab: undefined,
      }));
      const waiting = waitingFlows.filter((row) => include(row.project, row.task_id))
        .map((row) => queueTask(ui, { ...row, id: row.task_id }, { reason: row.wait.reason, chip: null, flow: null,
          side: flowPill(ui.vocabulary.flows, row), tab: FLOW_TAB }));
      const inProgress = items.filter((row) => row.type !== "decision" && include(row.project, row.id)).map((row) => {
        const flow = taskFlow(row);
        return queueTask(ui, row, { reason: row.next ? [el("span", { class: "muted" }, "Next:"), " ", row.next] : null,
          chip: statusChip(ui.vocabulary, row), flow: null, side: [el("span", { class: "muted", "data-assignee": true }, row.assignee ?? "unassigned"),
            childProgress(row), flow ? flowPill(ui.vocabulary.flows, flow) : null], tab: undefined });
      });
      const open = status.counts.open_decisions;
      function metric(view, label, value, filters, tone, rows) {
        const group = tone === "you" ? "decisions" : tone;
        const jump = () => {
          const heading = queue.querySelector('[data-group="' + group + '"] h2');
          heading.setAttribute("tabindex", "-1");
          heading.focus({ preventScroll: true });
          heading.parentElement.scrollIntoView({ block: "start" });
        };
        return el("div", { class: "panel metric", "data-tone": tone, "data-zero": value === 0 || null },
          el("a", { "data-focus": "metric:" + tone, href: ui.router.href({ ...decisionsRoute, view, filters }) }, el("span", {}, label),
            el("strong", { "data-count": group }, value)),
          rows.length ? el("button", { class: "needs-jump", "data-focus": "jump:" + tone, type: "button",
            "aria-label": "Jump to " + label, onClick: jump }, "↓") : null);
      }
      arrangeChildren(metrics, [
        metric("decisions", "Open decisions", open, { scope: "open" }, "you", inlineDecisions),
        metric("tasks", "Blocked work", blocked.length, { wstatus: "blocked" }, "blocked", blocked),
        metric("flows", "Flows waiting", waiting.length, { fstate: WAITING }, "waiting", waiting),
        metric("flows", "Active flows", flows.filter((flow) => flow.state !== CLOSED).length, { fstate: "active" }, "active", [])]);
      decisions.note.textContent = open + " open, oldest first";
      updateMoreDecisions(decisions.more, open, inlineDecisions.length);
      const drawn = decisions.handles.size > 0;
      projects = status.projects;
      unavailable.replaceChildren(...unavailableMark(projects));
      const readErrors = projectReadErrors(ui, projects, () => projects);
      const quiet = open === 0 && !blocked.length && !waiting.length;
      const standsInQueue = quiet && readErrors.length > 0;
      errors.replaceChildren(...(standsInQueue ? [] : readErrors));
      queueErrors.replaceChildren(...(standsInQueue ? readErrors : []));
      const calm = quiet && !standsInQueue
        ? el("section", { "data-calm": true }, el("div", { class: "panel calm" },
          el("h3", {}, "Nothing needs you right now"),
          el("p", { class: "muted" }, "No open decisions, no blocked tasks and no flows waiting on a reply. New ones appear here as agents work.")))
        : null;
      const before = standsInQueue ? [queueErrors] : calm === null ? [] : [calm];
      const after = [
        group("blocked", "Blocked", "with the reason recorded at the change", blocked),
        group(WAITING, "Waiting on a reply", "flows awaiting a reply", waiting),
        group("in-progress", "In progress", "top-level tasks not listed above", inProgress),
      ].filter((section) => section !== null);
      // The decisions section is never removed or moved while it holds a kept card.
      arrangeChildren(queue, [...before, ...(drawn ? [decisions.section] : []), ...after]);
      rail.render(status, flows);
    },
    dispose() {
      disposed = true;
      rail.dispose();
      root.replaceChildren();
    },
  };
}
