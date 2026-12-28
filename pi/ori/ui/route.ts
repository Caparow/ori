import { KIND_LABELS, STATUS_LABELS, SEARCH_MODES, TIMELINE_GROUPS, capitalised, dateTimeLabel, TASK_SEGMENTS, DECISION_SEGMENTS, FLOW_SEGMENTS, type DecisionSegment, type FlowSegment, type TaskSegment } from "./vocabulary.js";

export const views = ["Needs you", "Decisions", "Timeline", "Tasks", "Flows"] as const;
export type View = typeof views[number] | "Search" | "Files" | "Projects";

// Keys 1–6 open these; the sixth is Files in a project tab and All projects otherwise.
export function viewTabs(project: string | undefined): View[] {
  return [...views, project ? "Files" : "Projects"];
}

export function viewLabel(view: View, project: string | undefined): string {
  if (view === "Tasks") return project ? "Tasks" : "All tasks";
  if (view === "Flows") return project ? "Flows" : "All flows";
  if (view === "Projects") return "All projects";
  return view;
}

export interface Route {
  view: View;
  project?: string;
  // Inspecting a record or its files keeps the active project tab.
  pinned?: { kind: "record"; project: string; key: string } | { kind: "files"; project: string; task?: string };
  query: string;
  tasks: TaskSegment;
  decisions: DecisionSegment;
  flows: FlowSegment;
  filters: TaskFilters;
  timeline: TimelineFilter;
  search: SearchFacets;
}

export function routeSegments(route: Route) {
  function group<T extends string>(items: readonly { value: T; label: string }[], value: T, set: (value: T) => void) {
    const active = items.findIndex(item => item.value === value);
    return { items, active, select(index: number) {
      if (index === active || !items[index]) return false;
      set(items[index].value);
      return true;
    } };
  }
  switch (route.view) {
    case "Tasks": return group(TASK_SEGMENTS, route.tasks, value => { route.tasks = value; });
    case "Decisions": return group(DECISION_SEGMENTS, route.decisions, value => { route.decisions = value; });
    case "Flows": return group(FLOW_SEGMENTS, route.flows, value => { route.flows = value; });
  }
}

export interface TaskFilters {
  type: string | undefined;
  status: string | undefined;
  flowState: string | undefined;
  tags: string[];
  root: boolean;
}

export interface TimelineFilter {
  // Keys of the chosen event groups; undefined shows the default groups.
  groups: string[] | undefined;
  task: string | undefined;
  since: string | undefined;
  until: string | undefined;
}

export const NO_TIMELINE_FILTER: TimelineFilter = { groups: undefined, task: undefined, since: undefined, until: undefined };

export interface SearchFacets {
  mode: string;
  visibility: "shown" | "hidden" | "archived";
  type: string[];
  status: string[];
  field: string[];
  tags: string[];
}

export const DEFAULT_SEARCH: SearchFacets = { mode: "ranked", visibility: "shown", type: [], status: [], field: [], tags: [] };

export const NO_TASK_FILTERS: TaskFilters = { type: undefined, status: undefined, flowState: undefined, tags: [], root: false };

// Whether the tree holds matching tasks and their ancestors only.
export const matchesOnly = ({ type, status, flowState, tags }: TaskFilters) => !!(type || status || flowState || tags.length);

export function initialRoute(project: string | undefined): Route {
  return { view: "Needs you", project, query: "", tasks: "current", decisions: "open", flows: "active",
    filters: NO_TASK_FILTERS, timeline: NO_TIMELINE_FILTER, search: DEFAULT_SEARCH };
}

const tagLabel = (tags: string[]) => (tags.length === 1 ? "tag:" : "tags:") + tags.join(",");

export function taskLabels(filters: TaskFilters): string[] {
  const labels: string[] = [];
  if (filters.type) labels.push(KIND_LABELS[filters.type]);
  if (filters.status) labels.push(STATUS_LABELS[filters.status]);
  if (filters.flowState) labels.push(capitalised(filters.flowState));
  if (filters.tags.length) labels.push(tagLabel(filters.tags));
  if (filters.root) labels.push("Top-level only");
  return labels;
}

export const localStamp = (instant: string | undefined) => instant ? dateTimeLabel(instant) : "";

export function enabledGroups(filter: TimelineFilter) {
  return TIMELINE_GROUPS.filter(group => filter.groups ? filter.groups.includes(group.key) : group.default);
}

export function timelineLabels(route: Route): string[] {
  const filter = route.timeline;
  const labels: string[] = [];
  if (filter.groups) labels.push(enabledGroups(filter).map(group => group.label).join(", ") || "No groups");
  if (route.project && filter.task) labels.push(filter.task);
  if (filter.since) labels.push("from " + localStamp(filter.since));
  if (filter.until) labels.push("before " + localStamp(filter.until));
  return labels;
}

export const VISIBILITY: readonly { value: SearchFacets["visibility"]; label: string }[] = [
  { value: "shown", label: "Closed shown" },
  { value: "hidden", label: "Closed hidden" },
  { value: "archived", label: "Archived shown" },
];

export const visibilityLabel = (value: string) => VISIBILITY.find(item => item.value === value)!.label;

export function searchLabels(facets: SearchFacets): string[] {
  const labels: string[] = [];
  if (facets.mode !== DEFAULT_SEARCH.mode) labels.push(SEARCH_MODES.find(item => item.value === facets.mode)!.label);
  labels.push(visibilityLabel(facets.visibility).toLowerCase());
  if (facets.type.length) labels.push(facets.type.map(value => KIND_LABELS[value]).join(", "));
  if (facets.status.length) labels.push(facets.status.map(value => STATUS_LABELS[value]).join(", "));
  if (facets.field.length) labels.push(facets.field.join(", "));
  if (facets.tags.length) labels.push(tagLabel(facets.tags));
  return labels;
}

export function filterLabels(route: Route): string[] {
  switch (route.view) {
    case "Tasks": return taskLabels(route.filters);
    case "Timeline": return timelineLabels(route);
    case "Search": return searchLabels(route.search);
    default: return [];
  }
}
