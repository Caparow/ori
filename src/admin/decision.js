import { arrangeChildren, el, pageHead, VIEW_TITLES, zoneLabel } from "/admin/dom.js";
import { projectReadErrors, unavailableMark, groupProjects } from "/admin/read_errors.js";
import { listPaging, readListPages } from "/admin/paging.js";
import { decisionList, decisionCard, keepCards, ANSWERED } from "/admin/decision_card.js";

export const DECISION_SCOPE = "scope";
const LIST = "task_decisions";
const PAGE_SIZE = 12;
const OPEN = "open";
const ALL = "all";
const SCOPES = Object.freeze({ open: "Open", answered: "Answered", all: "All" });

export function mountDecisions(ui, root, route) {
  const project = route.project;
  const view = el("section", { class: "decisions-view", "data-view": project === null ? "decisions" : null });
  const errors = el("div", { class: "decision-read-errors" });
  const unavailable = el("div", { class: "decision-unavailable" });
  const list = el("div", { class: "decision-list" });
  const more = el("div", { class: "decision-more" });
  const paging = listPaging({ api: ui.api, reloadView: ui.live.reloadView, remember: ui.router.remember }, "Ori did not read the decisions.", { catchInitial: false });
  let currentScope = scopeOf(route);
  let pages = 1;
  let restore = true;
  let sequence = 0;
  let disposed = false;
  let projects = [];
  const groups = new Map();
  const choose = (scope, button) => {
    if (scope === currentScope) return;
    const current = ui.router.route();
    if (ui.router.go({ ...current, filters: { ...current.filters, [DECISION_SCOPE]: scope } }, { replace: false })) {
      const next = root.querySelector('[data-scope="' + scope + '"]');
      if (next !== button) next.focus();
    }
  };
  const filter = el("input", { type: "search", class: "ctrl-input", placeholder: "Filter decision ID or question",
    "aria-label": "Filter decisions", onInput: () => {
      clear.hidden = !filter.value && currentScope === OPEN;
      paging.reset();
      pages = 1;
      sequence += 1;
      ui.live.reloadView();
    } });
  const counts = new Map(Object.keys(SCOPES).map((key) => [key, el("span", { class: "tabcount", hidden: true })]));
  function showCount(scope, count, partial) {
    const badge = counts.get(scope);
    badge.hidden = count === null;
    badge.textContent = count === null ? "" : String(count) + (partial ? "+" : "");
    badge.title = partial ? count + " loaded, more available" : "";
  }
  const buttons = Object.entries(SCOPES).map(([scope, label]) => el("button", { type: "button",
    "data-scope": scope, "data-focus": "decision-scope:" + scope, "aria-pressed": String(scope === currentScope),
    onClick: (event) => choose(scope, event.currentTarget) }, label, counts.get(scope)));
  function clearFilters() {
    filter.value = "";
    if (currentScope !== OPEN) choose(OPEN, clear);
    else {
      filter.dispatchEvent(new filter.ownerDocument.defaultView.Event("input", { bubbles: true }));
      filter.focus();
    }
  }
  const clear = el("button", { type: "button", "data-clear-filters": true, hidden: currentScope === OPEN,
    class: "link-btn", onClick: clearFilters }, "Clear filters");
  const load = el("button", { type: "button", class: "btn", "data-focus": "decision-load-more", onClick: paging.loadMore }, "Load more");
  more.hidden = true;
  more.append(load);
  if (project === null) {
    view.append(pageHead(VIEW_TITLES.decisions, el("div", { class: "sub" }, el("span", {}, "Answer agent questions inline or reopen past decisions"),
      zoneLabel(ui.clock)), null), errors);
  }
  view.append(el("div", { class: "decision-tools" }, el("div", { class: "seg decision-segments", role: "group", "aria-label": "Show" }, buttons), filter, clear), unavailable, list, paging.failure, more);
  root.replaceChildren(view);

  function scopeOf(next) {
    return Object.hasOwn(SCOPES, next.filters[DECISION_SCOPE]) ? next.filters[DECISION_SCOPE] : OPEN;
  }

  return {
    shortcut(key) {
      if (key !== "x") return false;
      if (!clear.hidden) clearFilters();
      return true;
    },
    update(next) {
      const scope = scopeOf(next);
      if (scope === currentScope) return true;
      currentScope = scope;
      paging.reset();
      clear.hidden = !filter.value && currentScope === OPEN;
      restore = true;
      sequence += 1;
      for (const key of [ANSWERED, ALL]) counts.get(key).hidden = true;
      groups.clear();
      list.replaceChildren();
      more.hidden = true;
      for (const button of buttons) button.setAttribute("aria-pressed", String(button.dataset.scope === scope));
      ui.live.reloadView();
      return true;
    },
    async refresh(change) {
      if (restore) {
        pages = ui.router.memory()?.pages ?? 1;
        restore = false;
      }
      const version = sequence;
      const args = { ...(project === null ? { all: true } : { project }), state: currentScope === ALL ? "any" : currentScope,
        limit: PAGE_SIZE, ...filter.value.trim() ? { text: filter.value.trim() } : {} };
      const filtered = Boolean(filter.value.trim());
      const status = change.overview.status;
      const entry = status.projects.find(row => row.project === project);
      const projectCounts = entry?.error ? null : entry;
      const totals = project === null ? status.counts : projectCounts;
      const openCount = project === null ? status.counts.open_decisions : projectCounts?.open_decisions ?? null;
      const current = () => version === sequence && !disposed;
      const result = await paging.read(change, pages, async count => {
        const page = await readListPages(ui.api, LIST, args, count, current);
        if (current() && !filtered && currentScope === OPEN && openCount !== null && totals.answered_decisions == null) {
          page.answered = await ui.api.call(LIST, { ...args, state: ANSWERED });
          page.unavailable.push(...page.answered.unavailable);
        }
        return page;
      });
      if (!current() || !change.canApply() || !paging.accept(result)) return;
      pages = result.pages;
      const { items: rows, cursor } = result;
      projects = groupProjects(status.projects, result.unavailable, rows);
      const loaded = (state) => rows.filter((row) => row.resolution === state &&
        (state !== OPEN || (!row.archived && !row.ancestor_historical))).length;
      const morePages = cursor !== null;
      const served = filtered ? null : totals;
      const open = filtered ? (currentScope === ANSWERED ? null : loaded(OPEN)) : openCount;
      showCount(OPEN, open, filtered && morePages);
      if (served?.answered_decisions != null) showCount(ANSWERED, served.answered_decisions, false);
      else if (result.answered) showCount(ANSWERED, result.answered.items.length, result.answered.next_cursor !== null);
      else showCount(ANSWERED, currentScope === OPEN ? null : loaded(ANSWERED), morePages);
      if (served?.all_decisions != null) showCount(ALL, served.all_decisions, false);
      else showCount(ALL, currentScope === ALL ? rows.length : null, morePages);
      const byPath = new Map(projects.map(entry => [entry.project, entry]));
      const paths = new Set(project === null ? byPath.keys() : [project]);
      for (const path of groups.keys()) paths.add(path);
      const sections = [];
      for (const path of paths) {
        const entry = byPath.get(path);
        const mine = entry?.rows ?? [];
        let group = groups.get(path);
        if (group === undefined) {
          if (!mine.length) continue;
          const panel = decisionList();
          group = { panel, handles: new Map(),
            section: el("section", { class: "decision-group", "data-project": path }, panel) };
          groups.set(path, group);
        }
        group.handles = keepCards(group.panel, group.handles, mine,
          (row) => decisionCard(ui, row, { context: project === null, open: true }));
        if (group.handles.size === 0) {
          groups.delete(path);
          continue;
        }
        const name = ui.projects.name(path);
        group.section.setAttribute("aria-label", currentScope === OPEN && entry?.open_decisions != null && !entry.error
          ? name + " · " + entry.open_decisions + " open decisions" : name);
        sections.push(group.section);
      }
      if (project === null) {
        errors.replaceChildren(...projectReadErrors(ui.readErrors, projects, () => projects));
        unavailable.replaceChildren(...unavailableMark(projects));
      }
      arrangeChildren(list, sections.length ? sections : [el("p", { class: "muted decision-empty" }, filter.value ? "No matching decisions." : currentScope === ANSWERED
        ? "No answered decisions yet." : "No open decisions. Agents ask here when they need you.")]);
      more.hidden = cursor === null;
    },
    dispose() {
      disposed = true;
      root.replaceChildren();
    },
  };
}
