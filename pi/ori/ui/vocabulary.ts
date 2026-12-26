import type { ThemeColor } from "@earendil-works/pi-coding-agent";
import { sliceByColumn, stripTerminalSequences, visibleWidth } from "@earendil-works/pi-tui";

// Copied from src/vocabulary.rs (served as /admin/vocabulary.js); tests/vocabulary.test.mjs compares both.
export const STATUS_LABELS: Readonly<Record<string, string>> = {
  planned: "Planned",
  "in-progress": "In progress",
  blocked: "Blocked",
  paused: "Paused",
  closed: "Closed",
};

export const KIND_LABELS: Readonly<Record<string, string>> = {
  task: "Task",
  milestone: "Milestone",
  pull_request: "Pull request",
  sub_task: "Subtask",
  defect: "Defect",
  backlog_item: "Backlog item",
  decision: "Decision",
};

export const RELATION_LABELS: Readonly<Record<string, string>> = {
  block: "Blocks",
  duplicate: "Duplicates",
  relate: "Relates to",
};

export const FINDING_SEVERITIES: readonly string[] = ["low", "medium", "high", "critical"];

export const ARCHIVE_DISPOSITIONS: readonly string[] = ["completed", "cancelled", "superseded"];
export const CLOSE_DISPOSITIONS: readonly string[] = ["completed", "rejected"];

export interface LinkType {
  label: string;
  relation: string;
  incoming: boolean;
}

// TUI form.rs LINK_TYPES; the outgoing labels are the served relation labels, the incoming ones read the relation from its target.
export const LINK_TYPES: readonly LinkType[] = [
  { label: RELATION_LABELS.block, relation: "block", incoming: false },
  { label: "Blocked by", relation: "block", incoming: true },
  { label: RELATION_LABELS.duplicate, relation: "duplicate", incoming: false },
  { label: "Duplicated by", relation: "duplicate", incoming: true },
  { label: RELATION_LABELS.relate, relation: "relate", incoming: false },
];

export interface Edge {
  source: string;
  target: string;
  relation: string;
}

// An edge reads from the viewpoint of one of its tasks (TUI link_relation and link_peer).
export function linkLabel(edge: Edge, owner: string): string {
  const incoming = edge.target === owner && edge.relation !== "relate";
  const type = LINK_TYPES.find(item => item.relation === edge.relation && item.incoming === incoming);
  if (!type) throw new Error("Unknown link relation " + edge.relation);
  return type.label;
}

export function linkPeer(edge: Edge, owner: string): string {
  return edge.target === owner ? edge.source : edge.target;
}

// Values of the server's task list view (fields.rs); labels as in the TUI and web workspace.
export type TaskSegment = "current" | "all" | "archived";
export const TASK_SEGMENTS: readonly { value: TaskSegment; label: string }[] = [
  { value: "current", label: "Open" },
  { value: "all", label: "All" },
  { value: "archived", label: "Archived" },
];

export type DecisionSegment = "open" | "answered" | "all";
export const DECISION_SEGMENTS: readonly { value: DecisionSegment; label: string }[] = [
  { value: "open", label: "Open" },
  { value: "answered", label: "Answered" },
  { value: "all", label: "All" },
];

export type FlowSegment = "active" | "waiting" | "running" | "paused" | "closed" | "all";
export const FLOW_SEGMENTS: readonly { value: FlowSegment; label: string }[] = [
  { value: "active", label: "Active" },
  { value: "waiting", label: "Waiting" },
  { value: "running", label: "Running" },
  { value: "paused", label: "Paused" },
  { value: "closed", label: "Closed" },
  { value: "all", label: "All" },
];

// Flow states accepted by the filter sheet (TUI FILTER_OPTIONS).
export const FLOW_FILTER_STATES: readonly string[] = ["waiting", "running", "paused", "closed"];

// Timeline words, shaped as the daemon's /admin/vocabulary.js exports eventVerbs, decisionEventVerbs, ownerEventVerbs,
// timelineGroups and createdGroups.
export const EVENT_VERBS: Readonly<Record<string, string>> = {
  created: "created", updated: "edited", note: "added a note to", log: "logged progress on", status: "changed status of",
  task_answer: "answered", task_reopen: "reopened the decision", archive: "archived", branch_archive: "archived",
  reopen: "restored", branch_reopen: "restored", move: "moved", import: "imported", task_link: "linked", task_unlink: "unlinked",
  artifact_add: "stored", artifact_replace: "replaced", artifact_link: "linked", artifact_remove: "removed",
  flow_start: "started a flow on", flow_pause: "paused the flow on", flow_await: "is waiting for a reply on",
  flow_resume: "resumed the flow on", flow_close: "closed the flow on", flow_retired: "retired the flow on",
  flow_budget_adopt: "set a budget on", flow_pass_reserve: "started pass", flow_pass_finish: "finished pass",
};
export const DECISION_EVENT_VERBS: Readonly<Record<string, string>> = { created: "asked" };
export const OWNER_EVENT_VERBS: Readonly<Record<string, string>> = { flow_await: "are waiting for a reply on" };

export interface TimelineGroup {
  key: string;
  label: string;
  events: readonly string[];
  default: boolean;
}

export const TIMELINE_GROUPS: readonly TimelineGroup[] = [
  { key: "status", label: "Status", events: ["status"], default: true },
  { key: "notes", label: "Notes", events: ["note"], default: true },
  { key: "logs", label: "Logs", events: ["log"], default: false },
  { key: "decisions", label: "Decisions", events: ["created", "task_answer", "task_reopen"], default: true },
  { key: "files", label: "Files", events: ["artifact_add", "artifact_replace", "artifact_link", "artifact_remove"], default: true },
  { key: "flows", label: "Flows", events: ["flow_start", "flow_pause", "flow_await", "flow_resume", "flow_close", "flow_retired",
    "flow_budget_adopt", "flow_pass_reserve", "flow_pass_finish"], default: true },
  { key: "lifecycle", label: "Lifecycle", events: ["created", "updated", "archive", "reopen", "branch_archive", "branch_reopen", "move",
    "task_link", "task_unlink", "import"], default: true },
];
export const CREATED_GROUPS: Readonly<Record<"decision" | "other", string>> = { decision: "decisions", other: "lifecycle" };

// Key of the group a shown event belongs to; a creation belongs to Decisions or Lifecycle by the record's type.
export function eventGroup(type: string, taskType: string | undefined): string | undefined {
  if (type === "created") return CREATED_GROUPS[taskType === "decision" ? "decision" : "other"];
  return TIMELINE_GROUPS.find(group => group.events.includes(type))?.key;
}

// Search modes and field groups (TUI app/search.rs).
export const SEARCH_MODES: readonly { value: string; label: string }[] = [
  { value: "ranked", label: "Best match" },
  { value: "exact", label: "Exact text" },
  { value: "regex", label: "Pattern" },
  { value: "semantic", label: "Similar meaning" },
];
export const SEMANTIC_MODE = "semantic";

export const SEARCH_FIELD_GROUPS: readonly { label: string; fields: readonly string[] }[] = [
  { label: "Titles", fields: ["title"] },
  { label: "Descriptions", fields: ["description"] },
  { label: "Requirements", fields: ["requirements"] },
  { label: "Tags", fields: ["tag"] },
  { label: "Notes", fields: ["note"] },
  { label: "Logs", fields: ["log"] },
  { label: "Decisions", fields: ["question", "option", "answer", "reason"] },
  { label: "Files", fields: ["name", "filename", "file"] },
];

const MAX_TASK_TAGS = 16;

export function parseTags(text: string, scope: "task" | "filter" = "task"): string[] {
  if (!text.trim()) return [];
  const tags = new Set<string>();
  for (const part of text.split(",")) {
    const tag = part.trim().replace(/^#/, "").replace(/[A-Z]/g, letter => letter.toLowerCase());
    if (!/^[a-z0-9][a-z0-9._-]{0,47}$/.test(tag)) {
      throw new Error("Use lowercase letters, digits, '.', '_' or '-' (1–48 chars), starting with a letter or digit.");
    }
    tags.add(tag);
  }
  if (scope === "task" && tags.size > MAX_TASK_TAGS) throw new Error("Use at most " + MAX_TASK_TAGS + " tags per task.");
  return [...tags].sort();
}

export const formatTagList = (tags: readonly string[]) => tags.map(tag => "#" + tag).join(" ");

// Wraps `index + step` into [0, count). Precondition: index + step + count >= 0, so -1 (a value not found) steps from before the first.
export const cycle = (index: number, step: number, count: number) => (index + step + count) % count;

export const clampIndex = (value: number, count: number) => Math.max(0, Math.min(value, count - 1));

export function nextSegment<T extends string>(segments: readonly { value: T; label: string }[], value: T) {
  return segments[cycle(segments.findIndex(item => item.value === value), 1, segments.length)];
}

export function previousSegment<T extends string>(segments: readonly { value: T; label: string }[], value: T) {
  return segments[cycle(segments.findIndex(item => item.value === value), -1, segments.length)];
}

export const yesNoLabel = (value: boolean) => value ? "Yes" : "No";

export function capitalised(value: string): string {
  return value.charAt(0).toUpperCase() + value.slice(1);
}

export const STATUS_GLYPHS: Readonly<Record<string, string>> = {
  planned: "○", "in-progress": "◐", blocked: "■", paused: "◇", closed: "✓", open: "?", answered: "✓", rejected: "✕",
};
// Host-theme colour role of a state, and the motion of a stopped state that needs someone (glow) or of the live one (spin).
export type Role = Extract<ThemeColor, "muted" | "text" | "accent" | "success" | "warning" | "error">;
export type Motion = "spin" | "glow";
export const STATUS_ROLES: Readonly<Record<string, Role>> = {
  planned: "muted", "in-progress": "text", blocked: "error", paused: "warning", closed: "success", open: "accent", answered: "success", rejected: "error",
};
const STATUS_MOTIONS: Readonly<Record<string, Motion>> = { blocked: "glow", paused: "glow" };
export const DECISION_LABELS: Readonly<Record<string, string>> = { open: "Open", answered: "Answered" };
export const CLOSURE_LABELS: Readonly<Record<string, string>> = { rejected: "Rejected" };
export const FLOW_STATE_LABELS: Readonly<Record<string, string>> = {
  running: "Running", waiting: "Waiting", paused: "Paused", closed: "Closed", absent: "No flow",
};
export const FLOW_GLYPHS: Readonly<Record<string, string>> = { absent: "◌", running: "●", waiting: "◐", paused: "◇", closed: "✓" };
export const FLOW_ROLES: Readonly<Record<string, Role>> = { absent: "muted", running: "success", waiting: "accent", paused: "warning", closed: "success" };
export const FLOW_MOTIONS: Readonly<Record<string, Motion>> = { running: "spin", waiting: "glow", paused: "glow" };
// Running shows its still glyph, or these frames in turn while animated.
export const SPIN_FRAMES: readonly string[] = ["◐", "◓", "◑", "◒"];

// The key that reads a page again, which is also how an unreadable project is retried.
export const RETRY_KEY = "r";

// A task row carries one mark for its flow: the glyph of the state, or a dotted circle for no flow (book W6).
export const NO_FLOW = "absent";

export function flowMark(state: string): string {
  const glyph = FLOW_GLYPHS[state];
  if (glyph === undefined) throw new Error("Unknown flow state " + state);
  return glyph;
}

export interface StatusSubject {
  type?: string;
  status: string;
  resolution?: string;
  disposition?: string;
}

// Key of the status word a record shows: decisions read Open or Answered, a rejected closure reads Rejected.
export function displayStatus(subject: StatusSubject): string {
  if (subject.type === "decision") return subject.resolution === "answered" || subject.status === "closed" ? "answered" : "open";
  if (subject.status === "closed" && subject.disposition === "rejected") return "rejected";
  return subject.status;
}

function statusWord(key: string): string {
  const word = STATUS_LABELS[key] ?? DECISION_LABELS[key] ?? CLOSURE_LABELS[key];
  if (word === undefined) throw new Error("Unknown status " + key);
  return word;
}

export const ARCHIVED_STATUS = "archived";
const CHIP_DETAIL_GAP = "  ";

// A state shown in a row: an optional coloured glyph, the state word and the text after it. `short` replaces the chip when it does not fit.
// A task status reads as its word alone (`wordOnly`); its glyph shows in brackets when there is no room for the word.
export interface Chip {
  glyph?: string;
  word: string;
  detail?: string;
  short?: Chip;
  role: Role;
  motion?: Motion;
  wordOnly?: boolean;
}

export const EMPTY_CHIP: Chip = { word: "", role: "muted" };

// The chip with its glyph and word only; a status chip has the word alone.
export function chipWord(chip: Chip): string {
  return chip.glyph && !chip.wordOnly ? chip.glyph + " " + chip.word : chip.word;
}

export function chipText(chip: Chip): string {
  return chip.detail ? chipWord(chip) + CHIP_DETAIL_GAP + chip.detail : chipWord(chip);
}

export function bracketed(glyph: string): string {
  return "[" + glyph + "]";
}

export function statusChip(key: string): Chip {
  if (key === ARCHIVED_STATUS) return { word: "Archived", role: "muted" };
  const word = statusWord(key);
  const role = STATUS_ROLES[key];
  if (role === undefined) throw new Error("No colour role for status " + key);
  return { glyph: STATUS_GLYPHS[key], word, role, motion: STATUS_MOTIONS[key], wordOnly: !(key in DECISION_LABELS) };
}

export function flowRole(state: string): Role {
  const role = FLOW_ROLES[state];
  if (role === undefined) throw new Error("No colour role for flow state " + state);
  return role;
}

export function flowChip(state: string, detail?: string): Chip {
  const glyph = FLOW_GLYPHS[state];
  const word = FLOW_STATE_LABELS[state];
  if (glyph === undefined || word === undefined) throw new Error("Unknown flow state " + state);
  return { glyph, word, detail, role: flowRole(state), motion: FLOW_MOTIONS[state] };
}

// Ledger text shown in a terminal loses its escape sequences and control characters; a newline stays for multi-line text.
export function plain(text: string) {
  return stripTerminalSequences(text).replace(/[\x00-\x09\x0b-\x1f\x7f-\x9f]/g, " ");
}

// The editor expands tabs itself, so an edit pre-fill keeps tabs and line breaks and loses only what the terminal would act on; CRLF and a lone CR become a line feed.
export function editable(text: string) {
  return stripTerminalSequences(text).replace(/\r\n?/g, "\n").replace(/[\x00-\x08\x0b-\x1f\x7f-\x9f]/g, "");
}

export function oneLine(text: string) {
  return plain(text).replaceAll("\n", " ");
}

export function waitLabel(key: string | undefined): string {
  return "await: " + oneLine(key ?? "");
}

export function actorLabel(author: { kind: string; agent?: string } | undefined): string {
  if (author?.kind === "owner") return "You";
  return author?.agent ?? "Unknown";
}

const DATE_PART_DIGITS = 2;
const pad2 = (value: number) => String(value).padStart(DATE_PART_DIGITS, "0");

export function clockLabel(instant: string): string {
  const date = new Date(instant);
  return pad2(date.getHours()) + ":" + pad2(date.getMinutes());
}

const MILLISECONDS_PER_SECOND = 1000;
const SECONDS_PER_MINUTE = 60;
const MINUTES_PER_HOUR = 60;
const HOURS_PER_DAY = 24;

export function ageLabel(instant: string, now: Date): string {
  const minutes = Math.floor((now.getTime() - new Date(instant).getTime()) / MILLISECONDS_PER_SECOND / SECONDS_PER_MINUTE);
  if (minutes < 1) return "just now";
  if (minutes < MINUTES_PER_HOUR) return minutes + " min ago";
  const hours = Math.floor(minutes / MINUTES_PER_HOUR);
  if (hours < HOURS_PER_DAY) return hours + " h ago";
  return Math.floor(hours / HOURS_PER_DAY) + " d ago";
}

const SIZE_STEP = 1000;
const SIZE_DECIMALS_SCALE = 10;
const NO_SIZE = "—";

export function sizeLabel(bytes: bigint | undefined): string {
  if (bytes === undefined) return NO_SIZE;
  const value = Number(bytes);
  const units = ["B", "KB", "MB"];
  let scaled = value;
  let unit = 0;
  while (scaled >= SIZE_STEP && unit < units.length - 1) {
    scaled /= SIZE_STEP;
    unit++;
  }
  const text = unit === 0 ? String(scaled) : String(Math.round(scaled * SIZE_DECIMALS_SCALE) / SIZE_DECIMALS_SCALE);
  return text + " " + units[unit];
}

export const revisionLabel = (revision: bigint | number): string => "r" + revision;

const HASH_PREFIX_DIGITS = 8;

export function hashLabel(sha256: string, full: boolean): string {
  return "sha256:" + (full ? sha256 : sha256.slice(0, HASH_PREFIX_DIGITS));
}

export function budgetList(used: bigint, cap: bigint | undefined): string {
  return cap === undefined ? used + " rounds" : used + "/" + cap + " rounds";
}

export function budgetDetail(used: bigint, cap: bigint | undefined, open: bigint): string {
  const finished = used - open;
  const consumed = cap === undefined ? finished + (finished === 1n ? " round used" : " rounds used") : finished + " of " + cap + " rounds used";
  return open > 0n ? consumed + ", " + open + " in progress" : consumed;
}

const DAY_PARTS: Intl.DateTimeFormatOptions = { weekday: "long", day: "numeric", month: "long" };

// Today and Yesterday by local calendar day, then the weekday and date in English, as the web and the TUI read.
export function dayHeading(instant: string, now: Date): string {
  const date = new Date(instant);
  const sameDay = (a: Date, b: Date) => a.getFullYear() === b.getFullYear() && a.getMonth() === b.getMonth() && a.getDate() === b.getDate();
  const yesterday = new Date(now.getFullYear(), now.getMonth(), now.getDate() - 1);
  if (sameDay(date, now)) return "Today";
  if (sameDay(date, yesterday)) return "Yesterday";
  const parts = Object.fromEntries(new Intl.DateTimeFormat("en-GB", DAY_PARTS).formatToParts(date).map(part => [part.type, part.value]));
  return parts.weekday + " " + parts.day + " " + parts.month;
}

const FILE_EVENT_LABELS: Readonly<Record<string, string>> = {
  artifact_add: "File added", artifact_replace: "File replaced", artifact_link: "File linked", artifact_remove: "File removed",
};

export function fileEventLabel(type: string): string {
  const label = FILE_EVENT_LABELS[type];
  if (!label) throw new Error("Not a file event: " + type);
  return label;
}

// Shortest path suffix that no other path in the set shares (S4).
export function shortestSuffixes(paths: readonly string[]): Map<string, string> {
  const unique = [...new Set(paths)];
  const parts = new Map(unique.map(path => [path, path.split("/").filter(Boolean)]));
  const suffix = (path: string, depth: number) => parts.get(path)!.slice(-depth).join("/");
  const labels = new Map<string, string>();
  for (const path of unique) {
    const total = parts.get(path)!.length;
    let depth = 1;
    while (depth < total && unique.some(other => other !== path && suffix(other, depth) === suffix(path, depth))) depth++;
    labels.set(path, suffix(path, depth));
  }
  return labels;
}

export const timeZoneName = () => Intl.DateTimeFormat().resolvedOptions().timeZone;

export function dateTimeLabel(instant: string): string {
  const date = new Date(instant);
  return date.getFullYear() + "-" + pad2(date.getMonth() + 1) + "-" + pad2(date.getDate()) + " " + clockLabel(instant);
}

const AUTHOR_GAP = "  ";
const MIN_SOURCE_WIDTH = 2;
const ELLIPSIS = "…";

// Author stays whole; the hash or address after it ends in an ellipsis when it does not fit (S16).
export function fileSourceLine(author: string, source: string, width: number): string {
  const room = width - visibleWidth(author) - AUTHOR_GAP.length;
  if (room < MIN_SOURCE_WIDTH) return author;
  return author + AUTHOR_GAP + (visibleWidth(source) <= room ? source : sliceByColumn(source, 0, room - ELLIPSIS.length, true) + ELLIPSIS);
}

