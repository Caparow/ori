import { Key, matchesKey, parseKey, visibleWidth, truncateToWidth } from "@earendil-works/pi-tui";

export function normalizeKey(data: string) {
  // The parser does not name the Home and End sequences that tmux sends, which the key matcher knows.
  const key = parseKey(data) ?? (matchesKey(data, Key.home) ? "home" : matchesKey(data, Key.end) ? "end" : undefined);
  // Some terminals report the shift of a capital or a shifted symbol as a modifier.
  const shifted = key?.match(/^shift\+([^0-9])$/)?.[1];
  return shifted ? shifted.toUpperCase() : key;
}

// Named terminal keys, their labels and the input sent by a click.
const terminal = {
  enter: ["Enter", "\r"], backspace: ["Bksp", "\x7f"], escape: ["Esc", "\x1b"],
  left: ["←", "\x1b[D"], right: ["→", "\x1b[C"], up: ["↑", "\x1b[A"], down: ["↓", "\x1b[B"],
  pageUp: ["PgUp", "\x1b[5~"], pageDown: ["PgDn", "\x1b[6~"], home: ["Home", "\x1b[H"], end: ["End", "\x1b[F"],
  tab: ["Tab", "\t"], "shift+tab": ["Shift+Tab", "\x1b[Z"], space: ["Space", " "], delete: ["Del", "\x1b[3~"],
  f1: ["F1", "\x1bOP"], f2: ["F2", "\x1bOQ"], f4: ["F4", "\x1bOS"],
  "ctrl+s": ["Ctrl+S", "\x13"], "ctrl+r": ["Ctrl+R", "\x12"], "ctrl+k": ["Ctrl+K", "\x0b"],
  "ctrl+g": ["Ctrl+G", "\x07"], "ctrl+j": ["Ctrl+J", "\n"], "ctrl+u": ["Ctrl+U", "\x15"],
  "alt+enter": ["Alt+Enter", "\x1b\r"], "shift+enter": ["Shift+Enter", "\x1b[13;2u"],
} as const;

export const KEYS = {
  submit: "ctrl+s", enter: "enter", register: "R", reset: "ctrl+r", more: "]", answer: "w", reopen: "R",
  review: "!", abandon: "d", left: "left", right: "right", nextLink: "}", prevLink: "{", tab: "tab", prevTab: "shift+tab",
  toggle: "space", clearOne: "x", editOption: "e", owner: "o", status: "s", actions: "a", filter: "f", logs: "L",
  clear: "X", edit: "e", note: "c", new: "N", projects: "p", closeTab: "W", segment: "v", prevSegment: "V",
  up: "up", down: "down", pageUp: "pageUp", pageDown: "pageDown", details: "d", search: "/", commands: ":",
  refresh: "r", back: "backspace", leave: "f2", keys: "?", close: "escape", maximize: "f4",
  child: "n", link: "l", move: "m", archive: "x", unlink: "u", log: "L",
  commandsAlt: "ctrl+k", projectsAlt: "P", actionsAlt: "f1", leaveAlt: "ctrl+g",
  downAlt: "j", upAlt: "k", first: "g", last: "G", home: "home", end: "end",
  newlineAlt: "alt+enter", newlineShift: "shift+enter", newlineCtrl: "ctrl+j", deleteLine: "ctrl+u", delete: "delete",
  one: "1", two: "2", three: "3", four: "4", five: "5", six: "6", seven: "7", eight: "8", nine: "9",
} as const;

export type Binding = keyof typeof KEYS;
export const viewKeys = ["one", "two", "three", "four", "five", "six"] as const;
export const optionKeys = [...viewKeys, "seven", "eight", "nine"] as const;

function named(key: string): key is keyof typeof terminal {
  return Object.hasOwn(terminal, key);
}

export function keyLabel(id: Binding) {
  const key = KEYS[id];
  return named(key) ? terminal[key][0] : key;
}

export function inputFor(id: Binding) {
  const key = KEYS[id];
  return named(key) ? terminal[key][1] : key;
}

export function bound(data: string, id: Binding) {
  const key = KEYS[id];
  return named(key) ? matchesKey(data, key) : normalizeKey(data) === key;
}

export function isLeave(data: string) {
  return bound(data, "leave") || bound(data, "leaveAlt");
}

function binding(id: Binding) {
  return { key: keyLabel(id), ids: [id] };
}

function together(separator: string, ...ids: Binding[]) {
  return { key: ids.map(keyLabel).join(separator), ids };
}

type Group = "Views" | "Lists" | "Tasks" | "Forms" | "Global";
interface Definition {
  ids: Binding[];
  key: string;
  shortKey?: string;
  label: string;
  short?: string;
  tier: number;
  group: Group;
  help?: string;
  helpKey?: string;
}

export const HINTS = {
  "submit": { ...binding("submit"), label: "save", tier: 5, group: "Forms", help: "save, record, apply or review" },
  "open": { ...together("/", "right", "enter"), shortKey: keyLabel("enter"), helpKey: keyLabel("enter"), label: "open", tier: 5, group: "Lists", help: "open" },
  "enter": { ...binding("enter"), label: "open", tier: 5, group: "Forms", help: "new line (multiline) / next field" },
  "register-here": { ...binding("register"), label: "register this directory", short: "register", tier: 5, group: "Views" },
  "adopt": { ...binding("reset"), label: "adopt latest", short: "adopt", tier: 4, group: "Forms", help: "adopt latest or reset" },
  "reset": { ...binding("reset"), label: "reset", tier: 4, group: "Forms" },
  "more": { ...binding("more"), label: "load more", tier: 4, group: "Lists", help: "load the next page" },
  "choose": { ids: [...optionKeys], key: keyLabel(optionKeys[0]) + "–" + keyLabel(optionKeys.at(-1)!), label: "choose", tier: 4, group: "Tasks", help: "choose an option of an open decision" },
  "answer": { ...binding("answer"), label: "write answer", tier: 4, group: "Tasks", help: "write an answer" },
  "reopen": { ...binding("reopen"), label: "reopen", tier: 4, group: "Tasks", help: "reopen a decision or restore a branch" },
  "restore": { ...binding("reopen"), label: "restore", tier: 4, group: "Tasks" },
  "review": { ...binding("review"), label: "review", tier: 4, group: "Forms", help: "review a write with an unknown result" },
  "abandon": { ...binding("abandon"), label: "abandon", tier: 4, group: "Forms", help: "abandon that write" },
  "register": { ...binding("register"), label: "register", tier: 2, group: "Views", help: "register a project (Projects, picker, or none registered)" },
  "fold": { ...together("", "left", "right"), label: "fold", tier: 2, group: "Lists", help: "fold or unfold; elsewhere back / open" },
  "parent": { ...binding("left"), label: "parent", tier: 2, group: "Lists" },
  "next-link": { ...binding("nextLink"), label: "next link", tier: 2, group: "Lists", help: "next reference, file, log entry or Load more" },
  "prev-link": { ...binding("prevLink"), label: "prev link", tier: 1, group: "Lists", help: "previous reference, file, log entry or Load more" },
  "next-field": { ...binding("tab"), label: "next field", tier: 2, group: "Forms", help: "next field" },
  "change": { ...together("", "left", "right"), label: "change", tier: 2, group: "Forms", help: "move the caret or change a choice" },
  "toggle": { ...binding("toggle"), label: "toggle", tier: 2, group: "Forms", help: "toggle" },
  "newline": { ...binding("enter"), label: "new line", tier: 2, group: "Forms" },
  "clear-one": { ...binding("clearOne"), label: "clear", tier: 2, group: "Forms", help: "clear a multi-value Search filter" },
  "edit-option": { ...binding("editOption"), label: "edit option", tier: 2, group: "Forms", help: "edit the chosen option" },
  "save-copy": { ...binding("status"), label: "save copy", tier: 2, group: "Tasks" },
  "owner": { ...binding("owner"), label: "open", tier: 2, group: "Tasks", help: "open the owning task or budget root" },
  "status": { ...binding("status"), label: "status", tier: 0, group: "Tasks", help: "change status, or save a stored file" },
  "actions": { ...binding("actions"), label: "actions", tier: 3, group: "Tasks", help: "actions" },
  "filter": { ...binding("filter"), label: "filter", tier: 2, group: "Lists", help: "filters" },
  "logs": { ...binding("logs"), label: "logs", tier: 2, group: "Lists", help: "show or hide logs (Timeline)" },
  "clear": { ...binding("clear"), label: "clear filters", short: "clear", tier: 2, group: "Lists", help: "clear filters" },
  "edit": { ...binding("edit"), label: "edit", tier: 0, group: "Tasks", help: "edit fields" },
  "note": { ...binding("note"), label: "add note", tier: 0, group: "Tasks", help: "add a note" },
  "new": { ...binding("new"), label: "new task", tier: 0, group: "Tasks", help: "new task" },
  "projects": { ...binding("projects"), label: "projects", tier: 0, group: "Views", help: "all projects" },
  "close-tab": { ...binding("closeTab"), label: "close tab", tier: 0, group: "Views", help: "close an extra project tab" },
  "segment": { ...binding("segment"), label: "segment", tier: 0, group: "Lists", help: "next segment" },
  "move": { ...together("", "up", "down"), label: "move", tier: 1, group: "Lists", help: "move" },
  "scroll": { ...together("/", "pageUp", "pageDown"), label: "scroll", tier: 1, group: "Lists" },
  "details": { ...binding("details"), label: "hide details", short: "details", tier: 1, group: "Lists", help: "hide or show details" },
  "search": { ...binding("search"), label: "search", tier: 3, group: "Views", help: "search" },
  "commands": { ...binding("commands"), label: "commands", tier: 3, group: "Views", help: "commands" },
  "refresh": { ...binding("refresh"), label: "refresh", tier: 1, group: "Global", help: "refresh" },
  "back-bksp": { ...together("/", "left", "back"), shortKey: keyLabel("back"), helpKey: keyLabel("back"), label: "back", tier: 5, group: "Global", help: "back" },
  "bksp": { ...binding("back"), label: "back", tier: 5, group: "Global" },
  "leave-f2": { ...binding("leave"), label: "back", tier: 5, group: "Forms", help: "leave a form, search, filters, palette or picker" },
  "keys": { ...binding("keys"), label: "keys", tier: 5, group: "Global", help: "this list" },
  "close-pi": { ...binding("close"), label: "close", tier: 5, group: "Global", help: "close Ori" },
} as const satisfies Record<string, Definition>;

export interface Hint {
  id: keyof typeof HINTS;
  input: string;
  label?: string;
  short?: string;
}

export function hint(id: Hint["id"], label?: string): Hint {
  const { ids } = HINTS[id];
  return { id, input: inputFor(id === "choose" ? ids[0] : ids[ids.length - 1]), label };
}

const recordIds: Hint["id"][] = ["open", "enter", "answer", "reopen", "restore", "actions"];

export function recordHints(hints: Hint[]) {
  return recordIds.map(id => hints.findIndex(item => item.id === id)).filter(index => index >= 0);
}

export function activeHints(actions: readonly { binding?: Binding; display?: Hint | false }[]) {
  const available = new Map(actions.map(action => [action.binding, action]));
  return {
    has: (id: Binding) => available.has(id),
    get(id: Hint["id"]) {
      for (const binding of HINTS[id].ids) {
        const action = available.get(binding);
        if (action && action.display !== false) return action.display ?? hint(id);
      }
    },
  };
}

export function parts(hint: Hint, compact: boolean) {
  const spec: Definition = HINTS[hint.id];
  const key = compact ? spec.shortKey ?? spec.key : spec.key;
  const short = hint.label === undefined ? spec.short : hint.short;
  return { key, label: (compact && short) || hint.label || spec.label };
}

const extra: Record<Group, [readonly Binding[], string][]> = {
  Views: [[viewKeys, "open a view"], [["tab", "prevTab"], "next / previous project outside task detail"], [["commandsAlt"], "commands"], [["projectsAlt"], "all projects"]],
  Lists: [[["downAlt", "upAlt"], "move"], [["first", "last"], "first / last row"], [["home", "end"], "first / last row"],
    [["pageUp", "pageDown"], "ten rows, or scroll an open record"], [["prevSegment"], "previous segment"]],
  Tasks: [[["tab", "prevTab"], "next / previous task tab"], [["child"], "add a subtask"], [["link"], "add a link"], [["move"], "move"], [["archive"], "archive the branch"],
    [["unlink"], "remove a link"], [["log"], "append a root log"], [["actionsAlt"], "actions"]],
  Forms: [[["prevTab"], "previous field"], [["up", "down"], "line up or down (multiline) / previous or next field"],
    [["newlineAlt", "newlineShift"], "new line"], [["newlineCtrl"], "new line"], [["deleteLine"], "delete to line start"],
    [["delete"], "clear a multi-value Search filter"], [["leaveAlt"], "leave a form, search, filters, palette or picker"]],
  Global: [[["maximize"], "maximize"]],
};

export const helpRows = (Object.keys(extra) as Group[]).flatMap(group => [
  ...Object.values(HINTS).flatMap((spec: Definition) => spec.group === group && spec.help
    ? [{ group, ids: spec.helpKey ? spec.ids.slice(-1) : spec.ids, key: spec.helpKey ?? spec.key, label: spec.help }] : []),
  ...extra[group].map(([ids, label]) => ({ group, ...together(ids[0] === "up" ? "" : " ", ...ids), label })),
]);

const order = Object.keys(HINTS);
const lastDrops: Hint["id"][] = ["open", "enter", "register-here", "keys", "submit", "close-pi"];
export type Fitted = { index: number; key: string; label: string; x: number }[][];

export function fit(hints: readonly Hint[], width: number, rows: number, segmentShown = false, actions?: "notice" | "footer"): Fitted {
  const shown = hints.map((hint, index) => ({ hint, index,
    tier: actions === "footer" && hint.id === "actions" ? HINTS.keys.tier : HINTS[hint.id].tier }))
    .filter(({ hint }) => (!segmentShown || hint.id !== "segment") && (actions !== "notice" || hint.id !== "actions"))
    .sort((a, b) => order.indexOf(a.hint.id) - order.indexOf(b.hint.id));

  function layout(compact: boolean, gap: number): Fitted | undefined {
    const lines: Fitted = [[]];
    let end = 0;
    for (const { hint, index } of shown) {
      const { key, label } = parts(hint, compact);
      const size = visibleWidth(key + " " + label);
      if (size > width) return;
      if (end && end + gap + size > width) {
        if (lines.length === rows) return;
        lines.push([]);
        end = 0;
      }
      const x = end ? end + gap : 0;
      lines[lines.length - 1].push({ index, key, label, x });
      end = x + size;
    }
    return lines;
  }

  const full = layout(false, 3);
  if (full) return full;
  for (;;) {
    const compact = layout(true, 3);
    if (compact) return compact;
    const lowest = Math.min(...shown.map(item => item.tier));
    if (lowest === 5) break;
    shown.splice(shown.findLastIndex(item => item.tier === lowest), 1);
  }
  for (const id of lastDrops) {
    const tight = layout(true, 2);
    if (tight) return tight;
    if (shown.length === 1) break;
    const index = shown.findIndex(item => item.hint.id === id);
    if (index >= 0) shown.splice(index, 1);
  }
  const { hint, index } = shown[0];
  const { key, label } = parts(hint, true);
  return [[{ index, key, label: truncateToWidth(label, width - visibleWidth(key) - 1, "…"), x: 0 }]];
}
