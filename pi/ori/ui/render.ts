import type { Theme, ThemeColor } from "@earendil-works/pi-coding-agent";
import { Markdown, sliceByColumn, truncateToWidth, visibleWidth, wrapTextWithAnsi, type Input } from "@earendil-works/pi-tui";
import { projectName, scopeProject, shortViewLabel, UNAVAILABLE_PROJECTS_LABEL, UNREADABLE_TAB, viewLabel, viewTabs, type Detail, type List, type Route, type Row } from "./browse.js";
import type { Submission } from "./edit.js";
import { FILTER_SHEETS } from "./filters.js";
import type { FilterForm, Form } from "./form.js";
import { DECISION_SEGMENTS, FLOW_SEGMENTS, RETRY_KEY, oneLine, plain, TASK_SEGMENTS, chipText, chipWord, type Chip, displayStatus, fileSourceLine, flowMark, FLOW_MOTIONS, flowRole, SPIN_FRAMES, bracketed, shortestSuffixes, statusChip, timeZoneName } from "./vocabulary.js";

export interface Page {
  route: Route;
  list: List;
  index: number;
  expanded: boolean;
  scroll: number;
  listScroll?: number;
  readerLink?: number;
  selectedKey?: string;
  pinned?: Row;
  newActivity?: boolean;
}

export interface ActionHint {
  key: string;
  label: string;
  group: string;
}

export type Presentation = "inline" | "maximized";
export type Target =
  | { kind: "tab" | "row" | "menu" | "choice" | "link" | "field" | "hint" | "scope" | "segment"; index: number }
  | { kind: "maximize" | "list" | "reader" | "projects" };

export interface Hit {
  x: number;
  y: number;
  width: number;
  height: number;
  target: Target;
}

export interface Screen {
  detailsVisible?: boolean;
  pinnedProject?: string;
  projects: readonly (string | undefined)[];
  registered: readonly string[];
  attention: Readonly<Record<string, string>>;
  unreadable: ReadonlySet<string>;
  presentation: Presentation;
  page: Page;
  busy: boolean;
  online: boolean;
  detail?: Detail;
  form?: Form;
  filters?: FilterForm;
  choice?: number;
  search?: Input;
  review?: Submission;
  // Animation frame; undefined shows every state in its still form.
  frame: number | undefined;
  message: string;
  footer: string[];
  menu?: { items: ActionHint[]; index: number; title?: string };
}

// Clip before applying theme colours. A reset inside the text breaks the row highlight.
function cell(text: string, width: number) {
  const value = oneLine(text);
  return visibleWidth(value) <= width ? value : sliceByColumn(value, 0, width - 1, true) + "…";
}

function projectLabels(rows: Row[], registered: readonly string[]) {
  return shortestSuffixes([...registered, ...rows.map(row => row.project).filter(Boolean)]);
}

export function windowStart(index: number, count: number, size: number) {
  return Math.max(0, Math.min(index - Math.floor(size / 2), count - size));
}

const MIN_ID_WIDTH = 4;
const MIN_TITLE_WIDTH = 12;

// Brightness of a glowing colour at each frame, as a share of the role's own colour.
const GLOW_STEPS = [0.5, 0.65, 0.8, 1, 0.8, 0.65];
const TRUECOLOR_FOREGROUND = /\x1b\[38;2;(\d+);(\d+);(\d+)m/;
const FAINT_ON = "\x1b[2m";
const FAINT_OFF = "\x1b[22m";
const FOREGROUND_DEFAULT = "\x1b[39m";
const BOLD_ON = "\x1b[1m";

const rgbForeground = (r: number, g: number, b: number) => "\x1b[38;2;" + r + ";" + g + ";" + b + "m";

// What the text around a span has: the foreground it returns to and whether it is bold.
interface Surround {
  foreground: string;
  bold: boolean;
}

// A role with an RGB colour steps through GLOW_STEPS; any other role alternates faint and bold.
// The span leaves the foreground and the weight as it found them.
function glow(theme: Theme, role: ThemeColor, text: string, frame: number, surround: Surround | undefined) {
  const foreground = surround?.foreground ?? FOREGROUND_DEFAULT;
  // A truecolor terminal can still give a role an ANSI palette index or the default foreground (the host's system theme).
  const rgb = theme.getColorMode() === "truecolor" ? TRUECOLOR_FOREGROUND.exec(theme.getFgAnsi(role)) : null;
  if (rgb) {
    const [r, g, b] = rgb.slice(1).map(value => Math.round(Number(value) * GLOW_STEPS[frame % GLOW_STEPS.length]));
    return rgbForeground(r, g, b) + text + foreground;
  }
  const coloured = theme.fg(role, text) + foreground;
  return (frame % 2 ? theme.bold(coloured) : FAINT_ON + coloured + FAINT_OFF) + (surround?.bold ? BOLD_ON : "");
}

// Inside a selected row (`surround` given) only a glowing span is coloured, so the selection keeps its own foreground.
function tint(theme: Theme, role: ThemeColor, motion: Chip["motion"], text: string, frame: number | undefined, surround: Surround | undefined) {
  if (motion === "glow" && frame !== undefined) return glow(theme, role, text, frame, surround);
  return surround === undefined ? theme.fg(role, text) : text;
}

// The mark before a title keeps its role colour on a selected row too, and returns to the selection's foreground after it.
function markColour(theme: Theme, role: ThemeColor, motion: Chip["motion"], mark: string, frame: number | undefined, surround: Surround | undefined) {
  if (surround === undefined || (motion === "glow" && frame !== undefined)) return tint(theme, role, motion, mark, frame, surround);
  const opening = theme.getFgAnsi(role);
  // A faint role (SGR 2) is ended with SGR 22, which also ends bold.
  const faint = opening.includes(FAINT_ON);
  return opening + mark + (faint ? FAINT_OFF : "") + surround.foreground + (faint && surround.bold ? BOLD_ON : "");
}

function chipColour(theme: Theme, chip: Chip, text: string, frame: number | undefined, surround: Surround | undefined) {
  return tint(theme, chip.role, chip.motion, text, frame, surround);
}

function spun(glyph: string, motion: Chip["motion"], frame: number | undefined) {
  return motion === "spin" && frame !== undefined ? SPIN_FRAMES[frame % SPIN_FRAMES.length] : glyph;
}

// The chip as shown at a frame: a spinning glyph takes the frame's glyph.
function framed(chip: Chip, frame: number | undefined): Chip {
  if (frame === undefined || chip.motion !== "spin") return chip;
  return { ...chip, glyph: chip.glyph === undefined ? undefined : spun(chip.glyph, chip.motion, frame), short: chip.short && framed(chip.short, frame) };
}

interface Placed {
  at: number;
  height: number;
  index: number;
}

const RETRY_HINT = RETRY_KEY + " retry";
const RECOMMENDED = "Recommended";
const CHOSEN = "Chosen";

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

const MAX_LABEL_WIDTH = 14;
const MIN_HEAD_WIDTH = 2;
const NOTHING_NEEDS_YOU = "Nothing needs you right now";
const NO_MATCH = "No match · f widens it: closed state, type, status, field or tag filters, or the search mode";

// A label too long for its cell shortens its leading path so the project key stays whole.
function labelCell(label: string, room: number) {
  if (visibleWidth(label) <= room) return cell(label, room);
  const split = label.lastIndexOf("/");
  const key = label.slice(split + 1);
  const headRoom = room - visibleWidth(key) - 1;
  return split < 0 || headRoom < MIN_HEAD_WIDTH ? cell(key, room) : cell(label.slice(0, split), headRoom) + "/" + key;
}

const matchCount = (count: number) => count + (count === 1 ? " match" : " matches");

// A row line starts with the selection marker or an equally wide indent, and its columns are separated by gaps.
const ROW_MARGIN = 2;
const COLUMN_GAP = 2;
const ROW_FRAME = ROW_MARGIN + COLUMN_GAP;
const ID_WIDTH_SHARE = 2;
const STACKED_ROW_LINES = 2;
const STACKED_ROW_LINES_WITH_SUBTITLE = 3;
function treeMaxLevels(inner: number, stacked: boolean, idWidth: number, labelPart: number) {
  const budget = stacked
    ? Math.min(Math.floor(inner / 2), inner - 2 - MIN_TITLE_WIDTH)
    : Math.min(Math.floor(inner / 2), inner - idWidth - 1 - 2 - MIN_TITLE_WIDTH - 2 - 3 - labelPart);
  return Math.max(0, Math.floor(budget / 2));
}

function treeGuides(depth: number, maxLevels: number) {
  if (depth <= 0 || maxLevels <= 0) return "";
  return depth <= maxLevels ? "│ ".repeat(depth) : "│ ".repeat(maxLevels - 1) + "… ";
}
// Scope bar: tabs are separated by a gap, the active one is bracketed, and the tabs left out are counted after a mark.
const TAB_GAP = "  ";

interface Placement {
  top: number;
  placed: Placed[];
}

// Rows that stand for a project or a set of projects, not for a record of one.
const PROJECT_LIST_ROWS: readonly Row["target"]["kind"][] = ["project", "register", "unavailable"];

// The line of unavailable projects stands above the sections and has no heading of its own.
function startsSection(list: List, sectioned: boolean, index: number, first: boolean) {
  const item = list.rows[index];
  return sectioned && item.target.kind !== "unavailable" && (first || item.section !== list.rows[index - 1]?.section);
}

// The rows that fit the height, starting from the window that holds the selection. `headerLines` precede the first row.
function placeRows(list: List, index: number, height: number, rowHeight: number, headerLines: number): Placement {
  const sectioned = list.rows.some(row => row.section);
  const fit = (top: number) => {
    const placed: Placed[] = [];
    let used = top === 0 ? headerLines : 0;
    for (let i = top; i < list.rows.length; i++) {
      const heading = startsSection(list, sectioned, i, i === top) ? 1 : 0;
      const heightOfRow = list.rows[i].target.kind === "unavailable" ? 1 : rowHeight;
      if (used + heading + heightOfRow > height) break;
      placed.push({ at: used + heading, height: heightOfRow, index: i });
      used += heading + heightOfRow;
    }
    return placed;
  };
  let top = windowStart(index, list.rows.length, Math.max(1, Math.floor(height / rowHeight)));
  let placed = fit(top);
  while (placed.length && placed[placed.length - 1].index < index && top < index) placed = fit(++top);
  return { top: placed.length ? top : 0, placed };
}

interface Columns {
  idWidth: number;
  stateWidth: number;
  labelOf(row: Row): string;
  labelRoom(label: string): number;
  roomFor(row: Row): number;
}

// Widths of the ID, project label and state columns of the rows in view.
function rowColumns(rows: Row[], labels: Map<string, string>, width: number, labelled: boolean): Columns {
  const idWidth = Math.min(Math.floor(width / ID_WIDTH_SHARE), Math.max(0, ...rows.map(row => visibleWidth(row.id))));
  const labelOf = (row: Row) => labels.get(row.project) ?? projectName(row.project);
  const known = [...labels.values()];
  const keyOf = (label: string) => label.slice(label.lastIndexOf("/") + 1);
  // A label whose key another project's label also ends in stays whole: the key alone would not name one project.
  const shared = (label: string) => known.some(other => other !== label && keyOf(other) === keyOf(label));
  const labelRoom = (label: string) => shared(label) ? visibleWidth(label) : Math.min(MAX_LABEL_WIDTH, visibleWidth(label));
  const labelWidth = labelled ? Math.max(0, ...rows.map(row => labelRoom(labelOf(row)))) : 0;
  // The least width at which the labels ending in one key still read differently and none is cut to the bare key.
  const distinctWidth = (label: string) => {
    const siblings = known.filter(other => keyOf(other) === keyOf(label));
    for (let room = visibleWidth(keyOf(label)); room < visibleWidth(label); room++) {
      const forms = siblings.map(other => labelCell(other, room));
      if (new Set(forms).size === forms.length && !forms.includes(keyOf(label))) return room;
    }
    return visibleWidth(label);
  };
  const keyWidth = Math.max(0, ...rows.map(row => shared(labelOf(row)) ? distinctWidth(labelOf(row)) : visibleWidth(keyOf(labelOf(row)))));
  const shortestState = Math.max(0, ...rows.map(row => visibleWidth(chipText(row.chip.short ?? row.chip))));
  // The label gives way to the state, down to the project key.
  const rawReserve = Math.max(Math.min(labelWidth, keyWidth), Math.min(labelWidth, width - idWidth - ROW_FRAME - COLUMN_GAP - shortestState));
  const maxProtected = Math.max(0, ...rows.map(row => protectedStateWidth(row.chip)));
  const labelBudget = Math.max(0, width - idWidth - ROW_FRAME - COLUMN_GAP - maxProtected);
  const labelReserve = Math.min(rawReserve, labelBudget >= 3 ? labelBudget : 0);
  const stateRoom = width - idWidth - ROW_FRAME - (labelReserve ? labelReserve + COLUMN_GAP : 0);
  // A row without an ID gives its empty ID column to the state, and without a label needs no gap before it.
  const roomFor = (row: Row) => stateRoom + (row.id ? 0 : (idWidth ? idWidth + COLUMN_GAP : 0) + (labelReserve ? 0 : COLUMN_GAP));
  const stateWidth = Math.max(0, ...rows.map(row => Math.min(roomFor(row), visibleWidth(chipText(row.chip)))));
  return { idWidth, stateWidth, labelOf, labelRoom, roomFor };
}

// What a status or flow state shrinks to: a status glyph is never bare, a flow glyph is.
function bracketedGlyph(chip: Chip) {
  if (chip.glyph === undefined) throw new Error("A status without a glyph: " + chip.word);
  return bracketed(chip.glyph);
}

function tightForm(chip: Chip) {
  return chip.wordOnly ? bracketedGlyph(chip) : chip.glyph;
}

function protectedStateWidth(chip: Chip) {
  const tight = tightForm(chip);
  return tight === undefined ? Math.min(4, visibleWidth(chipText(chip))) : visibleWidth(tight);
}

function stackedState(chip: Chip, room: number, protectedWidth: number) {
  const full = chipText(chip);
  if (visibleWidth(full) <= room) return full;
  if (chip.short) {
    const short = chipText(chip.short);
    if (visibleWidth(short) <= room) return short;
    if (room >= Math.max(protectedWidth, 4)) return cell(short, room);
    return tightForm(chip) ?? cell(short, room);
  }
  return tightForm(chip) ?? cell(full, room);
}

// The state beside a title shortens to its word, then to its glyph, and the title gives way before the state is dropped.
function inlineState(chip: Chip, full: string, titleRoom: number, stacked: boolean) {
  const fits = (candidate: string | undefined) => !stacked && !!candidate && visibleWidth(full) + COLUMN_GAP + visibleWidth(candidate) <= titleRoom;
  const tight = tightForm(chip);
  const whole = [chipText(chip), chip.short && chipText(chip.short), chipWord(chip), tight].find(fits);
  const squeezed = !stacked && !!tight && visibleWidth(tight) + COLUMN_GAP + Math.min(visibleWidth(full), MIN_TITLE_WIDTH) <= titleRoom ? tight : undefined;
  return { text: whole ?? squeezed ?? "", whole: whole !== undefined };
}

// Entries are a headline, message lines and the retry hint. Short of room, only the headlines stay, one per project,
// and when even those do not fit the last line counts the projects left out.
function fitUnreadable(entries: string[][], height: number, retry: string): string[] {
  const whole = entries.flat();
  if (whole.length <= height) return whole;
  const headlines = entries.map(entry => entry[0]);
  if (headlines.length < height) return [...headlines, retry];
  if (headlines.length === height) return headlines;
  const room = Math.max(height - 1, 0);
  return [...headlines.slice(0, room), "+" + (headlines.length - room) + " more"].slice(0, Math.max(height, 0));
}

function listRows(page: Page, theme: Theme, labels: Map<string, string>, width: number, height: number, split: boolean, unreadableRoom: number, frame: number | undefined) {
  const { index, list } = page;
  const stacked = split && page.route.view !== "Projects";
  const rowHeight = stacked ? (list.rows.some(row => row.subtitle) ? STACKED_ROW_LINES_WITH_SUBTITLE : STACKED_ROW_LINES) : 1;
  const sectioned = list.rows.some(row => row.section);
  const scoped = scopeProject(page.route) !== undefined;
  const unreadableEntries = (list.unreadable ?? []).map(item => [
    ...wrapTextWithAnsi(item.headline, width - ROW_MARGIN).map(line => theme.fg("warning", line)),
    ...wrapAtSeparators(oneLine(item.message), width - ROW_MARGIN).map(line => theme.fg("muted", line)),
    theme.fg("muted", RETRY_HINT),
  ]);
  const unreadable = fitUnreadable(unreadableEntries, Math.max(height, unreadableRoom), theme.fg("muted", RETRY_HINT));
  const { top, placed } = placeRows(list, index, height, rowHeight, unreadable.length || (list.calm ? 1 : 0));
  const rows = placed.map(item => list.rows[item.index]);
  const { idWidth, stateWidth, labelOf, labelRoom, roomFor } = rowColumns(rows, labels, width, stacked && !scoped);
  const lines: string[] = [];
  if (top === 0 && height > 0) lines.push(...unreadable);
  if (list.calm && top === 0 && height > 0) lines.push(theme.fg("muted", cell(NOTHING_NEEDS_YOU, width - ROW_MARGIN)));
  let titleShown = false;
  const tree = page.route.view === "Tasks";
  const avail = width - ROW_MARGIN;
  rows.forEach((item, i) => {
    const selected = placed[i].index === index;
    const dimmed = item.context && !selected;
    const rowFrame = dimmed ? undefined : frame;
    const chip = framed(item.chip, rowFrame);
    // A selected row keeps the selection's foreground; only a glowing span sets its own and then restores it.
    const selectionForeground = selected ? theme.getFgAnsi("text") : undefined;
    const surround = (bold: boolean): Surround | undefined => selectionForeground === undefined ? undefined : { foreground: selectionForeground, bold };
    if (startsSection(list, sectioned, placed[i].index, i === 0)) lines.push(theme.bold(cell(item.section ?? "", avail)));
    const paint = (text: string) => selected
      ? theme.bg("selectedBg", theme.fg("text", truncateToWidth("▌ " + text, width, "", true)))
      : dimmed ? theme.fg("dim", " ".repeat(ROW_MARGIN) + text) : " ".repeat(ROW_MARGIN) + text;
    const minState = protectedStateWidth(chip);
    const label = labelOf(item);
    const labelBudget = tree ? Math.min(labelRoom(label), avail - MIN_ID_WIDTH - COLUMN_GAP - MIN_TITLE_WIDTH - COLUMN_GAP - minState) : labelRoom(label);
    const labelText = !stacked && !scoped && !PROJECT_LIST_ROWS.includes(item.target.kind) && labelBudget >= 3 ? labelCell(label, labelBudget) : "";
    const labelPart = labelText ? labelText + " ".repeat(COLUMN_GAP) : "";
    const inlineIdWidth = item.id ? Math.min(idWidth, Math.max(MIN_ID_WIDTH, avail - visibleWidth(labelPart) - COLUMN_GAP - MIN_TITLE_WIDTH)) : 0;
    const guides = tree ? treeGuides(item.depth, treeMaxLevels(avail, stacked, inlineIdWidth, visibleWidth(labelPart))) : "";
    const guidesWidth = visibleWidth(guides);
    const unavailable = item.target.kind === "unavailable";
    if (stacked && !unavailable) {
      const maxIdForRow = Math.max(MIN_ID_WIDTH, avail - guidesWidth - (item.id ? COLUMN_GAP : 0) - minState);
      const rowIdWidth = item.id ? Math.min(idWidth, maxIdForRow) : 0;
      const id = cell(item.id, rowIdWidth);
      const prefix = item.id ? id + " ".repeat((guidesWidth ? 0 : rowIdWidth - visibleWidth(id)) + COLUMN_GAP) : "";
      const rowMaxState = Math.max(minState, avail - guidesWidth - visibleWidth(prefix));
      const rowState = Math.min(rowMaxState, Math.max(minState, Math.min(stateWidth, roomFor(item))));
      const state = stackedState(chip, rowState, minState);
      const labelSpace = avail - guidesWidth - visibleWidth(prefix + state) - COLUMN_GAP;
      const project = labelSpace >= 3 && !scoped ? labelCell(label, labelSpace) : "";
      const leading = guides + prefix + project;
      const gap = " ".repeat(Math.max(0, avail - visibleWidth(leading + state)));
      lines.push(paint(dimmed ? leading + gap + state : (selected ? leading : theme.fg("muted", leading)) + gap
        + chipColour(theme, chip, state, rowFrame, surround(false))));
    }
    const id = cell(item.id, inlineIdWidth);
    const lead = stacked ? "" : tree ? labelPart + guides + (id ? id + " " : "")
      : (id ? id + " ".repeat(inlineIdWidth - visibleWidth(id) + COLUMN_GAP) : "") + labelPart;
    const progress = (item.progress ? "  " + item.progress : "") + (item.assignee ? "  · " + oneLine(item.assignee) : "");
    const titleRoom = avail - visibleWidth(lead);
    const title = oneLine(item.target.kind === "project" ? label : item.title);
    const flow = item.flow;
    // The line of unavailable projects leads with its chip's glyph; a task row leads with its flow's mark.
    const marked = unavailable ? { mark: chip.glyph ?? "", role: chip.role, motion: undefined }
      : flow === undefined ? undefined : { mark: spun(flowMark(flow), FLOW_MOTIONS[flow], rowFrame), role: flowRole(flow), motion: FLOW_MOTIONS[flow] };
    const mark = marked?.mark ?? "";
    const indent = stacked ? guides : "";
    const lead2 = indent + (mark ? mark + " " : "");
    const full = lead2 + title + progress;
    const titleLeadWidth = visibleWidth(lead2);
    const fitted = (room: number) => {
      if (visibleWidth(full) <= room) return full;
      const roomWithProgress = room - visibleWidth(progress);
      if (progress && roomWithProgress >= titleLeadWidth + MIN_TITLE_WIDTH) return cell(lead2 + title, roomWithProgress) + progress;
      return cell(lead2 + title, room);
    };
    const { text: stateText, whole } = inlineState(chip, full, titleRoom, stacked);
    const plainText = fitted(whole || !stateText ? titleRoom : titleRoom - visibleWidth(stateText) - COLUMN_GAP);
    if (selected) titleShown = plainText === full;
    const padding = stateText ? " ".repeat(Math.max(0, titleRoom - visibleWidth(plainText + stateText))) : "";
    if (dimmed) lines.push(paint(lead + plainText + padding + stateText));
    else {
      const text = marked && plainText.startsWith(lead2)
        ? indent + markColour(theme, marked.role, marked.motion, mark, rowFrame, surround(true)) + plainText.slice(indent.length + mark.length)
        : plainText;
      const state = stateText ? padding + chipColour(theme, chip, stateText, rowFrame, surround(false)) : "";
      lines.push(paint(selected ? lead + theme.bold(text) + state : theme.fg("muted", lead) + text + state));
    }
    if (item.subtitle && stacked && !unavailable) {
      const [author, ...source] = oneLine(item.subtitle).split("  ");
      const text = fileSourceLine(author, source.join("  "), avail);
      lines.push(paint(dimmed ? text : theme.fg("muted", text)));
    }
  });
  return { lines, titleShown, top, size: rows.length, placed, rowHeight };
}

function prose(text: string, width: number, theme: Theme) {
  return new Markdown(text, 0, 0, {
    heading: s => theme.fg("mdHeading", s), link: s => theme.fg("mdLink", s),
    linkUrl: s => theme.fg("mdLinkUrl", s), code: s => theme.fg("mdCode", s),
    codeBlock: s => theme.fg("mdCodeBlock", s), codeBlockBorder: s => theme.fg("mdCodeBlockBorder", s),
    quote: s => theme.fg("mdQuote", s), quoteBorder: s => theme.fg("mdQuoteBorder", s),
    hr: s => theme.fg("mdHr", s), listBullet: s => theme.fg("mdListBullet", s),
    bold: s => theme.bold(s), italic: s => theme.italic(s), underline: s => theme.underline(s),
    strikethrough: s => theme.strikethrough(s),
  }).render(width).map(line => line.replace(/\x1b\]8;[^\x1b]*\x1b\\/g, ""));
}

const READING_WIDTH = 84;
const PATH_INDENT = "  ";

function content(screen: Screen, width: number, height: number, theme: Theme, label: string | undefined, titleShown: boolean, dryRun = false) {
  const { page, detail, review, choice } = screen;
  const current = page.list.rows[page.index];
  const pinned: string[] = [];
  const targets: { target: Target; start: number; end: number }[] = [];
  const lines: string[] = [];
  if (height <= 0) return { lines, targets, offset: 0, pinned: 0, total: 0 };
  let scroll = page.scroll;
  const wrap = (text: string) => wrapTextWithAnsi(plain(text), width);
  const wrapOne = (text: string) => wrap(oneLine(text));
  const wrapStyledPath = (value: string) => {
    if (visibleWidth(value) <= width) return [value];
    return wrapTextWithAnsi(value, width - PATH_INDENT.length).map((line, i) => (i ? PATH_INDENT : "") + line);
  };
  const wrapPath = (text: string) => wrapStyledPath(plain(text));
  const heading = (text: string) => theme.bold(theme.fg("accent", text));
  if (review) {
    const shown = review.review.join("\n");
    lines.push(heading("Review"));
    if (!shown.includes(review.project)) lines.push(...wrapPath(review.project));
    if (review.id && review.id !== review.project && !shown.includes(review.id)) lines.push(...wrapOne(review.id));
    for (const value of review.review) lines.push(...(value.includes(review.project) ? wrapPath(value) : wrap(value)));
  } else if (current) {
    const task = detail?.record?.task;
    const state = chipText(task ? statusChip(displayStatus({ type: task.type_, status: task.status, resolution: task.resolution, disposition: task.disposition })) : current.chip);
    const identity = [current.id, state, label ?? projectName(current.project)].filter(Boolean).join("  ·  ");
    if (!PROJECT_LIST_ROWS.includes(current.target.kind)) {
      const metadata = wrapOne(identity);
      if (height >= 2) pinned.push(theme.fg("accent", metadata[0]));
      lines.push(...metadata.slice(pinned.length).map(s => theme.fg("muted", s)));
    }
    const title = task?.title ?? current.title;
    if (!titleShown || title !== current.title || current.target.kind === "project" || current.target.kind === "file") lines.push(...(current.target.kind === "project" ? wrapPath(title) : wrapOne(title)).map(s => theme.bold(s)));
    if (!PROJECT_LIST_ROWS.includes(current.target.kind) && (choice !== undefined || page.expanded || label?.includes("/"))) {
      const path = wrapPath(current.project).map(s => theme.fg("muted", s));
      if (choice !== undefined && path.length + pinned.length + 1 < height) pinned.push(...path);
      else lines.push(...path);
    }
    const sections = detail?.sections ?? [];
    const labelWidth = Math.max(0, ...sections.filter(s => !s.markdown && !s.heading).map(s => visibleWidth(s.label)));
    let linkIndex = 0;
    for (const section of sections) {
      if (section.heading) {
        lines.push(heading(section.label + " " + section.body));
        continue;
      }
      const shownChip = section.chip && framed(section.chip, screen.frame);
      const text = shownChip ? chipColour(theme, shownChip, chipText(shownChip), screen.frame, undefined) : section.markdown ? plain(section.body) : oneLine(section.body);
      if (section.markdown) {
        lines.push("");
        if (section.label) lines.push(heading(section.label));
        lines.push(...prose(text, width, theme));
      } else {
        const prefix = section.label ? theme.fg("muted", section.label.padEnd(labelWidth) + "  ") : "";
        if (section.location) lines.push(...wrapStyledPath(prefix + text));
        else {
          const start = lines.length;
          const selected = section.open && page.expanded && choice === undefined && page.readerLink === linkIndex;
          const margin = selected ? "▌ " : "";
          const stacked = section.open && visibleWidth(margin + prefix + section.open.id) > width;
          const hanging = " ".repeat(margin.length + (stacked ? 0 : visibleWidth(prefix)));
          const parts = wrapTextWithAnsi(text, Math.max(1, width - hanging.length));
          if (stacked) parts.unshift("");
          for (const part of parts) {
            const line = (lines.length === start ? margin + prefix : hanging) + part;
            lines.push(selected ? theme.bg("selectedBg", truncateToWidth(line, width, "", true)) : line);
          }
          if (section.open) {
            targets.push({ target: { kind: "link", index: linkIndex++ }, start, end: lines.length });
            if (selected && scroll < 0) scroll = Math.max(0, start - Math.floor((height - pinned.length) / 2));
          }
        }
      }
    }
    const record = detail?.record?.task;
    const open = record !== undefined && displayStatus({ type: "decision", status: record.status, resolution: record.resolution }) === "open";
    for (const [i, option] of (detail?.record?.options ?? []).entries()) {
      const selected = i === choice;
      const prefix = (selected ? "▸ " : "  ") + (i + 1) + "  ";
      const start = lines.length;
      const mark = i === 0 && open ? RECOMMENDED : record?.chosenOption === BigInt(i + 1) ? CHOSEN : "";
      const text = mark ? oneLine(option) + "   " + mark : oneLine(option);
      for (const part of wrapTextWithAnsi(text, width - prefix.length)) {
        const line = (lines.length === start ? prefix : " ".repeat(prefix.length)) + part;
        lines.push(selected ? heading(line) : line);
      }
      targets.push({ target: { kind: "choice", index: i }, start, end: lines.length });
      if (selected && scroll < 0) scroll = Math.max(0, start - Math.floor((height - pinned.length) / 2));
    }
    if (screen.form?.stale) lines.push(...wrap("Changed elsewhere · compare with the current record before editing"));
  }
  if (!current && !lines.length && !page.list.unreadable?.length && !page.list.failed) lines.push(theme.fg("muted", screen.busy ? "Loading…" : page.route.view === "Search" && !page.route.query
    ? "Press / to search" : page.route.view === "Search" ? NO_MATCH : page.route.view === "Needs you" ? NOTHING_NEEDS_YOU : "No items in this view"));
  const room = height - pinned.length;
  scroll = Math.max(0, Math.min(scroll, lines.length - room));
  if (!dryRun) page.scroll = scroll;
  const visible = lines.slice(scroll, scroll + room);
  if (scroll + room < lines.length) {
    visible[room - 1] = truncateToWidth(visible[room - 1], width - 2, "…") + theme.fg("dim", " ↓");
  }
  return { lines: [...pinned, ...visible], targets, offset: pinned.length - scroll, pinned: pinned.length, total: pinned.length + lines.length };
}

const keyLabels = new Map([
  ["Enter", "↵"], ["Backspace", "⌫"], ["Left", "←"], ["Right", "→"],
  ["Tab", "⇥"], ["Shift+Tab", "⇤"], ["Shift+P", "⇧P"],
]);

function actionMenu(menu: NonNullable<Screen["menu"]>, theme: Theme, width: number, height: number) {
  const { items, index } = menu;
  const title = menu.title ?? "Actions  ·  " + (index + 1) + "/" + items.length;
  const header = height > 1 ? [theme.bold(title)] : [];
  const start = windowStart(index, items.length, height - header.length);
  const keys = items.map(item => keyLabels.get(item.key) ?? item.key);
  const size = Math.max(0, ...keys.map(key => visibleWidth(key)));
  const lines = items.slice(start, start + height - header.length).map((item, i) => {
    const selected = i + start === index;
    const key = keys[start + i];
    const chord = key + " ".repeat(size - visibleWidth(key));
    const label = cell(item.label, width - size - 4);
    const space = width - size - visibleWidth(label) - 4;
    const group = visibleWidth(item.group) + 2 <= space ? " ".repeat(space - visibleWidth(item.group)) + item.group : "";
    return selected
      ? theme.bg("selectedBg", theme.fg("text", theme.bold("▌ " + chord + "  " + label + group)))
      : "  " + theme.fg("accent", chord) + "  " + label + theme.fg("muted", group);
  });
  return { lines: [...header, ...lines], first: start, offset: header.length };
}

function shortcuts(hints: string[], width: number, height: number, theme: Theme, browsing: boolean) {
  const shown = hints.map((text, index) => ({ text, index }));
  // Keep the first row under the pointer when detail actions arrive.
  const middle = Math.ceil(hints.length / 2);
  const split = browsing && height === 2
    && visibleWidth(hints.slice(0, middle).join("  ")) <= width
    && visibleWidth(hints.slice(middle).join("  ")) <= width;
  function wrap(compact: boolean) {
    const lines = [""];
    const hits: Hit[] = [];
    for (const { text, index } of shown) {
      const hint = compact ? text.replace("adopt latest", "adopt") : text;
      const size = visibleWidth(hint);
      const gap = compact ? " " : "  ";
      const line = lines[lines.length - 1];
      if (line && ((split && index === middle) || visibleWidth(line + gap) + size > width)) lines.push("");
      const y = lines.length - 1;
      if (lines[y]) lines[y] += gap;
      hits.push({ x: visibleWidth(lines[y]), y, width: size, height: 1, target: { kind: "hint", index } });
      const [key, ...label] = hint.split(" ");
      lines[y] += theme.fg("accent", theme.bold(key)) + " " + label.join(" ");
    }
    return { lines, hits };
  }
  const priority = [
    /^(⇧P|v |c |m |e |s |p )/,
    /^(f |N |d |\] |o )/,
    /^(↑ |↓ |⇞ |⇟ |←|⌫ |⇥ |F2 )/,
    /^(\/ |: |! |1–9 |w |R )/,
    /^r /,
    /^(↵|→\/↵)/,
    /^(⌃|\? |⎋ )/,
  ];
  const tier = (text: string) => {
    const rank = priority.findIndex(pattern => pattern.test(text));
    return rank < 0 ? 1 : rank;
  };
  for (;;) {
    const result = wrap(false);
    if (result.lines.length <= height) return result;
    const lowest = Math.min(6, ...shown.map(({ text }) => tier(text)));
    if (lowest === 6) return wrap(true);
    shown.splice(shown.findLastIndex(({ text }) => tier(text) === lowest), 1);
  }
}

export function fits(columns: number, rows: number) {
  return columns >= 24 && rows >= 8;
}

const SPLIT_WIDTH = 96;
const LIST_WIDTH = 0.50;
const MIN_READER_WIDTH = 38;

function scopeTabs(screen: Screen, width: number, columns: number, state: string, theme: Theme, hits: Hit[]) {
  const tabs = screen.projects;
  const active = tabs.indexOf(screen.page.route.project);
  const modal = !!screen.review || !!screen.form || !!screen.filters || !!screen.search || !!screen.menu || screen.choice !== undefined;
  const canSwitchScope = !modal && tabs.length > 1;
  const pinnedCount = screen.pinnedProject !== undefined && tabs[1] === screen.pinnedProject ? 2 : 1;
  const fullButton = screen.presentation === "inline" ? "[F4 Maximize]" : "[F4 Restore]";
  const shortButton = "[F4]";
  const suffixes = shortestSuffixes([...screen.registered, ...tabs.filter((path): path is string => path !== undefined)]);
  const indices = tabs.map((_, i) => i);
  const projectHint = "⇥ project";
  const hintWidth = visibleWidth(TAB_GAP + projectHint);
  const budget = (button: string) => width - visibleWidth(state + button) - 3;
  const marker = (hidden: number[]) => "+" + hidden.length + (hidden.some(i => tabs[i] !== undefined && screen.unreadable.has(tabs[i]!)) ? UNREADABLE_TAB : "");
  const cells = (shown: Set<number>, allLabel: string) => {
    const hiddenLeft = indices.filter(i => !shown.has(i) && i < active);
    const hiddenRight = indices.filter(i => !shown.has(i) && i > active);
    const result: { text: string; index?: number }[] = [];
    let markLeft = hiddenLeft.length > 0;
    for (const i of indices) {
      if (!shown.has(i)) continue;
      if (markLeft && i > hiddenLeft[0]) {
        result.push({ text: marker(hiddenLeft) });
        markLeft = false;
      }
      const path = tabs[i];
      const name = path === undefined ? allLabel : cell(suffixes.get(path)!, 18) + (screen.attention[path] ? " " + screen.attention[path] : "");
      result.push({ text: i === active ? "[" + name + "]" : name, index: i });
    }
    if (hiddenRight.length) result.push({ text: marker(hiddenRight) });
    return result;
  };
  const used = (entries: ReturnType<typeof cells>) => visibleWidth(entries.map(entry => entry.text).join(TAB_GAP));
  const fullHint = tabs.length > 1;
  const candidates: [string, string, string, boolean, boolean][] = [
    ["Ori   ", "All Projects", fullButton, fullHint, false],
    ["Ori   ", "All Projects", shortButton, fullHint, false],
    ["Ori   ", "All", shortButton, fullHint, false],
    ["Ori   ", "All Projects", shortButton, fullHint, true],
    ["Ori   ", "All", shortButton, fullHint, true],
    ["Ori   ", "All", shortButton, false, true],
    ["", "All", shortButton, false, true],
  ];
  const outward = indices.filter(i => i >= pinnedCount && i !== active).sort((a, b) => Math.abs(a - active) - Math.abs(b - active));
  function paint(prefix: string, entries: ReturnType<typeof cells>, reserveHint: boolean, button: string) {
    let title = theme.bold(prefix);
    entries.forEach(({ text, index }, i) => {
      if (i) title += TAB_GAP;
      const x = 2 + visibleWidth(title);
      const w = visibleWidth(text);
      if (canSwitchScope && index === undefined) {
        const hx = w < 3 && x > 2 ? x - 1 : x;
        hits.push({ x: hx, y: 1, width: Math.min(Math.max(3, w), columns - hx), height: 1, target: { kind: "projects" } });
      } else if (canSwitchScope && index !== active && index !== undefined) {
        const hx = w < 3 ? Math.max(2, x - 1) : x;
        hits.push({ x: hx, y: 1, width: Math.max(w, 3), height: 1, target: { kind: "scope", index } });
      }
      title += index === active ? theme.fg("accent", theme.bold(text)) : text;
    });
    if (reserveHint) {
      if (canSwitchScope) hits.push({ x: 4 + visibleWidth(title), y: 1, width: visibleWidth(projectHint), height: 1,
        target: { kind: "scope", index: (active + 1) % tabs.length } });
      title += canSwitchScope ? theme.fg("muted", TAB_GAP + projectHint) : " ".repeat(hintWidth);
    }
    return { title, button };
  }
  for (const [prefix, allLabel, button, reserveHint, windowed] of candidates) {
    if (width < 26 && prefix) continue;
    const room = budget(button) - visibleWidth(prefix) - (reserveHint ? hintWidth : 0);
    const shown = new Set(windowed ? [...indices.slice(0, pinnedCount), active] : indices);
    let entries = cells(shown, allLabel);
    if (used(entries) > room) continue;
    const blocked = new Set<"left" | "right">();
    if (windowed) for (const i of outward) {
      const side = i < active ? "left" : "right";
      if (blocked.has(side)) continue;
      shown.add(i);
      const next = cells(shown, allLabel);
      if (used(next) <= room) entries = next;
      else {
        shown.delete(i);
        blocked.add(side);
      }
    }
    return paint(prefix, entries, reserveHint, button);
  }
  const room = Math.max(1, budget(shortButton));
  const entries = cells(new Set([active]), "All");
  if (used(entries) <= room) return paint("", entries, false, shortButton);
  const tab = entries.find(entry => entry.index === active)!;
  return paint("", [{ ...tab, text: cell(tab.text, room) }], false, shortButton);
}

function viewBar(screen: Screen, width: number, columns: number, theme: Theme, hits: Hit[], browsing: boolean) {
  const { route, list } = screen.page;
  const { view } = route;
  const project = scopeProject(route);
  const tabs = viewTabs(project);
  const active = tabs.indexOf(view);
  const label = (i: number, short: boolean) => (i + 1) + " " + (short ? shortViewLabel(tabs[i]) : viewLabel(tabs[i], project));
  const tabCells = (short: boolean, digits: boolean) => tabs.map((_, i) => i === active ? "[" + label(i, short) + "]" : digits ? String(i + 1) : label(i, short));
  const segments = view === "Tasks" ? TASK_SEGMENTS : view === "Decisions" ? DECISION_SEGMENTS : view === "Flows" ? FLOW_SEGMENTS : [];
  const activeValue = view === "Tasks" ? route.tasks : view === "Decisions" ? route.decisions : route.flows;
  const activeSegment = segments.findIndex(segment => segment.value === activeValue);
  const counts: Partial<Record<(typeof segments)[number]["value"], number>> | undefined = view === "Tasks" ? undefined : list.counts;
  const filters = FILTER_SHEETS[view]?.labels(route) ?? [];
  const visibility = view === "Search" ? filters.find(text => /^(closed |archived )/.test(text))! : "";
  const searchEnd = route.query ? matchCount(list.rows.length) : "";
  const descriptor = view === "Timeline" ? [timeZoneName(), ...filters].join(" · ") : view === "Search"
    ? ["Search", route.query, ...filters, searchEnd].filter(Boolean).join(" · ")
    : view === "Projects" && active < 0 ? "All projects" : "";
  const tabSize = (cells: string[]) => visibleWidth(cells.join(TAB_GAP));
  const cycleLabel = "v/V";
  const cycleSuffix = TAB_GAP + cycleLabel;
  type Strip = { controls: { text: string; index: number }[]; text: string; next?: number };
  const stripText = ({ controls, text, next }: Strip) => controls.map(control => control.text).join(TAB_GAP) + text
    + (next === undefined ? "" : cycleSuffix);
  function strip(mode: "full" | "noInactiveCounts" | "active", cue: boolean, room: number): Strip {
    const controls = segments.flatMap(({ value, label }, i) => {
      if (mode === "active" && i !== activeSegment) return [];
      const count = i === activeSegment || mode === "full" ? counts?.[value] : undefined;
      const text = label + (count === undefined ? "" : " " + count);
      return [{ text: i === activeSegment ? "[" + text + "]" : text, index: i }];
    });
    const next = cue && segments.length ? (activeSegment + 1) % segments.length : undefined;
    const tail = segments.length && filters.length ? " · " + filters.join(" · ") : descriptor;
    const free = room - visibleWidth(stripText({ controls, text: "", next }));
    return { controls, text: free >= 4 ? cell(tail, free) : "", next };
  }
  function compactDescriptor(room: number): string | undefined {
    if (!descriptor) return "";
    if (room < 1) return undefined;
    if (view !== "Search" || visibleWidth(descriptor) <= room) return cell(descriptor, room);
    const required = "Search · " + visibility;
    if (visibleWidth(required) > room) return undefined;
    const end = " · " + searchEnd;
    const withCount = searchEnd && visibleWidth(required + end) <= room;
    const spare = room - visibleWidth(required) - (withCount ? visibleWidth(end) : 0) - 3;
    return "Search · " + (route.query && spare > 0 ? cell(route.query, spare) + " · " : "") + visibility + (withCount ? end : "");
  }
  function paint(left: string[], right: Strip, digits: boolean, collapsed = false) {
    let navigation = "";
    left.forEach((text, i) => {
      if (i && !collapsed) navigation += TAB_GAP;
      const x = 2 + visibleWidth(navigation);
      if (browsing && (collapsed || i !== active)) {
        const hx = digits && !collapsed ? Math.max(1, x - 1) : x;
        const w = digits && !collapsed ? Math.min(3, columns - hx) : visibleWidth(text);
        const index = !collapsed ? i : i === 0 ? (active < 0 ? tabs.length - 1 : (active - 1 + tabs.length) % tabs.length)
          : (active + 1) % tabs.length;
        hits.push({ x: hx, y: 2, width: w, height: 1, target: { kind: "tab", index } });
      }
      navigation += collapsed || i === active ? theme.fg("accent", theme.bold(text)) : text;
    });
    const text = stripText(right);
    let rx = width - visibleWidth(text);
    const gap = " ".repeat(Math.max(0, rx - visibleWidth(navigation)));
    for (const { text, index } of right.controls) {
      if (browsing && index !== activeSegment) {
        hits.push({ x: 2 + rx, y: 2, width: visibleWidth(text), height: 1, target: { kind: "segment", index } });
      }
      rx += visibleWidth(text + TAB_GAP);
    }
    if (browsing && right.next !== undefined) {
      rx += visibleWidth(right.text);
      hits.push({ x: 2 + rx, y: 2, width: visibleWidth(cycleLabel), height: 1, target: { kind: "segment", index: right.next } });
    }
    return navigation + gap + theme.fg("muted", text);
  }
  const digitTabs = tabCells(true, true);
  const named = tabCells(false, false);
  const candidates = [named, ...(project === undefined ? [tabCells(true, false)] : []), digitTabs];
  for (const left of candidates) for (const cue of [true, false]) {
    const right = strip("full", cue, Infinity);
    const rightWidth = visibleWidth(stripText(right));
    if (tabSize(left) + (rightWidth ? 2 + rightWidth : 0) <= width) return paint(left, right, left === digitTabs);
  }
  const room = width - tabSize(digitTabs) - 2;
  if (segments.length) {
    for (const mode of ["noInactiveCounts", "active"] as const) for (const cue of [true, false]) {
      const right = strip(mode, cue, Infinity);
      if (visibleWidth(stripText(right)) <= room) return paint(digitTabs, right, true);
    }
    const right = strip("active", false, room);
    if (visibleWidth(stripText(right)) <= room) return paint(digitTabs, right, true);
  } else if (tabSize(digitTabs) <= width) {
    const text = compactDescriptor(room);
    if (text !== undefined) return paint(digitTabs, { controls: [], text }, true);
  }
  const collapsed = ["‹  ", cell(active < 0 ? viewLabel(view, project) : label(active, true), Math.max(1, width - 6)), "  ›"];
  const remaining = width - visibleWidth(collapsed.join("")) - 2;
  let right = segments.length ? strip("active", false, remaining) : { controls: [], text: compactDescriptor(remaining) ?? "" };
  if (visibleWidth(stripText(right)) > remaining) right = { controls: [], text: "" };
  return paint(collapsed, right, false, true);
}

export function render(screen: Screen, theme: Theme, columns: number, rows: number) {
  const hits: Hit[] = [];
  if (!fits(columns, rows)) return { lines: [cell("Ori · enlarge terminal", columns)], hits };
  const width = columns - 4;
  const muted = (text: string) => theme.fg("borderMuted", text);
  const { page, form, filters, review, search, menu } = screen;
  const { route, list, index } = page;
  const count = (list.rows.length ? index + 1 : 0) + "/" + list.rows.length + (list.nextCursor ? "+" : "");
  const state = !screen.online ? "OFFLINE" : screen.busy ? "Loading…" : count;
  const browsing = !page.expanded && !review && !form && !screen.filters && !search && !menu && screen.choice === undefined;
  const filtering = !!filters && !review && !form && !search && !menu;
  const { title, button } = scopeTabs(screen, width, columns, state, theme, hits);
  const header = title + " ".repeat(Math.max(0, width - visibleWidth(title) - visibleWidth(state) - 2 - visibleWidth(button)))
    + theme.fg(screen.online ? "muted" : "warning", state) + "  " + theme.fg("accent", button);
  hits.push({ x: columns - 2 - button.length, y: 1, width: button.length, height: 1, target: { kind: "maximize" } });
  const lines = [header];
  const collapsed = list.rows.some(item => item.target.kind === "unavailable");
  const unavailable = list.unavailableProjects && !collapsed ? [UNAVAILABLE_PROJECTS_LABEL + list.unavailableProjects] : [];
  const message = screen.message || [...unavailable, ...list.warnings].join(" · ");
  const notices = [];
  if (message) notices.push(theme.fg("warning", cell(message, width)));
  if (page.newActivity) notices.push(theme.fg("accent", width >= 24 ? "New activity · r refresh" : "New activity · r"));
  if (rows - notices.length >= 7 || (!form && !screen.filters && !search)) {
    lines.push(viewBar(screen, width, columns, theme, hits, browsing));
  }
  const rule = muted("─".repeat(width));
  if (rows >= 14) {
    lines.push(rule);
    notices.unshift(rule);
  }
  const space = rows - 2 - lines.length - notices.length;
  const hints = shortcuts(screen.footer, width, rows >= 12 ? 2 : 1, theme, browsing);
  const height = space - hints.lines.length;
  for (const hit of hints.hits) hits.push({ ...hit, x: hit.x + 2, y: hit.y + rows - 1 - hints.lines.length });
  const top = lines.length + 1;
  if (menu) {
    const actions = actionMenu(menu, theme, width, height);
    for (let i = actions.offset; i < actions.lines.length; i++) {
      hits.push({ x: 2, y: top + i, width, height: 1, target: { kind: "menu", index: actions.first + i - actions.offset } });
    }
    lines.push(...actions.lines);
    while (lines.length < top - 1 + height) lines.push("");
  } else {
    const facets = FILTER_SHEETS.Search!.labels(route);
    const editor = search ? ["Search" + (facets.length ? "  ·  " + facets.join(" · ") : ""), ...search.render(width)] : !review && form ? form.render(width, Math.max(2, height - 1)) : [];
    const available = height - editor.length;
    const projects = projectLabels(list.rows, screen.registered);
    const showList = (browsing || (filtering && available >= 7)) && (list.rows.length > 0 || !!list.unreadable?.length);
    const showDetails = filtering || (screen.detailsVisible ?? true) || !showList;
    const split = showList && showDetails && columns >= SPLIT_WIDTH && available >= 2;
    const inner = width - 3;
    const left = split ? Math.min(inner - MIN_READER_WIDTH, Math.max(Math.round(inner * LIST_WIDTH), inner - READING_WIDTH)) : width;
    const project = projects.get(list.rows[index]?.project);
    let unreadableRoom = split || !showDetails ? available : available - 1;
    let size = showList && (split || !showDetails) ? available : 0;
    if (filtering && showList && !split) {
      const sheetHeight = Math.min(filters.naturalHeight(width), Math.max(4, available - 4));
      size = available - 1 - sheetHeight;
      unreadableRoom = size;
    } else if (showList && showDetails && !split && available >= 5) {
      const { titleShown } = listRows(page, theme, projects, left, available - 1, false, unreadableRoom, screen.frame);
      const natural = content(screen, Math.min(READING_WIDTH, width), available, theme, project, titleShown, true).total;
      const reserve = Math.min(Math.max(1, natural), Math.max(2, Math.floor(available / 3)));
      size = available - 1 - reserve;
    }
    const items = listRows(page, theme, projects, left, size, split, unreadableRoom, screen.frame);
    if (browsing) {
      for (const item of items.placed) {
        hits.push({ x: 2, y: top + item.at, width: left, height: item.height, target: { kind: "row", index: item.index } });
      }
      if (split || !showDetails) hits.push({ x: 2, y: top, width: left, height: available, target: { kind: "list" } });
    }
    if (!showDetails) {
      lines.push(...items.lines);
      while (lines.length < top - 1 + available) lines.push("");
    } else {
      const offset = split ? left + 3 : 0;
      if (filtering && !split) while (items.lines.length < size) items.lines.push("");
      const before = split || !items.lines.length ? 0 : items.lines.length + 1;
      const room = available - before;
      const x = offset + 2;
      const y = top + before;
      let panel: string[];
      if (filtering) {
        const sheet = filters.renderPanel(width - offset, room);
        panel = sheet.lines;
        for (const field of sheet.fieldHits) {
          hits.push({ x, y: y + field.y, width: width - offset, height: 1, target: { kind: "field", index: field.index } });
        }
      } else {
        const readerWidth = Math.min(READING_WIDTH, width - offset);
        const pending = !screen.detail && screen.busy;
        const reader = content(screen, readerWidth, room, theme, project, items.titleShown, pending || (page.selectedKey !== undefined && !list.rows.length));
        panel = reader.lines;
        for (const range of reader.targets) {
          const { target } = range;
          if (form || screen.filters || search || review || (target.kind === "link" && screen.choice !== undefined)) continue;
          const start = Math.max(reader.pinned, reader.offset + range.start);
          const end = Math.min(room, reader.offset + range.end);
          if (start < end) hits.push({ x, y: y + start, width: target.kind === "link" ? width - offset : readerWidth, height: end - start, target });
        }
        if (room) hits.push({ x, y, width: width - offset, height: room, target: { kind: "reader" } });
      }
      if (split) {
        for (let i = 0; i < available; i++) {
          lines.push(truncateToWidth(items.lines[i] ?? "", left, "", true) + muted(" │ ") + (panel[i] ?? ""));
        }
      } else {
        if (items.lines.length) lines.push(...items.lines, rule);
        lines.push(...panel);
        while (lines.length < top - 1 + available) lines.push("");
        lines.push(...editor);
      }
    }
  }
  const edge = muted("│");
  return {
    hits,
    lines: [
      muted("╭" + "─".repeat(columns - 2) + "╮"),
      ...[...lines, ...notices, ...hints.lines].map(line => edge + " " + truncateToWidth(line, width, "…", true) + " " + edge),
      muted("╰" + "─".repeat(columns - 2) + "╯"),
    ],
  };
}
