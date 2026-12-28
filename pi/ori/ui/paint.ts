import type { Theme, ThemeColor } from "@earendil-works/pi-coding-agent";
import { sliceByColumn, truncateToWidth, visibleWidth } from "@earendil-works/pi-tui";
import { CHIP_DETAIL_GAP, FLOW_MOTIONS, SPIN_FRAMES, bracketed, flowMark, flowRole, oneLine, type Chip } from "./vocabulary.js";

// Clip before applying theme colours. A reset inside the text breaks the row highlight.
export function cell(text: string, width: number) {
  const value = oneLine(text);
  return visibleWidth(value) <= width ? value : sliceByColumn(value, 0, width - 1, true) + "…";
}

const MIN_MIDDLE_WIDTH = 4;

// Cuts the middle, so that both ends of an ID stay.
export function middleCell(text: string, width: number) {
  const size = visibleWidth(text);
  if (size <= width || width < MIN_MIDDLE_WIDTH) return cell(text, width);
  const head = Math.floor(width / 2);
  const tail = width - head;
  return cell(text, head) + sliceByColumn(text, size - tail, tail, true);
}

// Brightness of a glowing colour at each frame, as a share of the role's own colour.
const GLOW_STEPS = [0.5, 0.65, 0.8, 1, 0.8, 0.65];
const TRUECOLOR_FOREGROUND = /\x1b\[38;2;(\d+);(\d+);(\d+)m/;
const FAINT_ON = "\x1b[2m";
const FAINT_OFF = "\x1b[22m";
const FOREGROUND_DEFAULT = "\x1b[39m";

const rgbForeground = (r: number, g: number, b: number) => "\x1b[38;2;" + r + ";" + g + ";" + b + "m";

// A role with an RGB colour steps through GLOW_STEPS; any other role alternates faint and bold.
// The span ends in `foreground`, the colour of the text around it, or in the default colour.
function glow(theme: Theme, role: ThemeColor, text: string, frame: number, foreground?: string) {
  // A truecolor terminal can still give a role an ANSI palette index or the default foreground (the host's system theme).
  const rgb = theme.getColorMode() === "truecolor" ? TRUECOLOR_FOREGROUND.exec(theme.getFgAnsi(role)) : null;
  if (rgb) {
    const [r, g, b] = rgb.slice(1).map(value => Math.round(Number(value) * GLOW_STEPS[frame % GLOW_STEPS.length]));
    return rgbForeground(r, g, b) + text + (foreground ?? FOREGROUND_DEFAULT);
  }
  const coloured = theme.fg(role, text) + (foreground ?? "");
  return frame % 2 ? theme.bold(coloured) : FAINT_ON + coloured + FAINT_OFF;
}

function tint(theme: Theme, role: ThemeColor, motion: Chip["motion"], text: string, frame: number | undefined) {
  return motion === "glow" && frame !== undefined ? glow(theme, role, text, frame) : theme.fg(role, text);
}

// A mark inside the selection: its role colour, then the selection's foreground again.
function selectedMark(theme: Theme, role: ThemeColor, motion: Chip["motion"], mark: string, frame: number | undefined) {
  const foreground = theme.getFgAnsi("text");
  if (motion === "glow" && frame !== undefined) return glow(theme, role, mark, frame, foreground);
  const opening = theme.getFgAnsi(role);
  return opening + mark + (opening.includes(FAINT_ON) ? FAINT_OFF : "") + foreground;
}

export function chipColour(theme: Theme, chip: Chip, text: string, frame: number | undefined) {
  return tint(theme, chip.role, chip.motion, text, frame);
}

function spun(glyph: string, motion: Chip["motion"], frame: number | undefined) {
  return motion === "spin" && frame !== undefined ? SPIN_FRAMES[frame % SPIN_FRAMES.length] : glyph;
}

// The chip as shown at a frame: a spinning glyph takes the frame's glyph.
export function framed(chip: Chip, frame: number | undefined): Chip {
  if (frame === undefined || chip.motion !== "spin") return chip;
  return { ...chip, glyph: chip.glyph === undefined ? undefined : spun(chip.glyph, chip.motion, frame) };
}

// A run of a row's text. Its colour gives way to the selection's and to the dim of a context row.
export interface Span {
  text: string;
  role?: ThemeColor;
  bold?: boolean;
  motion?: Chip["motion"];
  // One cell that keeps its colour on a selected row.
  mark?: boolean;
  // The title of the row or the actor of an event, bold while selected.
  title?: boolean;
}

export const spansWidth = (spans: readonly Span[]) => spans.reduce((sum, span) => sum + visibleWidth(span.text), 0);

export function cutSpans(spans: Span[], width: number): Span[] {
  if (width < 1) return [];
  if (spansWidth(spans) <= width) return spans;
  const result: Span[] = [];
  let room = width - 1;
  for (const span of spans) {
    const size = visibleWidth(span.text);
    if (size > room) return [...result, { ...span, text: sliceByColumn(span.text, 0, room, true) + "…" }];
    result.push(span);
    room -= size;
  }
  return result;
}

// The used rounds stand out from the cap; the task that holds a shared budget and the dash for none do not.
export function roundsSpans(rounds: string): Span[] {
  const used = /^\d*/.exec(rounds)![0];
  return [...used ? [{ text: used, role: "text" as const, bold: true }] : [], { text: rounds.slice(used.length), role: "muted" }];
}

// The spans of a state in one of its written forms. Beside a glyph the word stays still and the glyph alone moves.
export function stateSpans(chip: Chip, text: string): Span[] {
  const { glyph, role, motion, rounds } = chip;
  if (rounds !== undefined && text.endsWith(CHIP_DETAIL_GAP + rounds)) {
    return [...stateSpans({ ...chip, rounds: undefined }, text.slice(0, -rounds.length)), ...roundsSpans(rounds)];
  }
  if (glyph !== undefined && text === bracketed(glyph)) return [{ text: "[", role }, { text: glyph, role, motion, mark: true }, { text: "]", role }];
  if (glyph !== undefined && text.startsWith(glyph)) {
    const rest = text.slice(glyph.length);
    return [{ text: glyph, role, motion, mark: true }, ...rest ? [{ text: rest, role }] : []];
  }
  return text ? [{ text, role, motion }] : [];
}

export const flowSpan = (state: string): Span => ({ text: flowMark(state), role: flowRole(state), motion: FLOW_MOTIONS[state], mark: true });

const MILESTONE_ID = { role: "text", bold: true } as const;

// Colour of an ID by the kind of its record; a decision's follows its state.
export function idSpan(id: string, type: string | undefined, chip: Chip): Span {
  const style = type === "milestone" ? MILESTONE_ID : { role: type === "defect" ? "error" as const : type === "backlog_item" ? "dim" as const
    : type === "decision" ? chip.role : "muted" as const };
  return { text: id, ...style };
}

export function severitySpan(severity: string, label: string): Span {
  return severity === "high" || severity === "critical" ? { text: label, role: "error", bold: true }
    : { text: label, role: severity === "medium" ? "warning" : "muted" };
}

export function progressSpans(done: bigint, total: bigint): Span[] {
  if (done === 0n || done === total) return [{ text: "[" + done + "/" + total + "]", role: done ? "success" : "muted" }];
  return [{ text: "[", role: "muted" }, { text: String(done), role: "success", bold: true }, { text: "/" + total + "]", role: "muted" }];
}

export function paintSpans(theme: Theme, spans: readonly Span[], frame: number | undefined): string {
  return spans.map(({ text, role, bold, motion }) => {
    const shown = bold ? theme.bold(spun(text, motion, frame)) : spun(text, motion, frame);
    return role === undefined ? shown : tint(theme, role, motion, shown, frame);
  }).join("");
}

export interface RowState {
  selected: boolean;
  // An ancestor shown only for the tree: dim and still unless selected.
  context: boolean;
}

const ROW_INDENT = "  ";
const SELECTION_BAR = "▌";

// The selected line of a list, a menu or a reader: the bar on the pane's own background, then `body` on the fill.
export function selectedLine(theme: Theme, body: string, width: number): string {
  const fill = truncateToWidth(" " + body, width - visibleWidth(SELECTION_BAR), "", true);
  return theme.fg("accent", SELECTION_BAR) + theme.bg("selectedBg", theme.fg("text", fill));
}

// One line of a list, its two margin cells included.
export function paintRow(theme: Theme, spans: readonly Span[], width: number, { selected, context }: RowState, frame: number | undefined): string {
  if (selected) {
    // A palette colour could vanish against the fill, so marks keep theirs on a truecolor terminal only.
    const marked = theme.getColorMode() === "truecolor";
    return selectedLine(theme, spans.map(({ text, role, motion, mark, title }) => {
      const shown = spun(text, motion, frame);
      if (mark && marked && role !== undefined) return selectedMark(theme, role, motion, shown, frame);
      return title ? theme.bold(shown) : shown;
    }).join(""), width);
  }
  if (context) return theme.fg("dim", ROW_INDENT + spans.map(span => span.text).join(""));
  return ROW_INDENT + paintSpans(theme, spans, frame);
}
