import { cutSpans, spansWidth, type Span } from "./paint.js";

export function windowStart(index: number, count: number, size: number) {
  return Math.max(0, Math.min(index - Math.floor(size / 2), count - size));
}

// A row line starts with the selection marker or an equally wide indent, and its columns are separated by gaps.
export const ROW_MARGIN = 2;

// The lines of one row without their margin, and whether the title is shown in full. The details repeat a title that is not,
// and always the sentence of an event.
export interface RowLines {
  lines: Span[][];
  whole: boolean;
  // Cells before the disclosure of a branch that can fold.
  disclosure?: number;
}

// Cells between what stands at the left of a row and what stands at its right edge.
export const COLUMN_GAP = 2;

export const gap = (width: number): Span => ({ text: " ".repeat(Math.max(0, width)) });

export interface Part<Name extends string> {
  name: Name;
  // Stands before the part unless it is the first at its side.
  lead: Span;
  // At the right edge of the row.
  right: boolean;
  // Cells the part takes when nothing gives way; a part of no cells is absent.
  width: number;
  // The part in at most `room` cells.
  draw(room: number): Span[];
}

// The part shortens to `to` cells, or goes when that is 0.
export interface Step<Name extends string> {
  part: Name;
  to: number;
}

export interface FittedRow<Name extends string> {
  spans: Span[];
  // Cells each part shows; 0 for one that went.
  widths: ReadonlyMap<Name, number>;
}

function usedCells<Name extends string>(parts: Part<Name>[], widths: ReadonlyMap<Name, number>, edge: number) {
  let used = 0;
  let before: Part<Name> | undefined;
  for (const part of parts) {
    const width = widths.get(part.name)!;
    if (!width) continue;
    used += width + (!before ? 0 : part.right && !before.right ? edge : spansWidth([part.lead]));
    before = part;
  }
  return used;
}

// Cells a list leaves to its columns, below what they would take.
type Limits<Name extends string> = ReadonlyMap<Name, number>;

// Parts give way in the order of the steps until the row fits. What the last steps gave up beyond that goes back, the last to give
// way first; a part that went comes back only while none that goes after it is missing.
function fittedWidths<Name extends string>(parts: Part<Name>[], order: readonly Step<Name>[], room: number, edge: number, limits: Limits<Name>): Map<Name, number> {
  const goes = (name: Name) => order.findLastIndex(({ part, to }) => part === name && !to);
  // Where a column is missing from the list, so is what goes before it.
  let missing = Math.max(-1, ...[...limits].map(([name, width]) => width ? -1 : goes(name)));
  const widths = new Map(parts.map(({ name, width }) => {
    const at = missing > 0 ? goes(name) : -1;
    return [name, at >= 0 && at < missing ? 0 : Math.min(width, limits.get(name) ?? width)];
  }));
  const free = () => room - usedCells(parts, widths, edge);
  const shorten = (part: Part<Name>, width: number) => widths.set(part.name, width < 1 ? 0 : spansWidth(part.draw(width)));
  const taken: { part: Part<Name>; before: number; at: number }[] = [];
  for (const [at, { part: name, to }] of order.entries()) {
    const over = -free();
    if (over <= 0) break;
    const part = parts.find(item => item.name === name);
    const before = widths.get(name) ?? 0;
    if (!part || before <= to) continue;
    shorten(part, to && Math.max(to, before - over));
    taken.push({ part, before, at });
  }
  for (const { part, before, at } of taken.reverse()) {
    const now = widths.get(part.name)!;
    if (now) shorten(part, Math.min(before, now + free()));
    else if (at > missing) {
      widths.set(part.name, before);
      if (free() >= 0) continue;
      widths.set(part.name, 0);
      missing = at;
    }
  }
  return widths;
}

// The one way a row is laid out: its parts, and the order in which they give way when it is short of room.
export function fitRow<Name extends string>(parts: Part<Name>[], order: readonly Step<Name>[], room: number, edge = COLUMN_GAP, limits: Limits<Name> = new Map()): FittedRow<Name> {
  const widths = fittedWidths(parts, order, room, edge, limits);
  const side = (right: boolean) => parts.filter(part => part.right === right && widths.get(part.name)! > 0)
    .flatMap((part, i) => [...i ? [part.lead] : [], ...part.draw(widths.get(part.name)!)]);
  const [left, right] = [side(false), side(true)];
  const spans = [...left, gap(Math.max(right.length ? edge : 0, room - spansWidth(left) - spansWidth(right))), ...right];
  return { spans: cutSpans(spans, room), widths };
}

// The rows of a list. A column in `aligned` takes the same cells in every row: the fewest any of them leaves it.
export function fitRows<Name extends string>(rows: Part<Name>[][], order: readonly Step<Name>[], aligned: readonly Name[], room: number): (index: number) => FittedRow<Name> {
  const limits = new Map<Name, number>();
  for (const parts of rows) {
    const widths = fittedWidths(parts, order, room, COLUMN_GAP, new Map());
    for (const { name, width } of parts) {
      const shown = widths.get(name)!;
      if (aligned.includes(name) && shown < width) limits.set(name, Math.min(shown, limits.get(name) ?? shown));
    }
  }
  return index => fitRow(rows[index], order, room, COLUMN_GAP, limits);
}
