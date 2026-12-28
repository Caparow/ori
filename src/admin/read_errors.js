import { el } from "/admin/dom.js";

/** Keep overview order and report a project once if any read failed. */
export function reconcileProjects(projects, ...reports) {
  const rows = new Map(projects.map(row => [row.project, row]));
  for (const unavailable of reports) {
    for (const row of unavailable) {
      const current = rows.get(row.project);
      if (!current?.error) rows.set(row.project, { ...current, ...row });
    }
  }
  return [...rows.values()];
}

/** A list may include projects registered since the overview was read. */
export function groupProjects(projects, unavailable, rows) {
  const groups = new Map(reconcileProjects(projects, unavailable).map(entry =>
    [entry.project, { ...entry, rows: [] }]));
  for (const row of rows) {
    if (!groups.has(row.project)) groups.set(row.project, { project: row.project, rows: [] });
    groups.get(row.project).rows.push(row);
  }
  return [...groups.values()];
}

/** Retry reading a project: refresh everything, then toast when that project reads again (P24). */
export async function retryRead({ refresh, name, toast, refocus }, button, project, readable) {
  const doc = button.ownerDocument;
  const focused = doc.activeElement === button;
  if (!await refresh()) return;
  if (focused && !button.isConnected) refocus(doc, button.dataset.focus);
  if (readable()) toast(name(project) + " is readable again.");
}

/** The "Unavailable projects: N" mark beside a total that omits the projects whose rows carry an error. */
export function unavailableProjects(projects, { prefix = "", className = "unavailable-projects" } = {}) {
  const unavailable = projects.filter((row) => row.error).length;
  return unavailable > 0 ? [el("span", { class: className, role: "status" }, prefix + "Unavailable projects: " + unavailable)] : [];
}

/** The mark for a view whose banners collapse: from COLLAPSE_FROM projects up, the collapsed line carries the count. */
export function unavailableMark(projects) {
  return collapsesReadErrors(projects) ? [] : unavailableProjects(projects);
}

const COLLAPSE_FROM = 2;
const BANNERS_EXPANDED_KEY = "unavailable.expanded";
const RETRY_FOCUS = "retry-read:";

function readErrorBanner(projectName, row, retry) {
  const name = projectName(row.project);
  const served = row.error.cause != null;
  const cause = row.error.cause ?? row.error.message;
  return el("div", { class: "readerr", role: "status" },
    el("span", {}, el("b", {}, name), served ? " could not be read: " : " could not be read. ", cause,
      served && !cause.endsWith(".") ? "." : "", " ", row.error.fix,
      " Its tasks and decisions are missing here."),
    el("button", { type: "button", class: "btn small", "aria-label": "Retry reading " + name, "data-focus": RETRY_FOCUS + row.project,
      onClick: (event) => retry(event.currentTarget, row.project) }, "Retry"));
}

/** Whether the unreadable projects collapse into one line in place of their banners. */
export function collapsesReadErrors(projects) {
  return projects.filter((row) => row.error).length >= COLLAPSE_FROM;
}

/** A Retry can confirm recovery only from a successful list read and its overview. */
export function listReadErrors(actions) {
  let confirmed = [];
  return (projects, applied) => {
    confirmed = applied ? projects : [];
    return projectReadErrors(actions, projects, () => confirmed);
  };
}

export function projectReadErrors(actions, projects, currentProjects) {
  return readErrorBanners(actions, projects, "readerr-list", (button, project) =>
    retryRead(actions, button, project, () => currentProjects().some((item) => item.project === project && !item.error)));
}

/** One unreadable project keeps its banner; several collapse into a line that expands in place to the banners. */
export function readErrorBanners({ storage, name: projectName }, projects, listId, retry) {
  const failed = projects.filter((row) => row.error);
  const banners = failed.map((row) => readErrorBanner(projectName, row, retry));
  if (failed.length < COLLAPSE_FROM) return banners;
  const group = el("div", { class: "readerr-group" });
  const draw = () => {
    const expanded = storage.read(BANNERS_EXPANDED_KEY) === true;
    const toggle = el("button", { type: "button", class: "readerr readerr-toggle", "aria-expanded": String(expanded),
      "aria-controls": listId, "data-focus": "readerr-toggle",
      onClick: () => {
        storage.write(BANNERS_EXPANDED_KEY, !expanded);
        draw();
        group.firstElementChild.focus();
      } },
    el("span", { class: "readerr-disc", "aria-hidden": "true" }, expanded ? "▾" : "▸"),
    el("span", { class: "readerr-line" }, el("span", { class: "unavailable-projects" }, "Unavailable projects: " + failed.length),
      " · " + failed.map((row) => projectName(row.project)).join(", ")));
    group.replaceChildren(toggle, ...expanded ? [el("div", { class: "readerr-list", id: listId }, banners)] : []);
  };
  draw();
  return [group];
}
