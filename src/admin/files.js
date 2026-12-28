// Project and task file lists and artifact details.
import { bindShortcut, listKeys, actor, ancestorPath, button, factsGrid, arrangeChildren, copyText, ico, renderMarkdown, dialogHead, disclosure, el, operationError, relativeTime, zoneLabel } from "/admin/dom.js";
import { CURSOR_STALE, readLeadingPages, readListPages } from "/admin/paging.js";
import { createSelection, emptySelection } from "/admin/selection.js";

const HASH_DIGITS = 8;
const FILES_PER_PAGE = 50;

const LIST = "artifact_list";
const SHOW = "artifact_show";
const READ_ONLY = "Files are read-only here. Use Select to rename or permanently delete.";
const WEB_LINK = /^(https?|ftp|mailto):/i;
const MARKDOWN = /\.(md|markdown)$/i;
const TEXT = /\.(txt|text|csv|tsv|log|jsonl?|toml|ya?ml|ini|xml|html?|css|m?js|jsx|tsx?|py|rs|go|java|c|h|cpp|sh|sql|diff|patch)$/i;
const BYTES_PER_UNIT = 1000;
const SIZE_UNITS = Object.freeze(["B", "KB", "MB"]);
const TENTHS = 10;

function argsFor(scope) {
  return scope.task === null ? { project: scope.project } : { project: scope.project, task: scope.task };
}

function label(file) {
  return file.source === "stored" ? "Stored by Ori" : file.url ? "Linked URL" : "Linked path";
}

export function fileSize(bytes, locale) {
  const rounded = unit => Math.round(bytes * TENTHS / BYTES_PER_UNIT ** unit) / TENTHS;
  let unit = 0;
  let amount = rounded(unit);
  while (amount >= BYTES_PER_UNIT && unit < SIZE_UNITS.length - 1) {
    unit += 1;
    amount = rounded(unit);
  }
  const display = amount + " " + SIZE_UNITS[unit];
  return { display, title: bytes.toLocaleString(locale) + " bytes" };
}

function size(bytes, locale) {
  if (bytes === null) return el("span", { class: "file-size" }, "—");
  const { display, title } = fileSize(bytes, locale);
  return el("span", { class: "file-size", title }, display);
}

function download(ui, scope, file, title, className) {
  return el("a", { class: className, href: ui.api.downloadUrl(scope, file.name, file.revision), download: "",
    onClick: () => ui.toast("Download started: " + file.name) }, title);
}

function actions(ui, scope, file) {
  if (file.source === "stored") {
    return download(ui, scope, file, "Download", "btn small");
  }
  if (file.url && WEB_LINK.test(file.url)) {
    return el("a", { class: "btn small", href: file.url, target: "_blank", rel: "noopener" }, ["Open link ", ico("external")]);
  }
  const value = file.url ?? file.location;
  return button(file.url ? "Copy link" : "Copy path", async (event) => {
    await copyText(event.currentTarget.ownerDocument.defaultView, value, ui.toast);
  }, "btn small");
}

function versionRows(ui, scope, file, detailed) {
  return file.versions.map((version) => {
    const hash = version.sha256 === null ? "—" :
      el("code", { title: version.sha256 }, detailed ? null : "sha256:", version.sha256.slice(0, HASH_DIGITS) + "…");
    const link = version.source === "stored"
      ? download(ui, scope, { ...version, name: file.name }, "Download r" + version.revision, "link-btn") : null;
    const revision = "r" + version.revision;
    const recorded = relativeTime(ui.clock, version.recorded_at);
    if (!detailed) return el("div", { class: "file-revision" },
      el("span", {}, revision), recorded ?? "—", el("span", {}, hash), link);
    return el("tr", {}, el("td", {}, revision), el("td", {}, recorded),
      el("td", {}, size(version.size, ui.clock.locale)), el("td", {}, actor(version.author)),
      el("td", {}, hash), el("td", {}, link));
  });
}

function revisionPage(api, scope, name, cursor) {
  const args = { ...argsFor(scope), name, versions: true };
  if (scope.revision !== undefined) args.revision = scope.revision;
  return api.call(SHOW, cursor === null ? args : { ...args, cursor });
}

async function readVersions(api, scope, name, depth, active) {
  let file;
  const result = await readLeadingPages(api, async (cursor) => {
    // A stale cursor can restart the read even after disposal.
    if (!active()) return { items: [], next_cursor: null, unavailable: [] };
    const page = await revisionPage(api, scope, name, cursor);
    if (cursor === null) file = page;
    return { items: page.versions, next_cursor: page.next_cursor, unavailable: [] };
  }, depth, active);
  return { ...file, versions: result.items, more: result.cursor !== null, next_cursor: result.cursor, pages: result.pages };
}

async function extendVersions(api, scope, file, active) {
  try {
    const next = await revisionPage(api, scope, file.name, file.next_cursor);
    return { ...file, versions: [...file.versions, ...next.versions], next_cursor: next.next_cursor,
      more: next.next_cursor !== null, pages: file.pages + 1 };
  } catch (failure) {
    if (!api.isError(failure, CURSOR_STALE)) throw failure;
    return readVersions(api, scope, file.name, file.pages + 1, active);
  }
}

function setLoading(more, loading) {
  more.disabled = loading;
  more.textContent = loading ? "Loading…" : "Load more";
}

function versions(ui, scope, file, count, more) {
  count.textContent = file.versions.length + (file.more ? "+" : "");
  const headings = ["Revision", "Recorded", "Size", "By", "SHA-256", "Download"];
  return el("div", { class: "file-versions" },
    el("table", {}, el("thead", {}, el("tr", {}, headings.map((heading) => el("th", { scope: "col" }, heading)))),
      el("tbody", {}, versionRows(ui, scope, file, true))), file.more ? more : null);
}

function versionsDisclosure(ui, scope, file, key, restoreDownload) {
  const content = el("div", {});
  const details = disclosure(file.version_count + " revisions", content);
  const summary = details.firstElementChild;
  summary.dataset.focus = "file-versions:" + key;
  let page = null;
  const error = el("div", {});
  const more = button("Load more", load, "btn small");
  const active = () => true;
  async function load() {
    if (more.disabled) return;
    setLoading(more, true);
    error.replaceChildren();
    try {
      page = page ? await extendVersions(ui.api, scope, page, active) : await readVersions(ui.api, scope, file.name, 1, active);
      content.replaceChildren(el("div", { class: "file-revisions" },
        el("div", {}, versionRows(ui, scope, page, false)), el("div", {}, error, page.more ? more : null)));
      if (restoreDownload && summary === details.ownerDocument.activeElement) {
        const link = [...content.querySelectorAll("a")].find((item) => item.href === restoreDownload);
        link?.focus({ preventScroll: true });
      }
    } catch (failure) {
      if (!ui.api.isError(failure, null)) throw failure;
      (page ? error : content).replaceChildren(operationError("Ori did not read revisions of " + file.name + ".", failure));
    } finally {
      setLoading(more, false);
    }
  }
  details.addEventListener("toggle", () => {
    if (details.open && !page) return load();
  });
  return details;
}

function renderRow(ui, project, file, withTask, restoreDownload, retired, check) {
  const scope = { project, task: file.task_id ?? null, ...retired ? { revision: file.revision } : {} };
  const key = JSON.stringify([project, scope.task, file.name]);
  const action = actions(ui, scope, file);
  action.dataset.focus = "file-action:" + file.source + ":" + key;
  const open = () => ui.dialogs.openArtifact({ ...scope, name: file.name });
  const stored = file.source === "stored";
  const source = stored ? (file.sha256 ? "sha256:" + file.sha256.slice(0, HASH_DIGITS) + "…" : "Stored by Ori") : file.url || file.location;
  const row = el("div", { class: "file-row", "data-file": file.name, "data-owner": scope.task ?? "Project",
    onClick: (event) => { if (!event.target.closest("button,a,details")) open(); } },
    el("div", { class: "file-main" },
      el("span", { class: "file-icon", "data-storage": file.source, "aria-hidden": "true" }, stored ? "▤" : "↗"),
      el("button", { type: "button", class: "file-name", title: "Show details of " + file.name,
        "data-focus": "artifact:" + key,
        onClick: open }, file.name),
      el("div", { class: "file-info" }, actor(file.author), " ", el("span", { class: "id", title: source, "data-prefix": stored }, source)),
      withTask ? null : el("span", { class: "file-owner muted" }, scope.task)),
    withTask ? el("span", { class: "file-owner" }, scope.task === null ? "Project" :
      el("button", { type: "button", class: "link-btn", "data-focus": "file-owner:" + key,
        onClick: () => ui.dialogs.openTask({ project, id: scope.task }) }, scope.task)) : null,
    el("span", { class: "file-kind", "data-storage": file.source }, stored ? "Stored" : "Linked"),
    el("button", { type: "button", class: "id", "data-revision": file.revision, "data-focus": "file-controls:" + key,
      "aria-label": "Actions and revisions for " + file.name, "aria-expanded": "false",
      onClick: (event) => {
        const control = event.currentTarget;
        const panel = control.parentElement.querySelector(".file-actions");
        panel.hidden = !panel.hidden;
        control.setAttribute("aria-expanded", String(!panel.hidden));
      } }, "r" + file.revision),
    el("span", {}, relativeTime(ui.clock, file.recorded_at)),
    size(file.size, ui.clock.locale),
    el("div", { class: "file-actions", hidden: true }, action,
      file.version_count > 1 ? versionsDisclosure(ui, scope, file, key, restoreDownload) : null), check);
  bindDownload(row, () => action);
  return row;
}

function bindDownload(root, current) {
  bindShortcut(root, "s", (event) => {
    const link = event.target.closest("a[download]") ?? current();
    if (link.hasAttribute("download")) link.click();
  });
}

export function fileList(ui, scope) {
  const withTask = scope.task === null;
  const root = el("div", { class: "file-table", "data-component": "file-list", "data-project": scope.project, "data-owner": String(withTask) });
  listKeys(root, ".file-name", ".file-row");
  const panel = el("div", { class: "panel" });
  const header = el("div", { class: "file-header" }, ["File", ...withTask ? ["Task"] : [], "Storage", "Rev", "Updated", "Size"]
    .map((text) => el("span", {}, text)));
  let disposed = false;
  let retired = false;
  let pages = 1;
  let generation = 0;
  let previous = new Map();
  const state = emptySelection();
  const choice = (value, label) => el("label", {}, el("input", { type: "radio", value, name: "fileScope",
    checked: value === "current", onChange: () => switchScope(value === "retired") }), label);
  // A drawer and the project list can both be mounted. Each radio group needs its own form owner.
  const switcher = el("form", { onSubmit: event => event.preventDefault() },
    el("div", { class: "file-scope", role: "radiogroup", "aria-label": "File history" },
      choice("current", "Current"), choice("retired", "Retired")));
  const bulk = createSelection(ui, root, state, { drawer: !withTask, switcher, retired: () => retired, switchScope });
  const tools = el("div", { class: "file-tools" }, el("p", { class: "file-read-only muted" }, READ_ONLY), bulk.select);
  const failure = el("div", {});
  root.append(tools, bulk.bar, failure, panel);
  const review = el("button", { type: "button", class: "btn small", "data-bulk": "retired",
    onClick: () => bulk.start(true) }, "Review retired");
  const more = button("Load more", () => {
    if (more.disabled) return;
    more.disabled = true;
    pages += 1;
    ui.live.refreshPanel(list);
  }, "btn small");

  function switchScope(next) {
    generation += 1;
    retired = next;
    state.picks.clear();
    pages = 1;
    previous.clear();
    panel.replaceChildren(el("p", { class: "file-empty muted", role: "status" }, "Loading…"));
    failure.replaceChildren();
    switcher.querySelector('[value="' + (retired ? "retired" : "current") + '"]').checked = true;
    bulk.loading(true);
    ui.live.refreshPanel(list);
  }

  function render(items, hasMore) {
    const current = new Map();
    const active = root.ownerDocument.activeElement;
    let restoreSummary = null;
    const focus = root.contains(active) && active.dataset.focus;
    const focusedIndex = [...previous.values()].findIndex(({ row }) => row.contains(active));
    const firstNew = previous.size;
    for (const file of items) {
      const key = JSON.stringify([file.task_id, file.name]);
      const existing = previous.get(key);
      if (existing && existing.revision === file.revision && existing.versions === file.version_count) {
        current.set(key, existing);
        continue;
      }
      const focusedDownload = existing?.row.contains(active) && active.matches(".file-revision a") ? active.href : null;
      const row = renderRow(ui, scope.project, file, withTask, focusedDownload, retired, bulk.check(file));
      current.set(key, { revision: file.revision, versions: file.version_count, row });
      if (existing && existing.row.querySelector("[data-revision]").ariaExpanded === "true") {
        row.querySelector("[data-revision]").click();
        const details = row.querySelector("details");
        if (details && existing.row.querySelector("details[open]")) details.open = true;
      }
      if (focusedDownload) restoreSummary = row.querySelector("summary");
    }
    previous = current;
    const rows = [...current.values()].map(({ row }) => row);
    more.disabled = false;
    arrangeChildren(panel, items.length ? [header, ...rows, ...hasMore ? [more] : []]
      : [el("p", { class: "file-empty muted" }, retired ? "No retired files." : ["No files or links yet. ", review])]);
    bulk.refresh();
    if (restoreSummary) restoreSummary.focus({ preventScroll: true });
    else if ((focusedIndex >= 0 || active === more) && !active.isConnected) {
      const same = focus && [...root.querySelectorAll("[data-focus]")].find(node => node.dataset.focus === focus);
      const index = active === more ? firstNew : focusedIndex;
      (same || rows[Math.min(index, rows.length - 1)]?.querySelector(".file-name") ||
        (state.active ? bulk.bar.querySelector("[data-bulk=done]") : bulk.select)).focus({ preventScroll: true });
    }
  }

  const list = {
    el: root,
    async refresh(change) {
      const current = ++generation;
      const valid = () => !disposed && current === generation;
      try {
        if (!withTask && !retired) {
          const items = scope.items();
          if (!change.canApply()) return;
          pages = Math.min(pages, Math.max(1, Math.ceil(items.length / FILES_PER_PAGE)));
          render(items.slice(0, pages * FILES_PER_PAGE), items.length > pages * FILES_PER_PAGE);
        } else {
          const page = await readListPages(ui.api, LIST, { ...argsFor(scope), limit: FILES_PER_PAGE,
            ...retired ? { retired: true } : {} }, pages, valid);
          if (!valid() || !change.canApply()) return;
          pages = page.pages;
          render(page.items, page.cursor !== null);
        }
        failure.replaceChildren();
      } catch (error) {
        if (!ui.api.isError(error, null) || ui.api.isUnreachable(error)) throw error;
        if (!valid() || !change.canApply()) return;
        bulk.loading(true);
        failure.replaceChildren(operationError("Ori did not read the files.", error),
          button("Retry", () => ui.live.refreshPanel(list), "btn small"));
      }
    },
    dispose() {
      disposed = true;
      bulk.dispose();
    },
  };
  return list;
}

/** The head of a file dialog: the path row above the file name. The loading frame builds the same head, so Close stays put. */
function fileDialogHead(name, onClose, options) {
  const heading = dialogHead(name, null, onClose, options);
  const path = el("div", { class: "file-path" });
  heading.querySelector("h2").before(path);
  return { heading, path };
}

/** A dialog frame element with the file dialog class added to the class in `attributes`. */
export function fileDialogFrame(attributes, ...children) {
  return el("div", { ...attributes, class: attributes.class + " file-dialog" }, ...children);
}

/** The head of the loading frame of a file dialog: the loaded head with the parts known from the reference. */
export function fileLoadingHead(ui, ref, onClose) {
  const { heading, path } = fileDialogHead(ref.name, onClose, { focusTitle: false });
  let owner;
  if (ref.task === null) {
    owner = "Project";
  } else {
    // A disabled link keeps the row as tall as the loaded one; plain text is 0.36 px shorter.
    owner = ancestorPath([{ id: ref.task, title: ref.task }], 0, () => {});
    owner.querySelector("button").disabled = true;
  }
  path.replaceChildren(ui.projects.name(ref.project), el("span", { class: "faint" }, "/"), owner);
  return heading;
}

export async function openArtifactDialog(ui, host, ref) {
  let disposed = false;
  const active = () => !disposed;
  async function read(depth) {
    const file = await readVersions(ui.api, ref, ref.name, depth, active);
    const owner = ref.task === null || disposed ? null : await ui.api.call("task_show", argsFor(ref));
    return [file, owner];
  }
  const [initial, initialOwner] = await read(1);
  const popup = fileDialogFrame({ "data-dialog": "artifact", "data-artifact": ref.name, class: "dlg-frame" });
  const { heading, path } = fileDialogHead(ref.name, () => ui.dialogs.close(), { focusTitle: true });
  const controls = el("div", { class: "file-actions" });
  const body = el("div", { class: "dlg-body" });
  const refreshError = el("div", {});
  const moreError = el("div", {});
  const close = button("Close", () => ui.dialogs.close(), "btn");
  popup.append(heading, body, el("div", { class: "dlg-foot" }, close, controls));
  let current = null;
  let pendingRefresh = null;
  let pendingMore = false;
  let running = null;
  const more = button("Load more", () => {
    if (disposed || pendingMore) return;
    pendingMore = true;
    moreError.replaceChildren();
    setLoading(more, true);
    running ??= drain();
  }, "btn small");

  async function preview(file, box) {
    const win = box.ownerDocument.defaultView;
    let truncated;
    const markdown = MARKDOWN.test(file.name);
    const url = ui.api.downloadUrl(ref, file.name, file.revision);
    let text;
    try {
      const result = await ui.api.preview(url, file.size);
      truncated = result.truncated;
      const bytes = result.bytes;
      const decoder = new win.TextDecoder("utf-8", { fatal: true });
      text = truncated ? decoder.decode(bytes, { stream: true }) : decoder.decode(bytes);
      if (text.includes("\0")) throw new Error("Binary file");
    } catch {
      if (!disposed && body.contains(box)) box.replaceChildren(el("p", { class: "muted" }, "Preview unavailable. Download the file to read it."));
      return;
    }
    if (disposed || !body.contains(box)) return;
    box.replaceChildren(el("div", { class: "file-preview-head" }, markdown ? "Preview (Markdown)" : "Preview (Plain text)",
      truncated ? " · Truncated to the first 64 KiB" : null),
    el("div", { class: "file-preview-body" }, markdown ? renderMarkdown(text) : el("pre", {}, text)));
  }

  function paint(file, owner) {
    if (current && JSON.stringify(current) === JSON.stringify({ file, owner })) return;
    const open = (item) => ui.dialogs.openTask({ project: ref.project, id: item.id });
    const selected = ref.revision === undefined ? file.versions[0] : file;
    const zone = zoneLabel(ui.clock);
    const updateZone = () => {
      zone.hidden = ![...popup.querySelectorAll("time")].some((node) => node.checkVisibility());
    };
    path.replaceChildren(ui.projects.name(ref.project), el("span", { class: "faint" }, "/"),
      owner === null ? "Project" : ancestorPath([...owner.ancestors, owner].map(({ id }) => ({ id, title: id })), owner.ancestors_omitted, open),
      zone);
    const action = file.source === "stored" ? download(ui, ref, file, "Save copy", "btn you") : actions(ui, ref, file);
    action.dataset.focus = "artifact-action";
    arrangeChildren(controls, [action]);
    const facts = factsGrid([
      ["Source", label(file)], ["Revision", el("span", { class: "id", "data-revision": file.revision }, "r" + file.revision)], ["Size", size(file.size, ui.clock.locale)],
      ["Author", actor(selected.author)],
      ["Owner", owner === null ? "The project " + ui.projects.name(ref.project) :
        button(["On ", el("span", { class: "id" }, owner.id), " ", owner.title], () => open(owner), "link-btn")],
      ["Updated", relativeTime(ui.clock, selected.recorded_at)],
    ]);
    const source = file.source === "stored"
      ? el("p", { class: "file-digest" }, "SHA-256 ", el("code", { class: "file-sha256" }, file.sha256))
      : el("div", { class: "file-location" },
        file.url ? "External link. Ori does not fetch or keep the target." : "Local path. Ori reads the file but keeps no copy.",
        el("code", { title: file.location }, file.url ?? file.location));
    const count = el("span", { class: "faint" });
    const revisions = disclosure(["Revisions and checksums ", count], [
      el("dl", { class: "file-facts" }, el("dt", {}, ref.revision === undefined ? "Current revision" : "Pinned revision"), el("dd", {}, "r" + file.revision),
        file.sha256 === null ? null : [el("dt", {}, "SHA-256"), el("dd", {}, el("code", {}, file.sha256))]),
      versions(ui, ref, file, count, more),
    ]);
    revisions.open = body.querySelector("details")?.open === true;
    revisions.addEventListener("toggle", updateZone);
    const previous = file.sha256 && current?.file.sha256 === file.sha256 ? body.querySelector(".file-preview") : null;
    body.replaceChildren(facts, source, revisions, refreshError, moreError,
      el("p", { class: "file-read-only muted" }, "Files are read-only here. Agents store and link files over MCP or the CLI."));
    if (file.source === "stored" && (TEXT.test(file.name) || MARKDOWN.test(file.name))) {
      const box = previous ?? el("div", { class: "file-preview" }, "Loading preview…");
      revisions.before(box);
      if (!previous) preview(file, box);
    }
    zone.hidden = selected.recorded_at === null && !(revisions.open && revisions.querySelector("time"));
    current = { file, owner };
  }

  async function drain() {
    try {
      while (!disposed && (pendingMore || pendingRefresh)) {
        const extending = pendingMore;
        try {
          if (extending) {
            if (current.file.more) {
              const file = await extendVersions(ui.api, ref, current.file, active);
              if (!disposed) paint(file, current.owner);
            }
            pendingMore = false;
          } else {
            const change = pendingRefresh;
            pendingRefresh = null;
            const [file, owner] = await read(current.file.pages);
            if (!disposed && change.canApply()) {
              refreshError.replaceChildren();
              paint(file, owner);
            }
          }
        } catch (failure) {
          if (!ui.api.isError(failure, null) || (!extending && ui.api.isUnreachable(failure))) throw failure;
          pendingMore = false;
          const error = extending ? moreError : refreshError;
          if (!disposed) error.replaceChildren(operationError("Ori did not read revisions of " + ref.name + ".", failure));
        }
        if (!disposed && pendingRefresh && !pendingMore) setLoading(more, false);
      }
    } finally {
      running = null;
      pendingRefresh = null;
      pendingMore = false;
      if (!disposed) setLoading(more, false);
    }
  }

  bindDownload(popup, () => controls.firstElementChild);
  paint(initial, initialOwner);
  host.show(popup, { size: "artifact" });
  return {
    dispose() {
      disposed = true;
    },
    update() {
      return true;
    },
    async refresh(change) {
      if (change.initial || disposed) return;
      pendingRefresh = change;
      return running ??= drain();
    },
  };
}
