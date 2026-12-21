import type { Theme } from "@earendil-works/pi-coding-agent";
import { Markdown, sliceByColumn, stripTerminalSequences, truncateToWidth, visibleWidth, wrapTextWithAnsi, type Input } from "@earendil-works/pi-tui";
import { projectName, views, type Detail, type List, type Route, type Row } from "./browse.js";
import type { Submission } from "./edit.js";
import type { Form } from "./form.js";

export interface Page {
  route: Route;
  list: List;
  index: number;
  expanded: boolean;
  scroll: number;
  listScroll?: number;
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
  | { kind: "tab" | "row" | "menu" | "choice" | "hint" | "scope"; index: number }
  | { kind: "maximize" | "list" | "reader" };

export interface Hit {
  x: number;
  y: number;
  width: number;
  height: number;
  target: Target;
}

export interface Screen {
  projects: readonly (string | undefined)[];
  presentation: Presentation;
  page: Page;
  busy: boolean;
  online: boolean;
  detail?: Detail;
  form?: Form;
  choice?: number;
  search?: Input;
  review?: Submission;
  message: string;
  footer: string[];
  menu?: { items: ActionHint[]; index: number };
}

function plain(text: string) {
  return stripTerminalSequences(text).replace(/[\x00-\x09\x0b-\x1f\x7f-\x9f]/g, " ");
}

// Clip before applying theme colours. A reset inside the text breaks the row highlight.
function cell(text: string, width: number) {
  const value = plain(text).replaceAll("\n", " ");
  return visibleWidth(value) <= width ? value : sliceByColumn(value, 0, width - 1, true) + "…";
}

function projectLabels(rows: Row[]) {
  const projects = [...new Set(rows.map(row => row.project))].sort();
  const names = new Map<string, number>();
  const labels = new Map<string, string>();
  const mark = (i: number) => labels.set(projects[i], "#" + (i + 1) + " " + projectName(projects[i]));
  for (const [i, project] of projects.entries()) {
    const short = cell(projectName(project), 14);
    const first = names.get(short);
    if (first === undefined) names.set(short, i);
    else {
      mark(first);
      mark(i);
    }
  }
  return labels;
}

function windowStart(index: number, count: number, size: number) {
  return Math.max(0, Math.min(index - Math.floor(size / 2), count - size));
}

function listRows(page: Page, theme: Theme, labels: Map<string, string>, width: number, height: number, split: boolean) {
  const { index, list } = page;
  const stacked = split && page.route.view !== "Projects";
  const size = Math.min(stacked ? Math.floor(height / 2) : height, list.rows.length);
  const top = windowStart(index, list.rows.length, size);
  const rows = list.rows.slice(top, top + size);
  const idWidth = Math.min(Math.floor(width / 2), Math.max(0, ...rows.map(row => visibleWidth(row.id))));
  const stateWidth = Math.min(width - idWidth - 4, Math.max(0, ...rows.map(row => visibleWidth(row.state))));
  const lines: string[] = [];
  let titleShown = false;
  rows.forEach((item, i) => {
    const selected = top + i === index;
    const paint = (text: string) => selected
      ? theme.bg("selectedBg", theme.fg("text", truncateToWidth("▌ " + text, width, "", true)))
      : "  " + text;
    const id = cell(item.id, idWidth);
    const prefix = idWidth ? id + " ".repeat(idWidth - visibleWidth(id) + 2) : "";
    if (stacked) {
      const state = cell(item.state, stateWidth);
      const room = width - visibleWidth(prefix) - stateWidth - 4;
      const project = room > 1 ? cell(labels.get(item.project) ?? projectName(item.project), room) : "";
      const gap = " ".repeat(width - 2 - visibleWidth(prefix + project + state));
      lines.push(paint(selected ? prefix + project + gap + state
        : theme.fg("muted", prefix + project) + gap + theme.fg("accent", state)));
    }
    const indent = "  ".repeat(Math.min(item.depth, 4));
    const lead = stacked ? "" : prefix;
    const text = cell(indent + item.title, width - visibleWidth(lead) - 2);
    if (selected) titleShown = text === indent + item.title;
    lines.push(paint(selected ? lead + theme.bold(text) : theme.fg("muted", lead) + text));
  });
  return { lines, titleShown, top, size, rowHeight: stacked ? 2 : 1 };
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

function content(screen: Screen, width: number, height: number, theme: Theme, label: string | undefined, titleShown: boolean) {
  const { page, detail, review, choice } = screen;
  const current = page.list.rows[page.index];
  const pinned: string[] = [];
  const choices: { index: number; start: number; end: number }[] = [];
  const lines: string[] = [];
  if (!height) return { lines, choices, offset: 0, pinned: 0 };
  const wrap = (text: string) => wrapTextWithAnsi(plain(text), width);
  const heading = (text: string) => theme.bold(theme.fg("accent", text));
  if (review) {
    lines.push(heading("Review"), ...wrap(review.project + "  " + (review.id ?? "")));
    for (const value of review.review) lines.push(...wrap(value));
  } else if (current) {
    const task = detail?.record?.task;
    const state = task ? task.resolution ?? task.status : current.state;
    const identity = [current.id, state, label ?? projectName(current.project)].filter(Boolean).join("  ·  ");
    if (current.target.kind !== "project") {
      const metadata = wrap(identity);
      if (height >= 2) pinned.push(theme.fg("accent", metadata[0]));
      lines.push(...metadata.slice(pinned.length).map(s => theme.fg("muted", s)));
    }
    const title = task?.title ?? current.title;
    if (!titleShown || title !== current.title) lines.push(...wrap(title).map(s => theme.bold(s)));
    if (choice !== undefined || page.expanded || label) {
      const path = wrap(current.project).map(s => theme.fg("muted", s));
      if (choice !== undefined && path.length + pinned.length + 1 < height) pinned.push(...path);
      else lines.push(...path);
    }
    const sections = detail?.sections ?? [];
    const labelWidth = Math.max(0, ...sections.filter(s => !s.markdown).map(s => visibleWidth(s.label)));
    for (const section of sections) {
      const text = plain(section.body);
      if (section.markdown) {
        lines.push("");
        if (section.label) lines.push(heading(section.label));
        lines.push(...prose(text, width, theme));
      } else {
        const prefix = section.label ? theme.fg("muted", section.label.padEnd(labelWidth) + "  ") : "";
        lines.push(...wrapTextWithAnsi(prefix + text, width));
      }
    }
    for (const [i, option] of (detail?.record?.options ?? []).entries()) {
      const selected = i === choice;
      const prefix = (selected ? "▸ " : "  ") + (i + 1) + "  ";
      const start = lines.length;
      for (const part of wrapTextWithAnsi(plain(option), width - prefix.length)) {
        const line = (lines.length === start ? prefix : " ".repeat(prefix.length)) + part;
        lines.push(selected ? heading(line) : line);
      }
      choices.push({ index: i, start, end: lines.length });
      if (selected && page.scroll < 0) page.scroll = Math.max(0, start - Math.floor((height - pinned.length) / 2));
    }
    if (screen.form?.stale) lines.push(...wrap("Changed elsewhere · compare with the current record before editing"));
  }
  if (!current && !lines.length) lines.push(theme.fg("muted", screen.busy ? "Loading…" : page.route.view === "Search" && !page.route.query
    ? "Press / to search" : "No items in this view"));
  const room = height - pinned.length;
  page.scroll = Math.max(0, Math.min(page.scroll, lines.length - room));
  const visible = lines.slice(page.scroll, page.scroll + room);
  if (page.scroll + room < lines.length) {
    visible[room - 1] = truncateToWidth(visible[room - 1], width - 2, "…") + theme.fg("dim", " ↓");
  }
  return { lines: [...pinned, ...visible], choices, offset: pinned.length - page.scroll, pinned: pinned.length };
}

const keyLabels = new Map([
  ["Enter", "↵"], ["Backspace", "⌫"], ["Left", "←"], ["Right", "→"],
  ["Tab", "⇥"], ["Shift+Tab", "⇤"], ["Shift+P", "⇧P"],
]);

function actionMenu(menu: NonNullable<Screen["menu"]>, theme: Theme, width: number, height: number) {
  const { items, index } = menu;
  const title = "Actions  ·  " + (index + 1) + "/" + items.length;
  const header = height > 1 ? [theme.bold(title)] : [];
  const start = windowStart(index, items.length, height - header.length);
  const keys = items.map(item => keyLabels.get(item.key) ?? item.key);
  const size = Math.max(...keys.map(key => visibleWidth(key)));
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
  for (;;) {
    const result = wrap(false);
    if (result.lines.length <= height) return result;
    const secondary = shown.findLastIndex(({ text }) => !/^(⌃|⎋ |\? )/.test(text));
    if (secondary < 0) return wrap(true);
    shown.splice(secondary, 1);
  }
}

export function fits(columns: number, rows: number) {
  return columns >= 24 && rows >= 8;
}

const SPLIT_WIDTH = 96;
const LIST_WIDTH = 0.37;

function scopeTabs(screen: Screen, width: number, theme: Theme, hits: Hit[], browsing: boolean) {
  const { route } = screen.page;
  const tabs = screen.projects;
  const active = tabs.indexOf(route.project);
  const canSwitch = browsing && tabs.length > 1 && route.view !== "Projects" && route.view !== "Files";
  const prefix = width >= 26 ? "Ori   " : "";
  const hint = canSwitch && width >= 42 ? "  ⇥ project" : "";
  const room = width - prefix.length - hint.length;
  const labels = tabs.map(path => path ? cell(projectName(path), 18) : room >= 22 ? "All Projects" : "All");
  const names = labels.map((name, i) => labels.indexOf(name) === labels.lastIndexOf(name) ? name : "#" + i + " " + name);
  let start = active;
  let end = active + 1;
  let space = room - visibleWidth(names[active]) - 2;
  while (start > 0 && space >= visibleWidth(names[start - 1]) + 2) space -= visibleWidth(names[--start]) + 2;
  while (end < names.length && space >= visibleWidth(names[end]) + 2) space -= visibleWidth(names[end++]) + 2;
  let title = theme.bold(prefix);
  for (let i = start; i < end; i++) {
    if (i !== start) title += "  ";
    if (i === active) title += theme.fg("accent", theme.bold(cell("[" + names[i] + "]", room)));
    else {
      if (canSwitch) hits.push({ x: 2 + visibleWidth(title), y: 1, width: visibleWidth(names[i]), height: 1, target: { kind: "scope", index: i } });
      title += names[i];
    }
  }
  if (hint) hits.push({ x: 4 + visibleWidth(title), y: 1, width: hint.length - 2, height: 1,
    target: { kind: "scope", index: (active + 1) % tabs.length } });
  return title + theme.fg("muted", hint);
}

export function render(screen: Screen, theme: Theme, columns: number, rows: number) {
  const hits: Hit[] = [];
  if (!fits(columns, rows)) return { lines: [cell("Ori · enlarge terminal", columns)], hits };
  const width = columns - 4;
  const muted = (text: string) => theme.fg("borderMuted", text);
  const { page, form, review, search, menu } = screen;
  const { route, list, index } = page;
  const view = route.view;
  const count = (list.rows.length ? index + 1 : 0) + "/" + list.rows.length + (list.nextCursor ? "+" : "");
  const state = !screen.online ? "OFFLINE" : screen.busy ? "Loading…" : count;
  const filter = view === "Tasks" ? route.finished ? "all" : "unfinished"
    : view === "Decisions" ? route.allDecisions ? "all" : "open" : view === "Search" ? route.query : "";
  const size = screen.presentation === "inline" ? "[F4 Maximize]" : "[F4 Restore]";
  const button = width >= visibleWidth(state + size) + 6 ? size : "[F4]";
  const browsing = !page.expanded && !review && !form && !search && !menu && screen.choice === undefined;
  const title = scopeTabs(screen, width - visibleWidth(state + button) - 3, theme, hits, browsing);
  const header = title + " ".repeat(width - visibleWidth(title + state + button) - 2)
    + theme.fg(screen.online ? "muted" : "warning", state) + "  " + theme.fg("accent", button);
  hits.push({ x: columns - 2 - button.length, y: 1, width: button.length, height: 1, target: { kind: "maximize" } });
  const active = views.findIndex(tab => tab === view);
  const tabs = views.map(tab => tab === view ? "[" + tab + "]" : tab);
  const full = active >= 0 && visibleWidth(tabs.join("  ") + "  " + filter) <= width;
  const labels = full ? tabs : ["‹", view, "›"];
  const lines = [header];
  const message = screen.message || list.warnings.join(" · ");
  const notices = [];
  if (message) notices.push(theme.fg("warning", cell(message, width)));
  if (page.newActivity) notices.push(theme.fg("accent", width >= 24 ? "New activity · r refresh" : "New activity · r"));
  if (rows - notices.length >= 7 || (!form && !search)) {
    let navigation = "";
    labels.forEach((tab, i) => {
      if (i) navigation += full ? "  " : " ";
      if (browsing && active >= 0 && (full || i !== 1)) {
        const index = full ? i : (active + i - 1 + views.length) % views.length;
        hits.push({ x: 2 + visibleWidth(navigation), y: 2, width: visibleWidth(tab), height: 1, target: { kind: "tab", index } });
      }
      navigation += !full || i === active ? theme.fg("accent", theme.bold(tab)) : tab;
    });
    lines.push(navigation + theme.fg("muted", "  " + plain(filter)));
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
    const editor = search ? ["Search", ...search.render(width)] : !review && form ? form.render(width, Math.max(2, height - 1)) : [];
    const available = height - editor.length;
    const projects = projectLabels(list.rows);
    const showList = browsing && list.rows.length > 0;
    const split = showList && columns >= SPLIT_WIDTH && available >= 2;
    const left = split ? Math.round((width - 3) * LIST_WIDTH) : width;
    const size = split ? available : showList && available >= 5 ? Math.floor(available / 3) : 0;
    const items = listRows(page, theme, projects, left, size, split);
    for (let i = 0; i < items.size; i++) {
      hits.push({ x: 2, y: top + i * items.rowHeight, width: left, height: items.rowHeight, target: { kind: "row", index: items.top + i } });
    }
    if (split) hits.push({ x: 2, y: top, width: left, height: available, target: { kind: "list" } });
    const offset = split ? left + 3 : 0;
    const before = split || !items.size ? 0 : items.size + 1;
    const room = available - before;
    const readerWidth = Math.min(READING_WIDTH, width - offset);
    const reader = content(screen, readerWidth, room, theme, projects.get(list.rows[index]?.project), items.titleShown);
    const x = offset + 2;
    const y = top + before;
    for (const choice of reader.choices) {
      const start = Math.max(reader.pinned, reader.offset + choice.start);
      const end = Math.min(room, reader.offset + choice.end);
      if (start < end && !form && !search) {
        hits.push({ x, y: y + start, width: readerWidth, height: end - start, target: { kind: "choice", index: choice.index } });
      }
    }
    if (room) hits.push({ x, y, width: width - offset, height: room, target: { kind: "reader" } });
    if (split) {
      for (let i = 0; i < available; i++) {
        lines.push(truncateToWidth(items.lines[i] ?? "", left, "", true) + muted(" │ ") + (reader.lines[i] ?? ""));
      }
    } else {
      if (items.size) lines.push(...items.lines, rule);
      lines.push(...reader.lines);
      while (lines.length < top - 1 + available) lines.push("");
      lines.push(...editor);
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
