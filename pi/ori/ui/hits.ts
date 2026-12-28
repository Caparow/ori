export type Target =
  | { kind: "inspector" | "entry" | "tab" | "row" | "toggle" | "menu" | "choice" | "link" | "field" | "hint" | "scope" | "segment"; index: number }
  | { kind: "maximize" | "list" | "reader" | "projects" | "keys" | "refresh" | "more" };

export interface Hit {
  x: number;
  y: number;
  width: number;
  height: number;
  target: Target;
}

// The text of one control in a strip. The active tab or segment has no target: it keeps its cells and does nothing.
export interface StripCell {
  x: number;
  width: number;
  target?: Target;
}

// Cells a control claims on each side of its text.
const STRIP_PADDING = 1;
// The outer border takes one column on each side.
const FRAME_BORDER = 1;

export const hitIndex = (hits: readonly Hit[], x: number, y: number) =>
  hits.findIndex(hit => x >= hit.x && x < hit.x + hit.width && y >= hit.y && y < hit.y + hit.height);

// The targets of the controls of one strip, given from left to right. Neighbours share the gap between them; an odd cell goes to the right one.
export function stripHits(cells: readonly StripCell[], y: number, height: number, columns: number): Hit[] {
  const rightClaim = (gap: number) => Math.min(STRIP_PADDING, Math.floor(gap / 2));
  return cells.flatMap(({ x, width, target }, i) => {
    if (!target) return [];
    const previous = cells[i - 1];
    const next = cells[i + 1];
    const end = x + width;
    const before = previous && x - previous.x - previous.width;
    const left = x - Math.min(STRIP_PADDING, before === undefined ? x - FRAME_BORDER : before - rightClaim(before));
    const right = end + (next ? rightClaim(next.x - end) : Math.min(STRIP_PADDING, columns - FRAME_BORDER - end));
    return [{ x: left, y, width: right - left, height, target }];
  });
}

// Where a row of a list stands: the first of its lines, counted from the top of the list, and their number.
export interface Placed {
  at: number;
  height: number;
  index: number;
  // Where the disclosure of a branch that can fold stands, counted from the first cell of the row.
  disclosure?: number;
}

const DISCLOSURE_TARGET_WIDTH = 3;

// The targets of a list drawn from column 2: each row, before it the disclosure of a branch, and, for the wheel, the `height` lines of the list itself.
// Rows also take the margin cell beside the border. A list that shares its height with the details passes no height.
export function listHits(placed: readonly Placed[], y: number, width: number, height: number | undefined): Hit[] {
  const rows: Hit[] = placed.flatMap(({ at, height, index, disclosure }): Hit[] => [
    ...disclosure === undefined ? [] : [{ x: FRAME_BORDER + disclosure, y: y + at, width: DISCLOSURE_TARGET_WIDTH, height: 1, target: { kind: "toggle" as const, index } }],
    { x: FRAME_BORDER, y: y + at, width, height, target: { kind: "row", index } },
  ]);
  return height === undefined ? rows : [...rows, { x: FRAME_BORDER, y, width, height, target: { kind: "list" } }];
}
