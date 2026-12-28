import { choices, chosenValues, VALUE_SEPARATOR, type Choice, type FieldSet } from "./fields.js";
import { enabledGroups, localStamp, taskLabels, timelineLabels, VISIBILITY, visibilityLabel, DEFAULT_SEARCH, NO_TASK_FILTERS, NO_TIMELINE_FILTER, type SearchFacets, type Route, type TaskFilters, type View } from "./route.js";
import { SEARCH_FIELD_GROUPS, SEARCH_MODES, FLOW_FILTER_STATES, KIND_LABELS, STATUS_LABELS, TIMELINE_GROUPS, capitalised, parseTags, shortestSuffixes, timeZoneName } from "./vocabulary.js";

const ANY: Choice = { value: "", label: "Any" };

const FILTERS_ACTION = "Filters";

const tagField = (tags: string[]) => ({ label: "Tags · comma-separated (AND)", value: tags.join(", ") });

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

const ON_OFF: readonly Choice[] = [{ value: "off", label: "Off" }, { value: "on", label: "On" }];
const PERIOD_FORMAT = /^(\d{4})-(\d{2})-(\d{2})(?: (\d{2}):(\d{2}))?$/;
const PERIOD_HINT = "Enter a date (YYYY-MM-DD) or a local date and time (YYYY-MM-DD HH:MM)";

function timelineGroups(enabled: (group: typeof TIMELINE_GROUPS[number], index: number) => boolean) {
  const groups = TIMELINE_GROUPS.filter(enabled);
  const isDefault = TIMELINE_GROUPS.every(group => groups.includes(group) === group.default);
  return !isDefault ? groups.map(group => group.key) : undefined;
}

export function toggleLogs(route: Route) {
  const current = enabledGroups(route.timeline);
  const groups = timelineGroups(group => current.includes(group) !== (group.key === "logs"));
  route.timeline = { ...route.timeline, groups };
}

function timelineSheet(route: Route, registered?: readonly string[]): FieldSet {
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
  if (!route.project && registered?.length) {
    const labels = shortestSuffixes(registered);
    const index = fields.length;
    fields.push({ label: "Project", value: "",
      choices: [{ value: "", label: "All Projects" }, ...choices(registered, path => labels.get(path)!)],
      derive: project => {
        fields.length = index + 1;
        if (project) fields.push({ label: "Task ID", value: "" });
      } });
  }
  return { action: FILTERS_ACTION, dirty: false, fields };
}

function timelineReset(sheet: FieldSet) {
  sheet.fields.forEach((field, index) => {
    field.value = index < TIMELINE_GROUPS.length ? (TIMELINE_GROUPS[index].default ? "on" : "off") : "";
    field.derive?.(field.value, sheet.fields);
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

function applyTimeline(route: Route, sheet: FieldSet) {
  const values = sheet.fields.map(field => field.value);
  const groups = timelineGroups((_, i) => values[i] === "on");
  const rest = values.slice(TIMELINE_GROUPS.length);
  const task = route.project ? rest.shift()!.trim() : rest[3]?.trim();
  const since = parsePeriod("Period from", rest[0]);
  const until = parsePeriod("Period to", rest[1]);
  if (since && until && since >= until) throw new Error("Start time must precede end time");
  if (!route.project && rest[2]) route.project = rest[2];
  route.timeline = { groups, task: task || undefined, since, until };
}

const CLOSED_STATUS = "closed";
const CLOSED_FIELD = 1;
const STATUS_FIELD = 3;

// S39: hiding closed tasks removes Closed from the status filter; choosing Closed while they are hidden shows them.
function closedFilter(visibility: SearchFacets["visibility"], status: string[], changed: typeof CLOSED_FIELD | typeof STATUS_FIELD) {
  if (visibility === "hidden" && status.includes(CLOSED_STATUS)) {
    if (changed === CLOSED_FIELD) status = status.filter(value => value !== CLOSED_STATUS);
    else visibility = "shown";
  }
  return { visibility, status };
}

function searchSheet(facets: SearchFacets): FieldSet {
  return {
    action: FILTERS_ACTION,
    dirty: false,
    fields: [
      { label: "Mode", value: facets.mode, choices: SEARCH_MODES },
      { label: "Closed", value: facets.visibility, choices: VISIBILITY, derive: (text, fields) => {
        fields[STATUS_FIELD].value = closedFilter(text as SearchFacets["visibility"], chosenValues(fields[STATUS_FIELD]), CLOSED_FIELD).status.join(VALUE_SEPARATOR);
      } },
      { label: "Type", value: facets.type.join(VALUE_SEPARATOR), multiple: true, choices: choices(Object.keys(KIND_LABELS), kind => KIND_LABELS[kind]) },
      { label: "Status", value: facets.status.join(VALUE_SEPARATOR), multiple: true, choices: choices(Object.keys(STATUS_LABELS), key => STATUS_LABELS[key]),
        derive: (text, fields) => {
          const visibility = fields[CLOSED_FIELD].value as SearchFacets["visibility"];
          fields[CLOSED_FIELD].value = closedFilter(visibility, chosenValues({ ...fields[STATUS_FIELD], value: text }), STATUS_FIELD).visibility;
        },
        note: fields => "Closed state: " + visibilityLabel(fields[CLOSED_FIELD].value) },
      { label: "Field", value: facets.field.join(VALUE_SEPARATOR), multiple: true, choices: choices(SEARCH_FIELD_GROUPS.map(group => group.label), label => label) },
      tagField(facets.tags),
    ],
  };
}

function appliedSearch(sheet: FieldSet, previous: SearchFacets): SearchFacets {
  const [mode, closed, type, status, field, tags] = sheet.fields;
  const changed = previous.visibility !== "hidden" && previous.status.includes(CLOSED_STATUS) ? CLOSED_FIELD : STATUS_FIELD;
  const closedState = closedFilter(closed.value as SearchFacets["visibility"], chosenValues(status), changed);
  return { mode: mode.value, ...closedState, type: chosenValues(type), field: chosenValues(field), tags: parseTags(tags.value, "filter") };
}

function searchReset(sheet: FieldSet): void {
  const [, closed, type, status, field, tags] = sheet.fields;
  closed.value = DEFAULT_SEARCH.visibility;
  for (const item of [type, status, field, tags]) item.value = "";
  sheet.dirty = true;
}

export interface FilterSheet {
  heading: string;
  open(route: Route, registered?: readonly string[]): FieldSet;
  // Throws Error on invalid input; the sheet then stays open.
  apply(route: Route, sheet: FieldSet): void;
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
    apply: applyTimeline,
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
    reset: tasksReset,
    resettable: route => taskLabels(route.filters).length > 0,
    clear: route => {
      route.filters = NO_TASK_FILTERS;
    },
  },
};
