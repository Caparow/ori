import type { Theme } from "@earendil-works/pi-coding-agent";
import { Markdown, truncateToWidth, visibleWidth, wrapTextWithAnsi, type Input } from "@earendil-works/pi-tui";
import { activeTab, tabDetail, taskTabsOwnKey, type TaskTab, ALL_PROJECTS_KEY, projectName, readerLinks, UNAVAILABLE_PROJECTS_LABEL, UNREADABLE_TAB, focusedSection, type Detail, type List, type Row, type Page, type ReaderPlace } from "./page.js";
import { filterLabels, searchLabels, routeSegments, viewLabel, viewTabs, type View } from "./route.js";
import { formatPosition, position, type ListWindow, type PageKey } from "./paging.js";
import { type Submission } from "./session.js";
import type { FilterForm, Form } from "./form.js";
import { fit, helpRows, keyLabel, parts, viewKeys, type Hint } from "./keys.js";
import { listHits, stripHits, type Hit, type StripCell, type Target } from "./hits.js";
import { cell, chipColour, framed, paintRow, selectedLine } from "./paint.js";
import { drawPreview, optionMark, previewHeading, previewOf, type Preview } from "./preview.js";
import { contentHint, fileLines, moreLine, listRows, NOTHING_NEEDS_YOU, PROJECT_LIST_ROWS, projectLabels, selectionMin } from "./rows.js";
import { ROW_MARGIN, windowStart } from "./fit.js";
import { actorLabel, ageLabel, clockLabel, counted, oneLine, plain, chipText, cycle, displayStatus, shortestSuffixes, statusChip, timeZoneName } from "./vocabulary.js";

export interface ActionHint {
  more?: boolean;
  key: string;
  label: string;
  group: string;
}

export type Presentation = "inline" | "maximized";
export interface Screen {
  now?: Date;
  detailsVisible?: boolean;
  pinnedProject?: string;
  projects: readonly (string | undefined)[];
  registered: readonly string[];
  attention: Readonly<Record<string, string>>;
  decisions: Readonly<Record<string, string>>;
  unreadable: ReadonlySet<string>;
  presentation: Presentation;
  page: Page;
  busy: boolean;
  // The page of the list and that of the reader whose rows are being read.
  loading?: PageKey;
  readerLoading?: PageKey;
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
  pageFailure?: string;
  refreshFailure?: string;
  inbox?: { count: number; stale: boolean };
  footer: Hint[];
  keysHelp?: { scroll: number };
  // The footer hints about the selected record, the first of them opens it.
  recordHints?: readonly number[];
  menu?: ListWindow & { items: ActionHint[]; index: number; title?: string; loading?: boolean; diagnosis?: { detail: Detail; reader: Page["reader"] } };
}

type Layers = Pick<Screen, "page" | "keysHelp" | "search" | "filters" | "review" | "form" | "choice"> & { menu?: { index: number } };

export function activeLayer(state: Layers) {
  if (state.keysHelp) return { kind: "keys", help: state.keysHelp } as const;
  if (state.menu) return { kind: "menu" } as const;
  if (state.search) return { kind: "search", editor: state.search } as const;
  if (state.filters) return { kind: "filters", editor: state.filters } as const;
  if (state.review) return { kind: "review" } as const;
  if (state.form) return { kind: "form", editor: state.form } as const;
  if (state.choice !== undefined) return { kind: "choice" } as const;
  return { kind: state.page.expanded ? "reader" : "list" } as const;
}

const NO_MATCH = "No match · " + keyLabel("filter") + " widens it: closed state, type, status, field or tag filters, or the search mode";

const matchCount = (count: number, more: boolean) => count + (more ? "+" : "") + (count === 1 ? " match" : " matches");

// A tab's count follows its label after a space; no count leaves the label alone.
const countSuffix = (count: string | undefined) => count ? " " + count : "";

// Cuts the name and keeps the count whole; where not even a cut name fits beside it, the count goes.
function countedCell(name: string, suffix: string, width: number) {
  if (visibleWidth(name + suffix) <= width) return name + suffix;
  const room = width - visibleWidth(suffix);
  return room > 0 ? cell(name, room) + suffix : cell(name, width);
}

// On an inactive tab the count has a colour of its own; the text around it keeps the tab's.
function paintCount(theme: Theme, text: string, suffix: string) {
  if (!suffix || !text.endsWith(suffix)) return text;
  const count = suffix.slice(1);
  return text.slice(0, -count.length) + theme.fg(count === UNREADABLE_TAB ? "error" : "accent", theme.bold(count));
}

// Scope bar: tabs are separated by a gap, the active one is bracketed, and the tabs left out are counted after a mark.
const TAB_GAP = "  ";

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
const NARROW_READER = 48;
const LINK_TITLE_LINES = 2;
const PATH_INDENT = "  ";

// How the details stand beside the rest of the screen while browsing: rows of the pane, whether they are under the list and
// the hints about the record that the footer has no room for.
interface Browsing {
  rows: number;
  below: boolean;
  diagnosis?: boolean;
  hints: number[];
}

export interface ReaderPlacement {
  viewport: { room: number; total: number; start?: number; end?: number; entries: readonly { start: number; end: number }[] };
  scroll: number;
  // The section at the first visible line.
  top: ReaderPlace | undefined;
  focusVisible: boolean;
}

// Lines of the details from which the last one can hold hints.
const MIN_HINTED_LINES = 5;

export function presentDetail(detail: Detail): Detail {
  if (!detail.sections.some(section => section.retry)) return detail;
  const key = "Press " + keyLabel("refresh");
  const sections = detail.sections.map(section => section.retry
    ? { ...section, body: section.retry === "sentence" ? key + " to retry." : key }
    : section);
  return { ...detail, sections };
}

function content(screen: Screen, paneWidth: number, height: number, theme: Theme, label: string | undefined, titleShown: boolean, browsing: Browsing | undefined) {
  const { page, review, choice } = screen;
  const diagnosis = screen.menu?.diagnosis;
  const width = diagnosis ? paneWidth : Math.min(READING_WIDTH, paneWidth);
  const source = diagnosis?.detail ?? screen.detail;
  const detail = source && presentDetail(tabDetail(page, source));
  const tab = !diagnosis && activeLayer(screen).kind === "reader" && activeTab(page, detail);
  const current = page.list.rows[page.index];
  const pinned: string[] = [];
  const targets: { target: Target; start: number; end: number }[] = [];
  const lines: string[] = [];
  const hinted = browsing && !browsing.below && browsing.hints.length > 0 && height >= MIN_HINTED_LINES;
  if (hinted) height--;
  const reader = diagnosis?.reader ?? page.reader;
  const focus = focusedSection(reader, detail);
  let focusLine: number | undefined;
  let focusEnd: number | undefined;
  // Where each section of the reader starts. A continuation row moves down as its section grows, so it holds no place.
  const places = new Map<string, number>();
  const drawnSections = new Map<string, number>();
  const wrap = (text: string) => wrapTextWithAnsi(plain(text), width);
  const wrapOne = (text: string) => wrap(oneLine(text));
  const wrapStyledPath = (value: string) => {
    if (visibleWidth(value) <= width) return [value];
    return wrapTextWithAnsi(value, width - PATH_INDENT.length).map((line, i) => (i ? PATH_INDENT : "") + line);
  };
  const wrapPath = (text: string) => wrapStyledPath(plain(text));
  const heading = (text: string) => theme.bold(theme.fg("accent", text));
  function showPreview(preview: Preview, sections: Detail["sections"]) {
    (height >= 2 ? pinned : lines).push(theme.fg("accent", theme.bold(previewHeading(preview, width))));
    const drawn = drawPreview(theme, preview, width, screen.frame);
    targets.push(...drawn.targets.map(({ target, start, end }) => ({ target, start: start + lines.length, end: end + lines.length })));
    lines.push(...drawn.lines);
    const rest = sections.filter(section => section.fact === undefined || !drawn.whole.has(section.fact));
    if (rest.length || !drawn.titleWhole) lines.push(theme.fg("borderMuted", "─".repeat(width)));
    if (!drawn.titleWhole) lines.push(...wrapOne(preview.title).map(s => theme.bold(s)));
    showSections(rest);
  }
  function showIdentity(row: Row) {
    const task = detail?.record?.task;
    const state = chipText(task ? statusChip(displayStatus({ type: task.type_, status: task.status, resolution: task.resolution, disposition: task.disposition })) : { ...row.chip, rounds: undefined });
    const identity = [row.id, state, label ?? projectName(row.project)].filter(Boolean).join("  ·  ");
    if (!PROJECT_LIST_ROWS.includes(row.target.kind)) {
      const metadata = wrapOne(identity);
      if (height >= 2) pinned.push(theme.fg("accent", metadata[0]));
      lines.push(...metadata.slice(pinned.length).map(s => theme.fg("muted", s)));
    }
    const title = task?.title ?? row.title;
    if (!titleShown || title !== row.title || row.target.kind === "project" || row.target.kind === "file") lines.push(...(row.target.kind === "project" ? wrapPath(title) : wrapOne(title)).map(s => theme.bold(s)));
    if (!PROJECT_LIST_ROWS.includes(row.target.kind) && (choice !== undefined || page.expanded || label?.includes("/"))) {
      const path = wrapPath(row.project).map(s => theme.fg("muted", s));
      if (choice !== undefined && path.length + pinned.length + 1 < height) pinned.push(...path);
      else lines.push(...path);
    }
  }
  function showSections(sections: Detail["sections"]) {
    const labelWidth = Math.max(0, ...sections.filter(s => !s.markdown && !s.heading && s.open?.kind !== "link").map(s => visibleWidth(s.label)));
    const indices = new Map(readerLinks(detail).map((link, index) => [link, index]));
    const narrow = width < NARROW_READER;
    const indent = narrow ? " " : "  ";
    const margin = " ".repeat(ROW_MARGIN);
    const now = screen.now ?? new Date();
    let record = sections[0];
    for (const [index, section] of sections.entries()) {
      if (tab && section.log ? lines.length : section.markdown) lines.push("");
      if (section.page !== "revisions" || section.key !== undefined) record = section;
      // Extra fields of a paged record use the line offset from its keyed section.
      if (section.open?.kind !== "more" && (!section.page || section.key !== undefined)) {
        const name = section.key ?? JSON.stringify([section.page, section.label, section.heading ? "" : section.body]);
        const nth = drawnSections.get(name) ?? 0;
        drawnSections.set(name, nth + 1);
        places.set(name + nth, lines.length);
      }
      const focused = page.expanded && choice === undefined && focus === record;
      const start = lines.length;
      if (focused && section === focus) focusLine = start;
      if (section.open?.kind === "more") {
        const line = moreLine(theme, width, false, screen.readerLoading === section.open.page, 0);
        lines.push(focused ? plain(line).slice(ROW_MARGIN).trimEnd() : line);
        if (focused) focusEnd = lines.length;
        targets.push({ target: { kind: "link", index: indices.get(section.open)! }, start, end: lines.length });
        continue;
      }
      if (tab && (section.file || section.log)) {
        const state = { selected: focused, context: false };
        if (section.file) {
          const row = fileLines(section.file, width);
          for (const spans of row.lines) lines.push(paintRow(theme, spans, paneWidth, state, screen.frame));
        } else {
          const log = section.log!;
          const title = [log.recordedAt && clockLabel(log.recordedAt), oneLine(actorLabel(log.author))].filter(Boolean).join("  ");
          const room = width - ROW_MARGIN;
          const body = prose(plain(section.body), room, theme);
          const entry = [...wrapTextWithAnsi(title, room).map(line => theme.bold(line)), ...body];
          if (log.artifact) entry.push(...wrapTextWithAnsi("Pinned file  " + oneLine(log.artifact.name), room));
          for (const line of entry) lines.push(focused ? selectedLine(theme, plain(line), paneWidth) : margin + line);
        }
        if (focused) focusEnd = lines.length;
        targets.push({ target: { kind: "entry", index }, start, end: lines.length });
        continue;
      }
      if (section.heading) {
        const target = diagnosis && index === 0 && height > 1 ? pinned : lines;
        target.push(heading(section.label) + " " + theme.fg("muted", section.body));
        continue;
      }
      const shownChip = section.chip && framed(section.chip, screen.frame);
      const text = shownChip ? chipColour(theme, shownChip, chipText(shownChip), screen.frame) : section.markdown ? plain(section.body) : oneLine(section.body);
      const gutter = page.expanded && record.key !== undefined ? margin : "";
      const room = width - gutter.length;
      const put = (line: string) => lines.push(focused ? line : gutter + line);
      const muted = (line: string) => focused ? line : theme.fg("muted", line);
      if (section.note) {
        const { author, recordedAt } = section.note;
        const age = recordedAt && Number.isFinite(Date.parse(recordedAt)) ? ageLabel(recordedAt, now, narrow ? "compact" : undefined) : "";
        const name = cell(actorLabel(author), room - (age ? visibleWidth(age) + (narrow ? 3 : 2) : 0));
        const gap = narrow ? " · " : " ".repeat(room - visibleWidth(name + age));
        put(theme.bold(name) + (age ? muted(gap + age) : ""));
        for (const line of prose(text, room - indent.length, theme)) put(indent + (focused ? plain(line) : line));
      } else if (section.open?.kind === "link") {
        const id = oneLine(section.open.id);
        const relation = section.label;
        if (visibleWidth(id + " · " + relation) <= room) put(theme.bold(id) + muted(" · " + relation));
        else {
          for (const line of wrapTextWithAnsi(id, room)) put(theme.bold(line));
          put(muted(relation));
        }
        const cells = room - indent.length;
        const title = wrapTextWithAnsi(oneLine(section.open.title), cells);
        if (title.length > LINK_TITLE_LINES) title[LINK_TITLE_LINES - 1] = cell(title[LINK_TITLE_LINES - 1].trimEnd() + "…", cells);
        for (const line of title.slice(0, LINK_TITLE_LINES)) put(indent + line);
      } else if (section.markdown) {
        if (section.label) put(focused ? section.label : heading(section.label));
        for (const line of prose(text, room, theme)) put(focused ? plain(line) : line);
      } else {
        const label = section.label ? section.label.padEnd(labelWidth) + "  " : "";
        const prefix = focused || !label ? label : theme.fg("muted", label);
        if (section.location) lines.push(...wrapStyledPath(prefix + text));
        else {
          const stacked = section.open && visibleWidth(prefix + section.open.id) > room;
          const hanging = " ".repeat(stacked ? 0 : visibleWidth(prefix));
          const parts = wrapTextWithAnsi(text, Math.max(1, room - hanging.length));
          if (stacked) parts.unshift("");
          for (const part of parts) {
            const line = (lines.length === start ? prefix : hanging) + part;
            put(line);
          }
        }
      }
      if (focused) focusEnd = lines.length;
      if (section.open) targets.push({ target: { kind: "link", index: indices.get(section.open)! }, start, end: lines.length });
    }
  }
  function showOptions() {
    const record = detail?.record?.task;
    for (const [i, option] of (detail?.record?.options ?? []).entries()) {
      const selected = i === choice;
      const prefix = (selected ? "▸ " : "  ") + (i + 1) + "  ";
      const start = lines.length;
      const mark = record ? optionMark(record, i) : "";
      const text = mark ? oneLine(option) + "   " + mark : oneLine(option);
      for (const part of wrapTextWithAnsi(text, width - prefix.length)) {
        const line = (lines.length === start ? prefix : " ".repeat(prefix.length)) + part;
        lines.push(selected ? heading(line) : line);
      }
      targets.push({ target: { kind: "choice", index: i }, start, end: lines.length });
      if (selected) {
        focusLine = start;
        focusEnd = lines.length;
      }
    }
  }
  if (diagnosis) showSections(detail!.sections);
  else if (review) {
    lines.push(heading("Review"));
    if (review.draft?.action !== "Register project") lines.push(...wrapPath(review.project));
    if (review.id && review.draft?.task) lines.push(...wrapOne(review.id));
    for (const value of review.review) lines.push(...(value.includes(review.project) ? wrapPath(value) : wrap(value)));
  } else if (current && current.target.kind !== "more") {
    const open = screen.recordHints?.[0];
    const preview = browsing && previewOf({ now: screen.now, row: current, detail, project: label ?? projectName(current.project), loading: screen.busy, rows: browsing.rows,
      below: browsing.below, open: open === undefined ? undefined : { ...parts(screen.footer[open], true), index: open } });
    if (preview) showPreview(preview, detail?.sections ?? []);
    else {
      if (!tab) showIdentity(current);
      else if (tab.label === "Work") {
        const title = detail!.record!.task.title;
        if (!titleShown) {
          lines.push(...wrapOne(title).map(s => theme.bold(s)));
        }
        lines.push(...wrapPath(current.project).map(s => theme.fg("muted", s)));
        if (tab.sections.length && !tab.sections[0].markdown) lines.push("");
      } else if (!tab.sections.length) lines.push(theme.fg("muted", EMPTY_TAB[tab.label]));
      showSections(detail?.sections ?? []);
      showOptions();
    }
    if (screen.form?.stale) lines.push(...wrap("Changed elsewhere · compare with the current record before editing"));
  }
  if (!current && !lines.length && page.list.unreadable?.length && browsing?.diagnosis) {
    const [item] = page.list.unreadable;
    lines.push(...wrap(item.headline), ...wrap(item.message));
    if (item.fix) lines.push(...wrap(item.fix));
    lines.push(keyLabel("refresh") + " retry");
  }
  if (!current && !lines.length && !page.list.unreadable?.length && !page.list.failed) lines.push(theme.fg("muted", screen.busy ? "Loading…" : !screen.online && !page.list.pages ? "No data loaded yet." : page.route.view === "Search" && !page.route.query
    ? "Press " + keyLabel("search") + " to search" : page.route.view === "Search" ? NO_MATCH : page.route.view === "Needs you" ? NOTHING_NEEDS_YOU : "No items in this view"));
  return { total: pinned.length + lines.length, window };

  function window(roomHeight: number) {
    const available = hinted ? roomHeight - 1 : roomHeight;
    if (available <= 0) return { lines: [], targets: [], offset: 0, pinned: 0, hinted: false };
    // A stacked preview can shrink to one line after measurement. Its heading then scrolls with the text.
    if (available === 1 && pinned.length) {
      lines.unshift(pinned.pop()!);
      for (const [key, at] of places) places.set(key, at + 1);
      for (const range of targets) {
        range.start++;
        range.end++;
      }
    }
    const room = available - pinned.length;
    const held = reader.restoreTop && places.get(reader.restoreTop.section);
    let scroll = held === undefined ? reader.scroll : held + reader.restoreTop!.offset;
    const entries = tab && (tab.label === "Log" || tab.label === "Files");
    const focusShown = () => focusLine !== undefined && focusEnd !== undefined && focusLine < scroll + room && focusEnd > scroll;
    if (reader.revealFocus && focusLine !== undefined && !(reader.revealFocus === "keep" && focusShown())) {
      const end = focusEnd ?? focusLine + 1;
      const fromBelow = reader.revealFocus === "end" || (reader.revealFocus === "keep" && end <= scroll);
      if (fromBelow && reader.tab === "Log" && end - focusLine > room) scroll = end - room;
      else scroll = Math.min(focusLine, Math.max(scroll, Math.min(end, focusLine + room) - room));
    }
    scroll = Math.max(0, Math.min(scroll, lines.length - room));
    const first = [...places].filter(([, start]) => start <= scroll).at(-1);
    const placement: ReaderPlacement = {
      viewport: { room, total: lines.length, start: focusLine, end: focusEnd, entries: entries ? targets : [] },
      scroll, focusVisible: focusShown(), top: first && { section: first[0], offset: scroll - first[1] },
    };
    const visible = lines.slice(scroll, scroll + room);
    for (const [i, line] of visible.entries()) {
      const selected = choice === undefined && !focus?.file && !focus?.log && focusLine !== undefined && focusEnd !== undefined &&
        scroll + i >= focusLine && scroll + i < focusEnd;
      const clipped = !tab && i === room - 1 && scroll + room < lines.length;
      if (selected) visible[i] = selectedLine(theme, clipped ? truncateToWidth(line, width - ROW_MARGIN - 2, "…") + " ↓" : line, paneWidth);
      else if (clipped) visible[i] = truncateToWidth(line, width - 2, "…") + theme.fg("dim", " ↓");
    }
    return { lines: [...pinned, ...visible], targets, offset: pinned.length - scroll, pinned: pinned.length, hinted, placement };
  }
}

function keyHelp(state: NonNullable<Screen["keysHelp"]>, theme: Theme, columns: number, height: number) {
  const split = columns >= 100;
  const width = split ? Math.floor((columns - 6) / 2) : columns - 4;
  const sides: string[][] = [[], []];
  let previous = "";
  for (const { group, key, label } of helpRows) {
    const lines = sides[split && group !== "Views" && group !== "Lists" ? 1 : 0];
    if (previous !== group) lines.push(theme.bold(group));
    previous = group;
    const chord = theme.fg("accent", theme.bold(key));
    lines.push(...wrapTextWithAnsi(chord + " " + theme.fg("muted", label), width));
  }
  const total = Math.max(...sides.map(lines => lines.length));
  const scroll = Math.max(0, Math.min(state.scroll, total - height + 1));
  const lines = [theme.bold("Keys")];
  for (let i = scroll; lines.length < height; i++) {
    const left = sides[0][i] ?? "";
    lines.push(split ? truncateToWidth(left, width, "", true) + "  " + (sides[1][i] ?? "") : left);
  }
  return { lines, scroll };
}

function actionMenu(menu: NonNullable<Screen["menu"]>, theme: Theme, width: number, height: number) {
  const { items, index } = menu;
  const title = menu.title ?? "Actions  ·  " + (index + 1) + "/" + items.length;
  const header = height > 1 ? [theme.bold(title)] : [];
  const capacity = height - header.length;
  const anchor = capacity > 1 && items[index + 1]?.more ? index + 1 : index;
  const start = menu.top === undefined ? windowStart(anchor, items.length, capacity)
    : Math.max(0, anchor - capacity + 1, Math.min(menu.top, index, items.length - capacity));
  const keys = items.map(item => item.key);
  const size = Math.max(0, ...keys.map(key => visibleWidth(key)));
  const lines = items.slice(start, start + height - header.length).map((item, i) => {
    const selected = i + start === index;
    if (item.more) return moreLine(theme, width, selected, !!menu.loading, 0);
    const key = keys[start + i];
    const chord = key + " ".repeat(size - visibleWidth(key));
    const label = cell(item.label, width - size - 4);
    const space = width - size - visibleWidth(label) - 4;
    const group = visibleWidth(item.group) + 2 <= space ? " ".repeat(space - visibleWidth(item.group)) + item.group : "";
    return selected
      ? selectedLine(theme, theme.bold(chord + "  " + label + group), width)
      : "  " + theme.fg("accent", theme.bold(chord)) + "  " + label + theme.fg("muted", group);
  });
  return { lines: [...header, ...lines], first: start, offset: header.length };
}

function shortcuts(hints: Hint[], width: number, height: number, theme: Theme, segmentShown: boolean, actions?: "notice" | "footer") {
  const controls: StripCell[][] = [];
  const lines = fit(hints, width, height, segmentShown, actions).map(row => {
    const cells: StripCell[] = [];
    let line = "";
    for (const { index, key, label, x } of row) {
      if (x) line += theme.fg("borderMuted", x - visibleWidth(line) === 2 ? "  " : " · ");
      cells.push({ x: 2 + x, width: visibleWidth(key + " " + label), target: { kind: "hint", index } });
      line += theme.fg("accent", theme.bold(key)) + " " + theme.fg("muted", label);
    }
    controls.push(cells);
    return line;
  });
  return { lines, controls };
}

export function fits(columns: number, rows: number) {
  return columns >= 24 && rows >= 8;
}

// From this pane width on the details stand beside the list, below it they stand under the list.
const SPLIT_WIDTH = 100;
const MIN_SPLIT_ROWS = 2;
// Content rows below which the list has no room for details under it.
const MIN_STACKED_ROWS = 5;
const DETAIL_SHARE = 3;
const MIN_DETAIL_WIDTH = 38;
const MAX_DETAIL_WIDTH = 60;

// Columns of the details beside a list, of the `inner` columns the two share.
export function detailColumns(inner: number): number {
  return Math.min(MAX_DETAIL_WIDTH, Math.max(MIN_DETAIL_WIDTH, Math.round(inner / DETAIL_SHARE)));
}

// The line above the footer that reports a failure, a result or what the list leaves out.
function noticeText({ message, page: { list } }: Pick<Screen, "message" | "page">): string {
  const collapsed = list.rows.some(item => item.target.kind === "unavailable");
  const unavailable = list.unavailableProjects && !collapsed ? [UNAVAILABLE_PROJECTS_LABEL + list.unavailableProjects] : [];
  return message || [...unavailable, ...list.warnings].join(" · ");
}

const footerRows = (rows: number) => rows >= TALL_FOOTER_ROWS ? 2 : 1;

interface Notice {
  text: string;
  key?: "refresh" | "more";
  label?: string;
}

function inboxLine(screen: Screen, width: number, theme: Theme, controls: StripCell[]) {
  const { count, stale } = screen.inbox!;
  const project = screen.page.route.project!;
  const dot = theme.fg("borderMuted", " · ");
  const action = contentHint(theme, "actions", "Actions");
  const summary = "Inbox skipped " + counted(count, "project") + (stale ? " · stale" : "");
  if (visibleWidth(summary + dot + action) > width) {
    const compact = `Inbox${stale ? " stale" : ""} · ${count} skipped`;
    return theme.fg("warning", cell(visibleWidth(summary) <= width ? summary : compact, width));
  }
  let line = theme.fg("warning", summary);
  if (!stale) {
    const label = shortestSuffixes([...screen.registered, project]).get(project)!;
    const sync = "Sync continued for " + oneLine(label).replace(/[\p{Cf}\u2028\u2029]/gu, " ");
    if (visibleWidth(line + dot + sync + dot + action) <= width) line += dot + theme.fg("muted", sync);
  }
  line += dot;
  const index = screen.footer.findIndex(item => item.id === "actions");
  if (index !== -1) controls.push({ x: 2 + visibleWidth(line), width: visibleWidth(action), target: { kind: "hint", index } });
  return line + action;
}

function noticeLine(screen: Screen, message: string, retry: boolean, activity: boolean, width: number, theme: Theme,
  controls: StripCell[], browsing: boolean) {
  const { list } = screen.page;
  const failure = message && screen.pageFailure !== undefined;
  const separator = " · ";
  const size = (part: Notice) => visibleWidth(part.text) + (part.key ? visibleWidth(separator + keyLabel(part.key) + (part.label ? " " + part.label : "")) : 0);
  const parts: Notice[] = [];
  const more: Notice = { text: "Load more failed", key: "more", label: "retry" };
  const project: Notice = { text: UNAVAILABLE_PROJECTS_LABEL + list.unavailableProjects, key: "refresh", label: "retry" };
  const fresh: Notice = { text: "New activity", key: "refresh", label: "refresh" };
  if (failure) parts.push(more);
  if (retry) parts.push(project);
  if (activity) parts.push(fresh);
  const fits = () => parts.reduce((total, part) => total + size(part) + separator.length, -separator.length) <= width;
  if (retry && !fits()) project.text = "Unreadable";
  if (failure && !fits()) {
    more.text = "Page failed";
    more.label = "";
  }
  if (activity && !fits()) fresh.label = "";
  if (retry && !fits()) project.label = "";
  if (retry && !fits()) project.text = "!";
  if (failure && activity && !fits()) parts.pop();
  if (!failure && retry && activity && !fits()) project.key = undefined;
  const tight = !fits();
  const extra = failure ? [...new Set([screen.pageFailure, screen.refreshFailure].filter(Boolean))].join(separator)
    : retry ? screen.message || list.warnings.join(separator) : message;
  const dot = theme.fg("borderMuted", separator);
  let line = "";
  for (const part of parts) {
    if (line) line += tight ? "  " : dot;
    line += theme.fg(part === fresh ? "accent" : "warning", part.text);
    if (part.key) {
      line += part === project && tight ? " " : dot;
      const text = contentHint(theme, part.key, part.label ?? "");
      if (part.key === "more" || browsing) controls.push({ x: 2 + visibleWidth(line), width: visibleWidth(text), target: { kind: part.key } });
      line += text;
    }
  }
  const room = width - visibleWidth(line) - (line ? separator.length : 0);
  if (extra && room > 0) line += (line ? dot : "") + theme.fg("warning", cell(extra, room));
  return line;
}

type ListChrome = Pick<Screen, "message" | "page" | "pageFailure" | "inbox">;

// The selected record and its heading come first. Notices share a line before taking space from them.
function layoutListChrome(screen: ListChrome, columns: number, rows: number, browsing: boolean, inspecting: boolean) {
  const { page } = screen;
  const body = rows - FRAME_ROWS - BAR_ROWS - (rows >= RULED_ROWS ? RULES : 0) - footerRows(rows);
  const minimum = browsing ? selectionMin(page) : inspecting ? 2 : 0;
  const message = screen.pageFailure || noticeText(screen);
  const inbox = !message && screen.inbox && !(page.list.unavailableProjects && page.list.unreadable?.length);
  const notices = Math.min(Number(!!message || !!inbox) + Number(!!page.newActivity), Math.max(0, body - minimum));
  const height = body - notices;
  const details = height >= (columns >= SPLIT_WIDTH ? MIN_SPLIT_ROWS : MIN_STACKED_ROWS);
  function stackedHeight(available: number, natural: number) {
    const reserve = Math.min(Math.max(1, natural), Math.max(2, Math.floor(available / 3)));
    const calm = page.list.calm && !page.top ? 1 : 0;
    return Math.max(minimum + calm, available - 1 - reserve);
  }
  return { message, notices, height, details, stackedHeight, showInbox: inbox && notices > Number(!!page.newActivity) };
}

export function roomForDetails(screen: ListChrome, columns: number, rows: number): boolean {
  return layoutListChrome(screen, columns, rows, true, false).details;
}

// The scope bar's targets take the border above it too, the view bar's the rule below it and the last footer row's the border below it.
const SCOPE_BAR_TOP = 0;
const VIEW_BAR_TOP = 2;
const BORDERED_BAR_HEIGHT = 2;
// From this pane height on, rules separate the header and the footer from the content.
const RULED_ROWS = 14;
const RULES = 2;
// From this pane height on, the footer may take two rows.
const TALL_FOOTER_ROWS = 12;
// The top and bottom border, and the scope and view bars.
const FRAME_ROWS = 2;
const BAR_ROWS = 2;

// A part of the scope bar: a project tab, or the mark that counts the tabs left out, which has no index and an empty suffix.
interface ScopeEntry {
  text: string;
  suffix: string;
  index?: number;
}

interface ScopeTab extends ScopeEntry {
  name: string;
}

function scopeTabs(screen: Screen, width: number, columns: number, state: string, theme: Theme, hits: Hit[], modal: boolean) {
  const tabs = screen.projects;
  const active = tabs.indexOf(screen.page.route.project);
  const canSwitchScope = !modal && tabs.length > 1;
  const pinnedCount = screen.pinnedProject !== undefined && tabs[1] === screen.pinnedProject ? 2 : 1;
  const maximize = keyLabel("maximize");
  const fullButton = "[" + maximize + (screen.presentation === "inline" ? " Maximize]" : " Restore]");
  const shortButton = "[" + maximize + "]";
  const suffixes = shortestSuffixes([...screen.registered, ...tabs.filter((path): path is string => path !== undefined)]);
  const indices = tabs.map((_, i) => i);
  const tabKey = keyLabel("tab");
  const projectHint = tabKey + " project";
  const hintWidth = visibleWidth(TAB_GAP + projectHint);
  const budget = (button: string) => width - visibleWidth(state + button) - 3;
  const marker = (hidden: number[]) => "+" + hidden.length + (hidden.some(i => tabs[i] !== undefined && screen.unreadable.has(tabs[i]!)) ? UNREADABLE_TAB : "");
  const tabEntry = (i: number, allLabel: string): ScopeTab => {
    const path = tabs[i];
    const suffix = path === undefined ? "" : countSuffix(screen.attention[path]);
    const name = path === undefined ? allLabel : cell(suffixes.get(path)!, 18);
    return { text: i === active ? "[" + name + suffix + "]" : name + suffix, index: i, name, suffix };
  };
  const cells = (shown: Set<number>, allLabel: string) => {
    const hiddenLeft = indices.filter(i => !shown.has(i) && i < active);
    const hiddenRight = indices.filter(i => !shown.has(i) && i > active);
    const result: ScopeEntry[] = [];
    let markLeft = hiddenLeft.length > 0;
    for (const i of indices) {
      if (!shown.has(i)) continue;
      if (markLeft && i > hiddenLeft[0]) {
        result.push({ text: marker(hiddenLeft), suffix: "" });
        markLeft = false;
      }
      result.push(tabEntry(i, allLabel));
    }
    if (hiddenRight.length) result.push({ text: marker(hiddenRight), suffix: "" });
    return result;
  };
  const used = (entries: ScopeEntry[]) => visibleWidth(entries.map(entry => entry.text).join(TAB_GAP));
  const fullHint = tabs.length > 1 && !taskTabsOwnKey(screen.page, screen.detail, screen.busy);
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
  function paint(prefix: string, entries: ScopeEntry[], reserveHint: boolean, button: string) {
    let title = theme.bold(prefix);
    const controls: StripCell[] = [];
    entries.forEach(({ text, index, suffix }, i) => {
      if (i) title += TAB_GAP;
      const x = 2 + visibleWidth(title);
      const w = visibleWidth(text);
      controls.push({ x, width: w, target: !canSwitchScope || index === active ? undefined : index === undefined ? { kind: "projects" } : { kind: "scope", index } });
      title += index === active ? theme.fg("accent", theme.bold(text)) : paintCount(theme, text, suffix);
    });
    if (reserveHint) {
      if (canSwitchScope) controls.push({ x: 2 + visibleWidth(title + TAB_GAP), width: visibleWidth(projectHint),
        target: { kind: "scope", index: (active + 1) % tabs.length } });
      title += canSwitchScope ? TAB_GAP + theme.fg("accent", theme.bold(tabKey)) + theme.fg("muted", " project") : " ".repeat(hintWidth);
    }
    controls.push({ x: columns - 2 - visibleWidth(button), width: visibleWidth(button), target: { kind: "maximize" } });
    hits.push(...stripHits(controls, SCOPE_BAR_TOP, BORDERED_BAR_HEIGHT, columns));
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
  const tab = tabEntry(active, "All");
  const inner = room - visibleWidth("[]");
  const text = inner > 0 ? "[" + countedCell(tab.name, tab.suffix, inner) + "]" : cell("[" + tab.name + "]", room);
  return paint("", [{ ...tab, text }], false, shortButton);
}

function fileCounts(list: List, detail: Detail | undefined) {
  let stored = 0, linked = 0;
  for (const { target } of list.rows) {
    if (target.kind !== "file") continue;
    const file = target.file.revision === undefined ? detail?.file : target.file;
    if (!file) return "";
    if (file.source === "stored") stored++;
    if (file.source === "linked") linked++;
  }
  const suffix = list.pages?.files?.nextCursor ? "+" : "";
  return "Stored " + stored + suffix + " · Linked " + linked + suffix;
}

function viewBar(screen: Screen, width: number, columns: number, height: number, theme: Theme, hits: Hit[], modal: boolean) {
  const { route, list } = screen.page;
  const { view, project } = route;
  const tabs = viewTabs(project);
  const active = view === "Files" && route.pinned ? -1 : tabs.indexOf(view);
  const scope = project ?? ALL_PROJECTS_KEY;
  const counted: Partial<Record<View, string>> = project !== undefined && screen.unreadable.has(project) ? {}
    : { "Needs you": screen.attention[scope], Decisions: screen.decisions[scope] };
  const suffixes = tabs.map(tab => countSuffix(counted[tab]));
  const shortcut = (i: number) => keyLabel(viewKeys[i]);
  const name = (i: number, short: boolean) => shortcut(i) + " " + (short ? tabs[i] : viewLabel(tabs[i], project));
  const label = (i: number, short: boolean) => name(i, short) + suffixes[i];
  const tabCells = (short: boolean, digits: boolean) => tabs.map((_, i) => i === active ? "[" + label(i, short) + "]" : digits ? shortcut(i) : label(i, short));
  const { items: segments, active: activeSegment } = routeSegments(route) ?? { items: [], active: -1 };
  const counts: Partial<Record<(typeof segments)[number]["value"], number>> | undefined = view === "Tasks" ? undefined : list.counts;
  const filters = filterLabels(route);
  const visibility = view === "Search" ? filters.find(text => /^(closed |archived )/.test(text))! : "";
  const searchEnd = route.query ? matchCount(list.rows.filter(item => item.target.kind !== "more").length, list.pages?.search?.nextCursor !== undefined) : "";
  const descriptor = view === "Timeline" ? [timeZoneName(), ...filters].join(" · ") : view === "Search"
    ? ["Search", route.query, ...filters, searchEnd].filter(Boolean).join(" · ")
    : view === "Files" ? [project ? "" : "Files", list.rows.length ? fileCounts(list, screen.detail) : ""].filter(Boolean).join(" · ")
    : view === "Projects" && active < 0 ? "All projects" : "";
  const tabSize = (cells: string[]) => visibleWidth(cells.join(TAB_GAP));
  const cycleLabel = keyLabel("segment") + "/" + keyLabel("prevSegment");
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
    if (view === "Files" && visibleWidth(descriptor) > room) return "";
    if (view !== "Search" || visibleWidth(descriptor) <= room) return cell(descriptor, room);
    const required = "Search · " + visibility;
    if (visibleWidth(required) > room) return undefined;
    const end = " · " + searchEnd;
    const withCount = searchEnd && visibleWidth(required + end) <= room;
    const spare = room - visibleWidth(required) - (withCount ? visibleWidth(end) : 0) - 3;
    return "Search · " + (route.query && spare > 0 ? cell(route.query, spare) + " · " : "") + visibility + (withCount ? end : "");
  }
  function paint(left: string[], right: Strip, collapsed = false) {
    let navigation = "";
    const controls: StripCell[] = [];
    left.forEach((text, i) => {
      if (i && !collapsed) navigation += TAB_GAP;
      const x = 2 + visibleWidth(navigation);
      const w = visibleWidth(text);
      if (!collapsed) controls.push({ x, width: w, target: i === active ? undefined : { kind: "tab", index: i } });
      else if (i === 0) controls.push({ x, width: w, target: { kind: "tab", index: active < 0 ? tabs.length - 1 : cycle(active, -1, tabs.length) } });
      // The label and the arrow after it are one control.
      else if (i === 1) controls.push({ x, width: w + visibleWidth(left[2]), target: { kind: "tab", index: cycle(active, 1, tabs.length) } });
      navigation += collapsed || i === active ? theme.fg("accent", theme.bold(text)) : paintCount(theme, text, suffixes[i]);
    });
    const text = stripText(right);
    let rx = width - visibleWidth(text);
    const gap = " ".repeat(Math.max(0, rx - visibleWidth(navigation)));
    for (const { text, index } of right.controls) {
      controls.push({ x: 2 + rx, width: visibleWidth(text), target: index === activeSegment ? undefined : { kind: "segment", index } });
      rx += visibleWidth(text + TAB_GAP);
    }
    if (right.next !== undefined) {
      controls.push({ x: 2 + rx + visibleWidth(right.text), width: visibleWidth(cycleLabel), target: { kind: "segment", index: right.next } });
    }
    if (!modal) hits.push(...stripHits(controls, VIEW_BAR_TOP, height, columns));
    return { line: navigation + gap + theme.fg("muted", text), segmentShown: right.next !== undefined };
  }
  const digitTabs = tabCells(true, true);
  const named = tabCells(false, false);
  const candidates = [named, ...(project === undefined ? [tabCells(true, false)] : []), digitTabs];
  for (const left of candidates) for (const cue of [true, false]) {
    const right = strip("full", cue, Infinity);
    const rightWidth = visibleWidth(stripText(right));
    if (tabSize(left) + (rightWidth ? 2 + rightWidth : 0) <= width) return paint(left, right);
  }
  const room = width - tabSize(digitTabs) - 2;
  if (segments.length) {
    for (const mode of ["noInactiveCounts", "active"] as const) for (const cue of [true, false]) {
      const right = strip(mode, cue, Infinity);
      if (visibleWidth(stripText(right)) <= room) return paint(digitTabs, right);
    }
    const right = strip("active", false, room);
    if (visibleWidth(stripText(right)) <= room) return paint(digitTabs, right);
  } else if (tabSize(digitTabs) <= width) {
    const text = compactDescriptor(room);
    if (text !== undefined) return paint(digitTabs, { controls: [], text });
  }
  const singleRoom = Math.max(1, width - 6);
  const collapsed = ["‹  ", active < 0 ? cell(viewLabel(view, project), singleRoom) : countedCell(name(active, true), suffixes[active], singleRoom), "  ›"];
  const remaining = width - visibleWidth(collapsed.join("")) - 2;
  let right = segments.length ? strip("active", false, remaining) : { controls: [], text: compactDescriptor(remaining) ?? "" };
  if (visibleWidth(stripText(right)) > remaining) right = { controls: [], text: "" };
  return paint(collapsed, right, true);
}

const MIN_TASK_HEADER_ROWS = 12;
const EMPTY_TAB = { Decisions: "No decisions.", Files: "No files.", Log: "No log entries yet.", Flow: "No flow events.", Timeline: "No events." };
const SHORT_TAB: Record<TaskTab, string> = { Work: "Wk", Decisions: "Dec", Files: "Fil", Log: "Log", Flow: "Flw", Timeline: "Tml" };

function taskBar(detail: Detail, active: TaskTab, columns: number, y: number, theme: Theme, hits: Hit[]) {
  const tabs = detail.tabs!;
  const index = tabs.findIndex(tab => tab.label === active);
  const width = columns - 4;
  const cells = tabs.map(({ label, count }, i) => ({ label, i, suffix: count === undefined ? "" : " (" + count + ")" }));
  const size = (labels: string[]) => visibleWidth(labels.join(" ")) + 2;
  let names = cells.map(cell => cell.label + cell.suffix);
  if (size(names) > width) names = cells.map(cell => cell.label);
  if (size(names) > width) names = cells.map(cell => SHORT_TAB[cell.label]);
  let entries = names.map((text, i) => ({ text, i }));
  if (size(names) > width) {
    const first = Math.min(Math.max(index - 1, 0), tabs.length - 3);
    entries = entries.slice(first, first + 3);
    if (first) entries.unshift({ text: "‹", i: first - 1 });
    if (first + 3 < tabs.length) entries.push({ text: "›", i: first + 3 });
  }
  const controls: StripCell[] = [];
  let line = "";
  for (const { text, i } of entries) {
    if (line) line += " ";
    const label = i === index ? "[" + text + "]" : text;
    controls.push({ x: 2 + visibleWidth(line), width: visibleWidth(label), target: i === index ? undefined : { kind: "inspector", index: i } });
    line += i === index ? theme.fg("accent", theme.bold(label)) : paintCount(theme, label, cells[i].suffix);
  }
  const key = keyLabel("tab");
  const hint = key + " next tab";
  const gap = width - visibleWidth(line + hint);
  if (gap >= TAB_GAP.length) {
    controls.push({ x: 2 + width - visibleWidth(hint), width: visibleWidth(hint), target: { kind: "inspector", index: cycle(index, 1, tabs.length) } });
    line += " ".repeat(gap) + theme.fg("accent", theme.bold(key)) + theme.fg("muted", " next tab");
  }
  hits.push(...stripHits(controls, y, 1, columns));
  return line;
}

function readerPosition(page: Page, detail: Detail | undefined) {
  if (!page.expanded || !detail) return;
  const selected = focusedSection(page.reader, detail);
  if (!selected?.page) return;
  const group = detail.pages?.[selected.page];
  if (!group) return;
  return formatPosition(selected.position ?? group.items.length, group.items.length, !!group.nextCursor);
}

// Where the drawn rows stand, which the next drawing starts from.
interface Placement {
  list?: { top: number; line: number | undefined };
  reader?: ReaderPlacement;
  menuTop?: number;
  keysScroll?: number;
}

export function render(screen: Screen, theme: Theme, columns: number, rows: number) {
  const placement: Placement = {};
  const hits: Hit[] = [];
  if (!fits(columns, rows)) return { lines: [cell("Ori · enlarge terminal", columns)], hits, placement };
  const width = columns - 4;
  const muted = (text: string) => theme.fg("borderMuted", text);
  const { page, form, review, search, menu } = screen;
  const { route, list, index } = page;
  const count = readerPosition(page, screen.detail) ?? position(list.rows.map(item => item.target.kind === "more"), index);
  const state = !screen.online ? "OFFLINE" : screen.busy ? "Loading…" : count;
  const layer = activeLayer(screen);
  const browsing = layer.kind === "list";
  const filtering = layer.kind === "filters";
  const modal = !browsing && layer.kind !== "reader";
  const { title, button } = scopeTabs(screen, width, columns, state, theme, hits, modal);
  const header = title + " ".repeat(Math.max(0, width - visibleWidth(title) - visibleWidth(state) - 2 - visibleWidth(button)))
    + theme.fg(screen.online ? "muted" : "warning", state) + "  " + theme.fg("accent", button);
  const lines = [header];
  const tab = layer.kind === "reader" && activeTab(page, screen.detail);
  const chrome = layoutListChrome(screen, columns, rows, browsing, !!tab);
  const { message, notices: noticeRows } = chrome;
  let retry = false;
  let segmentShown = false;
  const showBar = rows - noticeRows >= 7 || (!form && !screen.filters && !search);
  if (showBar) {
    const bar = viewBar(screen, width, columns, rows >= RULED_ROWS ? BORDERED_BAR_HEIGHT : 1, theme, hits, modal);
    segmentShown = bar.segmentShown;
    lines.push(bar.line);
  }
  const rule = muted("─".repeat(width));
  if (rows >= RULED_ROWS) lines.push(rule);
  const inboxControls: StripCell[] = [];
  const inbox = chrome.showInbox ? inboxLine(screen, width, theme, inboxControls) : undefined;
  const actionsHint = inboxControls.length ? "notice" : screen.inbox ? "footer" : undefined;
  const hints = shortcuts(screen.footer, width, footerRows(rows), theme, segmentShown, actionsHint);
  let height = chrome.height + Number(!showBar) + footerRows(rows) - hints.lines.length;
  let taskTitleShown = false;
  if (tab) {
    if (rows >= MIN_TASK_HEADER_ROWS && height >= 3) {
      const task = screen.detail!.record!.task;
      const status = chipText(statusChip(displayStatus({ type: task.type_, status: task.status, disposition: task.disposition })));
      const title = cell(task.id + "  ·  " + task.title, width - visibleWidth(status) - 2);
      taskTitleShown = title === oneLine(task.id + "  ·  " + task.title);
      lines.push(theme.fg("accent", theme.bold(title)) + " ".repeat(width - visibleWidth(title + status)) + status);
      height--;
    }
    lines.push(taskBar(screen.detail!, tab.label, columns, lines.length + 1, theme, hits));
    height--;
  }
  hints.controls.forEach((controls, i) => {
    const last = i === hints.lines.length - 1;
    hits.push(...stripHits(controls, rows - 1 - hints.lines.length + i, last ? BORDERED_BAR_HEIGHT : 1, columns));
  });
  const drawnHints = [...inboxControls, ...hints.controls.flat()].map(({ target }) => target);
  const recordHints = (screen.recordHints ?? []).filter(index => !drawnHints.some(target => target?.kind === "hint" && target.index === index));
  const top = lines.length + 1;
  if (layer.kind === "keys") {
    hits.push({ x: 2, y: top, width, height, target: { kind: "keys" } });
    const help = keyHelp(layer.help, theme, columns, height);
    placement.keysScroll = help.scroll;
    lines.push(...help.lines);
  } else if (menu?.diagnosis) {
    hits.push({ x: 2, y: top, width, height, target: { kind: "reader" } });
    const reader = content(screen, width, height, theme, undefined, false, undefined).window(height);
    placement.reader = reader.placement;
    lines.push(...reader.lines);
    while (lines.length < top - 1 + height) lines.push("");
  } else if (menu) {
    const actions = actionMenu(menu, theme, width, height);
    placement.menuTop = actions.first;
    for (let i = actions.offset; i < actions.lines.length; i++) {
      hits.push({ x: 2, y: top + i, width, height: 1, target: { kind: "menu", index: actions.first + i - actions.offset } });
    }
    lines.push(...actions.lines);
    while (lines.length < top - 1 + height) lines.push("");
  } else {
    const facets = searchLabels(route.search);
    const editor = search ? ["Search" + (facets.length ? "  ·  " + facets.join(" · ") : ""), ...search.render(width)] : !review && form ? form.render(width, Math.max(2, height - 1)) : [];
    const available = height - editor.length;
    const projects = projectLabels(list.rows, screen.registered);
    const diagnosis = browsing && !list.rows.length && list.unreadable?.length === 1 && !chrome.details;
    const showList = !diagnosis && (browsing || (filtering && available >= 7)) && (list.rows.length > 0 || !!list.unreadable?.length);
    const beside = columns >= SPLIT_WIDTH && available >= MIN_SPLIT_ROWS;
    const showDetails = filtering || !showList || ((screen.detailsVisible ?? true) && chrome.details);
    const split = showList && showDetails && beside;
    const inner = width - 3;
    const left = split ? inner - detailColumns(inner) : width;
    const project = projects.get(list.rows[index]?.project);
    let unreadableRoom = split || !showDetails ? available : available - 1;
    let stacked: ReturnType<typeof content> | undefined;
    let size: number | ((titleShown: boolean) => number) = showList && (split || !showDetails) ? available : 0;
    if (filtering && showList && !split) {
      const sheetHeight = Math.min(layer.editor.naturalHeight(width), Math.max(4, available - 4));
      size = available - 1 - sheetHeight;
      unreadableRoom = size;
    } else if (showList && showDetails && !split) {
      size = titleShown => {
        stacked = content(screen, width, available, theme, project, titleShown, { rows, below: true, hints: [] });
        return chrome.stackedHeight(available, stacked.total);
      };
    }
    const items = listRows(page, theme, projects, left, size, unreadableRoom, screen.frame, screen.loading);
    retry = !!(showList && list.unreadable?.length && list.unavailableProjects && !items.retry);
    placement.list = items.placement;
    if (browsing) {
      if (items.retry) hits.push(...stripHits([{ x: 2 + items.retry.x, width: items.retry.width, target: { kind: "refresh" } }],
        top + items.retry.y, 1, columns - 1));
      // The list also takes the margin cell beside the border, on both sides when it spans the pane.
      const listHitWidth = split ? left + 1 : left + 2;
      hits.push(...listHits(items.placed, top, listHitWidth, split || !showDetails ? available : undefined));
    }
    if (!showDetails) {
      lines.push(...items.lines);
      while (lines.length < top - 1 + available) lines.push("");
    } else {
      const offset = split ? left + 3 : 0;
      if (filtering && !split && typeof size === "number") while (items.lines.length < size) items.lines.push("");
      const before = split || !items.lines.length ? 0 : items.lines.length + 1;
      const room = available - before;
      const x = offset + 2;
      const y = top + before;
      let panel: string[];
      if (filtering) {
        const sheet = layer.editor.renderPanel(width - offset, room);
        panel = sheet.lines;
        for (const field of sheet.fieldHits) {
          hits.push({ x, y: y + field.y, width: width - offset, height: 1, target: { kind: "field", index: field.index } });
        }
      } else {
        const readerWidth = Math.min(READING_WIDTH, width - offset);
        const reader = (stacked ?? content(screen, width - offset, room, theme, project, tab ? taskTitleShown : items.titleShown,
          browsing ? { rows, below: !split, diagnosis, hints: recordHints } : undefined)).window(room);
        panel = reader.lines;
        placement.reader = reader.placement;
        if (reader.hinted) {
          const row = shortcuts(recordHints.map(index => screen.footer[index]), readerWidth, 1, theme, false);
          while (panel.length < room - 1) panel.push("");
          panel.push(row.lines[0]);
          const controls = row.controls[0].map(({ x: from, width, target }): StripCell =>
            ({ x: from + offset, width, target: target?.kind === "hint" ? { kind: "hint", index: recordHints[target.index] } : undefined }));
          hits.push(...stripHits(controls, y + room - 1, 1, columns));
        }
        for (const range of reader.targets) {
          const { target } = range;
          if (modal && !(layer.kind === "choice" && target.kind !== "link")) continue;
          const start = Math.max(reader.pinned, reader.offset + range.start);
          const end = Math.min(room, reader.offset + range.end);
          if (start < end) hits.push({ x, y: y + start, width: target.kind === "link" || target.kind === "entry" ? width - offset : readerWidth, height: end - start, target });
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
  if (rows >= RULED_ROWS) lines.push(rule);
  function notice(text: string, retry: boolean, activity: boolean) {
    const controls: StripCell[] = [];
    lines.push(noticeLine(screen, text, retry, activity, width, theme, controls, browsing));
    // A content hint stops at the inner margin, one cell before the frame.
    hits.push(...stripHits(controls, lines.length, 1, columns - 1));
  }
  if (inbox) {
    lines.push(inbox);
    hits.push(...stripHits(inboxControls, lines.length, 1, columns - 1));
  } else if (noticeRows) notice(message, retry, noticeRows === 1 && !!page.newActivity);
  if (noticeRows === 2) notice("", false, true);
  const edge = muted("│");
  return {
    hits,
    placement,
    lines: [
      muted("╭" + "─".repeat(columns - 2) + "╮"),
      ...[...lines, ...hints.lines].map(line => edge + " " + truncateToWidth(line, width, "…", true) + " " + edge),
      muted("╰" + "─".repeat(columns - 2) + "╯"),
    ],
  };
}
