import { dialogHead, el, INPUT_DEBOUNCE_MS, operationError } from "/admin/dom.js";
import { readErrorBanners } from "/admin/read_errors.js";

const LIMIT = 10;

const VIEW_KEYS = /^[1-6]$/;
const TASK_KEY_GROUPS = Object.freeze(["es", "cL", "n", "lu", "mx", "w"]);

/** Navigation rows: the views, Search and Register project read the bound commands; the rest name keys bound elsewhere. */
function navigationKeys(commands) {
  const named = (key) => commands.find((item) => item.key === key).label;
  return [
    { label: commands.filter((item) => VIEW_KEYS.test(item.key)).map((item) => item.label).join(" / "), key: "1 – 6" },
    { label: "Projects", key: "p" }, { label: named("R"), key: "R" },
    { label: "Move the selection", key: "↑ ↓ · k j" }, { label: "Open the selected row", key: "Enter" },
    { label: "Tree: collapse or go to the parent / expand or enter", key: "← / →" },
    { label: "Tab bar: previous / next tab", key: "← / →" }, { label: "Browser history back", key: "Alt+←" },
    { label: named("/"), key: "/" }, { label: "Command palette", key: "Ctrl/⌘+K · :" },
    { label: "Close the top layer", key: "Esc" }, { label: "Key list", key: "?" },
  ];
}

/** Task rows: the wording and keys of the actions menu. */
function taskKeys(actions) {
  const named = (key) => {
    if (!Object.hasOwn(actions, key)) throw new Error("The key list names no action for the key " + key);
    return actions[key];
  };
  return [
    { label: "Actions", key: "a" },
    ...TASK_KEY_GROUPS.map((group) => ({ label: [...group].map(named).join(" / "), key: [...group].join(" / ") })),
    { label: named("reopen") + " / " + named("restore"), key: "R" },
    { label: "New task", key: "N" },
  ];
}

export function openCommands(ui, host, kind, commands, projects, taskActions) {
  const help = kind === "help";
  const close = () => ui.dialogs.close();
  const root = el("div", { class: "dlg-frame", "data-dialog": kind },
    dialogHead(help ? "Key list" : "Command palette", null, close));
  const body = el("div", { class: "dlg-body" });
  root.append(body);
  const key = (value) => el("kbd", { class: "kbd" }, value);
  const row = (item) => [el("span", {}, item.label), item.key ? key(item.key) : null];
  if (help) {
    const section = (title, items) => el("section", {}, el("h3", {}, title),
      items.map((item) => el("div", { class: "command-item" }, row(item))));
    body.append(el("div", { class: "shortcut-columns" },
      section("Navigation", navigationKeys(commands)),
      section("Task keys", taskKeys(taskActions))));
    host.show(root, { size: "help" });
    return;
  }
  const input = el("input", { class: "ctrl-input", type: "text", placeholder: "Find a command, project or active task",
    "aria-label": "Filter commands", autocomplete: "off", autofocus: true, role: "combobox",
    "aria-expanded": "true", "aria-controls": "command-list" });
  const list = el("div", { id: "command-list", class: "panel", role: "listbox", "aria-label": "Commands" });
  const notice = el("div", {});
  body.append(input, list, notice);
  host.show(root, { size: "commands" });
  const choices = [...commands, ...projects.map((project) => ({
    label: ui.projects.name(project) + " · " + project,
    run: () => ui.router.go(ui.router.projectPage(project), { replace: false }),
  }))];
  const view = root.ownerDocument.defaultView;
  let timer;
  let generation = 0;
  let selection = 0;
  let following = true;
  let height = null;
  let visible = [];
  function reveal(active) {
    active.scrollIntoView({ block: "nearest" });
  }
  function checkPosition() {
    const active = list.children[selection];
    if (!following || !active || height === null) return;
    const row = active.getBoundingClientRect();
    const area = body.getBoundingClientRect();
    // A manual scroll can hide the selection before a resize or a pending reply.
    following = row.top >= area.top - 0.5 && row.bottom <= area.top + height + 0.5;
    if (following && area.height < height && row.bottom > area.bottom + 0.5 && root.ownerDocument.activeElement === input) {
      reveal(active);
    }
  }
  function select(index) {
    selection = index;
    for (const [i, button] of [...list.children].entries()) button.setAttribute("aria-selected", String(i === index));
    const active = list.children[index];
    if (active) {
      input.setAttribute("aria-activedescendant", active.id);
      if (following) reveal(active);
    } else input.removeAttribute("aria-activedescendant");
  }
  async function run(item) {
    if (!input.disabled) {
      input.disabled = true;
      if (await close()) item.run();
      else input.disabled = false;
    }
  }
  function render(index) {
    list.replaceChildren(...visible.map((item, i) => el("button", { type: "button", class: "command-item",
      role: "option", id: "command-" + i, tabindex: "-1", onClick: () => run(item) }, row(item))));
    select(index);
  }
  function filter() {
    view.clearTimeout(timer);
    const request = ++generation;
    const words = input.value.trim();
    const terms = words.toLocaleLowerCase().split(/\s+/u);
    visible = choices.filter((item) => {
      const label = item.label.toLocaleLowerCase();
      return terms.every((term) => label.includes(term));
    }).slice(0, LIMIT);
    notice.replaceChildren();
    following = true;
    render(0);
    timer = view.setTimeout(async () => {
      if (!root.isConnected) return;
      try {
        const page = await ui.api.call("task_list", { all: true, view: "current", limit: LIMIT, ...words ? { words } : {} });
        if (!root.isConnected || request !== generation) return;
        for (const task of page.items) {
          if (visible.length === LIMIT) break;
          visible.push({
            label: task.id + " · " + task.title + " · " + ui.projects.name(task.project),
            run: () => ui.dialogs.openTask(task),
          });
        }
        checkPosition();
        render(selection);
        if (page.unavailable.length) {
          notice.replaceChildren(...readErrorBanners({ storage: ui.storage, name: ui.projects.name }, page.unavailable, "command-readerr-list", () => {
            input.focus();
            filter();
          }));
        } else if (!visible.length) notice.replaceChildren(el("span", { role: "status" }, "No matching commands."));
      } catch (error) {
        if (!ui.api.isError(error, null)) throw error;
        if (root.isConnected && request === generation) notice.replaceChildren(operationError("Could not load tasks", error));
      }
    }, INPUT_DEBOUNCE_MS);
  }
  input.addEventListener("input", filter);
  input.addEventListener("keydown", (event) => {
    if (!visible.length || event.isComposing || event.altKey || event.metaKey || event.ctrlKey) return;
    if (event.key === "Enter") run(visible[selection]);
    else if (event.key === "ArrowDown" || event.key === "ArrowUp") {
      following = true;
      select((selection + (event.key === "ArrowDown" ? 1 : -1) + visible.length) % visible.length);
    } else return;
    event.preventDefault();
  });
  filter();
  const size = new view.ResizeObserver(([entry]) => {
    if (!root.isConnected) return size.disconnect();
    checkPosition();
    height = entry.borderBoxSize[0].blockSize;
  });
  size.observe(body, { box: "border-box" });
}
