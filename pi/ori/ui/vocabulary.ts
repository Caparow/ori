import type { ThemeColor } from "@earendil-works/pi-coding-agent";
import { stripTerminalSequences } from "@earendil-works/pi-tui";
import type { TaskLink, Wait } from "ori-api";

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

// An edge reads from the viewpoint of one of its tasks (TUI link_relation and link_peer).
export function linkLabel(edge: TaskLink, owner: string): string {
  const incoming = edge.target === owner && edge.relation !== "relate";
  const type = LINK_TYPES.find(item => item.relation === edge.relation && item.incoming === incoming);
  if (!type) throw new Error("Unknown link relation " + edge.relation);
  return type.label;
}

export function linkPeer(edge: TaskLink, owner: string): string {
  return edge.target === owner ? edge.source : edge.target;
}

export const linkIdentity = ({ source, target, relation }: TaskLink) => JSON.stringify([source, target, relation]);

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

// Timeline words, shaped as the daemon's /admin/vocabulary.js exports events, eventVerbs, decisionEventVerbs, ownerEventVerbs
// and timelineGroups.
export const EVENT_VERBS: Readonly<Record<string, string>> = {
  created: "created", updated: "edited", note: "added a note to", log: "logged progress on", status: "changed status of",
  task_answer: "answered", task_reopen: "reopened the decision", archive: "archived", branch_archive: "archived",
  reopen: "restored", branch_reopen: "restored", move: "moved", import: "imported", task_link: "linked", task_unlink: "unlinked",
  artifact_add: "stored", artifact_replace: "replaced", artifact_link: "linked", artifact_remove: "removed",
  flow_start: "started a flow on", flow_pause: "paused the flow on", flow_await: "is waiting for a reply on",
  flow_resume: "resumed the flow on", flow_close: "closed the flow on", flow_retired: "retired the flow on",
  flow_budget_adopt: "set a budget on", flow_pass_reserve: "started pass", flow_pass_finish: "finished pass",
};
export const EVENT_LABELS: Readonly<Record<string, string>> = {
  created: "Task created", updated: "Task updated", note: "Note added", log: "Log entry", status: "Status changed", move: "Task moved",
  link: "Tasks linked", unlink: "Tasks unlinked", import: "Imported", task_answer: "Decision answered", task_reopen: "Decision reopened",
  flow_start: "Flow started", flow_pause: "Flow paused", flow_await: "Flow awaiting input", flow_resume: "Flow resumed", flow_close: "Flow closed",
  flow_budget_adopt: "Round budget set", flow_pass_reserve: "Pass reserved", flow_pass_finish: "Pass finished",
  artifact_add: "File added", artifact_link: "File linked", artifact_replace: "File replaced", artifact_remove: "File removed",
  task_link: "Tasks linked", task_unlink: "Tasks unlinked", flow_retired: "Flow retired", branch_archive: "Branch archived",
  branch_reopen: "Branch restored", archive: "Task archived", reopen: "Task restored",
};
export const DECISION_EVENT_VERBS: Readonly<Record<string, string>> = { created: "asked" };
export const OWNER_EVENT_VERBS: Readonly<Record<string, string>> = { flow_await: "are waiting for a reply on" };

export interface TimelineGroup {
  key: string;
  label: string;
  default: boolean;
}

export const TIMELINE_GROUPS: readonly TimelineGroup[] = [
  { key: "status", label: "Status", default: true },
  { key: "notes", label: "Notes", default: true },
  { key: "logs", label: "Logs", default: false },
  { key: "decisions", label: "Decisions", default: true },
  { key: "files", label: "Files", default: true },
  { key: "flows", label: "Flows", default: true },
  { key: "lifecycle", label: "Lifecycle", default: true },
];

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
  planned: "muted", "in-progress": "text", blocked: "error", paused: "warning", closed: "success", open: "accent", answered: "success", rejected: "muted",
};
const STATUS_MOTIONS: Readonly<Record<string, Motion>> = { blocked: "glow", paused: "glow" };
export const DECISION_LABELS: Readonly<Record<string, string>> = { open: "Open", answered: "Answered" };
export const CLOSURE_LABELS: Readonly<Record<string, string>> = { rejected: "Rejected" };
export const FLOW_STATE_LABELS: Readonly<Record<string, string>> = {
  running: "Running", waiting: "Waiting", paused: "Paused", closed: "Closed", absent: "No flow",
};
export const FLOW_GLYPHS: Readonly<Record<string, string>> = { absent: "◌", running: "●", waiting: "◐", paused: "◇", closed: "✓" };
export const FLOW_ROLES: Readonly<Record<string, Role>> = { absent: "muted", running: "success", waiting: "accent", paused: "warning", closed: "text" };
export const FLOW_MOTIONS: Readonly<Record<string, Motion>> = { running: "spin", waiting: "glow", paused: "glow" };
// Running shows its still glyph, or these frames in turn while animated.
export const SPIN_FRAMES: readonly string[] = ["◐", "◓", "◑", "◒"];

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
export const CHIP_DETAIL_GAP = "  ";

// A state shown in a row: an optional coloured glyph, the state word and the text after it.
// A task status reads as its word alone (`wordOnly`); its glyph shows in brackets when there is no room for the word.
export interface Chip {
  glyph?: string;
  word: string;
  detail?: string;
  // The rounds of a flow, last.
  rounds?: string;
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
  return [chipWord(chip), chip.detail, chip.rounds].filter((part, i) => !i || part).join(CHIP_DETAIL_GAP);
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

export function waitLabel(key: string): string {
  return "await: " + oneLine(key);
}

export function waitDetail({ key, reason }: Wait, separator: string): string {
  return [key && waitLabel(key), reason].filter(Boolean).join(separator);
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

export function ageLabel(instant: string, now: Date, style?: "compact"): string {
  const minutes = Math.floor((now.getTime() - new Date(instant).getTime()) / MILLISECONDS_PER_SECOND / SECONDS_PER_MINUTE);
  if (minutes < 1) return style === "compact" ? "now" : "just now";
  if (minutes < MINUTES_PER_HOUR) return minutes + (style === "compact" ? "m" : " min ago");
  const hours = Math.floor(minutes / MINUTES_PER_HOUR);
  if (hours < HOURS_PER_DAY) return hours + (style === "compact" ? "h" : " h ago");
  return Math.floor(hours / HOURS_PER_DAY) + (style === "compact" ? "d" : " d ago");
}

const SIZE_STEP = 1000;
const SIZE_DECIMALS_SCALE = 10;
const NO_SIZE = "—";

export function sizeLabel(bytes: bigint | undefined): string {
  if (bytes === undefined) return NO_SIZE;
  const value = Number(bytes);
  if (value < SIZE_STEP) return value + " B";
  const rounded = (unit: number) => Math.round(value * SIZE_DECIMALS_SCALE / unit) / SIZE_DECIMALS_SCALE;
  const kb = rounded(SIZE_STEP);
  return kb < SIZE_STEP ? kb + " KB" : rounded(SIZE_STEP * SIZE_STEP) + " MB";
}

export const revisionLabel = (revision: bigint | number): string => "r" + revision;

const HASH_PREFIX_DIGITS = 8;

export function hashLabel(sha256: string, full: boolean): string {
  return "sha256:" + (full ? sha256 : sha256.slice(0, HASH_PREFIX_DIGITS));
}

export function budgetList(used: bigint, cap: bigint | undefined): string {
  return used + (cap === undefined ? "" : "/" + cap) + "r";
}

export const counted = (count: bigint | number, singular: string): string => count + " " + singular + (Number(count) === 1 ? "" : "s");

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

// Shortest path suffix that no other path in the set shares (S4).
export function shortestSuffixes(paths: readonly string[]): Map<string, string> {
  const pending = new Map([...new Set(paths)].map(path => [path, path.split("/").filter(Boolean)]));
  const labels = new Map<string, string>();
  for (let depth = 1; pending.size; depth++) {
    const counts = new Map<string, number>();
    for (const [path, parts] of pending) {
      if (depth > parts.length) {
        labels.set(path, path);
        pending.delete(path);
        continue;
      }
      const suffix = parts.slice(-depth).join("/");
      labels.set(path, suffix);
      counts.set(suffix, (counts.get(suffix) ?? 0) + 1);
    }
    for (const path of pending.keys()) if (counts.get(labels.get(path)!) === 1) pending.delete(path);
  }
  return labels;
}

const DUE_DATE_PARTS: Intl.DateTimeFormatOptions = { weekday: "short", day: "numeric", month: "short" };

// The local day a budget ends, `Thu 7 Jan`.
export function dueDateLabel(instant: string): string {
  const parts = Object.fromEntries(new Intl.DateTimeFormat("en-GB", DUE_DATE_PARTS).formatToParts(new Date(instant)).map(part => [part.type, part.value]));
  return parts.weekday + " " + parts.day + " " + parts.month;
}

export const timeZoneName = () => Intl.DateTimeFormat().resolvedOptions().timeZone;

export function dateTimeLabel(instant: string): string {
  const date = new Date(instant);
  return date.getFullYear() + "-" + pad2(date.getMonth() + 1) + "-" + pad2(date.getDate()) + " " + clockLabel(instant);
}

export const FIELD_GAP = "  ";
