import { basename } from "node:path";
import { type Artifact, type Event, type Flow, type FlowSummary, type SearchHit, type TaskDetail, type ListedLink, type TaskSummary } from "ori-api";
import { type More, type PageKey, type Pages, type ListWindow } from "./paging.js";
import { actorLabel, ageLabel, counted, displayStatus, FIELD_GAP, hashLabel, revisionLabel, sizeLabel, statusChip, type Chip, type Role, type DecisionSegment, type FlowSegment } from "./vocabulary.js";
import type { Route } from "./route.js";

export const REGISTER_ROW_TITLE = "Register project…";

// Why a project could not be read and what to do about it, as the server words them.
export interface UnreadableSource {
  cause: string;
  fix: string;
}

// Numbers of a project's open work.
export interface ProjectCounts {
  openTasks: bigint;
  openDecisions: bigint;
  blocked: bigint;
  flows: number;
}

// Search identifies the file, but only the Files reader knows its current revision.
type SearchFile = Pick<Artifact, "name" | "taskId"> & { revision?: never };

// Only the list supplies a total. From Search we know the revisions loaded so far.
export function fileVersions(file: Artifact | SearchFile, revisions: Pages["revisions"]) {
  if (file.revision !== undefined) return file.versionCount === undefined ? undefined : counted(file.versionCount, "revision");
  if (!revisions) return undefined;
  return revisions.nextCursor === undefined ? counted(revisions.items.length, "revision") : revisions.items.length + "+ revisions";
}

type Target = More | { kind: "task" | "register" }
  | { kind: "flow"; flow: FlowSummary }
  | { kind: "project"; key?: string; counts?: ProjectCounts; failure?: UnreadableSource }
  | { kind: "unavailable"; sources: { label: string; source: UnreadableSource }[] }
  | { kind: "event"; event: Event }
  | { kind: "hit"; hit: SearchHit }
  | { kind: "file"; file: Artifact | SearchFile };

export interface Row {
  key: string;
  project: string;
  id: string;
  title: string;
  state: string;
  depth: number;
  context: boolean;
  chip: Chip;
  // The glyph of the state stands before the ID.
  leading?: boolean;
  // Colour of the ID and the title; unset, the ID is muted and the title plain text.
  tone?: Role;
  // The flow state key of a task row, or NO_FLOW; rows that carry no flow mark leave it unset.
  flow?: string;
  // The kind of the record; rows that stand for no task or decision leave it unset.
  type?: string;
  severity?: string;
  // What a blocking task blocks: the first IDs and the number of all; none of either means its parent.
  blocks?: { ids: readonly string[]; count: number };
  // Whether the list holds a child of this row.
  hasChildren?: boolean;
  // The branch is closed or archived.
  ended?: boolean;
  // The rows of the branch are left out.
  folded?: boolean;
  children?: { done: bigint; total: bigint };
  // Who stored or linked a file, and its short hash or its address.
  source?: { author: string; address: string };
  assignee?: string;
  // How long ago a question was asked.
  age?: string;
  section?: string;
  page?: PageKey;
  target: Target;
}

export interface List {
  rows: Row[];
  // Every row of a tree; `rows` leaves out those in folded branches.
  all?: Row[];
  warnings: string[];
  pages?: Pages;
  totals?: Map<string, number>;
  moreProject?: string;
  counts?: Partial<Record<FlowSegment | DecisionSegment, number>>;
  // Projects in scope that could not be read; the interface words the count.
  unavailableProjects?: number;
  unreadablePaths?: readonly string[];
  calm?: boolean;
  unreadable?: Unreadable[];
  // The read failed; the page keeps its own failure notice instead of an empty-list text.
  failed?: boolean;
}

export interface Unreadable {
  headline: string;
  message: string;
  fix?: string;
}

export interface ReaderLink {
  project: string;
  id: string;
  title: string;
  kind: "parent" | "subtask" | "link" | "decision";
}

export type FactKey =
  | "status" | "read only" | "archived" | "project" | "path" | "asked by" | "assignee" | "tags" | "needs input"
  | "severity" | "blocking" | "reason" | "description" | "next" | "progress" | "flow" | "wait" | "decisions"
  | "answer" | "by" | "options" | "" | "loading" | "budget" | "deadline" | "passes" | "checkpoint" | "outcome"
  | "storage" | "revision" | "versions" | "size" | "task" | "source" | "error" | "retry" | "open roots" | "blocked"
  | "flows" | "location" | "category";

export interface RecordDetail {
  task: TaskDetail;
  options: string[];
  notes: string[];
  children: TaskSummary[];
  links: ListedLink[];
}

export type TaskTab = "Work" | "Decisions" | "Files" | "Log" | "Flow" | "Timeline";

export interface Detail {
  tabs?: { label: TaskTab; count?: bigint; sections: Detail["sections"] }[];
  pages?: Pages;
  // `key` identifies a section that can hold the selection across reads; `fact` names the fact of the preview that says the same.
  sections: { label: string; body: string; retry?: "key" | "sentence"; markdown?: boolean; location?: boolean; chip?: Chip; heading?: boolean; open?: ReaderLink | More; key?: string; page?: PageKey; position?: number; fact?: FactKey; file?: Row; log?: Event; note?: Event }[];
  record?: RecordDetail;
  file?: Artifact;
  // The flow of a task that has one, or the flow of a row about a flow.
  flow?: Flow;
  // The title of the task that holds a file.
  taskTitle?: string;
}

export const PROJECT_OWNER = "Project";

export const UNREADABLE_TAB = "(!)";
// The key of the workspace totals among the tab counts; no project path is empty.
export const ALL_PROJECTS_KEY = "";

export const UNAVAILABLE_PROJECTS_LABEL = "Unavailable projects: ";
export const UNAVAILABLE_ROW_KEY = row("", "", "", "", { kind: "unavailable", sources: [] }).key;

// From this many unreadable projects on, a view shows one line that opens the list of them (S50).
export const COLLAPSED_UNREADABLE = 2;

export function unavailableSummary(names: string[]) {
  return UNAVAILABLE_PROJECTS_LABEL + names.length + " · " + names.join(", ");
}

export function projectName(path: string) {
  return path ? basename(path) || path : "All projects";
}

export interface ReaderPlace { section: string; offset: number }

interface ReaderPosition {
  index?: number;
  scroll: number;
  top?: ReaderPlace;
  restoreTop?: ReaderPlace;
  focusKey?: string;
  focusVisible?: boolean;
  revealFocus?: boolean | "keep" | "end";
}

export interface ReaderState extends ReaderPosition {
  tab?: TaskTab;
  saved?: Partial<Record<TaskTab, ReaderPosition>>;
}

export function activeTab(page: Page, detail: Detail | undefined) {
  if (page.expanded) return detail?.tabs?.find(tab => tab.label === (page.reader.tab ?? "Work"));
}

// The task reader owns Tab even while its first detail read is pending.
export function taskTabsOwnKey(page: Page, detail: Detail | undefined, busy: boolean) {
  const row = page.list.rows[page.index];
  return activeTab(page, detail) !== undefined ||
    (busy && !detail && page.expanded && row?.target.kind === "task" && row.type !== "decision");
}

export function tabDetail(page: Page, detail: Detail): Detail {
  const tab = activeTab(page, detail);
  return tab ? { ...detail, sections: tab.sections } : detail;
}

export function selectTab(reader: ReaderState, tab: TaskTab): ReaderState {
  const { tab: current, saved, ...position } = reader;
  const next = saved?.[tab];
  return { ...next ?? { scroll: 0 }, tab, saved: { ...saved, [current ?? "Work"]: position },
    restoreTop: next?.scroll ? next.top : undefined,
    revealFocus: tab === "Files" || tab === "Log" || next?.focusVisible ? "keep" : false };
}

export function readerLinks(detail: Detail | undefined) {
  return detail?.sections.flatMap(section => section.open ? [section.open] : []) ?? [];
}

export function focusedSection(reader: ReaderState, detail: Detail | undefined) {
  if (reader.focusKey !== undefined) return detail?.sections.find(section => section.key === reader.focusKey);
}

export interface Page extends ListWindow {
  route: Route;
  list: List;
  index: number;
  expanded: boolean;
  reader: ReaderState;
  preview?: ReaderState;
  // The screen line of the selected row, and the one the next drawing of the list puts it back on.
  line?: number;
  heldLine?: number;
  newActivity?: boolean;
}

export function isFileHit(hit: SearchHit): hit is SearchHit & { source: string; artifact: string } {
  return hit.source !== undefined;
}

export function row(project: string, id: string, state: string, title: string, target: Target): Row {
  const identity = target.kind === "more" ? target.page : target.kind === "event" ? target.event.eventId
    : target.kind === "hit" ? (isFileHit(target.hit) ? target.hit.artifact : "") : target.kind === "file" ? target.file.name : id;
  return { project, id, state, chip: { word: state, role: "muted" }, title, target, depth: 0, context: false, key: JSON.stringify([project, id, target.kind, identity]) };
}

const UNASSIGNED = "unassigned";
export const IN_PROGRESS_SECTION = "In progress";

export function taskRow(t: TaskSummary, section?: string) {
  const result = row(t.project, t.id, t.status, t.title, { kind: "task" });
  result.chip = statusChip(displayStatus({ type: t.type_, status: t.status, disposition: t.disposition }));
  result.type = t.type_;
  if (t.childTotal) result.children = { done: t.childDone, total: t.childTotal };
  result.section = section;
  if (section === IN_PROGRESS_SECTION) result.assignee = t.assignee ?? UNASSIGNED;
  return result;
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

export function fileRows(project: string, files: Artifact[]) {
  const chips = fileChips(files, new Date());
  return files.map((file, i) => {
    const item = row(project, file.taskId ?? "", revisionLabel(file.revision), file.name, { kind: "file", file });
    item.chip = chips[i];
    item.source = { author: actorLabel(file.author), address: file.sha256 ? hashLabel(file.sha256, false) : file.location };
    return item;
  });
}

export function foldRows(all: readonly Row[], folded: (row: Row) => boolean): Row[] {
  const rows: Row[] = [];
  let hiddenBelow = Infinity;
  for (const row of all) {
    if (row.depth > hiddenBelow) continue;
    const hides = row.hasChildren === true && folded(row);
    hiddenBelow = hides ? row.depth : Infinity;
    rows.push(hides ? { ...row, folded: true } : row);
  }
  return rows;
}

// The row that holds this one, or -1 for a root.
export function parentIndex(rows: readonly Row[], index: number): number {
  let parent = index - 1;
  while (parent >= 0 && rows[parent].depth >= rows[index].depth) parent--;
  return rows[index].depth ? parent : -1;
}

// Where the row stands in the list, or its nearest visible ancestor when a folded branch holds it; -1 when it is not loaded.
export function visibleIndex({ rows, all = rows }: List, key: string | undefined): number {
  if (key === undefined) return -1;
  if (all === rows) return rows.findLastIndex(row => row.key === key);
  const visible = new Map(rows.map((row, i) => [row.key, i]));
  let at = all.findIndex(row => row.key === key);
  while (at >= 0 && !visible.has(all[at].key)) at = parentIndex(all, at);
  return at < 0 ? -1 : visible.get(all[at].key)!;
}
