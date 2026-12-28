import type { Theme } from "@earendil-works/pi-coding-agent";
import { visibleWidth, wrapTextWithAnsi } from "@earendil-works/pi-tui";
import type { Artifact, Budget, Flow, FlowSummary, SearchHit, TaskDetail } from "ori-api";
import { eventName } from "./events.js";
import { fileVersions, isFileHit, PROJECT_OWNER, REGISTER_ROW_TITLE, readerLinks, type FactKey, type Detail, type Row } from "./page.js";
import type { Target } from "./hits.js";
import { cell, cutSpans, flowSpan, middleCell, paintSpans, spansWidth, progressSpans, roundsSpans, severitySpan, type Span } from "./paint.js";
import type { RowLines } from "./fit.js";
import { ageLabel, actorLabel, budgetList, capitalised, displayStatus, dueDateLabel, FLOW_STATE_LABELS, flowRole, formatTagList, KIND_LABELS, NO_FLOW, oneLine, plain, revisionLabel, sizeLabel, statusChip, waitDetail, waitLabel, yesNoLabel } from "./vocabulary.js";

const LABEL_WIDTH = 12;
const TITLE_LINES = 2;
const TAG_LINES = 2;
// In a pane of at most this many rows an open decision shows fewer options.
const COMPACT_ROWS = 36;
const COMPACT_OPTIONS = 3;
const OPTIONS = 5;
const OPTIONS_FACT = "options";
// Under the list there may be room for one fact, so the first of these that is present comes first.
const LEADING_FACTS: readonly FactKey[] = ["retry", OPTIONS_FACT, "reason", "wait", "budget", "passes", "versions", "next", "path", "status"];

// One field of the selected record.
export interface Fact {
  // Names the fact; a section of the details that says no more carries the same name.
  name: FactKey;
  label: string;
  value(room: number): RowLines;
  target?: Target;
}

// What the details show first about a record while browsing.
export interface Preview {
  kind: string;
  // The row that registers a project has none.
  id?: string;
  title: string;
  // Lines the title may take.
  titleLines: number;
  facts: Fact[];
}

export interface PreviewInput {
  now?: Date;
  row: Row;
  detail: Detail | undefined;
  project: string;
  loading: boolean;
  // Rows of the pane.
  rows: number;
  // Whether the details stand under the list.
  below: boolean;
  // The footer's hint that opens the record.
  open?: { key: string; label: string; index: number };
}

function wrapped(text: string, room: number, limit: number, style: (line: string) => Span[]): RowLines {
  const all = wrapTextWithAnsi(plain(text), room);
  if (all.length <= limit) return { lines: all.map(style), whole: true };
  return { lines: [...all.slice(0, limit - 1), cell(all[limit - 1] + "…", room)].map(style), whole: false };
}

const inline = (name: FactKey, ...spans: Span[]): Fact =>
  ({ name, label: name, value: room => ({ lines: [cutSpans(spans, room)], whole: spansWidth(spans) <= room }) });

// Text as it was written, its line breaks and runs of spaces read as one space.
const text = (name: FactKey, value: string, role: Span["role"]): Fact =>
  ({ name, label: name, value: room => wrapped(plain(value).trim().replace(/\s+/g, " "), room, Infinity, line => [{ text: line, role }]) });

const tagSpans = (line: string): Span[] => line.split(/(#)/).filter(Boolean).map(part => ({ text: part, role: part === "#" ? "muted" : "text" }));

// The titles from the root to the parent; the outermost give way first, and an ellipsis stands for those left out.
function pathFact(task: TaskDetail, link: number): Fact {
  const titles = task.ancestors.map(ancestor => oneLine(ancestor.title));
  return {
    name: "path", label: "path", target: { kind: "link", index: link },
    value: room => {
      for (let from = 0; ; from++) {
        const cut = from > 0 || task.ancestorsOmitted > 0n;
        const path = [...cut ? ["…"] : [], ...titles.slice(from)].join(" / ");
        if (visibleWidth(path) <= room || from === titles.length - 1) return { lines: [[{ text: middleCell(path, room), role: "muted" }]], whole: false };
      }
    },
  };
}

const RECOMMENDED = "Recommended";
const CHOSEN = "Chosen";

// Which of a decision's options carries a mark.
export function optionMark(task: TaskDetail, index: number): string {
  const open = displayStatus({ type: "decision", status: task.status, resolution: task.resolution }) === "open";
  return index === 0 && open ? RECOMMENDED : task.chosenOption === BigInt(index + 1) ? CHOSEN : "";
}

function optionFacts(task: TaskDetail, options: string[], { rows, open }: PreviewInput): Fact[] {
  const name = task.resolution === "answered" ? "" : OPTIONS_FACT;
  const shown = options.slice(0, rows <= COMPACT_ROWS ? COMPACT_OPTIONS : OPTIONS);
  const facts = shown.map((option, index): Fact => ({
    name, label: "[" + (index + 1) + "]", target: { kind: "choice", index },
    value: room => {
      const mark = optionMark(task, index);
      const suffix = mark && "  " + mark;
      return { lines: [[{ text: cell(option, room - visibleWidth(suffix)), role: "text" }, { text: suffix, role: "muted" }]], whole: false };
    },
  }));
  const more = options.length - shown.length;
  if (more > 0) {
    const spans: Span[] = [{ text: more + " more options", role: "muted" }];
    if (open) spans.push({ text: " · ", role: "borderMuted" }, { text: open.key, role: "accent", bold: true }, { text: " " + open.label, role: "muted" });
    facts.push({ ...inline(name, ...spans), label: "", target: open && { kind: "hint", index: open.index } });
  }
  return facts;
}

function decisionFacts(task: TaskDetail, options: string[], input: PreviewInput): Fact[] {
  const answer = task.answer === undefined ? [] : [
    text("answer", task.answer, "success"),
    inline("by", { text: oneLine(actorLabel(task.answerer)), role: task.answerer?.kind === "owner" ? "accent" : "text" }),
    ...task.reason ? [text("reason", task.reason, "text")] : [],
  ];
  return [...answer, ...optionFacts(task, options, input)];
}

// The facts of a task or decision, in the order of the standalone preview. Before its detail is read the row gives what it knows.
function recordFacts(input: PreviewInput): Fact[] {
  const { row, detail, project, loading } = input;
  const task = detail?.record?.task;
  const type = task?.type_ ?? row.type;
  const chip = task ? statusChip(displayStatus({ type, status: task.status, resolution: task.resolution, disposition: task.disposition })) : row.chip;
  const facts = [inline("status", { text: chip.word, role: chip.role }, ...type === undefined ? [] : [{ text: " · " + KIND_LABELS[type], role: "muted" as const }])];
  // The sections say these two in full.
  for (const { body, fact } of detail?.sections ?? []) if (fact === "read only" || fact === "archived") facts.push(text(fact, body, "warning"));
  facts.push(projectFact(project));
  if (task?.ancestors.length) facts.push(pathFact(task, readerLinks(detail).findIndex(link => link.kind === "parent")));
  if (type === "decision" && task?.author?.agent !== undefined && task.createdAt) {
    facts.push(inline("asked by", { text: oneLine(task.author.agent), role: "text" }, { text: " · " + ageLabel(task.createdAt, input.now ?? new Date()), role: "muted" }));
  }
  if (task?.assignee) facts.push(text("assignee", task.assignee, "text"));
  if (task?.tags.length) facts.push({ name: "tags", label: "tags", value: room => wrapped(formatTagList(task.tags), room, TAG_LINES, tagSpans) });
  if (task?.needsInput) facts.push(inline("needs input", { text: yesNoLabel(true), role: "accent" }));
  const severity = task ? task.severity : row.severity;
  if (severity !== undefined) facts.push(inline("severity", severitySpan(severity, capitalised(severity))));
  if (task ? task.blocking : row.blocks) facts.push(inline("blocking", { text: yesNoLabel(true), role: "error" }));
  if (task?.reason && type !== "decision") facts.push(text("reason", task.reason, "error"));
  if (task?.desc) facts.push(type === "decision" ? inline("description", { text: oneLine(task.desc), role: "text" }) : text("description", task.desc, "text"));
  if (task?.next) facts.push(text("next", task.next, "text"));
  const progress = task ? { done: task.counts.childDone, total: task.counts.childTotal } : row.children;
  if (progress?.total) facts.push(inline("progress", ...progressSpans(progress.done, progress.total)));
  const flow = detail ? detail.flow : row.flow === undefined || row.flow === NO_FLOW ? undefined : { state: row.flow, wait: undefined, budget: undefined };
  if (flow) {
    const { state, budget } = flow;
    const waitKey = state === "waiting" ? flow.wait?.key : undefined;
    const rounds = budget === undefined ? [] : [{ text: " " }, ...roundsSpans(budgetList(budget.used, budget.cap))];
    facts.push(inline("flow", flowSpan(state), { text: " " + FLOW_STATE_LABELS[state], role: flowRole(state) }, ...rounds));
    if (waitKey) facts.push(text("wait", waitLabel(waitKey), "accent"));
  }
  const open = task?.branchCounts.openDecisions;
  if (open && type !== "decision") facts.push(inline("decisions", { text: open + " open in this branch", role: "accent" }));
  if (task && type === "decision") facts.push(...decisionFacts(task, detail!.record!.options, input));
  if (loading && !detail) facts.push({ ...inline("loading", { text: "Loading selected task…", role: "muted" }), label: "" });
  return facts;
}

const METER_CELLS = 10;

// The rounds of a budget: finished, in progress and left. A budget without a cap, or with a cap of no rounds, has no meter.
function meterSpans({ used, open, cap }: Budget): Span[] {
  if (!cap) return [];
  const cells = (rounds: bigint) => Number((rounds < cap ? rounds : cap) * BigInt(METER_CELLS) / cap);
  const done = cells(used - open);
  const spent = cells(used);
  return [{ text: "[", role: "muted" }, { text: "█".repeat(done), role: "success" }, { text: "▒".repeat(spent - done), role: "text" },
    { text: "░".repeat(METER_CELLS - spent), role: "dim" }, { text: "]", role: "muted" }, { text: " " }];
}

const projectFact = (project: string) => inline("project", { text: project, role: "muted" });

// The facts of a flow; before its detail is read the row gives what it knows.
function flowFacts(row: FlowSummary, { detail, project, loading }: PreviewInput): Fact[] {
  const { state, revision, budget = row.budget, wait, checkpoint, next, outcome, openPasses }: Partial<Flow> & Pick<Flow, "state" | "revision"> = detail?.flow ?? { state: row.state, revision: row.revision, wait: row.wait, checkpoint: row.checkpoint, outcome: row.outcome };
  const facts: Fact[] = [{ ...inline("flow", flowSpan(state), { text: " " + FLOW_STATE_LABELS[state], role: flowRole(state) }, { text: " (" + revisionLabel(revision) + ")", role: "muted" }), label: "state" }];
  if (budget) facts.push(inline("budget", ...meterSpans(budget), ...roundsSpans(budgetList(budget.used, budget.cap))));
  else if (row.budgetRoot) facts.push(inline("budget", { text: "shared with " + row.budgetRoot, role: "muted" }));
  if (budget?.deadline) facts.push(inline("deadline", { text: dueDateLabel(budget.deadline), role: "muted" }));
  if (openPasses) facts.push(inline("passes", { text: openPasses.length + " open", role: "text" }));
  else if (loading) facts.push(inline("passes", { text: "Loading…", role: "muted" }));
  if (wait?.key || wait?.reason) facts.push(text("wait", waitDetail(wait, " — "), "accent"));
  for (const [name, value] of [["checkpoint", checkpoint], ["next", next], ["outcome", outcome]] as const) if (value) facts.push(text(name, value, "muted"));
  return [...facts, projectFact(project)];
}

function fileFacts(file: Artifact, versions: string | undefined, { detail }: PreviewInput): Fact[] {
  const { taskId } = file;
  return [
    inline("storage", { text: file.source, role: "text" }),
    inline("revision", { text: revisionLabel(file.revision), role: "text" }),
    ...versions === undefined ? [] : [inline("versions", { text: versions, role: "muted" })],
    inline("size", { text: sizeLabel(file.size), role: "text" }),
    text("task", taskId === undefined ? PROJECT_OWNER : [taskId, detail?.taskTitle].filter(Boolean).join(" "), "text"),
    ...file.source === "stored" ? [] : [inline("source", { text: oneLine(file.location), role: "muted" })],
  ];
}

function projectFacts({ project: path, target }: Row): Fact[] {
  if (target.kind !== "project") throw new Error("Not a project: " + path);
  const { failure, counts } = target;
  const count = (name: FactKey, value: bigint | number, role: Span["role"]) => inline(name, { text: String(value), role });
  return [
    ...failure ? [text("error", failure.cause, "error"), text("retry", failure.fix, "muted")] : [],
    ...counts ? [count("open roots", counts.openTasks, "text"), count("decisions", counts.openDecisions, "accent"), count("blocked", counts.blocked, "error"),
      count("flows", counts.flows, "text")] : [],
    { ...text("location", path, "muted"), label: "path" },
  ];
}

function hitFacts(hit: SearchHit, { row, project }: PreviewInput): Fact[] {
  const { word, role } = row.chip;
  const own = isFileHit(hit) ? text("task", hit.taskId ?? PROJECT_OWNER, "text")
    : inline("status", { text: word, role }, ...hit.taskType === undefined ? [] : [{ text: " · " + KIND_LABELS[hit.taskType], role: "muted" as const }]);
  return [own, projectFact(project)];
}

function leadingFirst(facts: Fact[]): Fact[] {
  const name = LEADING_FACTS.find(name => facts.some(fact => fact.name === name));
  return [...facts.filter(fact => fact.name === name), ...facts.filter(fact => fact.name !== name)];
}

function recordPreview(input: PreviewInput): Preview | undefined {
  const { row, detail, project } = input;
  const { target } = row;
  const named = { id: row.id, title: row.title, titleLines: TITLE_LINES };
  switch (target.kind) {
    case "event":
      return { kind: "EVENT", id: row.id || PROJECT_OWNER, title: row.title, titleLines: Infinity,
        facts: [projectFact(project), inline("category", { text: eventName(target.event), role: "text" })] };
    case "task": return { ...named, kind: "PREVIEW", title: detail?.record?.task.title ?? row.title, facts: recordFacts(input) };
    case "flow": return { ...named, kind: "FLOW", facts: flowFacts(target.flow, input) };
    case "file": {
      const file = detail?.file ?? target.file;
      const versions = fileVersions(target.file, detail?.pages?.revisions);
      return { ...named, kind: "FILE", id: row.title, facts: file.revision === undefined ? [] : fileFacts(file, versions, input) };
    }
    case "project": return { ...named, kind: "PROJECT", id: project, title: (target.key ? "[" + target.key + "] " : "") + project, facts: projectFacts(row) };
    case "hit": return { ...named, ...isFileHit(target.hit) ? { kind: "FILE", id: row.title } : { kind: "PREVIEW" }, facts: hitFacts(target.hit, input) };
    case "register": return { kind: "PREVIEW", title: REGISTER_ROW_TITLE, titleLines: TITLE_LINES, facts: [] };
    case "unavailable": return undefined;
  }
}

// What the details open with; the line that stands for several unavailable projects shows its sections alone.
export function previewOf(input: PreviewInput): Preview | undefined {
  const preview = recordPreview(input);
  return preview && input.below ? { ...preview, facts: leadingFirst(preview.facts) } : preview;
}

const NAMED_KINDS: readonly Preview["kind"][] = ["FILE", "PROJECT"];

// Short of room a name is cut and an ID stays whole, without the rules and then without its kind.
export function previewHeading({ kind, id }: Preview, width: number): string {
  if (id === undefined) return "── " + kind + " ──";
  const ruled = (name: string) => "── " + kind + " · " + name + " ──";
  if (NAMED_KINDS.includes(kind)) return cell(ruled(cell(id, Math.max(1, width - visibleWidth(ruled(""))))), width);
  const named = kind + " · " + id;
  return [ruled(id), named].find(heading => visibleWidth(heading) <= width) ?? cell(id, width);
}

export interface DrawnPreview {
  lines: string[];
  targets: { target: Target; start: number; end: number }[];
  // The facts shown in full, by name.
  whole: ReadonlySet<FactKey>;
  titleWhole: boolean;
}

// The title and the facts, one below the other, the values after a column of labels.
export function drawPreview(theme: Theme, { title, titleLines, facts }: Preview, width: number, frame: number | undefined): DrawnPreview {
  const shownTitle = wrapped(oneLine(title), width, titleLines, line => [{ text: line, bold: true }]);
  const lines = shownTitle.lines.map(spans => paintSpans(theme, spans, frame));
  const targets: DrawnPreview["targets"] = [];
  const whole = new Set<FactKey>();
  for (const { name, label, value, target } of facts) {
    const left = label ? LABEL_WIDTH : 0;
    const shown = value(width - left);
    const start = lines.length;
    shown.lines.forEach((spans, i) => lines.push(paintSpans(theme, [{ text: (i ? "" : label).padEnd(left), role: "muted" }, ...spans], frame)));
    if (shown.whole) whole.add(name);
    if (target) targets.push({ target, start, end: lines.length });
  }
  return { lines, targets, whole, titleWhole: shownTitle.whole };
}
