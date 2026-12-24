import { arrangeChildren, budgetSummary, el, flowPill } from "/admin/dom.js";
import { recentList } from "/admin/timeline.js";

const RECENT_LIMIT = 6;
const CLOSED = "closed";

export function mountRail(ui, project) {
  const rail = el("aside", { class: "rail" });
  const viewport = rail.ownerDocument.documentElement;
  const size = new ResizeObserver(() => {
    const offset = parseFloat(rail.ownerDocument.defaultView.getComputedStyle(rail).top);
    rail.toggleAttribute("data-tall", rail.offsetHeight + offset > viewport.clientHeight);
  });
  size.observe(viewport);
  size.observe(rail);
  return {
    el: rail,
    render: (status, flows) => renderRail(ui, rail, project, status, flows),
    dispose: () => size.disconnect(),
  };
}

function renderRail(ui, rail, project, status, flows) {
  const scoped = project !== null;
  const active = flows.filter((row) => row.state !== CLOSED && (!scoped || row.project === project));
  const link = (view, label) => {
    const local = scoped && view === "timeline";
    const route = { view: local ? "project" : view, project: local ? project : null, tab: local ? view : null,
      dialog: null, form: null, search: null, filters: {} };
    return el("a", { href: ui.router.href(route), class: "link-btn", "data-focus": "rail:" + view }, label);
  };
  const budgets = active.map((row) => el("button", {
    type: "button", class: "rail-budget", "data-preview": "task", "data-list": "preview",
    "data-project": row.project, "data-task-id": row.task_id, "data-focus": "budget:" + row.project + "#" + row.task_id,
    onClick: () => ui.dialogs.openTask({ project: row.project, id: row.task_id }, "flow"),
  },
  el("span", { class: "id" }, row.task_id), el("span", { class: "t" }, row.title),
  scoped ? null : el("span", { class: "rail-project", title: row.project }, ui.projects.name(row.project)),
  el("span", { class: "rail-meta" }, budgetSummary(row, ui.clock), flowPill(ui.vocabulary.flows, row))));
  arrangeChildren(rail, [
    el("h2", { class: "rail-title" }, "Activity & flow budgets", el("small", {}, scoped ? ui.projects.name(project) : "Live workspace")),
    el("section", { class: "rail-sec panel", "aria-label": "Recent changes" },
      el("h3", {}, "Recent changes", link("timeline", "Timeline")),
      recentList(ui, status.recent.slice(0, RECENT_LIMIT))),
    el("section", { class: "rail-sec panel", "aria-label": "Flows" },
      el("h3", {}, "Flow budgets (" + active.length + ")", link("flows", "All flows")),
      el("div", {}, budgets.length ? budgets : el("p", { class: "muted" }, "No active flows.")))]);
}
