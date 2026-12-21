import type { Theme } from "@earendil-works/pi-coding-agent";
import { truncateToWidth, visibleWidth, wrapTextWithAnsi, type Input } from "@earendil-works/pi-tui";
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
}

export interface Screen {
  page: Page;
  busy: boolean;
  online: boolean;
  detail?: Detail;
  form?: Form;
  choice?: number;
  search?: Input;
  review?: Submission;
  message: string;
  hints: string[];
  help: boolean;
}

function plain(text: string) {
  return text.replace(/[\x00-\x09\x0b-\x1f\x7f-\x9f]/g, " ");
}

function cell(text: string, width: number) {
  return truncateToWidth(plain(text).replaceAll("\n", " "), Math.max(1, width), "…", true);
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

function listLine(item: Row, width: number, selected: boolean, project: string) {
  const indent = "  ".repeat(Math.min(item.depth, 4));
  const label = (selected ? "▌ " : "  ") + indent;
  if (item.target.kind === "project") return label + item.title;
  const who = width < 66 ? [project, item.id, item.state].filter(Boolean).join("  ")
    : [cell(project, 14), cell(item.id, 14), cell(item.state, 12)].join(" ");
  return label + who + "  " + item.title;
}

function content(screen: Screen, width: number, height: number, theme: Theme, label: string | undefined) {
  const { page, detail, review, choice } = screen;
  const current = page.list.rows[page.index];
  const pinned: string[] = [];
  const lines: string[] = [];
  const add = (text: string) => {
    for (const part of plain(text).split("\n")) lines.push(...wrapTextWithAnsi(part, width));
  };
  if (review) {
    add("Review  ·  " + review.project + "  " + (review.id ?? ""));
    review.review.forEach(add);
  } else if (current) {
    if (current.target.kind !== "project") {
      const task = detail?.record?.task;
      const state = task ? task.resolution ?? task.status : current.state;
      add([label ?? projectName(current.project), current.id, state].filter(Boolean).join("  ") + "  ·  " + (task?.title ?? current.title));
      if (choice !== undefined) {
        const path = wrapTextWithAnsi(plain(current.project), width);
        if (path.length < height) {
          pinned.push(...path.map(part => theme.fg("accent", part)));
          height -= path.length;
        } else add(current.project);
      } else if (page.expanded || label) add(current.project);
    }
    for (const text of detail?.lines ?? []) add(text);
    for (const [index, option] of (detail?.record?.options ?? []).entries()) {
      const start = lines.length;
      add((index === choice ? "▸ " : "  ") + (index + 1) + "  " + option);
      if (index === choice) {
        for (let i = start; i < lines.length; i++) lines[i] = theme.fg("accent", lines[i]);
        if (page.scroll < 0) page.scroll = Math.max(0, start - Math.floor(height / 2));
      }
    }
    if (screen.form?.stale) add("Changed elsewhere · compare with the current record before editing");
  }
  if (!lines.length) lines.push(screen.busy ? "Loading…" : page.route.view === "Search" && !page.route.query
    ? "Press / to search" : "No items in this view");
  page.scroll = Math.max(0, Math.min(page.scroll, lines.length - height));
  const visible = lines.slice(page.scroll, page.scroll + height);
  if (page.scroll + height < lines.length) {
    visible[height - 1] = truncateToWidth(visible[height - 1], width - 2, "…") + theme.fg("dim", " ↓");
  }
  return [...pinned, ...visible];
}

function pack(keys: string[], width: number) {
  const rows: string[] = [];
  for (const key of keys) {
    const last = rows.at(-1);
    if (last && visibleWidth(last + "   " + key) <= width) rows[rows.length - 1] += "   " + key;
    else rows.push(key);
  }
  return rows;
}

function shortcuts(hints: string[], width: number) {
  const full = pack(hints, width);
  if (full.length <= 2) return full;
  const fixed = ["F1 keys", ...hints.filter(hint => hint.startsWith("Esc "))];
  const actions = hints.filter(hint => !fixed.includes(hint));
  const shown: string[] = [];
  for (const hint of actions) {
    const next = pack([...shown, hint, ...fixed], width);
    if (next.length <= 2 && next.every(line => visibleWidth(line) <= width)) shown.push(hint);
  }
  return pack([...shown, ...fixed], width);
}

export function fits(columns: number, rows: number) {
  return columns >= 24 && rows >= 14;
}

export function render(screen: Screen, theme: Theme, columns: number, rows: number): string[] {
  if (!fits(columns, rows)) return [cell("Ori · enlarge terminal", columns)];
  const height = rows - 4;
  const width = columns - 4;
  const accent = (text: string) => theme.fg("accent", text);
  const muted = (text: string) => theme.fg("borderMuted", text);
  const { page, form, review, search } = screen;
  const { route, list, index } = page;
  const view = route.view;
  const count = (list.rows.length ? index + 1 : 0) + "/" + list.rows.length;
  const scope = projectName(route.project ?? (view === "Files" ? route.fileProject : undefined) ?? "");
  const state = !screen.online ? "OFFLINE" : screen.busy ? "Loading…" : count;
  const filter = view === "Tasks" ? route.finished ? "all" : "unfinished"
    : view === "Decisions" ? route.allDecisions ? "all" : "open" : view === "Search" ? route.query : "";
  const title = cell("Ori   " + scope, width - visibleWidth(state) - 1);
  const header = accent(theme.bold(title)) + " " + (screen.online ? state : theme.fg("warning", state));
  const tabs = views.map(tab => tab === view ? "[" + tab + "]" : tab).join("  ");
  const navigation = views.some(tab => tab === view) && visibleWidth(tabs + "  " + filter) <= width
    ? tabs.replace("[" + view + "]", accent("[" + view + "]")) + "  " + plain(filter)
    : accent("‹ " + view + " ›") + "  " + plain(filter);
  if (screen.help) {
    const keys = pack(screen.hints, width);
    return [header, accent("Keys  ·  " + view), ...keys, accent("Esc back")].map(line => truncateToWidth(line, width, "…", true));
  }
  const hintRows = shortcuts(screen.hints, width);
  const message = screen.message || list.warnings.join(" · ");
  const footer = [...(message ? [theme.fg("warning", plain(message))] : []), ...hintRows.map(accent)];
  const rule = muted("─".repeat(width));
  const compact = (form || search) && height - 5 - footer.length < 3;
  const result = compact ? [header, navigation] : [header, navigation, rule];
  const bodyHeight = height - 2 - result.length - footer.length;
  const editor = search ? ["Search", ...search.render(width)] : !review && form ? form.render(width, bodyHeight - 1) : [];
  const available = Math.max(1, bodyHeight - editor.length);
  const labels = projectLabels(list.rows);
  let preview = available;
  if (!page.expanded && !review && list.rows.length && available >= 4) {
    const size = Math.min(list.rows.length, screen.choice !== undefined || form ? 1 : Math.floor(available / 2));
    const top = Math.max(0, Math.min(index - Math.floor(size / 2), list.rows.length - size));
    for (let i = top; i < top + size; i++) {
      const item = list.rows[i];
      const line = cell(listLine(item, width, i === index, labels.get(item.project) ?? projectName(item.project)), width);
      result.push(i === index ? theme.bg("selectedBg", theme.bold(line)) : line);
    }
    result.push(rule);
    preview -= size + 1;
  }
  const current = list.rows[index];
  const label = current && labels.get(current.project);
  const body = content(screen, width, preview, theme, label);
  result.push(...body, ...Array<string>(preview - body.length).fill(""), ...editor.slice(0, Math.max(0, bodyHeight - preview)), ...footer);
  const edge = muted("│");
  return [
    muted("╭" + "─".repeat(columns - 2) + "╮"),
    ...result.map(line => edge + " " + truncateToWidth(line, width, "…", true) + " " + edge),
    muted("╰" + "─".repeat(columns - 2) + "╯"),
  ];
}
