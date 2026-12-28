import type { Theme } from "@earendil-works/pi-coding-agent";
import { visibleWidth, wrapTextWithAnsi } from "@earendil-works/pi-tui";
import type { Event } from "ori-api";
import { actionText, eventName, eventParts, type EventAction } from "./events.js";
import { matchesOnly, type View } from "./route.js";
import { isFileHit, projectName, PROJECT_OWNER, type List, type Row, type Unreadable, type Page } from "./page.js";
import { COLUMN_GAP, ROW_MARGIN, windowStart, type RowLines, fitRow, fitRows, gap, type FittedRow, type Part, type Step } from "./fit.js";
import type { Placed } from "./hits.js";
import { keyLabel } from "./keys.js";
import { cell, cutSpans, flowSpan, idSpan, middleCell, paintRow, progressSpans, roundsSpans, severitySpan, spansWidth, stateSpans, type Span } from "./paint.js";
import type { PageKey } from "./paging.js";
import { TASK_SEGMENTS, bracketed, capitalised, chipText, chipWord, clockLabel, counted, oneLine, shortestSuffixes, waitLabel, FIELD_GAP, type Chip } from "./vocabulary.js";

export function projectLabels(rows: Row[], registered: readonly string[]) {
  return shortestSuffixes([...registered, ...rows.map(row => row.project).filter(Boolean)]);
}

const MIN_ID_WIDTH = 4;
const MIN_TITLE_WIDTH = 12;

// How a view shows its rows. The list path (window, headings, margin, selection, dimming, targets) is the same for every view.
interface ListForm {
  // Lines of one row.
  height: number;
  // A blank line stands before every heading but the first in the window.
  spaced?: boolean;
  heading(section: string): Span[];
  row(index: number): RowLines;
}

interface FormInput {
  page: Page;
  labels: Map<string, string>;
  // Columns of the list, margin included.
  width: number;
}

const plainHeading = (width: number) => (section: string): Span[] => [{ text: cell(section, width - ROW_MARGIN), bold: true }];

// The heading of a group between rules, which go first when it does not fit.
function ruledHeading(text: string, width: number): Span[] {
  const room = width - ROW_MARGIN;
  const ruled = "── " + text + " ──";
  return [{ text: visibleWidth(ruled) <= room ? ruled : cell(text, room), role: "accent", bold: true }];
}

// The name of a project with the longest of its counts that fits beside it; the name is cut only when none does.
function projectHeading({ labels, width }: FormInput, counts: (project: string) => string[]) {
  return (project: string): Span[] => {
    const name = labels.get(project) ?? projectName(project);
    const room = width - ROW_MARGIN;
    const suffix = counts(project).map(count => " · " + count).find(suffix => visibleWidth(name + suffix) <= room);
    return [{ text: cell(name, room), bold: true }, ...suffix === undefined ? [] : [{ text: suffix, role: "muted" as const }]];
  };
}

const SPACE = gap(1);
const PART_SEPARATOR: Span = { text: " · ", role: "muted" };

// Shortens at its end.
const words = <Name extends string>(name: Name, span: Span, lead = SPACE): Part<Name> =>
  ({ name, lead, right: false, width: visibleWidth(span.text), draw: room => [{ ...span, text: cell(span.text, room) }] });

// Shown whole or not at all.
const whole = <Name extends string>(name: Name, spans: Span[], lead = SPACE): Part<Name> => ({ name, lead, right: false, width: spansWidth(spans), draw: () => spans });

const atRight = <Name extends string>(part: Part<Name>): Part<Name> => ({ ...part, right: true });

const padded = (spans: Span[], width: number): Span[] => [...spans, gap(width - spansWidth(spans))];

// Takes `width` cells whatever it holds, so that what follows it lines up.
const column = <Name extends string>(part: Part<Name>, width: number): Part<Name> => ({ ...part, width, draw: room => padded(part.width ? part.draw(room) : [], room) });

const listIdWidth = (rows: Row[]) => Math.max(0, ...rows.map(row => visibleWidth(oneLine(row.id))));

// Columns of the list from which a column is shown.
const STATUS_WORD_LIST_WIDTH = 50;
const SEVERITY_LIST_WIDTH = 60;
const BLOCKS_LIST_WIDTH = 90;
// The widest task status, "In progress".
const TASK_STATUS_WIDTH = 11;
const MAX_BLOCKS = 3;
const MAX_TREE_INDENT_DEPTH = 10;

function hasLaterSibling(rows: Row[], index: number, level: number) {
  for (let i = index + 1; i < rows.length; i++) if (rows[i].depth <= level) return rows[i].depth === level;
  return false;
}

// Two cells for each level; a branch deeper than the room allows carries its depth as a number.
function treeIndent(rows: Row[], index: number, room: number): Span[] {
  const { depth } = rows[index];
  if (!depth || room <= 0) return [];
  const guides = (levels: number) => Array.from({ length: levels }, (_, i) => hasLaterSibling(rows, index, i + 1) ? "│ " : "  ").join("");
  const connector = hasLaterSibling(rows, index, depth) ? "├" : "└";
  if (depth <= Math.min(MAX_TREE_INDENT_DEPTH, Math.floor(room / 2))) return [{ text: guides(depth - 1) + connector + " ", role: "dim" }];
  const tag = depth + " ";
  const outer = room - visibleWidth(connector + tag);
  if (outer < 0) return [{ text: guides(Math.floor(room / 2)), role: "dim" }];
  return [{ text: guides(Math.min(MAX_TREE_INDENT_DEPTH, Math.floor(outer / 2))) + connector, role: "dim" }, { text: tag, role: "muted" }];
}

function blocksText({ blocks }: Row) {
  if (!blocks) return "";
  if (!blocks.count) return "Blocks parent";
  const named = blocks.ids.slice(0, MAX_BLOCKS);
  if (!named.length) return "Blocks";
  const others = blocks.count - named.length;
  return "Blocks " + named.join(", ") + (others > 0 ? " +" + others : "");
}

// A blocked or paused task shows its glyph before the word; the other states read as the word alone.
function taskStatus(chip: Chip, width: number): Span[] {
  if (width < STATUS_WORD_LIST_WIDTH) return stateSpans(chip, bracketedGlyph(chip));
  const spans = stateSpans(chip, chip.motion ? chip.glyph + " " + chip.word : chip.word);
  return [...spans, gap(TASK_STATUS_WIDTH - spansWidth(spans))];
}

type TaskPart = "guides" | "disclosure" | "id" | "mark" | "title" | "severity" | "blocks" | "progress" | "status";
const TASK_ORDER: readonly Step<TaskPart>[] = [
  { part: "title", to: MIN_TITLE_WIDTH }, { part: "guides", to: 1 }, { part: "blocks", to: 0 }, { part: "severity", to: 0 }, { part: "progress", to: 0 },
  { part: "id", to: MIN_ID_WIDTH }, { part: "title", to: 1 },
];

function taskForm(input: FormInput): ListForm {
  const { page: { list: { rows, all = rows }, route }, width } = input;
  const foldable = !matchesOnly(route.filters);
  const segment = TASK_SEGMENTS.find(item => item.value === route.tasks)!.label.toLowerCase();
  let counts: Map<string, number> | undefined;
  return {
    height: 1,
    heading: projectHeading(input, project => {
      if (!counts) {
        counts = new Map();
        for (const { section, context } of all) {
          if (section !== undefined && !context) counts.set(section, (counts.get(section) ?? 0) + 1);
        }
      }
      const count = counts.get(project) ?? 0;
      const counted = count + (input.page.list.moreProject === project ? "+ tasks" : count === 1 ? " task" : " tasks");
      return [counted + " · " + segment, counted];
    }),
    row: index => {
      const row = rows[index];
      const id = oneLine(row.id);
      const drawIndent = (room: number) => treeIndent(rows, index, room);
      const fitted = fitRow([
        { name: "guides", lead: gap(0), right: false, width: spansWidth(drawIndent(width)), draw: drawIndent },
        whole("disclosure", [{ text: row.folded ? "▸" : row.hasChildren ? "▾" : "·", role: "muted" }], gap(0)),
        words("id", idSpan(id, row.type, row.chip)),
        whole("mark", row.flow === undefined ? [] : [flowSpan(row.flow)]),
        words("title", { text: oneLine(row.title), role: "text", title: true }),
        atRight(whole("severity", row.severity !== undefined && width >= SEVERITY_LIST_WIDTH ? [severitySpan(row.severity, capitalised(row.severity))] : [])),
        atRight(whole("blocks", width >= BLOCKS_LIST_WIDTH ? [{ text: oneLine(blocksText(row)), role: "muted" }] : [], gap(COLUMN_GAP))),
        atRight(whole("progress", row.children ? progressSpans(row.children.done, row.children.total) : [])),
        atRight(whole("status", taskStatus(row.chip, width))),
      ], TASK_ORDER, width - ROW_MARGIN);
      const drawn = rowLines(row, fitted, "title");
      return foldable && row.hasChildren ? { ...drawn, disclosure: fitted.widths.get("guides")! } : drawn;
    },
  };
}

// `title` names the part that holds the title of the row.
const rowLines = <Name extends string>(row: Row, { spans, widths }: FittedRow<Name>, title: Name): RowLines =>
  ({ lines: [spans], whole: widths.get(title) === visibleWidth(oneLine(row.title)) });

// The widest decision state, "Answered".
const DECISION_STATE_WIDTH = 8;

const DECISION_ORDER: readonly Step<"mark" | "id" | "title" | "state">[] = [
  { part: "title", to: MIN_TITLE_WIDTH }, { part: "state", to: 0 }, { part: "id", to: MIN_ID_WIDTH }, { part: "title", to: 1 },
];

function decisionForm(input: FormInput): ListForm {
  const { page: { list: { rows }, route }, width } = input;
  const decisions = (project: string) => input.page.list.totals!.get(project)!;
  const idWidth = listIdWidth(rows);
  const fitted = fitRows(rows.map(({ id, type, chip, title, target }) => target.kind === "more" || target.kind === "unavailable" ? [] : [
    whole("mark", stateSpans(chip, glyphOf(chip))),
    column(words("id", idSpan(oneLine(id), type, chip)), idWidth),
    words("title", { text: oneLine(title), role: chip.role, title: true }),
    atRight(column(whole("state", [{ text: chip.word, role: chip.role }]), width >= STATUS_WORD_LIST_WIDTH ? DECISION_STATE_WIDTH : 0)),
  ]), DECISION_ORDER, ["state"], width - ROW_MARGIN);
  return {
    height: 1,
    heading: project => {
      const count = decisions(project);
      const name = input.labels.get(project) ?? projectName(project);
      const counted = name + " · " + count + " " + (route.decisions === "all" ? count === 1 ? "decision" : "decisions" : route.decisions);
      return ruledHeading(visibleWidth(counted) <= width - ROW_MARGIN ? counted : name, width);
    },
    row: index => rowLines(rows[index], fitted(index), "title"),
  };
}

const MIN_LABEL_WIDTH = 3;
const MIN_HEAD_WIDTH = 2;
// The share of a row that a project label or the kind of an event may take.
const TRAILING_SHARE = 4;

// A label too long for its cell shortens its leading path so the project key stays whole.
function labelCell(label: string, room: number) {
  if (visibleWidth(label) <= room) return cell(label, room);
  const split = label.lastIndexOf("/");
  const key = label.slice(split + 1);
  const headRoom = room - visibleWidth(key) - 1;
  return split < 0 || headRoom < MIN_HEAD_WIDTH ? cell(key, room) : cell(label.slice(0, split), headRoom) + "/" + key;
}

const keyOfLabel = (label: string) => label.slice(label.lastIndexOf("/") + 1);

// The least width at which the labels ending in one key still read differently and none is cut to the bare key.
function distinctWidth(label: string, width: number, known: readonly string[]) {
  const key = keyOfLabel(label);
  const siblings = known.filter(other => keyOfLabel(other) === key);
  if (siblings.length < 2) return 0;
  for (let room = visibleWidth(key); room < width; room++) {
    const forms = siblings.map(other => labelCell(other, room));
    if (new Set(forms).size === forms.length && !forms.includes(key)) return room;
  }
  return width;
}

const labelOf = ({ project }: Row, labels: Map<string, string>) => labels.get(project) ?? projectName(project);

// The project column of a list: as wide as its longest label, up to its share of the row or what tells the projects apart.
function labelColumnWidth(rows: Row[], labels: Map<string, string>, room: number) {
  const known = [...labels.values()];
  const shown = new Set(rows.filter(row => row.project).map(row => labelOf(row, labels)));
  let widest = 0;
  let least = Math.max(MIN_LABEL_WIDTH, Math.floor(room / TRAILING_SHARE));
  for (const label of shown) {
    const width = visibleWidth(label);
    widest = Math.max(widest, width);
    if (width > least) least = Math.max(least, distinctWidth(label, width, known));
  }
  return Math.min(widest, least);
}

function glyphOf(chip: Chip) {
  if (chip.glyph === undefined) throw new Error("A status without a glyph: " + chip.word);
  return chip.glyph;
}

// What a status shrinks to: its glyph is never bare.
const bracketedGlyph = (chip: Chip) => bracketed(glyphOf(chip));

function projectPart(row: Row, labels: Map<string, string>, lead: Span): Part<"project"> {
  const label = oneLine(labelOf(row, labels));
  return { name: "project", lead, right: true, width: visibleWidth(label), draw: room => [{ text: labelCell(label, room), role: "muted" }] };
}

const WAIT_LABEL_WIDTH = visibleWidth(waitLabel(""));
// Cells of a wait: a key that says most of its name, one still told from another, and the least, without the label before it.
const WAIT_WIDTH = WAIT_LABEL_WIDTH + 12;
const SHORT_WAIT_WIDTH = WAIT_LABEL_WIDTH + 5;
const MIN_WAIT_WIDTH = 5;
// A title keeps this much until the fields beside it have given way.
const SHARED_TITLE_WIDTH = 24;

// The key a flow waits for; its label goes when it leaves the key too little.
function waitPart<Name extends string>(name: Name, { detail = "", role }: Chip, lead: Span): Part<Name> {
  const width = visibleWidth(detail);
  return { name, lead, right: false, width,
    draw: room => [{ text: cell(room >= Math.min(SHORT_WAIT_WIDTH, width) ? detail : detail.slice(waitLabel("").length), room), role }] };
}

// What a row of Needs you says about itself: the severity of blocked work, the assignee of work in progress or the age of a question.
function needsFact(row: Row, labelled: boolean): Span {
  if (row.assignee !== undefined) return { text: oneLine(row.assignee), role: "muted" };
  if (row.type === "decision") return { text: labelled || row.age === undefined ? "" : row.age, role: "muted" };
  return { text: row.severity === undefined ? row.chip.word : capitalised(row.severity), role: row.chip.role };
}

// A waiting row starts with the glyph of its state, so the state goes before its key and its project shorten.
const needsOrder = (projectWidth: number): readonly Step<"leading" | "id" | "mark" | "title" | "state" | "fact" | "budget" | "project">[] => [
  { part: "title", to: SHARED_TITLE_WIDTH }, { part: "budget", to: 0 }, { part: "state", to: 0 }, { part: "project", to: projectWidth },
  { part: "fact", to: WAIT_WIDTH }, { part: "title", to: MIN_TITLE_WIDTH }, { part: "fact", to: SHORT_WAIT_WIDTH }, { part: "project", to: 0 },
  { part: "fact", to: MIN_WAIT_WIDTH }, { part: "id", to: MIN_ID_WIDTH }, { part: "fact", to: 0 }, { part: "title", to: 1 },
];

function needsForm({ page: { list: { rows, totals }, route }, labels, width }: FormInput): ListForm {
  const room = width - ROW_MARGIN;
  const labelled = route.project === undefined;
  const idWidth = listIdWidth(rows);
  const order = needsOrder(labelled ? labelColumnWidth(rows, labels, room) : 0);
  return {
    height: 1,
    heading: section => {
      const count = totals?.get(section);
      const name = section.toUpperCase();
      const label = count === undefined ? name : name + " (" + count + ")";
      return ruledHeading(visibleWidth(label) > room ? name : label, width);
    },
    row: index => {
      const row = rows[index];
      const { chip, tone } = row;
      const waiting = row.target.kind === "flow";
      return rowLines(row, fitRow([
        whole("leading", row.leading ? stateSpans(chip, glyphOf(chip)) : []),
        column(words("id", { text: oneLine(row.id), role: tone }), idWidth),
        whole("mark", row.flow === undefined ? [] : [flowSpan(row.flow)]),
        words("title", { text: oneLine(row.title), role: tone, title: true }),
        atRight(whole("state", waiting ? stateSpans(chip, chipWord(chip)) : [])),
        atRight(waiting ? waitPart("fact", chip, { text: PART_SEPARATOR.text, role: chip.role }) : words("fact", needsFact(row, labelled))),
        atRight(whole("budget", waiting && chip.rounds !== undefined ? roundsSpans(chip.rounds) : [], PART_SEPARATOR)),
        ...labelled ? [projectPart(row, labels, PART_SEPARATOR)] : [],
      ], order, room), "title");
    },
  };
}

// The widest flow state, "◐ Waiting".
const FLOW_STATE_WIDTH = 9;

// The state goes first: the glyph before the ID also shows it.
const FLOW_ORDER: readonly Step<"mark" | "id" | "title" | "wait" | "project" | "state" | "budget">[] = [
  { part: "title", to: SHARED_TITLE_WIDTH }, { part: "wait", to: WAIT_WIDTH }, { part: "title", to: MIN_TITLE_WIDTH }, { part: "state", to: 0 },
  { part: "wait", to: SHORT_WAIT_WIDTH }, { part: "project", to: 0 }, { part: "wait", to: MIN_WAIT_WIDTH }, { part: "id", to: MIN_ID_WIDTH }, { part: "budget", to: 0 },
  { part: "wait", to: 0 }, { part: "title", to: 1 },
];

function flowForm({ page: { list: { rows }, route }, labels, width }: FormInput): ListForm {
  const room = width - ROW_MARGIN;
  const idWidth = listIdWidth(rows);
  const projectWidth = route.project === undefined ? labelColumnWidth(rows, labels, room) : 0;
  const budgetWidth = Math.max(0, ...rows.map(({ chip }) => visibleWidth(chip.rounds ?? "")));
  const fitted = fitRows(rows.map(row => row.target.kind === "more" || row.target.kind === "unavailable" ? [] : [
    whole("mark", stateSpans(row.chip, glyphOf(row.chip))),
    column(words("id", { text: oneLine(row.id), role: "muted" }), idWidth),
    words("title", { text: oneLine(row.title), role: "text", title: true }),
    waitPart("wait", row.chip, gap(COLUMN_GAP)),
    ...projectWidth ? [column(projectPart(row, labels, SPACE), projectWidth)] : [],
    atRight(column(whole("state", stateSpans(row.chip, chipWord(row.chip))), FLOW_STATE_WIDTH)),
    atRight(column(whole("budget", roundsSpans(row.chip.rounds ?? "")), budgetWidth)),
  ]), FLOW_ORDER, ["project", "state", "budget"], room);
  return { height: 1, heading: section => ruledHeading(section, width), row: index => rowLines(rows[index], fitted(index), "title") };
}

const HIT_ORDER: readonly Step<"id" | "mark" | "owner" | "title" | "project" | "status">[] = [
  { part: "title", to: MIN_TITLE_WIDTH }, { part: "project", to: 0 }, { part: "status", to: 0 }, { part: "id", to: MIN_ID_WIDTH }, { part: "owner", to: MIN_ID_WIDTH }, { part: "title", to: 1 },
];

// A task or decision that matched reads as ID, flow mark, title, project and status; a file as its owner, name and project.
function hitForm({ page: { list: { rows }, route }, labels, width }: FormInput): ListForm {
  const room = width - ROW_MARGIN;
  const isFile = ({ target }: Row) => target.kind === "hit" && isFileHit(target.hit);
  const tasks = rows.filter(row => row.target.kind !== "more" && !isFile(row));
  const idWidth = listIdWidth(tasks);
  const statusText = ({ chip }: Row) => width < STATUS_WORD_LIST_WIDTH && chip.glyph !== undefined ? bracketedGlyph(chip) : chip.word;
  const statusWidth = Math.max(0, ...tasks.map(row => visibleWidth(statusText(row))));
  const projectWidth = route.project === undefined ? labelColumnWidth(rows, labels, room) : 0;
  const fitted = fitRows(rows.map(row => {
    if (row.target.kind === "more") return [];
    const file = isFile(row);
    const id: Span = { text: oneLine(row.id), role: "muted" };
    const title: Span = { text: oneLine(row.title), role: "text", title: true };
    return [
      ...file ? [words("owner", { text: id.text || PROJECT_OWNER, role: "text" }), words("title", title, { text: PART_SEPARATOR.text, role: "text" })]
        : [column(words("id", id), idWidth), whole("mark", [row.flow === undefined ? SPACE : flowSpan(row.flow)]), words("title", title)],
      ...projectWidth ? [column(projectPart(row, labels, SPACE), projectWidth)] : [],
      atRight(column(whole("status", file ? [] : stateSpans(row.chip, statusText(row))), statusWidth)),
    ];
  }), HIT_ORDER, ["project", "status"], room);
  return { height: 1, heading: section => ruledHeading(section, width), row: index => rowLines(rows[index], fitted(index), "title") };
}

const FILE_ORDER: readonly Step<"title" | "owner" | "facts">[] = [
  { part: "title", to: MIN_TITLE_WIDTH }, { part: "facts", to: 0 }, { part: "title", to: MIN_ID_WIDTH }, { part: "owner", to: MIN_ID_WIDTH }, { part: "title", to: 1 },
];
const MIN_ADDRESS_WIDTH = 2;
// The author stays whole while the hash or address after it shortens (S16).
const FILE_SOURCE_ORDER: readonly Step<"facts" | "author" | "address">[] = [
  { part: "address", to: MIN_ADDRESS_WIDTH }, { part: "address", to: 0 }, { part: "author", to: MIN_ID_WIDTH }, { part: "author", to: 0 }, { part: "facts", to: 1 },
];

const FILE_LINES = 2;

// A file takes two lines: its name, owner and facts, then who stored it and its hash or address. The facts go down when the name has no room beside them.
function fileForm({ page: { list: { rows } }, width }: FormInput): ListForm {
  const room = width - ROW_MARGIN;
  return {
    height: FILE_LINES,
    heading: plainHeading(width),
    row: index => {
      const row = rows[index];
      const { id, title, chip, source } = row;
      if (source === undefined) throw new Error("Not a file: " + title);
      const muted = (text: string): Span => ({ text, role: "muted" });
      const facts = muted(id ? chipText(chip) : chip.detail ?? "");
      const first = fitRow([
        words("title", { text: oneLine(title), role: "text", title: true }),
        atRight(words("owner", muted(id ? oneLine(id) : PROJECT_OWNER))),
        atRight(whole("facts", [facts], muted(FIELD_GAP))),
      ], FILE_ORDER, room);
      const second = fitRow([
        words("facts", first.widths.get("facts") ? muted("") : facts),
        words("author", muted(oneLine(source.author)), PART_SEPARATOR),
        words("address", muted(oneLine(source.address)), PART_SEPARATOR),
      ], FILE_SOURCE_ORDER, room);
      return { lines: [first.spans, second.spans], whole: rowLines(row, first, "title").whole };
    },
  };
}

// The least cells of a path; with fewer it is left out.
const MIN_PATH_WIDTH = 8;
// Cells of a key and a name kept before the counts give way.
const PROJECT_NAME_WIDTH = 20;
const COUNT_WIDTH = 2;
const FLOW_COUNT_WIDTH = 8;

const PROJECT_ORDER: readonly Step<"name" | "path" | "open" | "decisions" | "flows" | "mark" | "unreadable">[] = [
  { part: "path", to: MIN_PATH_WIDTH }, { part: "path", to: 0 }, { part: "name", to: PROJECT_NAME_WIDTH },
  { part: "flows", to: 0 }, { part: "decisions", to: 0 }, { part: "name", to: MIN_TITLE_WIDTH }, { part: "open", to: 0 }, { part: "unreadable", to: 0 }, { part: "name", to: 1 },
];

// The key and the name; the key leaves the name its least cells.
function projectNameSpans(key: string | undefined, name: Span, room: number): Span[] {
  if (!key) return [{ ...name, text: cell(name.text, room) }];
  const shownKey = cell("[" + key + "]", Math.max(1, room - 1 - Math.min(MIN_ID_WIDTH, visibleWidth(name.text))));
  return [{ text: shownKey, role: "muted" }, SPACE, { ...name, text: cell(name.text, room - visibleWidth(shownKey) - 1) }];
}

// A project reads as key, name, path and counts; the last row registers one.
function projectForm({ page: { list: { rows } }, labels, width }: FormInput): ListForm {
  const nameSpans = (row: Row, room: number) => {
    if (row.target.kind !== "project") return [];
    return projectNameSpans(row.target.key, { text: oneLine(labelOf(row, labels)), role: row.target.failure ? "error" : "text", title: true }, room);
  };
  let nameWidth = 0;
  let openWidth = COUNT_WIDTH;
  let decisionWidth = COUNT_WIDTH;
  let flowWidth = FLOW_COUNT_WIDTH;
  for (const row of rows) {
    nameWidth = Math.max(nameWidth, spansWidth(nameSpans(row, Infinity)));
    if (row.target.kind !== "project" || !row.target.counts) continue;
    const { openTasks, openDecisions, flows } = row.target.counts;
    openWidth = Math.max(openWidth, String(openTasks).length);
    decisionWidth = Math.max(decisionWidth, String(openDecisions).length);
    flowWidth = Math.max(flowWidth, counted(flows, "flow").length);
  }
  const count = (name: "open" | "decisions" | "flows", text: string, size: number) => atRight(whole(name, [{ text: text.padStart(size), role: "text" }], { ...PART_SEPARATOR, role: "text" }));
  const fitted = fitRows(rows.map(row => {
    if (row.target.kind !== "project") return [words("name", { text: row.title, role: "muted", title: true })];
    const { failure, counts } = row.target;
    const path = oneLine(row.title);
    return [
      column({ name: "name", lead: SPACE, right: false, width: nameWidth, draw: room => nameSpans(row, room) }, nameWidth),
      { name: "path", lead: SPACE, right: false, width: visibleWidth(path), draw: room => [{ text: middleCell(path, room), role: "muted" }] },
      ...failure ? [atRight(whole("mark", stateSpans(row.chip, glyphOf(row.chip)))), atRight(whole("unreadable", [{ text: row.chip.word, role: row.chip.role }]))] : [],
      ...counts ? [count("open", counts.openTasks + " open", openWidth + " open".length), count("decisions", counts.openDecisions + " dec", decisionWidth + " dec".length),
        count("flows", counted(counts.flows, "flow"), flowWidth)] : [],
    ];
  }), PROJECT_ORDER, ["name", "open", "decisions", "flows"], width - ROW_MARGIN);
  return { height: 1, heading: plainHeading(width), row: index => rowLines(rows[index], fitted(index), "path") };
}

const CLOCK_WIDTH = 5;
const NO_CLOCK = "—";
const MIN_ACTION_WIDTH = 4;
const MIN_ACTOR_WIDTH = 3;
const MIN_NAME_WIDTH = 2;
// Cells below which the title of an event's record is left out.
const MIN_EVENT_TITLE_WIDTH = 7;
// Columns of a row from which one project's events show what kind they are.
const EVENT_NAME_ROOM = 60;
const WIDE_GAP_ROOM = 56;
const STATUS_ARROW = " → ";

// A past change of status is drawn still, and takes the selection's colour as the words around it do.
function statusForms({ from, to }: Extract<EventAction, { to: Chip }>): Span[][] {
  const words = (text: string): Span => ({ text, role: "muted" });
  const full = (chip: Chip): Span => ({ text: chip.glyph + " " + chip.word, role: chip.role });
  const tight = (chip: Chip): Span => ({ text: bracketedGlyph(chip), role: chip.role });
  const sentence = [...from ? [words("changed status from "), full(from), words(" to ")] : [words("changed status to ")], full(to)];
  const short = from ? [[full(from), words(STATUS_ARROW), full(to)], [tight(from), words(STATUS_ARROW), tight(to)]] : [[full(to)]];
  return [[...sentence, words(" on")], sentence, ...short, [tight(to)]];
}

// The words of an event in at most `room` cells, or their shortest form.
function actionSpans(action: EventAction, room: number): Span[] {
  if ("to" in action) {
    const forms = statusForms(action);
    return forms.find(form => spansWidth(form) <= room) ?? forms[forms.length - 1];
  }
  const verb = oneLine(action.verb);
  const text = oneLine(actionText(action));
  const nameRoom = action.name === undefined ? 0 : room - (visibleWidth(text) - visibleWidth(oneLine(action.name)));
  const shown = visibleWidth(text) <= room ? text
    : nameRoom >= MIN_NAME_WIDTH ? actionText({ ...action, verb, name: cell(action.name!, nameRoom) }) : cell(verb, room);
  return [{ text: shown, role: "muted" }];
}

function actorSpan(author: Event["author"], text: string): Span {
  if (author?.kind === "owner") return { text, role: "accent", bold: true, title: true };
  return author?.agent === undefined ? { text, role: "muted", title: true } : { text, role: "text", bold: true, title: true };
}

const EVENT_ORDER: readonly Step<"clock" | "actor" | "action" | "id" | "title" | "right">[] = [
  { part: "title", to: MIN_EVENT_TITLE_WIDTH }, { part: "title", to: 0 }, { part: "action", to: MIN_ACTION_WIDTH }, { part: "actor", to: MIN_ACTOR_WIDTH },
  { part: "id", to: MIN_ID_WIDTH }, { part: "right", to: 0 },
];

function timelineForm({ page: { list, route }, labels, width }: FormInput): ListForm {
  const room = width - ROW_MARGIN;
  const projectWidth = route.project === undefined ? labelColumnWidth(list.rows, labels, room) : undefined;
  const trailing = (row: Row, event: Event) => {
    if (projectWidth !== undefined) return labelCell(labelOf(row, labels), projectWidth);
    return room >= EVENT_NAME_ROOM ? cell(eventName(event), Math.floor(room / TRAILING_SHARE)) : "";
  };
  return {
    height: 1,
    spaced: true,
    heading: plainHeading(width),
    row: index => {
      const row = list.rows[index];
      if (row.target.kind !== "event") throw new Error("Not an event: " + row.key);
      const { event } = row.target;
      const { actor, action, target, link } = eventParts(event);
      const id = oneLine(target);
      const title = link ? "" : oneLine(event.taskTitle ?? "");
      const drawAction = (cells: number) => actionSpans(action, cells);
      const { spans } = fitRow([
        whole("clock", [{ text: (event.recordedAt ? clockLabel(event.recordedAt) : NO_CLOCK).padEnd(CLOCK_WIDTH), role: "muted" }]),
        words("actor", actorSpan(event.author, oneLine(actor)), gap(COLUMN_GAP)),
        { name: "action", lead: SPACE, right: false, width: spansWidth(drawAction(Infinity)), draw: drawAction },
        { name: "id", lead: SPACE, right: false, width: visibleWidth(id), draw: cells => [{ text: middleCell(id, cells), role: "muted" }] },
        { name: "title", lead: SPACE, right: false, width: visibleWidth(title),
          draw: cells => padded([{ text: cell(title, cells).replace(/ +…$/, "…"), role: "text", title: true }], cells) },
        atRight(whole("right", [{ text: trailing(row, event), role: "muted" }])),
      ], EVENT_ORDER, room, room >= WIDE_GAP_ROOM ? COLUMN_GAP : 1);
      return { lines: [spans], whole: false };
    },
  };
}

const FORMS: Readonly<Record<View, (input: FormInput) => ListForm>> = {
  "Tasks": taskForm, "Needs you": needsForm, "Decisions": decisionForm, "Timeline": timelineForm,
  "Flows": flowForm, "Projects": projectForm, "Files": fileForm, "Search": hitForm,
};

export function moreLine(theme: Theme, width: number, selected: boolean, loading: boolean, depth: number) {
  const title = words("title", { text: loading ? "Loading…" : "Load more", role: "accent", bold: true });
  const indent = Math.max(0, Math.min(depth * 2, width - ROW_MARGIN - title.width));
  const { spans } = fitRow([title], [{ part: "title", to: 1 }], width - ROW_MARGIN - indent);
  return paintRow(theme, [gap(indent), ...spans], width, { selected, context: false }, undefined);
}

// The line that stands for all unavailable projects, the same in every view.
function unavailableRow({ chip, title }: Row, room: number): RowLines {
  const spans = [...stateSpans(chip, glyphOf(chip)), gap(1), { text: oneLine(title), role: chip.role, title: true }];
  return { lines: [cutSpans(spans, room)], whole: spansWidth(spans) <= room };
}

// Rows that stand for a project or a set of projects, not for a record of one.
export const PROJECT_LIST_ROWS: readonly Row["target"]["kind"][] = ["project", "register", "unavailable"];

interface Placement {
  top: number;
  placed: Placed[];
}

// The line of unavailable projects stands above the sections and has no heading of its own.
function startsSection(list: List, index: number, first: boolean) {
  const item = list.rows[index];
  return item.section !== undefined && (first || item.section !== list.rows[index - 1]?.section);
}

// The rows that fit the height. `headerLines` precede the first row.
function placeRows(page: Readonly<Page>, height: number, rowHeight: number, headerLines: number, spaced: boolean): Placement {
  const { list, index, heldLine: held, top: previous } = page;
  const fit = (top: number) => {
    const placed: Placed[] = [];
    let used = top === 0 ? headerLines : 0;
    let headed = false;
    for (let i = top; i < list.rows.length; i++) {
      const heading: number = startsSection(list, i, i === top) ? (spaced && headed ? 2 : 1) : 0;
      headed ||= heading > 0;
      const heightOfRow = list.rows[i].target.kind === "more" || list.rows[i].target.kind === "unavailable" ? 1 : rowHeight;
      if (used + heading + heightOfRow > height) break;
      placed.push({ at: used + heading, height: heightOfRow, index: i });
      used += heading + heightOfRow;
    }
    return placed;
  };
  let top: number;
  let placed: Placed[];
  if (held !== undefined && list.rows[index]) {
    // The highest window that leaves the selection no lower than the line it is held on.
    top = index;
    placed = fit(top);
    while (top > 0) {
      const above = fit(top - 1);
      const selected = above.find(place => place.index === index);
      if (!selected || selected.at > held) break;
      top--;
      placed = above;
    }
  } else {
    const showNext = list.rows[index + 1]?.target.kind === "more" && fit(index).length >= 2;
    const anchor = showNext ? index + 1 : index;
    top = previous === undefined ? windowStart(index, list.rows.length, Math.max(1, Math.floor(height / rowHeight))) : Math.min(previous, index);
    placed = fit(top);
    while ((!placed.length || placed.at(-1)!.index < anchor) && top < index) placed = fit(++top);
  }
  // At the end, include earlier rows while the last row still fits with all headings.
  const last = list.rows.length - 1;
  while (top > 0 && placed.at(-1)?.index === last) {
    const above = fit(top - 1);
    if (above.at(-1)?.index !== last) break;
    top--;
    placed = above;
  }
  return { top: placed.length ? top : 0, placed };
}

export function selectionMin({ route, list, index }: Readonly<Page>) {
  const item = list.rows[index];
  if (!item) return 0;
  const height = route.view === "Files" && item.target.kind !== "more" ? FILE_LINES : 1;
  return height + Number(item.section !== undefined);
}

export function contentHint(theme: Theme, action: "refresh" | "more", label: string) {
  return theme.fg("accent", theme.bold(keyLabel(action))) + (label ? theme.fg("muted", " " + label) : "");
}

export const NOTHING_NEEDS_YOU = "Nothing needs you right now";

// Wraps at spaces; a word wider than the line breaks after a "/" where it can, else at the width.
function wrapAtSeparators(text: string, width: number): string[] {
  const lines: string[] = [];
  let line = "";
  const place = (part: string, glue: string) => {
    if (line && visibleWidth(line + glue + part) <= width) line += glue + part;
    else {
      if (line) lines.push(line);
      line = part;
    }
  };
  for (const word of text.split(" ")) {
    if (visibleWidth(word) <= width) {
      place(word, " ");
      continue;
    }
    let chunk = "";
    const chunks: string[] = [];
    for (const segment of word.match(/[^/]*\/|[^/]+/g) ?? []) {
      for (let rest = segment; rest; ) {
        const room = width - visibleWidth(chunk);
        if (visibleWidth(rest) <= room) {
          chunk += rest;
          rest = "";
        } else if (chunk) {
          chunks.push(chunk);
          chunk = "";
        } else {
          chunks.push(rest.slice(0, width));
          rest = rest.slice(width);
        }
      }
    }
    if (chunk) chunks.push(chunk);
    chunks.forEach((part, i) => place(part, i ? "" : " "));
  }
  if (line) lines.push(line);
  return lines;
}

// Multiple failures have their own summary row. A single failure yields space to the selected record.
function fitUnreadable(item: Unreadable | undefined, height: number, width: number, theme: Theme):
  { lines: string[]; retry?: { x: number; y: number; width: number } } {
  if (!item || height <= 0) return { lines: [] };
  const cause = oneLine(item.message);
  const compact = theme.fg("error", cell(item.headline + ": " + cause, width));
  const hint = contentHint(theme, "refresh", "retry");
  if (height === 1) {
    const prefix = compact + theme.fg("borderMuted", " · ");
    return visibleWidth(prefix + hint) <= width
      ? { lines: [prefix + hint], retry: { x: visibleWidth(prefix), y: 0, width: visibleWidth(hint) } } : { lines: [compact] };
  }
  const headline = wrapTextWithAnsi(item.headline, width).map(line => theme.fg("error", theme.bold(line)));
  const body = height - headline.length - 1;
  let message = wrapAtSeparators(item.fix ? cause + " · " + oneLine(item.fix) : cause, width);
  if (message.length > body && item.fix) message = wrapAtSeparators(cause, width);
  const lines = message.length <= body ? [...headline, ...message.map(line => theme.fg("muted", line))] : [compact];
  lines.push(hint);
  return { lines, retry: { x: 0, y: lines.length - 1, width: visibleWidth(hint) } };
}

// The one list path: every view's rows are placed, headed, painted and measured here; the view's form gives their columns.
export function listRows(page: Readonly<Page>, theme: Theme, labels: Map<string, string>, width: number, size: number | ((titleShown: boolean) => number), unreadableRoom: number, frame: number | undefined, loading?: PageKey) {
  const { index, list } = page;
  const room = width - ROW_MARGIN;
  const form = FORMS[page.route.view]({ page, labels, width });
  const draw = (i: number) => list.rows[i].target.kind === "unavailable" ? unavailableRow(list.rows[i], room) : form.row(i);
  const current = list.rows[index];
  const measured = typeof size === "function" && current && current.target.kind !== "more" ? draw(index) : undefined;
  const height = typeof size === "function" ? size(!!measured?.whole) : size;
  const minimum = selectionMin(page);
  const calm = list.calm && height > minimum;
  const unreadable = fitUnreadable(list.unreadable?.[0], minimum ? height - minimum : unreadableRoom, room, theme);
  const { top, placed } = placeRows(page, height, form.height, unreadable.lines.length || Number(!!calm), form.spaced === true);
  const placement = placed.length ? { top, line: placed.find(place => place.index === index)?.at } : undefined;
  const showHeader = top === 0 && height > 0;
  const lines = showHeader ? unreadable.lines : [];
  if (calm && showHeader) lines.push(theme.fg("muted", cell(NOTHING_NEEDS_YOU, room)));
  let titleShown = false;
  placed.forEach((place, i) => {
    const item = list.rows[place.index];
    const selected = place.index === index;
    if (startsSection(list, place.index, i === 0)) {
      while (lines.length < place.at - 1) lines.push("");
      lines.push(paintRow(theme, form.heading(item.section ?? ""), width, { selected: false, context: false }, frame));
    }
    if (item.target.kind === "more") {
      lines.push(moreLine(theme, width, selected, loading === item.page, item.depth));
      return;
    }
    const { lines: content, whole, disclosure } = selected && measured ? measured : draw(place.index);
    if (selected) titleShown = whole;
    if (disclosure !== undefined) place.disclosure = ROW_MARGIN + disclosure;
    lines.push(...content.map(spans => paintRow(theme, spans, width, { selected, context: item.context }, frame)));
  });
  return { lines, titleShown, placed, placement, retry: showHeader ? unreadable.retry : undefined };
}
