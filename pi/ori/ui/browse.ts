import { input, ActivityService, ArtifactService, DecisionService, FlowService, SearchService, StatusService, TaskService, type DecisionSummary, type Artifact, type Coverage, type Failure, type FlowSummary, type Clients, type SearchHit, type TaskSummary } from "ori-api";
import { ACTIVITY_LIMIT, ATTENTION_LIMIT, LIST_LIMIT, scopedPage, hasMore, readPages, type PageKey, type PageReader, type Paging } from "./paging.js";
import { ARCHIVED_STATUS, EMPTY_CHIP, NO_FLOW, type Chip, type Role, FLOW_ROLES, STATUS_ROLES, SEARCH_FIELD_GROUPS, SEMANTIC_MODE, actorLabel, ageLabel, FIELD_GAP, displayStatus, budgetList, dayHeading, flowChip, hashLabel, revisionLabel, shortestSuffixes, sizeLabel, statusChip, waitLabel, FLOW_SEGMENTS } from "./vocabulary.js";
import { views, type View, type Route, matchesOnly } from "./route.js";
import { REGISTER_ROW_TITLE, type Row, type List, foldRows, isFileHit, row, taskRow, IN_PROGRESS_SECTION, PROJECT_OWNER, COLLAPSED_UNREADABLE, unavailableSummary } from "./page.js";
import { workspaceAttention, sourceOf, isUnreadable } from "./attention.js";
import { eventSentence } from "./events.js";

const TASK_HITS_HEADING = "Tasks & decisions";
const FILE_HITS_HEADING = "Stored & linked files";

export function hitStatus(hit: Pick<SearchHit, "taskId" | "taskArchived" | "taskStatus" | "taskDisposition" | "taskType">): string | undefined {
  if (hit.taskId === undefined) return undefined;
  if (hit.taskArchived) return ARCHIVED_STATUS;
  if (hit.taskStatus === undefined) throw new Error("Search hit " + hit.taskId + " has no task status");
  return displayStatus({ type: hit.taskType, status: hit.taskStatus, disposition: hit.taskDisposition });
}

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
  return cells.map((cell): Chip => {
    const [word, ...rest] = [cell.owner, cell.source.padEnd(source), cell.revision.padEnd(revision), cell.age.padEnd(age), cell.size.padStart(size)]
      .filter(field => field !== undefined);
    return { word, detail: rest.join(FIELD_GAP), role: "muted" };
  });
}

// A served task item carries its flow's state; none served means the task has no flow.
function servedFlow(result: Row, item: Pick<TaskSummary | SearchHit, "flowState">) {
  result.flow = item.flowState ?? NO_FLOW;
  return result;
}

function treeRow(item: TaskSummary): Row {
  const result = servedFlow(taskRow(item), item);
  result.context = item.context;
  result.severity = item.severity;
  result.ended = item.status === "closed" || item.archived;
  if (item.blocking) result.blocks = { ids: item.blocks ?? [], count: Number(item.blocksCount ?? 0n) };
  return result;
}

const taskKey = (project: string, id: string) => JSON.stringify([project, id]);

// A row whose parent is not in the list stands at the root.
function tree(items: TaskSummary[]) {
  const loaded = new Map<string, Row>();
  return items.map(item => {
    const result = treeRow(item);
    const parent = item.parent === undefined ? undefined : loaded.get(taskKey(item.project, item.parent));
    if (parent) {
      parent.hasChildren = true;
      result.depth = parent.depth + 1;
    }
    loaded.set(taskKey(item.project, item.id), result);
    return result;
  });
}

function byProject(rows: Row[]): Row[] {
  for (const item of rows) item.section = item.project;
  return rows;
}

function moreRow(key: PageKey, depth: number) {
  return { ...row("", "", "", "Load more", { kind: "more", page: key }), page: key, depth };
}

function continued(reader: PageReader, key: PageKey, rows: Row[], depth = 0): Row[] {
  for (const item of rows) item.page = key;
  if (hasMore(reader.pages, key)) rows.push(moreRow(key, depth));
  return rows;
}

function owningProject(path: string | undefined, scope: string | undefined) {
  const project = path ?? scope;
  if (!project) throw new Error("Missing project in workspace result");
  return project;
}

const UNREADABLE_GLYPH = "!";
const COLLAPSED_CHIP: Chip = { glyph: UNREADABLE_GLYPH, word: "", role: "error", wordOnly: true };

export const UNREADABLE_CHIP: Chip = { glyph: UNREADABLE_GLYPH, word: "Unreadable", role: "error" };

export async function browse(client: Clients, route: Route, paging: (Paging & { projectOrder?: string[]; folds?: ReadonlyMap<string, boolean> }) | undefined,
  sharedAttention: (() => ReturnType<typeof workspaceAttention>) | undefined, registered: readonly string[]): Promise<List> {
  return readPages(paging ?? {}, reader =>
    browseView(client, route, reader, registered, paging?.projectOrder ?? [], sharedAttention, paging?.folds));
}

function withUnavailable(list: List, { route, unreadable, registered }: Reading, order: readonly string[]): List {
  const unavailableProjects = route.project ? undefined : unreadable.size || undefined;
  if (!unreadable.size) return { ...list, unavailableProjects };
  const unreadablePaths = [...unreadable.keys()];
  const labels = shortestSuffixes([...registered, ...unreadablePaths]);
  const sources = [...new Set([...order, ...unreadablePaths])].flatMap(project => {
    const error = unreadable.get(project);
    return error ? [{ label: labels.get(project)!, source: sourceOf(error) }] : [];
  });
  if (unreadable.size < COLLAPSED_UNREADABLE) {
    const banners = sources.map(({ label, source }) => ({
      headline: UNREADABLE_GLYPH + " " + label + " could not be read", message: source.cause, fix: source.fix,
    }));
    return { ...list, unavailableProjects, unreadablePaths, calm: false, unreadable: banners };
  }
  const summary = row("", "", "", unavailableSummary(sources.map(({ label }) => label)), { kind: "unavailable", sources });
  summary.chip = COLLAPSED_CHIP;
  return { ...list, rows: [summary, ...list.rows], unavailableProjects, unreadablePaths, calm: false };
}

interface Reading {
  client: Clients;
  route: Route;
  reader: PageReader;
  folds?: ReadonlyMap<string, boolean>;
  scope: { project?: string; all?: boolean };
  projectOrder: string[] | undefined;
  warnings: Set<string>;
  unreadable: Map<string, Failure>;
  registered: readonly string[];
  sharedAttention?: () => ReturnType<typeof workspaceAttention>;
}

// The part of a list a view reads itself; the warnings gathered while reading are added after it.
type ViewList = Omit<List, "warnings">;

function readAttention({ client, route: { project }, sharedAttention }: Reading) {
  return sharedAttention ? sharedAttention() : workspaceAttention(client, project);
}

const NO_BUDGET = "—";

// The Flows view tells for every row where its budget is; a section of another view shows only a budget of its own.
function flowRows(reading: Reading, items: FlowSummary[], section?: string) {
  return items.map(f => {
    const result = row(owningProject(f.project, reading.route.project), f.taskId, f.state, f.title, { kind: "flow", flow: f });
    const waitText = f.state === "waiting" && f.wait?.key ? waitLabel(f.wait.key) : undefined;
    const own = f.budget && budgetList(f.budget.used, f.budget.cap);
    const chip = flowChip(f.state);
    result.chip = { ...chip, detail: waitText, rounds: section ? own : own ?? (f.budgetRoot ? "→" + f.budgetRoot : NO_BUDGET) };
    result.leading = true;
    result.section = section;
    return result;
  });
}

// A shared read given to the list of projects covers all of them.
async function projectsView({ client, sharedAttention, registered }: Reading): Promise<ViewList> {
  const attention = await (sharedAttention ? sharedAttention() : workspaceAttention(client));
  const summaries = new Map(attention.status.projects.map(item => [item.project, item]));
  const projects = registered.map(path => {
    const summary = summaries.get(path);
    const failure = summary && isUnreadable(summary) ? sourceOf(summary.error) : undefined;
    const counts = !failure && summary ? { openTasks: summary.openTasks ?? 0n, openDecisions: summary.openDecisions ?? 0n, blocked: summary.blocked ?? 0n,
      flows: Number(Object.entries(summary.flowStates ?? {}).reduce((sum, [state, count]) => state === "closed" ? sum : sum + count, 0n)) } : undefined;
    const item = row(path, "", "", path, { kind: "project", key: summary?.key, counts, failure });
    if (failure) item.chip = UNREADABLE_CHIP;
    return item;
  });
  return { rows: [...projects, row("", "", "", REGISTER_ROW_TITLE, { kind: "register" })] };
}

const SECTION_ROLES: Readonly<Record<string, Role>> = {
  "Decisions": STATUS_ROLES.open, "Blocked": STATUS_ROLES.blocked, "Waiting on a reply": FLOW_ROLES.waiting, [IN_PROGRESS_SECTION]: STATUS_ROLES["in-progress"],
};

async function needsYouView(reading: Reading): Promise<ViewList> {
  const { client, scope, route: { project }, reader } = reading;
  const limit = ATTENTION_LIMIT;
  const [{ status }, decisions, blocked, waiting, roots] = await Promise.all([
    readAttention(reading),
    reader.read("decisions", cursor => client.decisions.taskDecisionsJson(input(DecisionService.methods.taskdecisions.In,
      { ...scope, state: "open", interleave: project ? undefined : true, cursor, limit }))),
    reader.read("blocked", cursor => client.tasks.taskListJson(input(TaskService.methods.tasklist.In,
      { ...scope, attention: "blocked", excludeDecisions: true, cursor, limit }))),
    reader.read("waiting", cursor => client.flows.flowListJson(input(FlowService.methods.flowlist.In,
      { ...scope, attention: "waiting", cursor, limit }))),
    reader.read("progress", cursor => client.tasks.taskListJson(input(TaskService.methods.tasklist.In,
      { ...scope, root: true, attention: "in_progress_roots", excludeDecisions: true, cursor, limit }))),
  ]);
  const rows = continued(reader, "decisions", decisions.map(item => ({
    ...decisionRow(item), section: "Decisions", leading: true, age: item.createdAt && ageLabel(item.createdAt, new Date()),
  })));
  rows.push(...continued(reader, "blocked", blocked.map(item => ({ ...servedFlow(taskRow(item, "Blocked"), item), severity: item.severity }))));
  rows.push(...continued(reader, "waiting", flowRows(reading, waiting, "Waiting on a reply")));
  const calm = rows.length === 0;
  rows.push(...continued(reader, "progress", roots.map(item => servedFlow(taskRow(item, IN_PROGRESS_SECTION), item))));
  for (const item of rows) if (item.section) item.tone = SECTION_ROLES[item.section];
  const { openDecisions, blocked: blockedCount, waitingFlows } = status.counts;
  const totals = new Map([["Decisions", Number(openDecisions)], ["Blocked", Number(blockedCount)], ["Waiting on a reply", Number(waitingFlows)]]);
  return { rows, calm, totals };
}

function branchKey(parent: string | undefined): "tasks" | `branch:${string}` {
  return parent ? `branch:${parent}` : "tasks";
}

async function branch(reading: Reading, parent: string | undefined, depth: number): Promise<Row[]> {
  const { client, reader, folds, route } = reading;
  const { project } = route;
  const key = branchKey(parent);
  const items = await reader.read(key, cursor => client.tasks.taskListJson(input(TaskService.methods.tasklist.In,
    { project, parent, root: parent ? undefined : true, cursor, view: route.tasks, excludeDecisions: true, limit: LIST_LIMIT })));
  const rows: Row[] = [];
  for (const [i, item] of items.map(treeRow).entries()) {
    item.page = key;
    item.depth = depth;
    item.hasChildren = items[i].hasChildren;
    rows.push(item);
    const folded = folds?.get(item.key) ?? item.ended;
    if (!item.hasChildren || (folded && !reader.pages[branchKey(item.id)])) continue;
    const children = await branch(reading, item.id, depth + 1);
    item.hasChildren = children.length > 0;
    rows.push(...children);
  }
  if (hasMore(reader.pages, key)) rows.push(moreRow(key, depth));
  return rows;
}

async function tasksView(reading: Reading): Promise<ViewList> {
  const { client, route, scope, projectOrder, reader, folds } = reading;
  const { project } = route;
  const { filters } = route;
  if (project && !filters.root && !matchesOnly(filters)) return { rows: await branch(reading, undefined, 0) };
  const tasks = await reader.read("tasks", cursor => client.tasks.taskListJson(input(TaskService.methods.tasklist.In,
    { ...scope, projectOrder, cursor, limit: LIST_LIMIT, excludeDecisions: true, view: route.tasks, type: filters.type, status: filters.status,
      flowState: filters.flowState, tag: filters.tags.length ? filters.tags : undefined, root: filters.root || undefined,
      treeContext: !filters.root && matchesOnly(filters) ? true : undefined })),
    filters.root ? undefined : (prior, added) => {
      if (!folds?.size || matchesOnly(filters)) return added.length > 0;
      const rows = tree([...prior, ...added]);
      const fresh = new Set(rows.slice(prior.length).map(row => row.key));
      return foldRows(rows, row => folds.get(row.key) === true).some(row => fresh.has(row.key));
    });
  const rows = filters.root ? tasks.map(treeRow) : tree(tasks);
  return { rows: continued(reader, "tasks", project ? rows : byProject(rows)), moreProject: reader.pages.tasks!.nextProject };
}

function decisionRow(d: DecisionSummary) {
  const status = displayStatus({ type: "decision", status: d.status, resolution: d.resolution });
  const item = row(d.project, d.id, status, d.title, { kind: "task" });
  item.type = "decision";
  item.chip = statusChip(status);
  return item;
}

function decisionCounts(counts: { openDecisions?: bigint; answeredDecisions?: bigint; allDecisions?: bigint }) {
  return { open: Number(counts.openDecisions), answered: Number(counts.answeredDecisions), all: Number(counts.allDecisions) };
}

async function decisionsView(reading: Reading): Promise<ViewList> {
  const { client, route, reader, scope, projectOrder } = reading;
  const attention = await readAttention(reading);
  const counts = decisionCounts(attention.status.counts);
  const totals = new Map<string, number>();
  for (const p of attention.status.projects) {
    if (!isUnreadable(p)) totals.set(p.project, decisionCounts(p)[route.decisions]);
  }
  const state = route.decisions === "all" ? undefined : route.decisions;
  const items = await reader.read("decisions", cursor => client.decisions.taskDecisionsJson(
    input(DecisionService.methods.taskdecisions.In, { ...scope, projectOrder, cursor, limit: LIST_LIMIT, state })));
  const rows = items.map(decisionRow);
  return { rows: continued(reader, "decisions", byProject(rows)), counts, totals };
}

const UNDATED = "Undated";

async function timelineView(reading: Reading): Promise<ViewList> {
  const { client, route, scope, reader } = reading;
  const { project } = route;
  const events = await reader.read("timeline", cursor => client.activity.timelineJson(input(ActivityService.methods.timeline.In, {
    ...scope, cursor, limit: ACTIVITY_LIMIT, groups: route.timeline.groups, task: project ? route.timeline.task : undefined,
    since: route.timeline.since, until: route.timeline.until,
  })));
  return { rows: continued(reader, "timeline", events.map(event => {
    const item = row(owningProject(event.project, project), event.taskId ?? "", event.type_, eventSentence(event), { kind: "event", event });
    item.chip = EMPTY_CHIP;
    item.section = event.recordedAt ? dayHeading(event.recordedAt, new Date()) : UNDATED;
    return item;
  })) };
}

async function flowsView(reading: Reading): Promise<ViewList> {
  const { client, route, scope, reader } = reading;
  const state = route.flows === "all" ? undefined : route.flows;
  const [{ status }, items] = await Promise.all([readAttention(reading), reader.read("flows", cursor =>
    client.flows.flowListJson(input(FlowService.methods.flowlist.In, { ...scope, cursor, limit: LIST_LIMIT, state })))]);
  const states = status.flowStates;
  const counts = states && Object.fromEntries(FLOW_SEGMENTS.map(({ value }) => [value,
    Object.entries(states).reduce((n, [key, count]) => n + (value === "all" || (value === "active" ? key !== "closed" : value === key) ? Number(count) : 0), 0)]));
  return { rows: continued(reader, "flows", flowRows(reading, items)), counts };
}

function partialSearchWarning(part: { partial: boolean; unavailableCount: bigint; coverage?: Coverage[] }, registered: readonly string[]) {
  const coverage = part.coverage ?? [];
  const failed = coverage.filter(item => item.error);
  let unsearched = "";
  if (failed.length) {
    const labels = shortestSuffixes([...registered, ...coverage.map(item => item.project)]);
    unsearched = failed.map(item => labels.get(item.project)!).join(", ");
  }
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
  const id = hit.taskId ?? hit.task ?? "";
  const item = row(owner, id, hit.field, isFileHit(hit) ? hit.artifact : hit.taskTitle || hit.text || hit.snippet || hit.label || "", { kind: "hit", hit });
  item.type = hit.taskType;
  item.chip = status ? statusChip(status) : EMPTY_CHIP;
  // The status column holds words; an archived task has no glyph to shrink to.
  if (item.chip.glyph !== undefined) item.chip = { ...item.chip, wordOnly: true };
  return item;
}

async function searchView(reading: Reading): Promise<ViewList> {
  const { client, route, scope, warnings } = reading;
  const { project } = route;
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
  const hits = await reading.reader.read("search", async cursor => {
    const part = await client.search.searchQueryJson(input(SearchService.methods.searchquery.In,
    { ...scope, cursor, limit: ACTIVITY_LIMIT, text: route.query, verbose: true, mode: facets.mode,
      activeOnly: facets.visibility === "hidden" && !closedShown,
      archived: facets.visibility !== "archived" && closedShown ? false : undefined,
      type: facets.type.length ? facets.type : undefined, status: facets.status.length ? facets.status : undefined,
      field: fields.length ? fields : undefined, tag: facets.tags.length ? facets.tags : undefined }));
    const warnings = part.partial || part.unavailableCount ? [partialSearchWarning(part, reading.registered)] : [];
    return { items: part.items, nextCursor: part.nextCursor, unavailable: [], warnings };
  }, (prior, added) => {
    const keys = new Set(prior.map(hit => hitRow(hit, project).key));
    return added.some(hit => !keys.has(hitRow(hit, project).key));
  });
  const taskRows = new Map<string, Row>();
  const fileRows = new Map<string, Row>();
  for (const hit of hits) {
    const item = hitRow(hit, project);
    const group = isFileHit(hit) ? fileRows : taskRows;
    if (!group.has(item.key)) group.set(item.key, item);
  }
  for (const item of taskRows.values()) {
    if (item.target.kind === "hit" && item.target.hit.taskType !== "decision") servedFlow(item, item.target.hit);
  }
  const rows: Row[] = [];
  for (const [heading, group] of [[TASK_HITS_HEADING, taskRows], [FILE_HITS_HEADING, fileRows]] as const) {
    for (const item of group.values()) {
      item.section = heading + " (" + group.size + (hasMore(reading.reader.pages, "search") ? "+)" : ")");
      rows.push(item);
    }
  }
  return { rows: continued(reading.reader, "search", rows) };
}

async function filesView(reading: Reading): Promise<ViewList> {
  const { client, route } = reading;
  const project = route.pinned?.project ?? route.project;
  const task = route.pinned?.kind === "files" ? route.pinned.task : undefined;
  if (!project) throw new Error("Files requires a project");
  const files = await reading.reader.read("files", cursor => client.artifacts.artifactListJson(input(ArtifactService.methods.artifactlist.In,
    { project, task, direct: task ? true : undefined, cursor, limit: LIST_LIMIT })).then(scopedPage));
  const chips = fileChips(files, new Date());
  return {
    rows: continued(reading.reader, "files", files.map((file, i) => {
      const item = row(project, file.taskId ?? "", revisionLabel(file.revision), file.name, { kind: "file", file });
      item.chip = chips[i];
      item.source = { author: actorLabel(file.author), address: file.sha256 ? hashLabel(file.sha256, false) : file.location };
      return item;
    })),
  };
}

const VIEW_READERS: Readonly<Record<View, (reading: Reading) => Promise<ViewList>>> = {
  "Projects": projectsView, "Needs you": needsYouView, "Tasks": tasksView, "Decisions": decisionsView,
  "Timeline": timelineView, "Flows": flowsView, "Search": searchView, "Files": filesView,
};

export async function browseView(client: Clients, route: Route, reader: PageReader,
  registered: readonly string[], projectOrder: string[], sharedAttention?: () => ReturnType<typeof workspaceAttention>, folds?: ReadonlyMap<string, boolean>): Promise<List> {
  const { project } = route;
  const reading: Reading = { client, route, reader, folds, projectOrder: project ? undefined : projectOrder, scope: project ? { project } : { all: true },
    warnings: new Set<string>(), unreadable: new Map(), registered, sharedAttention };
  const order: string[] = [];
  if ((!project && views.some(view => view === route.view)) || route.view === "Needs you" || route.view === "Decisions") {
    const attention = await readAttention(reading);
    reading.sharedAttention = async () => attention;
    for (const summary of attention.status.projects) {
      const path = summary.project;
      order.push(path);
      if (isUnreadable(summary)) reading.unreadable.set(path, summary.error);
    }
    if (!registered.length) reading.registered = order;
  }
  const list = await VIEW_READERS[route.view](reading);
  for (const page of Object.values(reader.pages)) {
    if (!page) continue;
    for (const item of page.unavailable) reading.unreadable.set(item.project, item.error);
    for (const warning of page.warnings) reading.warnings.add(warning);
  }
  return withUnavailable({ ...list, pages: reader.pages, warnings: [...reading.warnings] }, reading, order);
}

export { views, type View, viewTabs, viewLabel, type Route, routeSegments, type TaskFilters, type TimelineFilter, NO_TIMELINE_FILTER, type SearchFacets, DEFAULT_SEARCH, NO_TASK_FILTERS, matchesOnly, initialRoute } from "./route.js";
export { foldRows, parentIndex, visibleIndex, REGISTER_ROW_TITLE, type UnreadableSource, type ProjectCounts, type Row, type List, type Unreadable, type ReaderLink, type Detail, PROJECT_OWNER, UNREADABLE_TAB, ALL_PROJECTS_KEY, UNAVAILABLE_PROJECTS_LABEL, projectName } from "./page.js";
export { type EventAction, type EventParts, eventParts, actionText, eventSentence, eventName } from "./events.js";
export { workspaceAttention, tabCounts, unreadableProjects, type TabCounts } from "./attention.js";
