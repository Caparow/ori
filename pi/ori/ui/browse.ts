import { basename } from "node:path";
import {
  complete,
  input,
  ActivityService,
  ArtifactService,
  DecisionService,
  FlowService,
  ProjectService,
  SearchService,
  StatusService,
  TaskService,
  pages,
  remainder,
  EventData_Archive,
  EventData_Log,
  EventData_Pass,
  EventData_Transition,
  EventData_Update,
  type Artifact,
  type AttentionItem,
  type Coverage,
  type Event,
  type Clients,
  type TaskDetail,
  type SearchHit,
  type TaskSummary,
  type UnavailableProject,
} from "ori-api";
import { readTask, type RecordDetail } from "./ledger.js";
import { TOP_LEVEL, type Choice } from "./edit.js";
import { ARCHIVED_STATUS, EMPTY_CHIP, NO_FLOW, RETRY_KEY, chipText, type Chip, DECISION_EVENT_VERBS, EVENT_VERBS, OWNER_EVENT_VERBS, SEARCH_FIELD_GROUPS, TIMELINE_GROUPS, eventGroup, SEMANTIC_MODE, STATUS_LABELS, actorLabel, ageLabel, budgetDetail, clockLabel, displayStatus, budgetList, dayHeading, dateTimeLabel, fileEventLabel, flowChip, formatTagList, hashLabel, revisionLabel, capitalised, sizeLabel, statusChip, waitLabel, linkLabel, linkPeer, yesNoLabel, DECISION_SEGMENTS, FLOW_SEGMENTS, type DecisionSegment, type FlowSegment, type TaskSegment } from "./vocabulary.js";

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
export function shortViewLabel(view: View): string {
  return view;
}

export interface Route {
  view: View;
  project?: string;
  fileProject?: string;
  task?: string;
  query: string;
  tasks: TaskSegment;
  decisions: DecisionSegment;
  flows: FlowSegment;
  filters: TaskFilters;
  timeline: TimelineFilter;
  search: SearchFacets;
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

function groupEvents(groups: readonly string[] | undefined): string[] | undefined {
  return groups && [...new Set(TIMELINE_GROUPS.filter(group => groups.includes(group.key)).flatMap(group => group.events))];
}

export interface SearchFacets {
  mode: string;
  visibility: "shown" | "hidden" | "archived";
  type: string[];
  status: string[];
  field: string[];
  tags: string[];
}

export const DEFAULT_SEARCH: SearchFacets = { mode: "ranked", visibility: "shown", type: [], status: [], field: [], tags: [] };

const TASK_HITS_HEADING = "Tasks & decisions";
const FILE_HITS_HEADING = "Stored & linked files";

export function hitStatus(hit: Pick<SearchHit, "taskId" | "taskArchived" | "taskStatus" | "taskType">): string | undefined {
  if (hit.taskId === undefined) return undefined;
  if (hit.taskArchived) return ARCHIVED_STATUS;
  if (hit.taskStatus === undefined) throw new Error("Search hit " + hit.taskId + " has no task status");
  return displayStatus({ type: hit.taskType, status: hit.taskStatus });
}

export const NO_TASK_FILTERS: TaskFilters = { type: undefined, status: undefined, flowState: undefined, tags: [], root: false };

// The project a page reads: Files keeps the project it was opened from when the route has none.
export function scopeProject(route: Route): string | undefined {
  return route.view === "Files" ? route.project ?? route.fileProject : route.project;
}

export function initialRoute(project: string | undefined): Route {
  return { view: "Needs you", project, query: "", tasks: "current", decisions: "open", flows: "active",
    filters: NO_TASK_FILTERS, timeline: NO_TIMELINE_FILTER, search: DEFAULT_SEARCH };
}

export const REGISTER_ROW_TITLE = "Register project…";

// Why a project could not be read and what to do about it, as the server words them.
export interface UnreadableSource {
  cause: string;
  fix: string;
}

type Target = { kind: "task" | "flow" | "register" }
  | { kind: "project"; failure?: UnreadableSource }
  | { kind: "unavailable"; sources: { project: string; source: UnreadableSource }[] }
  | { kind: "event"; event: Event }
  | { kind: "hit"; hit: SearchHit }
  | { kind: "file"; file: Artifact };

export interface Row {
  key: string;
  project: string;
  id: string;
  title: string;
  state: string;
  depth: number;
  context: boolean;
  chip: Chip;
  // The flow state key of a task row, or NO_FLOW; rows that carry no flow mark leave it unset.
  flow?: string;
  subtitle?: string;
  progress?: string;
  assignee?: string;
  section?: string;
  target: Target;
}

export interface List {
  rows: Row[];
  warnings: string[];
  nextCursor?: string;
  older?: boolean;
  counts?: Partial<Record<FlowSegment | DecisionSegment, number>>;
  // Projects in scope that could not be read; the interface words the count.
  unavailableProjects?: number;
  calm?: boolean;
  unreadable?: Unreadable[];
  // The read failed; the page keeps its own failure notice instead of an empty-list text.
  failed?: boolean;
}

export interface Unreadable {
  headline: string;
  message: string;
}

export interface ReaderLink {
  project: string;
  id: string;
  title: string;
  kind: "parent" | "subtask" | "link" | "decision";
}

export interface Detail {
  sections: { label: string; body: string; markdown?: boolean; location?: boolean; chip?: Chip; heading?: boolean; open?: ReaderLink }[];
  record?: RecordDetail;
}

function row(project: string, id: string, state: string, title: string, target: Target): Row {
  const identity = target.kind === "event" ? target.event.eventId
    : target.kind === "hit" ? target.hit.hit : target.kind === "file" ? target.file.name : id;
  return { project, id, state, chip: { word: state, role: "muted" }, title, target, depth: 0, context: false, key: JSON.stringify([project, id, target.kind, identity]) };
}

interface TaskLike {
  project: string;
  id: string;
  status: string;
  title: string;
  type_?: string;
  disposition?: string;
  childDone?: bigint;
  childTotal?: bigint;
  assignee?: string;
}

const FIELD_GAP = "  ";
const PROJECT_OWNER = "Project";

// Each field of a file row is padded to the widest value of its column, so it starts at the same cell in every row.
function fileChips(files: Pick<Artifact, "taskId" | "source" | "revision" | "recordedAt" | "size">[], now: Date) {
  const cells = files.map(file => ({
    owner: file.taskId ? undefined : PROJECT_OWNER,
    source: file.source,
    revision: revisionLabel(file.revision),
    age: file.recordedAt ? ageLabel(file.recordedAt, now) : "",
    size: sizeLabel(file.size),
  }));
  const widest = (field: "source" | "revision" | "age" | "size") => Math.max(0, ...cells.map(cell => cell[field].length));
  const [source, revision, age, size] = [widest("source"), widest("revision"), widest("age"), widest("size")];
  const fieldsChip = (fields: (string | undefined)[], short?: Chip): Chip => {
    const [word, ...rest] = fields.filter(field => field !== undefined);
    return { word, detail: rest.join(FIELD_GAP), short, role: "muted" };
  };
  return cells.map(cell => fieldsChip(
    [cell.owner, cell.source.padEnd(source), cell.revision.padEnd(revision), cell.age.padEnd(age), cell.size.padStart(size)],
    fieldsChip([cell.owner, cell.source.padEnd(source), cell.size.padStart(size)])));
}

const UNASSIGNED = "unassigned";
const IN_PROGRESS_SECTION = "In progress";

function taskRow(t: TaskLike, section?: string) {
  const result = row(t.project, t.id, t.status, t.title, { kind: "task" });
  result.chip = statusChip(displayStatus({ type: t.type_, status: t.status, disposition: t.disposition }));
  if (t.childTotal) result.progress = "[" + t.childDone + "/" + t.childTotal + "]";
  result.section = section;
  if (section === IN_PROGRESS_SECTION) result.assignee = t.assignee ?? UNASSIGNED;
  return result;
}

// A served task item carries its flow's state; none served means the task has no flow.
function servedFlow(result: Row, item: Pick<TaskSummary | AttentionItem | SearchHit, "flowState">) {
  result.flow = item.flowState ?? NO_FLOW;
  return result;
}

const taskKey = (project: string, id: string) => JSON.stringify([project, id]);

function tree(items: TaskSummary[]) {
  const depths = new Map<string, number>();
  return items.map(item => {
    const result = servedFlow(taskRow(item), item);
    result.context = item.context === true;
    result.depth = item.parent ? (depths.get(taskKey(item.project, item.parent)) ?? 0) + 1 : 0;
    depths.set(taskKey(item.project, item.id), result.depth);
    return result;
  });
}

const TASK_TIMELINE_EVENTS = 5n;
const FLOW_ORDER = ["waiting", "running", "paused", "closed"];
const inSegment = (segment: FlowSegment, state: string) =>
  segment === "all" || (segment === "active" ? state !== "closed" : segment === state);

function owningProject(path: string | undefined, scope: string | undefined) {
  const project = path ?? scope;
  if (!project) throw new Error("Missing project in workspace result");
  return project;
}

function flowPages(client: Clients, scope: { project?: string; all?: boolean }, state?: string) {
  return pages(cursor => client.flows.flowListJson(input(FlowService.methods.flowlist.In, { ...scope, state, cursor })));
}

export async function workspaceAttention(client: Clients, project?: string) {
  const scope = project ? { project } : { all: true };
  const [status, waiting] = await Promise.all([
    client.projects.projectStatusJson(input(ProjectService.methods.projectstatus.In, scope)),
    flowPages(client, scope, "waiting"),
  ]);
  const count = status.counts.attention;
  const unavailable = new Set([
    ...status.projects.filter(summary => summary.error).map(summary => summary.project),
    ...waiting.flatMap(page => (page.unavailable ?? []).map(item => item.project)),
  ]);
  return { status, waiting, count, unavailable: BigInt(unavailable.size), project };
}

export async function moveTargets(client: Clients, project: string, task: TaskDetail): Promise<Choice[]> {
  const parts = await pages(cursor => client.tasks.taskListJson(input(TaskService.methods.tasklist.In, { project, cursor })));
  const all = parts.flatMap(part => part.items);
  const excluded = new Set([task.id]);
  for (let grew = true; grew;) {
    grew = false;
    for (const item of all) {
      if (item.parent && excluded.has(item.parent) && !excluded.has(item.id)) {
        excluded.add(item.id);
        grew = true;
      }
    }
  }
  const targets = all.filter(item => !excluded.has(item.id) && item.id !== task.parent && item.type_ !== "decision" && item.status !== "closed")
    .map(item => ({ value: item.id, label: item.id + "  " + item.title }));
  return [...(task.parent ? [{ value: TOP_LEVEL, label: TOP_LEVEL }] : []), ...targets];
}

export const UNREADABLE_TAB = "(!)";

const RETRY_KEY_TEXT = "Press " + RETRY_KEY;
const RETRY_SENTENCE = RETRY_KEY_TEXT + " to retry.";
const UNREADABLE_GLYPH = "!";
export const UNAVAILABLE_PROJECTS_LABEL = "Unavailable projects: ";
const COLLAPSED_CHIP: Chip = { glyph: UNREADABLE_GLYPH, word: "", role: "warning", wordOnly: true };

// S21: a project's count is its open decisions, blocked tasks and waiting flows; zero shows nothing.
export const UNREADABLE_CHIP: Chip = { glyph: UNREADABLE_GLYPH, word: "Unreadable", role: "warning" };

type Attention = Awaited<ReturnType<typeof workspaceAttention>>;

function sourceOf(error: UnavailableProject["error"]): UnreadableSource {
  return { cause: error.cause ?? error.message, fix: error.fix };
}

function unreadableSources(attention: Attention): Map<string, UnreadableSource> {
  const unreadable = new Map<string, UnreadableSource>();
  for (const item of attention.waiting.flatMap(page => page.unavailable ?? [])) unreadable.set(item.project, sourceOf(item.error));
  for (const summary of attention.status.projects) if (summary.error) unreadable.set(summary.project, sourceOf(summary.error));
  return unreadable;
}

export function unreadableProjects(attention: Attention): Set<string> {
  return new Set(unreadableSources(attention).keys());
}

export function tabAttention(attention: Attention): Record<string, string> {
  const unreadable = unreadableProjects(attention);
  const result: Record<string, string> = {};
  for (const summary of attention.status.projects) {
    if (unreadable.has(summary.project)) {
      result[summary.project] = UNREADABLE_TAB;
      continue;
    }
    if (summary.attention === undefined) throw new Error("Project summary without attention: " + summary.project);
    if (summary.attention > 0n) result[summary.project] = "(" + summary.attention + ")";
  }
  return result;
}

export async function browse(client: Clients, route: Route, cursor?: string,
  sharedAttention?: () => ReturnType<typeof workspaceAttention>): Promise<List> {
  const unreadable = new Map<string, UnreadableSource>();
  const list = await browseView(client, route, cursor, unreadable, sharedAttention);
  const unavailableProjects = (list.unavailableProjects ?? (route.project ? 0 : unreadable.size)) || undefined;
  if (!unreadable.size) return { ...list, unavailableProjects };
  if (unreadable.size < COLLAPSED_UNREADABLE) {
    return { ...list, unavailableProjects, calm: false, unreadable: [...unreadable].map(([project, { cause }]) => ({ headline: projectName(project) + " could not be read", message: cause })) };
  }
  const sources = [...unreadable].map(([project, source]) => ({ project, source }));
  const names = sources.map(({ project }) => projectName(project)).join(", ");
  const summary = row("", "", "", UNAVAILABLE_PROJECTS_LABEL + sources.length + " · " + names, { kind: "unavailable", sources });
  summary.chip = COLLAPSED_CHIP;
  return { ...list, rows: [summary, ...list.rows], unavailableProjects, calm: false };
}

// From this many unreadable projects on, a view shows one line that opens the list of them (S50).
const COLLAPSED_UNREADABLE = 2;

interface Reading {
  client: Clients;
  route: Route;
  cursor: string | undefined;
  project: string | undefined;
  scope: { project?: string; all?: boolean };
  warnings: Set<string>;
  unreadable: Map<string, UnreadableSource>;
  sharedAttention?: () => ReturnType<typeof workspaceAttention>;
}

// The part of a list a view reads itself; the warnings gathered while reading are added after it.
type ViewList = Omit<List, "warnings">;

function collect<T>(reading: Reading, parts: { items: T[]; unavailable?: UnavailableProject[] }[]): T[] {
  for (const page of parts) {
    for (const item of page.unavailable ?? []) {
      reading.unreadable.set(item.project, sourceOf(item.error));
    }
  }
  return parts.flatMap(part => part.items);
}

function flowRows(reading: Reading, parts: Awaited<ReturnType<typeof flowPages>>, section?: string) {
  return collect(reading, parts).sort((a, b) => (b.since ?? "").localeCompare(a.since ?? "")).map(f => {
    const result = row(owningProject(f.project, reading.project), f.taskId, f.state, f.title, { kind: "flow" });
    const waitText = f.state === "waiting" && f.wait?.key ? waitLabel(f.wait.key) : undefined;
    const detail = [waitText, f.budget ? budgetList(f.budget.used, f.budget.cap) : undefined].filter(part => part !== undefined).join("  ") || undefined;
    const chip = flowChip(f.state, detail);
    result.chip = { ...chip, short: waitText ? { ...chip, word: waitText, detail: undefined } : undefined };
    result.section = section;
    return result;
  });
}

// The shared read covers one project when the page is in a project tab; the list of projects reads them all.
async function projectsView({ client, project, sharedAttention }: Reading): Promise<ViewList> {
  const [list, attention] = await Promise.all([
    client.projects.projectListJson(input(ProjectService.methods.projectlist.In, {})),
    sharedAttention && project === undefined ? sharedAttention() : workspaceAttention(client),
  ]);
  const unreadable = unreadableSources(attention);
  const projects = list.projects.map(path => {
    const failure = unreadable.get(path);
    const item = row(path, "", "", path, { kind: "project", failure });
    if (failure) item.chip = UNREADABLE_CHIP;
    return item;
  });
  return { rows: [...projects, row("", "", "", REGISTER_ROW_TITLE, { kind: "register" })] };
}

async function needsYouView(reading: Reading): Promise<ViewList> {
  const { client, project, scope, warnings, unreadable, sharedAttention } = reading;
  const rows: Row[] = [];
  const [{ status, waiting, unavailable }, roots] = await Promise.all([
    sharedAttention ? sharedAttention() : workspaceAttention(client, project),
    pages(cursor => client.tasks.taskListJson(input(TaskService.methods.tasklist.In,
      { ...scope, root: true, status: "in-progress", excludeDecisions: true, cursor }))),
  ]);
  for (const summary of status.projects) {
    if (!summary.error) continue;
    unreadable.set(summary.project, sourceOf(summary.error));
  }
  if (status.more.needsInput || status.more.decisionsOpen || status.more.blocked) {
    warnings.add("Showing attention highlights · see Tasks and Decisions for all rows");
  }
  for (const item of status.decisionsOpen) {
    rows.push(taskRow({ project: item.project, id: item.id, status: "planned", title: item.title, type_: "decision" }, "Decisions"));
  }
  const key = (item: Row) => taskKey(item.project, item.id);
  rows.push(...status.blocked.map(item => servedFlow(taskRow(item, "Blocked"), item)));
  const earlier = new Set(rows.map(key));
  rows.push(...flowRows(reading, waiting, "Waiting on a reply").filter(item => !earlier.has(key(item))));
  const listed = new Set(rows.map(key));
  const calm = rows.length === 0;
  rows.push(...collect(reading, roots).filter(item => !listed.has(taskKey(item.project, item.id))).map(item => servedFlow(taskRow(item, IN_PROGRESS_SECTION), item)));
  return { rows, calm, unavailableProjects: Number(unavailable) };
}

async function tasksView(reading: Reading): Promise<ViewList> {
  const { client, route, scope } = reading;
  const { filters } = route;
  const parts = await pages(cursor => client.tasks.taskListJson(input(TaskService.methods.tasklist.In,
    { ...scope, cursor, excludeDecisions: true, view: route.tasks, type: filters.type, status: filters.status,
      flowState: filters.flowState, tag: filters.tags.length ? filters.tags : undefined, root: filters.root || undefined,
      treeContext: !filters.root && (filters.type || filters.status || filters.flowState || filters.tags.length) ? true : undefined })));
  return { rows: tree(collect(reading, parts)) };
}

async function decisionsView(reading: Reading): Promise<ViewList> {
  const { client, route, scope } = reading;
  const parts = await pages(cursor => client.decisions.taskDecisionsJson(input(DecisionService.methods.taskdecisions.In,
    { ...scope, cursor })));
  const items = collect(reading, parts).map(d => {
    const item = row(d.project, d.id, d.resolution ?? d.status, d.title, { kind: "task" });
    const status = displayStatus({ type: "decision", status: d.status, resolution: d.resolution });
    item.chip = statusChip(status);
    return { item, status };
  });
  const inDecisionSegment = (segment: DecisionSegment, status: string) => segment === "all" || status === segment;
  const counts: Record<DecisionSegment, number> = { open: 0, answered: 0, all: items.length };
  for (const { status } of items) if (status === "open" || status === "answered") counts[status]++;
  return { rows: items.filter(({ status }) => inDecisionSegment(route.decisions, status)).map(({ item }) => item), counts };
}

const TIMELINE_PAGE = 25;

async function timelineView(reading: Reading): Promise<ViewList> {
  const { client, route, scope, project, cursor } = reading;
  const chosen = route.timeline.groups;
  const rows: Row[] = [];
  let next = cursor;
  // A creation belongs to Decisions or Lifecycle by the record's type, which only the client knows, so it reads on until the page is full.
  do {
    const part = await client.activity.timelineJson(input(ActivityService.methods.timeline.In, { ...scope, cursor: next, limit: BigInt(TIMELINE_PAGE - rows.length),
      event: groupEvents(chosen), task: project ? route.timeline.task : undefined, since: route.timeline.since, until: route.timeline.until }));
    next = part.nextCursor;
    for (const event of collect(reading, [part])) {
      const group = eventGroup(event.type_, event.taskType);
      if (chosen && (group === undefined || !chosen.includes(group))) continue;
      const clock = event.recordedAt ? clockLabel(event.recordedAt) : "";
      const item = row(owningProject(event.project, project), event.taskId ?? "", event.type_,
        clock + "  " + eventSentence(event) + (event.taskTitle ? "  ·  " + event.taskTitle : ""), { kind: "event", event });
      item.chip = EMPTY_CHIP;
      item.section = event.recordedAt ? dayHeading(event.recordedAt, new Date()) : undefined;
      rows.push(item);
    }
  } while (next && rows.length < TIMELINE_PAGE);
  return { rows, nextCursor: next, older: cursor !== undefined };
}

async function flowsView(reading: Reading): Promise<ViewList> {
  const { client, route, scope } = reading;
  const items = flowRows(reading, await flowPages(client, scope)).sort((a, b) => FLOW_ORDER.indexOf(a.state) - FLOW_ORDER.indexOf(b.state));
  const counts = Object.fromEntries(FLOW_SEGMENTS.map(segment => [segment.value, items.filter(item => inSegment(segment.value, item.state)).length])) as Record<FlowSegment, number>;
  return { rows: items.filter(item => inSegment(route.flows, item.state)), counts };
}

function partialSearchWarning(part: { partial: boolean; unavailableCount: bigint; coverage?: Coverage[] }) {
  const coverage = part.coverage ?? [];
  const unsearched = coverage.filter(item => item.error).map(item => projectName(item.project)).join(", ");
  const indexing = coverage.some(item => item.partial && !item.error);
  // The count and the names come first because the status line cuts the end of a long warning.
  return ["Partial search",
    part.unavailableCount ? "Unavailable sources: " + part.unavailableCount : "",
    unsearched,
    indexing ? "Indexing incomplete" : ""].filter(Boolean).join(" · ");
}

function hitRow(hit: SearchHit, project: string | undefined) {
  const owner = owningProject(hit.project, project);
  const status = hitStatus(hit);
  const isFile = hit.artifact !== undefined;
  const id = hit.taskId ?? hit.task ?? "";
  const item = row(owner, id, hit.field, isFile ? hit.artifact! : hit.taskTitle || hit.text || hit.snippet || hit.label || "", { kind: "hit", hit });
  item.chip = status ? statusChip(status) : EMPTY_CHIP;
  return { item, isFile, key: JSON.stringify([owner, id, hit.artifact ?? ""]) };
}

async function searchView(reading: Reading): Promise<ViewList> {
  const { client, route, scope, project, warnings } = reading;
  if (!route.query) return { rows: [] };
  const facets = route.search;
  if (facets.mode === SEMANTIC_MODE) {
    const settings = await client.status.settingsJson(input(StatusService.methods.settings.In, {}));
    if (!settings.semanticSearch) {
      if (settings.semanticFix === undefined) throw new Error("Daemon reports no semantic search fix");
      warnings.add(settings.semanticFix);
      return { rows: [] };
    }
  }
  // activeOnly hides closed and archived branches together; archived:false alone keeps closed ones.
  const closedShown = facets.visibility === "shown" || facets.status.includes("closed");
  const fields = SEARCH_FIELD_GROUPS.filter(item => facets.field.includes(item.label)).flatMap(item => [...item.fields]);
  const parts = await pages(cursor => client.search.searchQueryJson(input(SearchService.methods.searchquery.In,
    { ...scope, cursor, text: route.query, verbose: true, mode: facets.mode,
      activeOnly: facets.visibility === "hidden" && !closedShown,
      archived: facets.visibility !== "archived" && closedShown ? false : undefined,
      type: facets.type.length ? facets.type : undefined, status: facets.status.length ? facets.status : undefined,
      field: fields.length ? fields : undefined, tag: facets.tags.length ? facets.tags : undefined })));
  const taskRows = new Map<string, Row>();
  const fileRows = new Map<string, Row>();
  for (const part of parts) {
    if (part.partial || part.unavailableCount) warnings.add(partialSearchWarning(part));
    for (const hit of part.items) {
      const { item, isFile, key } = hitRow(hit, project);
      const group = isFile ? fileRows : taskRows;
      if (!group.has(key)) group.set(key, item);
    }
  }
  for (const item of taskRows.values()) {
    if (item.target.kind === "hit" && item.target.hit.taskType !== "decision") servedFlow(item, item.target.hit);
  }
  const rows: Row[] = [];
  for (const [heading, group] of [[TASK_HITS_HEADING, taskRows], [FILE_HITS_HEADING, fileRows]] as const) {
    for (const item of group.values()) {
      item.section = heading + " (" + group.size + ")";
      rows.push(item);
    }
  }
  return { rows };
}

async function filesView(reading: Reading): Promise<ViewList> {
  const { client, route, project } = reading;
  if (!project) return { rows: [] };
  const parts = await pages(cursor => client.artifacts.artifactListJson(input(ArtifactService.methods.artifactlist.In,
    { project, task: route.task, direct: route.task ? true : undefined, cursor })));
  const files = collect(reading, parts);
  const chips = fileChips(files, new Date());
  return {
    rows: files.map((file, i) => {
      const item = row(project, file.taskId ?? "", revisionLabel(file.revision), file.name, { kind: "file", file });
      item.chip = chips[i];
      item.subtitle = actorLabel(file.author) + "  " + (file.sha256 ? hashLabel(file.sha256, false) : file.location);
      return item;
    }),
  };
}

const VIEW_READERS: Readonly<Record<View, (reading: Reading) => Promise<ViewList>>> = {
  "Projects": projectsView, "Needs you": needsYouView, "Tasks": tasksView, "Decisions": decisionsView,
  "Timeline": timelineView, "Flows": flowsView, "Search": searchView, "Files": filesView,
};

async function browseView(client: Clients, route: Route, cursor: string | undefined, unreadable: Map<string, UnreadableSource>,
  sharedAttention?: () => ReturnType<typeof workspaceAttention>): Promise<List> {
  const project = scopeProject(route);
  const reading: Reading = { client, route, cursor, project, scope: project ? { project } : { all: true },
    warnings: new Set<string>(), unreadable, sharedAttention };
  const list = await VIEW_READERS[route.view](reading);
  // Attention groups overlap. Keep the first (most urgent) reason to show each task.
  const unique = new Map<string, Row>();
  for (const item of list.rows) if (!unique.has(item.key)) unique.set(item.key, item);
  return { ...list, rows: [...unique.values()], warnings: [...reading.warnings] };
}

export function projectName(path: string) {
  return path ? basename(path) || path : "All projects";
}

function eventLabel(key: string) {
  const words = key.replaceAll("_", " ").replace(/([a-z])([A-Z])/g, "$1 $2").toLowerCase();
  return words === "desc" ? "Description" : capitalised(words);
}

// Event types the daemon lists beside its link events; they read as the link events.
const LINK_EVENT_TYPES: Readonly<Record<string, string>> = { link: "task_link", unlink: "task_unlink" };
// The event names no other end of the link, so the sentence says only which side it was.
const LINK_TARGETS: Readonly<Record<string, string>> = { task_link: " to another task", task_unlink: " from another task" };

function tagEdit({ patch, tagsAdded = [], tagsRemoved = [] }: EventData_Update, id: string): string | undefined {
  if (Object.values(patch.toJSON()).some(value => value !== undefined)) return;
  const preview = (tags: string[], sign = "", limit = 3) => tags.slice(0, limit).map(tag => sign + "#" + tag).join(", ")
    + (tags.length > limit ? " +" + (tags.length - limit) + " more" : "");
  if (tagsAdded.length && tagsRemoved.length) {
    return "updated tags (" + preview(tagsAdded, "+", 2) + ", " + preview(tagsRemoved, "-", 2) + ") on " + id;
  }
  const tags = tagsAdded.length ? tagsAdded : tagsRemoved;
  if (!tags.length) return;
  return (tagsAdded.length ? "added " : "removed ") + (tags.length === 1 ? "tag " : "tags ") + preview(tags)
    + (tagsAdded.length ? " on " : " from ") + id;
}

// An event reads as actor, action, record (S30).
export function eventSentence(event: Event): string {
  const id = event.taskId ?? PROJECT_OWNER;
  const file = event.artifact?.name ?? (event.payload && "artifactChange" in event.payload ? event.payload.artifactChange.name : "");
  const status = (value: string | undefined) => value ? statusChip(value).word : "";
  const disposition = event.payload instanceof EventData_Transition ? event.payload.patch?.disposition : undefined;
  const reached = (value: string) => status(displayStatus({ type: "task", status: value, disposition }));
  const left = (value: string) => status(displayStatus({ type: "task", status: value, disposition: event.previousDisposition }));
  const type = LINK_EVENT_TYPES[event.type_] ?? event.type_;
  const verb = (event.author?.kind === "owner" ? OWNER_EVENT_VERBS[type] : undefined)
    ?? (event.taskType === "decision" ? DECISION_EVENT_VERBS[type] : undefined) ?? EVENT_VERBS[type];
  let phrase: string;
  if (type === "status") {
    phrase = event.previousStatus && event.newStatus ? "changed status from " + left(event.previousStatus) + " to " + reached(event.newStatus) + " on " + id
      : event.newStatus ? "changed status to " + reached(event.newStatus) + " on " + id : verb + " " + id;
  } else if (type === "updated" && event.payload instanceof EventData_Update) {
    phrase = tagEdit(event.payload, id) ?? verb + " " + id;
  } else if (verb === undefined) {
    phrase = eventLabel(type).toLowerCase() + " " + id;
  } else if (type.startsWith("artifact_")) {
    phrase = verb + " " + file + (type === "artifact_remove" ? " from " : " on ") + id;
  } else if (type.startsWith("flow_pass_")) {
    if (!(event.payload instanceof EventData_Pass)) throw new Error("Invalid pass event");
    phrase = verb + " " + event.payload.key + " on " + id;
  } else {
    phrase = verb + " " + id + (LINK_TARGETS[type] ?? "");
  }
  return actorLabel(event.author) + " " + phrase;
}

async function archivedSentence(client: Clients, project: string, task: string) {
  const { items } = await client.activity.timelineJson(input(ActivityService.methods.timeline.In,
    { project, task, event: ["archive"], limit: 1n }));
  const event = items[0];
  if (!event) return "It returns as " + STATUS_LABELS.closed + ".";
  if (!(event.payload instanceof EventData_Archive) || !event.payload.disposition || !event.previousStatus) {
    throw new Error("Invalid archive event");
  }
  return "Archived as " + capitalised(event.payload.disposition) + " by " + actorLabel(event.author)
    + ". It returns as " + STATUS_LABELS[event.previousStatus] + ".";
}

export async function inspect(client: Clients, item: Row, expanded: boolean): Promise<Detail> {
  const { target, project, id: task } = item;
  const scope = { project, task };
  const sections: Detail["sections"] = [];
  function add(label: string, body: string | undefined, markdown?: boolean, location?: boolean) {
    if (body) sections.push({ label, body, markdown, location });
  }
  const addFlow = (chip: Chip) => sections.push({ label: "Flow", body: chipText(chip), chip });
  async function addFlowDetail(flow: Awaited<ReturnType<Clients["flows"]["flowStatusJson"]>>["flow"]) {
    if (flow.wait) add("Waiting for", waitLabel(flow.wait.key) + "  " + (flow.wait.reason ?? ""));
    for (const key of ["checkpoint", "next", "outcome"] as const) {
      const text = await complete(client, project, task, flow.continuations, key, flow[key]);
      add(capitalised(key), text, true);
    }
    if (flow.budget) add("Budget", budgetDetail(flow.budget.used, flow.budget.cap, flow.budget.open)
      + (flow.budget.deadline ? "  " + dateTimeLabel(flow.budget.deadline) : ""));
    for (const pass of flow.openPasses) add("Pass " + pass.round, pass.key + "  " + pass.assignment);
  }
  function addFailure(source: UnreadableSource) {
    add("Cause", source.cause);
    add("Fix", source.fix);
    add("Retry", RETRY_KEY_TEXT);
  }
  switch (target.kind) {
    case "project":
      if (target.failure) addFailure(target.failure);
      break;
    case "unavailable":
      target.sources.forEach(({ project: path, source }, i) => {
        if (i) sections.push({ label: "", body: "" });
        const cause = source.cause.endsWith(".") ? source.cause : source.cause + ".";
        for (const body of [projectName(path) + " " + cause, source.fix, RETRY_SENTENCE]) sections.push({ label: "", body });
      });
      break;
    case "task": {
      const record = await readTask(client, project, task);
      const t = record.task;
      if (t.archived || t.ancestorHistorical) add("Read only", "Historical branch");
      if (t.archived && !t.parent) add("Archived", await archivedSentence(client, project, task), true);
      if (t.parent) sections.push({ label: "Parent", body: t.parent + "  " + (t.parentTitle ?? ""),
        open: { kind: "parent", project, id: t.parent, title: t.parentTitle ?? t.parent } });
      add("Assignee", t.assignee);
      if (t.tags?.length) add("Tags", formatTagList(t.tags));
      add("Next step", t.next, true);
      add("Description", t.desc, true);
      add("Acceptance", t.acceptance, true);
      add("Severity", t.severity === undefined ? undefined : capitalised(t.severity));
      add("Blocking", t.blocking === undefined ? undefined : yesNoLabel(t.blocking));
      add("Evidence", t.evidence, true);
      add("PR URL", t.prUrl);
      add("Position", t.position);
      add("Working revision", t.workingRevision);
      if (t.type_ === "decision") {
        if (t.answer !== undefined) {
          add(t.chosenOption ? "Answer #" + t.chosenOption : "Written answer", t.answer, true);
          add("Reason", t.reason, true);
          add("By", actorLabel(t.answerer));
        }
      }
      if (record.children.length) sections.push({ label: "Subtasks", body: "[" + t.counts.childDone + "/" + t.counts.childTotal + "]", heading: true });
      for (const child of record.children) {
        sections.push({ label: "Subtask", body: child.id + "  " + chipText(taskRow(child).chip) + "  " + child.title,
          open: { kind: "subtask", project, id: child.id, title: child.title } });
      }
      if (record.links.length) sections.push({ label: "Links", body: String(record.links.length), heading: true });
      for (const link of record.links) {
        const id = linkPeer(link, t.id);
        sections.push({ label: linkLabel(link, t.id), body: id, open: { kind: "link", project, id, title: id } });
      }
      for (const note of record.notes) add("Note", note, true);
      if (t.type_ !== "decision") {
        const children = await pages(cursor => client.decisions.taskDecisionsJson(input(DecisionService.methods.taskdecisions.In,
          { ...scope, cursor })));
        const decisions = children.flatMap(page => page.items);
        if (decisions.length) add("Open decisions", t.branchCounts.openDecisions + " in this branch");
        for (const child of decisions) {
          const status = displayStatus({ type: "decision", status: child.status, resolution: child.resolution });
          sections.push({ label: "Decision", body: child.id + "  " + chipText(statusChip(status)) + "  " + child.title,
            open: { kind: "decision", project, id: child.id, title: child.title } });
        }
      }
      const files = await pages(cursor => client.artifacts.artifactListJson(input(ArtifactService.methods.artifactlist.In,
        { project, task, cursor })));
      for (const file of files.flatMap(page => page.items)) add("File", file.name + "  " + revisionLabel(file.revision) + "  " + file.source);
      if (!t.parent && t.type_ !== "decision" && t.counts.logs > 0n) {
        const entries = await pages(cursor => client.activity.timelineJson(input(ActivityService.methods.timeline.In,
          { ...scope, event: ["log"], cursor })));
        for (const entry of entries.flatMap(page => page.items)) {
          if (!(entry.payload instanceof EventData_Log)) throw new Error("Invalid log event");
          const text = entry.truncated && entry.cursor
            ? JSON.parse(await remainder(client, project, task, entry.cursor)).text : entry.payload.text;
          add("Log", text, true);
        }
      }
      // A row from a list carries the served flow state; a row opened from an event does not, and the status then says "absent".
      if (item.flow !== NO_FLOW) {
        const { flow } = await client.flows.flowStatusJson(input(FlowService.methods.flowstatus.In, scope));
        if (flow.state !== NO_FLOW) {
          addFlow(flowChip(flow.state, flow.state === "waiting" && flow.wait?.key ? waitLabel(flow.wait.key) : undefined));
          await addFlowDetail(flow);
        }
      }
      const recent = await client.activity.timelineJson(input(ActivityService.methods.timeline.In, { ...scope, limit: TASK_TIMELINE_EVENTS }));
      for (const event of recent.items) {
        add("Timeline", (event.recordedAt ? clockLabel(event.recordedAt) + "  " : "") + eventSentence(event));
      }
      return { record, sections };
    }
    case "flow": {
      const { flow } = await client.flows.flowStatusJson(input(FlowService.methods.flowstatus.In, scope));
      addFlow(flowChip(flow.state));
      await addFlowDetail(flow);
      break;
    }
    case "file": {
      const { name, taskId, revision } = target.file;
      const { artifact: file } = await client.artifacts.artifactShowJson(input(ArtifactService.methods.artifactshow.In,
        { project, name, task: taskId, revision, versions: true }));
      const describe = (version: Pick<Artifact, "revision" | "source" | "size" | "sha256">) => {
        add(revisionLabel(version.revision), version.source);
        add("Size", sizeLabel(version.size));
        if (version.sha256) add("Hash", hashLabel(version.sha256, true));
      };
      describe(file);
      add("Location", file.location, false, true);
      for (const version of file.versions ?? []) if (version.revision !== revision) describe(version);
      if (file.more) add("History", "More revisions available in Ori");
      break;
    }
    case "event": {
      const e = target.event;
      add("When", e.recordedAt ? dateTimeLabel(e.recordedAt) : undefined);
      add("Time (UTC)", e.recordedAt);
      add("Revision", e.revision === undefined ? undefined : revisionLabel(e.revision));
      add("By", actorLabel(e.author));
      add("Task", e.taskTitle);
      if (e.type_.startsWith("artifact_")) add("Event", fileEventLabel(e.type_));
      add("Status", e.newStatus);
      // A Timeline pin reads the original event, not a second Baboon payload.
      const full = expanded && e.cursor;
      const fields: Record<string, unknown> = full
        ? JSON.parse(await remainder(client, project, e.taskId, full))
        : { description: e.description, reason: e.reason, ...e.payload?.toJSON() };
      if (!expanded && e.payload) {
        if ("patch" in e.payload && e.payload.patch) {
          const changed = Object.entries(e.payload.patch.toJSON()).filter(([, v]) => v !== undefined);
          add("Changed", changed.map(([k]) => eventLabel(k).toLowerCase()).join(", "));
        }
        if ("artifactChange" in e.payload) add("File", e.payload.artifactChange.name);
        if ("link" in e.payload) {
          add("Relation", e.payload.link.relation);
          add("Source", e.payload.link.source);
          add("Target", e.payload.link.target);
        }
      }
      function field(key: string, label: string, value: unknown) {
        if (Array.isArray(value)) {
          if (!value.length) add(label, "[]");
          value.forEach((entry, index) => field(key, label + " " + (index + 1), entry));
        } else if (value && typeof value === "object") {
          const record = "toJSON" in value && typeof value.toJSON === "function" ? value.toJSON() : value;
          const entries = Object.entries(record).filter(([, v]) => v !== undefined);
          // Tag-only edits carry the changes beside an empty patch.
          if (!entries.length && key !== "patch") add(label, "{}");
          for (const [name, entry] of entries) field(name, label + " · " + eventLabel(name), entry);
        } else {
          const prose = ["text", "description", "desc", "reason", "answer", "question", "options", "checkpoint", "outcome", "assignment", "result"].includes(key);
          add(label, String(value), prose);
        }
      }
      for (const [key, value] of Object.entries(fields)) {
        if (value === undefined || ["project", "type", "task_id", "recorded_at", "new_status"].includes(key)) continue;
        if ((key === "description" || key === "title" || key === "question") && value === item.title) continue;
        const label = eventLabel(key);
        if (Array.isArray(value) && ["Tags", "Tags added", "Tags removed"].includes(label)) add(label, formatTagList(value));
        else if (expanded || typeof value !== "object") field(key, label, value);
      }
      break;
    }
    case "hit": {
      const { hit } = target.hit;
      let offset: bigint | undefined = 0n;
      let text = "";
      while (offset !== undefined) {
        const part = await client.search.searchReadJson(input(SearchService.methods.searchread.In, { project, hit, offset }));
        text += part.text;
        offset = part.nextOffset;
      }
      add("Match", text);
      break;
    }
  }
  return { sections };
}
