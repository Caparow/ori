import { listKeys, activeFlows, arrangeChildren, childProgress, el, flowMark, flowPill, pageHead, severityTag, queueRow, relativeTime, statusChip, taskFlow, VIEW_TITLES, WORK_TAB, zoneLabel } from "/admin/dom.js";
import { listPaging, readListPages } from "/admin/paging.js";
import { reconcileProjects, projectReadErrors, unavailableMark } from "/admin/read_errors.js";
import { decisionList, decisionCard, keepCards, updateMoreDecisions } from "/admin/decision_card.js";
import { mountRail } from "/admin/rail.js";

const WAITING = "waiting";
const FLOW_TAB = "flow";
const ITEM_LIST = "items";
const DECISION_LIMIT = 6;
const QUEUE_LIMIT = 10;
const ROOTS_LIMIT = 200;
const DECISIONS_VIEW = "decisions";

function group(kind, title, note, rows, footer) {
  if (!rows.length) return null;
  return el("section", { "data-group": kind }, el("h2", {}, title, el("small", {}, note)),
    listKeys(el("div", { class: "panel", "data-list": ITEM_LIST }, rows), ".qrow", null), footer);
}

function queueTask(ui, row, { reason, chip, side, tab, flow, ancestors }) {
  const item = queueRow({
    project: row.project, id: row.id, title: row.title, chip, flow,
    context: [ui.projects.name(row.project), ...ancestors.map((entry) => entry.title)].join(" / "),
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
    pageHead(VIEW_TITLES.needs, counts, el("div", { class: "needs-actions" },
      el("button", { class: "btn", type: "button", "data-write": true, onClick: () => ui.dialogs.openForm("register", { project: null, task: null, path: null }) }, "+ Register project"),
      el("button", { class: "btn you", type: "button", "data-write": true, onClick: () => ui.dialogs.openForm("new-task", { project: null, task: null, path: null }) }, "+ New task"))), errors, unavailable, metrics,
    el("div", { class: "cols" }, queue, rail.el)));
  let disposed = false;
  let projects = [];
  function attention(kind, operation, title) {
    const depth = kind + "Pages";
    const paging = listPaging({ api: ui.api, reloadView: ui.live.reloadView,
      remember: ({ pages }) => ui.router.remember({ [depth]: pages }) }, "Ori did not read " + title + ".", { catchInitial: false });
    const more = el("button", { type: "button", class: "btn small", "data-focus": "more:" + kind, onClick: paging.loadMore },
      "Load more " + title);
    const footer = el("div", { class: "more-row" }, more, paging.failure);
    return {
      footer,
      read: change => paging.read(change, ui.router.memory()?.[depth] ?? 1, count =>
        readListPages(ui.api, operation, { all: true, attention: kind, limit: QUEUE_LIMIT }, count, () => !disposed)),
      accept(page) {
        if (!paging.accept(page)) return false;
        footer.hidden = page.cursor === null;
        return true;
      },
    };
  }
  const blocks = attention("blocked", "task_list", "blocked tasks");
  const waits = attention(WAITING, "flow_list", "waiting flows");
  // The decisions group persists while it holds a kept card (2.1 Kept cards).
  const decisionsRoute = ui.router.page(DECISIONS_VIEW, null, null, Object.freeze({}));
  const decisions = { note: el("small", {}), handles: new Map(),
    more: el("a", { class: "needs-more", "data-focus": "needs-more", href: ui.router.href(decisionsRoute) }),
    panel: decisionList() };
  decisions.section = el("section", { "data-group": "decisions" }, el("h2", {}, "Decisions", decisions.note, decisions.more), decisions.panel);

  return {
    update() {
      return true;
    },
    async refresh(change) {
      const { status, flows, flowUnavailable } = change.overview;
      const [blockedTasks, waitingFlows, roots] = await Promise.all([
        blocks.read(change),
        waits.read(change),
        readListPages(ui.api, "task_list", { all: true, limit: ROOTS_LIMIT, root: true,
          attention: "in_progress_roots", exclude_decisions: true }, Infinity, () => !disposed),
      ]);
      if (disposed || !change.canApply()) return;
      if (!blocks.accept(blockedTasks) || !waits.accept(waitingFlows)) return;
      const inlineDecisions = status.decisions_open.slice(0, DECISION_LIMIT);
      decisions.handles = keepCards(decisions.panel, decisions.handles,
        inlineDecisions,
        (row) => decisionCard(ui, row, { context: true, open: true, retain: true }));
      const blocked = blockedTasks.items.map((row) => queueTask(ui, row, {
        ancestors: row.ancestors ?? [],
        reason: row.reason ? el("span", { class: "muted" }, "“", row.reason, "”") : null,
        chip: null, flow: flowMark(ui.vocabulary.flows, taskFlow(row)),
        side: [row.severity ? severityTag(row.severity) : null, statusChip(ui.vocabulary, row),
          relativeTime(ui.clock, row.recorded_at)], tab: undefined,
      }));
      const waiting = waitingFlows.items
        .map((row) => queueTask(ui, { ...row, id: row.task_id }, { ancestors: row.ancestors, reason: row.wait.reason, chip: null, flow: null,
          side: flowPill(ui.vocabulary.flows, row), tab: FLOW_TAB }));
      const inProgress = roots.items.map((row) => {
        const flow = taskFlow(row);
        return queueTask(ui, row, { ancestors: row.ancestors ?? [], reason: row.next ? [el("span", { class: "muted" }, "Next:"), " ", row.next] : null,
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
        metric("tasks", "Blocked work", status.counts.blocked, { wstatus: "blocked" }, "blocked", blocked),
        metric("flows", "Flows waiting", status.counts.waiting_flows, { fstate: WAITING }, "waiting", waiting),
        metric("flows", "Active flows", activeFlows(status), { fstate: "active" }, "active", [])]);
      decisions.note.textContent = open + " open, oldest first";
      updateMoreDecisions(decisions.more, open, inlineDecisions.length);
      const drawn = decisions.handles.size > 0;
      projects = reconcileProjects(status.projects, blockedTasks.unavailable, waitingFlows.unavailable, roots.unavailable, flowUnavailable);
      unavailable.replaceChildren(...unavailableMark(projects));
      const readErrors = projectReadErrors(ui.readErrors, projects, () => projects);
      const quiet = open === 0 && status.counts.blocked === 0 && status.counts.waiting_flows === 0 && !blocked.length && !waiting.length;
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
        group("blocked", "Blocked", "with the reason recorded at the change", blocked, blocks.footer),
        group(WAITING, "Waiting on a reply", "flows awaiting a reply", waiting, waits.footer),
        group("in-progress", "In progress", "top-level tasks not listed above", inProgress, null),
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
