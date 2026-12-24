import { dialogHead, el, operationError } from "/admin/dom.js";

const LIMIT = 10;
const TASK_PAGE = 100;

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
    { label: "Back or close", key: "Esc" }, { label: "Key list", key: "?" },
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
  const notice = el("div", { role: "status" });
  body.append(input, list, notice);
  host.show(root, { size: "commands" });
  const choices = [...commands, ...projects.map((project) => ({
    label: ui.projects.name(project) + " · " + project,
    run: () => ui.router.go({ view: "project", project, tab: "tasks", filters: {}, dialog: null, form: null, search: null }, { replace: false }),
  }))];
  let loaded = false;
  let selection = 0;
  let visible = [];
  function select(index) {
    selection = index;
    for (const [i, button] of [...list.children].entries()) button.setAttribute("aria-selected", String(i === index));
    const active = list.children[index];
    if (active) {
      input.setAttribute("aria-activedescendant", active.id);
      active.scrollIntoView({ block: "nearest" });
    } else input.removeAttribute("aria-activedescendant");
  }
  async function run(item) {
    if (!input.disabled) {
      input.disabled = true;
      if (await close()) item.run();
      else input.disabled = false;
    }
  }
  function filter() {
    const query = input.value.trim().toLocaleLowerCase();
    visible = choices.filter((item) => item.label.toLocaleLowerCase().includes(query)).slice(0, LIMIT);
    list.replaceChildren(...visible.map((item, i) => el("button", { type: "button", class: "command-item",
      role: "option", id: "command-" + i, tabindex: "-1", onClick: () => run(item) }, row(item))));
    if (loaded) notice.textContent = visible.length ? "" : "No matching commands.";
    select(0);
  }
  input.addEventListener("input", filter);
  input.addEventListener("keydown", (event) => {
    if (!visible.length || event.isComposing || event.altKey || event.metaKey || event.ctrlKey) return;
    if (event.key === "Enter") run(visible[selection]);
    else if (event.key === "ArrowDown" || event.key === "ArrowUp") {
      select((selection + (event.key === "ArrowDown" ? 1 : -1) + visible.length) % visible.length);
    } else return;
    event.preventDefault();
  });
  filter();
  async function loadTasks() {
    let cursor = null;
    do {
      const page = await ui.api.call("task_list", { all: true, view: "current",
        limit: TASK_PAGE, ...cursor ? { cursor } : {} });
      if (!root.isConnected) return;
      for (const task of page.items) choices.push({
        label: task.id + " · " + task.title + " · " + ui.projects.name(task.project),
        run: () => task.type === "decision" ? ui.dialogs.openDecision(task) : ui.dialogs.openTask(task),
      });
      cursor = page.next_cursor;
    } while (cursor);
    loaded = true;
    const index = selection;
    filter();
    if (index) select(index);
  }
  loadTasks().catch((error) => {
    if (!ui.api.isError(error, null)) throw error;
    notice.replaceChildren(operationError("Could not load tasks", error));
  });
}
