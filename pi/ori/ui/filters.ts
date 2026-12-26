import { choices, chosenValues, VALUE_SEPARATOR, type Choice, type FieldSet } from "./edit.js";
import { DEFAULT_SEARCH, NO_TASK_FILTERS, NO_TIMELINE_FILTER, type SearchFacets, type Route, type TaskFilters, type TimelineFilter, type View } from "./browse.js";
import { SEARCH_FIELD_GROUPS, SEARCH_MODES, FLOW_FILTER_STATES, KIND_LABELS, STATUS_LABELS, TIMELINE_GROUPS, capitalised, dateTimeLabel, parseTags, timeZoneName } from "./vocabulary.js";

const ANY: Choice = { value: "", label: "Any" };

const FILTERS_ACTION = "Filters";

const tagField = (tags: string[]) => ({ label: "Tags · comma-separated (AND)", value: tags.join(", ") });
const tagLabel = (tags: string[]) => (tags.length === 1 ? "tag:" : "tags:") + tags.join(",");

function tasksSheet(filters: TaskFilters): FieldSet {
  return {
    action: FILTERS_ACTION,
    dirty: false,
    fields: [
      { label: "Type", value: filters.type ?? "",
        choices: [ANY, ...choices(Object.keys(KIND_LABELS).filter(kind => kind !== "decision"), kind => KIND_LABELS[kind])] },
      { label: "Status", value: filters.status ?? "", choices: [ANY, ...choices(Object.keys(STATUS_LABELS), key => STATUS_LABELS[key])] },
      { label: "Flow", value: filters.flowState ?? "", choices: [ANY, ...choices(FLOW_FILTER_STATES, capitalised)] },
      tagField(filters.tags),
      { label: "Top-level only", value: String(filters.root), choices: [{ value: "false", label: "No" }, { value: "true", label: "Yes" }] },
    ],
  };
}

function tasksReset(sheet: FieldSet) {
  const [type, status, flow, tags, root] = sheet.fields;
  type.value = status.value = flow.value = tags.value = "";
  root.value = "false";
  sheet.dirty = true;
}

function appliedTasks(sheet: FieldSet): TaskFilters {
  const [type, status, flow, tags, root] = sheet.fields.map(field => field.value);
  return { type: type || undefined, status: status || undefined, flowState: flow || undefined, tags: parseTags(tags, "filter"), root: root === "true" };
}

function filterLabels(filters: TaskFilters): string[] {
  const labels: string[] = [];
  if (filters.type) labels.push(KIND_LABELS[filters.type]);
  if (filters.status) labels.push(STATUS_LABELS[filters.status]);
  if (filters.flowState) labels.push(capitalised(filters.flowState));
  if (filters.tags.length) labels.push(tagLabel(filters.tags));
  if (filters.root) labels.push("Top-level only");
  return labels;
}

const ON_OFF: readonly Choice[] = [{ value: "off", label: "Off" }, { value: "on", label: "On" }];
const PERIOD_FORMAT = /^(\d{4})-(\d{2})-(\d{2})(?: (\d{2}):(\d{2}))?$/;
const PERIOD_HINT = "Enter a date (YYYY-MM-DD) or a local date and time (YYYY-MM-DD HH:MM)";

const localStamp = (instant: string | undefined) => instant ? dateTimeLabel(instant) : "";

function enabledGroups(filter: TimelineFilter) {
  return TIMELINE_GROUPS.filter(group => filter.groups ? filter.groups.includes(group.key) : group.default);
}

function timelineSheet(route: Route): FieldSet {
  const zone = timeZoneName();
  const on = enabledGroups(route.timeline);
  const fields: FieldSet["fields"] = TIMELINE_GROUPS.map(group => ({
    label: group.label, value: on.includes(group) ? "on" : "off", choices: ON_OFF,
  }));
  if (route.project) fields.push({ label: "Task ID", value: route.timeline.task ?? "" });
  fields.push(
    { label: "Period from (" + zone + ") · YYYY-MM-DD or YYYY-MM-DD HH:MM", value: localStamp(route.timeline.since) },
    { label: "Period to (" + zone + ", exclusive) · YYYY-MM-DD or YYYY-MM-DD HH:MM", value: localStamp(route.timeline.until) },
  );
  return { action: FILTERS_ACTION, dirty: false, fields };
}

function timelineReset(sheet: FieldSet) {
  sheet.fields.forEach((field, index) => {
    field.value = index < TIMELINE_GROUPS.length ? (TIMELINE_GROUPS[index].default ? "on" : "off") : "";
  });
  sheet.dirty = true;
}

// Returns the UTC instant of a local date or date and time, or undefined for an empty value.
function parsePeriod(label: string, value: string): string | undefined {
  const text = value.trim();
  if (!text) return undefined;
  const match = PERIOD_FORMAT.exec(text);
  const [year, month, day, hour, minute] = (match ?? []).slice(1).map(part => (part === undefined ? 0 : Number(part)));
  const date = new Date(year, month - 1, day, hour, minute);
  if (!match || date.getFullYear() !== year || date.getMonth() !== month - 1 || date.getDate() !== day
    || date.getHours() !== hour || date.getMinutes() !== minute) throw new Error(label + " · " + PERIOD_HINT);
  return date.toISOString().slice(0, 16) + ":00Z";
}

function appliedTimeline(route: Route, sheet: FieldSet): TimelineFilter {
  const values = sheet.fields.map(field => field.value);
  const groups = TIMELINE_GROUPS.filter((_, i) => values[i] === "on");
  const isDefault = TIMELINE_GROUPS.every(group => groups.includes(group) === group.default);
  const rest = values.slice(TIMELINE_GROUPS.length);
  const task = route.project ? rest.shift()!.trim() : "";
  const since = parsePeriod("Period from", rest[0]);
  const until = parsePeriod("Period to", rest[1]);
  if (since && until && since >= until) throw new Error("Start time must precede end time");
  return { groups: groups.length && !isDefault ? groups.map(group => group.key) : undefined, task: task || undefined, since, until };
}

function timelineLabels(route: Route): string[] {
  const filter = route.timeline;
  const labels: string[] = [];
  if (filter.groups) labels.push(enabledGroups(filter).map(group => group.label).join(", "));
  if (route.project && filter.task) labels.push(filter.task);
  if (filter.since) labels.push("from " + localStamp(filter.since));
  if (filter.until) labels.push("before " + localStamp(filter.until));
  return labels;
}

const CLOSED_FIELD = 1;
const STATUS_FIELD = 3;

const VISIBILITY: readonly (Choice & { value: SearchFacets["visibility"] })[] = [
  { value: "shown", label: "Closed shown" },
  { value: "hidden", label: "Closed hidden" },
  { value: "archived", label: "Archived shown" },
];

const visibilityLabel = (value: string) => VISIBILITY.find(item => item.value === value)!.label;

function searchSheet(facets: SearchFacets): FieldSet {
  return {
    action: FILTERS_ACTION,
    dirty: false,
    fields: [
      { label: "Mode", value: facets.mode, choices: SEARCH_MODES },
      { label: "Closed", value: facets.visibility, choices: VISIBILITY, derive: (text, fields) => {
        if (text === "hidden") fields[STATUS_FIELD].value = chosenValues(fields[STATUS_FIELD]).filter(value => value !== CLOSED_STATUS).join(VALUE_SEPARATOR);
      } },
      { label: "Type", value: facets.type.join(VALUE_SEPARATOR), multiple: true, choices: choices(Object.keys(KIND_LABELS), kind => KIND_LABELS[kind]) },
      { label: "Status", value: facets.status.join(VALUE_SEPARATOR), multiple: true, choices: choices(Object.keys(STATUS_LABELS), key => STATUS_LABELS[key]),
        derive: (text, fields) => {
          if (chosenValues({ ...fields[STATUS_FIELD], value: text }).includes(CLOSED_STATUS) && fields[CLOSED_FIELD].value === "hidden") fields[CLOSED_FIELD].value = "shown";
        },
        note: fields => "Closed state: " + visibilityLabel(fields[CLOSED_FIELD].value) },
      { label: "Field", value: facets.field.join(VALUE_SEPARATOR), multiple: true, choices: choices(SEARCH_FIELD_GROUPS.map(group => group.label), label => label) },
      tagField(facets.tags),
    ],
  };
}

const CLOSED_STATUS = "closed";

// S39: hiding closed tasks removes Closed from the status filter; choosing Closed while they are hidden shows them.
function appliedSearch(sheet: FieldSet, previous: SearchFacets): SearchFacets {
  const [mode, closed, type, status, field, tags] = sheet.fields;
  let visibility = closed.value as SearchFacets["visibility"];
  let statuses = chosenValues(status);
  if (visibility === "hidden" && statuses.includes(CLOSED_STATUS)) {
    if (previous.visibility !== "hidden" && previous.status.includes(CLOSED_STATUS)) statuses = statuses.filter(value => value !== CLOSED_STATUS);
    else visibility = "shown";
  }
  return { mode: mode.value, visibility, type: chosenValues(type), status: statuses, field: chosenValues(field), tags: parseTags(tags.value, "filter") };
}

function searchReset(sheet: FieldSet): void {
  const [, closed, type, status, field, tags] = sheet.fields;
  closed.value = DEFAULT_SEARCH.visibility;
  for (const item of [type, status, field, tags]) item.value = "";
  sheet.dirty = true;
}

function searchLabels(facets: SearchFacets): string[] {
  const labels: string[] = [];
  if (facets.mode !== DEFAULT_SEARCH.mode) labels.push(SEARCH_MODES.find(item => item.value === facets.mode)!.label);
  labels.push(visibilityLabel(facets.visibility).toLowerCase());
  if (facets.type.length) labels.push(facets.type.map(value => KIND_LABELS[value]).join(", "));
  if (facets.status.length) labels.push(facets.status.map(value => STATUS_LABELS[value]).join(", "));
  if (facets.field.length) labels.push(facets.field.join(", "));
  if (facets.tags.length) labels.push(tagLabel(facets.tags));
  return labels;
}

export interface FilterSheet {
  heading: string;
  open(route: Route): FieldSet;
  // Throws Error on invalid input; the sheet then stays open.
  apply(route: Route, sheet: FieldSet): void;
  labels(route: Route): string[];
  resettable(route: Route): boolean;
  clear(route: Route): void;
  reset(sheet: FieldSet): void;
}

export const FILTER_SHEETS: Partial<Record<View, FilterSheet>> = {
  Search: {
    heading: FILTERS_ACTION,
    open: route => searchSheet(route.search),
    apply: (route, sheet) => {
      route.search = appliedSearch(sheet, route.search);
    },
    labels: route => searchLabels(route.search),
    resettable: ({ search }) => search.visibility !== DEFAULT_SEARCH.visibility
      || search.type.length + search.status.length + search.field.length + search.tags.length > 0,
    reset: searchReset,
    clear: route => {
      route.search = { ...DEFAULT_SEARCH, mode: route.search.mode };
    },
  },
  Timeline: {
    heading: FILTERS_ACTION,
    open: timelineSheet,
    apply: (route, sheet) => {
      route.timeline = appliedTimeline(route, sheet);
    },
    labels: timelineLabels,
    reset: timelineReset,
    resettable: route => timelineLabels(route).length > 0,
    clear: route => {
      route.timeline = NO_TIMELINE_FILTER;
    },
  },
  Tasks: {
    heading: FILTERS_ACTION,
    open: route => tasksSheet(route.filters),
    apply: (route, sheet) => {
      route.filters = appliedTasks(sheet);
    },
    labels: route => filterLabels(route.filters),
    reset: tasksReset,
    resettable: route => filterLabels(route.filters).length > 0,
    clear: route => {
      route.filters = NO_TASK_FILTERS;
    },
  },
};
