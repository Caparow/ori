// Read-only file lists and artifact details.
import { actor, ancestorPath, button, factsGrid, arrangeChildren, copyText, ico, renderMarkdown, dialogHead, disclosure, el, operationError, readPages, relativeTime, zoneLabel } from "/admin/dom.js";

const HASH_DIGITS = 8;

const LIST = "artifact_list";
const SHOW = "artifact_show";
const READ_ONLY = "Files are read-only here. Agents store and link files over MCP or the CLI.";
const WEB_LINK = /^(https?|ftp|mailto):/i;
const PREVIEW_BYTES = 65536;
const MARKDOWN = /\.(md|markdown)$/i;
const TEXT = /\.(txt|text|csv|tsv|log|jsonl?|toml|ya?ml|ini|xml|html?|css|m?js|jsx|tsx?|py|rs|go|java|c|h|cpp|sh|sql|diff|patch)$/i;
const BYTES_PER_UNIT = 1000;
const SIZE_UNITS = Object.freeze(["B", "KB", "MB", "GB", "TB", "PB", "EB"]);

function argsFor(scope) {
  return scope.task === null ? { project: scope.project } : { project: scope.project, task: scope.task };
}

function label(file) {
  return file.source === "stored" ? "Stored by Ori" : file.url ? "Linked URL" : "Linked path";
}

function size(bytes, locale) {
  if (bytes === null) return "—";
  let unit = 0;
  let amount = bytes;
  while (amount >= BYTES_PER_UNIT && unit < SIZE_UNITS.length - 1) {
    amount /= BYTES_PER_UNIT;
    unit += 1;
  }
  const display = amount.toLocaleString(locale, { maximumFractionDigits: 1 }) + " " + SIZE_UNITS[unit];
  return el("span", { class: "file-size", title: bytes.toLocaleString(locale) + " bytes" }, display);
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

function versions(ui, scope, file, detailed) {
  const rows = versionRows(ui, scope, file, detailed);
  const more = file.more ? el("p", { class: "muted" }, "Showing the newest " + file.versions.length + " revisions.") : null;
  if (!detailed) return el("div", { class: "file-revisions" }, rows, more);
  const headings = ["Revision", "Recorded", "Size", "By", "SHA-256", "Download"];
  return el("div", { class: "file-versions" },
    el("table", {}, el("thead", {}, el("tr", {}, headings.map((heading) => el("th", { scope: "col" }, heading)))),
      el("tbody", {}, rows)), more);
}

function versionsDisclosure(ui, scope, file, key, restoreDownload) {
  const content = el("div", {});
  const details = disclosure(file.version_count + " revisions", content);
  const summary = details.firstElementChild;
  summary.dataset.focus = "file-versions:" + key;
  let loading = false;
  let loaded = false;
  details.addEventListener("toggle", async () => {
    if (!details.open || loading || loaded) return;
    loading = true;
    try {
      const all = await ui.api.call(SHOW, { ...argsFor(scope), name: file.name, versions: true });
      content.replaceChildren(versions(ui, scope, all, false));
      if (restoreDownload && summary === details.ownerDocument.activeElement) {
        const link = [...content.querySelectorAll("a")].find((item) => item.href === restoreDownload);
        link?.focus({ preventScroll: true });
      }
      loaded = true;
    } catch (error) {
      if (!ui.api.isError(error, null)) throw error;
      content.replaceChildren(operationError("Ori did not read revisions of " + file.name + ".", error));
    } finally {
      loading = false;
    }
  });
  return details;
}

function renderRow(ui, project, file, withTask, restoreDownload) {
  const scope = { project, task: file.task_id ?? null };
  const key = JSON.stringify([project, scope.task, file.name]);
  const action = actions(ui, scope, file);
  action.dataset.focus = "file-action:" + file.source + ":" + key;
  const open = () => ui.dialogs.openArtifact({ ...scope, name: file.name });
  const stored = file.source === "stored";
  const source = stored ? (file.sha256 ? "sha256:" + file.sha256.slice(0, HASH_DIGITS) + "…" : "Stored by Ori") : file.url || file.location;
  return el("div", { class: "file-row", "data-file": file.name,
    onClick: (event) => { if (!event.target.closest("button,a,details")) open(); } },
    el("div", { class: "file-main" },
      el("span", { class: "file-icon", "data-storage": file.source, "aria-hidden": "true" }, stored ? "▤" : "↗"),
      el("button", { type: "button", class: "file-name", title: "Show details of " + file.name,
        "data-focus": "artifact:" + key,
        onClick: open }, file.name),
      el("div", { class: "file-info" }, actor(file.author), " ", el("span", { class: "id", title: source, "data-prefix": stored }, source))),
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
    el("span", { class: "file-size" }, file.size === null ? "—" : size(file.size, ui.clock.locale)),
    el("div", { class: "file-actions", hidden: true }, action,
      file.version_count > 1 ? versionsDisclosure(ui, scope, file, key, restoreDownload) : null));
}

export function fileList(ui, scope) {
  const withTask = scope.task === null;
  const root = el("div", { class: "file-table", "data-component": "file-list", "data-project": scope.project, "data-owner": String(withTask) });
  const panel = el("div", { class: "panel" });
  const header = el("div", { class: "file-header" }, ["File", ...withTask ? ["Task"] : [], "Storage", "Rev", "Updated", "Size"]
    .map((text) => el("span", {}, text)));
  let previous = new Map();
  function render(items) {
    if (panel.parentElement !== root) root.replaceChildren(el("p", { class: "file-read-only muted" }, READ_ONLY), panel);
    const current = new Map();
    const active = root.ownerDocument.activeElement;
    let restoreSummary = null;
    for (const file of items) {
      const key = JSON.stringify([file.task_id, file.name]);
      const existing = previous.get(key);
      if (existing && existing.revision === file.revision) {
        current.set(key, existing);
        continue;
      }
      const focusedDownload = existing?.row.contains(active) && active.matches(".file-revision a") ? active.href : null;
      const row = renderRow(ui, scope.project, file, withTask, focusedDownload);
      current.set(key, { revision: file.revision, row });
      if (existing && existing.row.querySelector("[data-revision]").ariaExpanded === "true") {
        row.querySelector("[data-revision]").click();
        const details = row.querySelector("details");
        if (details && existing.row.querySelector("details[open]")) details.open = true;
      }
      if (focusedDownload) restoreSummary = row.querySelector("summary");
    }
    previous = current;
    arrangeChildren(panel, items.length ? [header, ...[...current.values()].map(({ row }) => row)]
      : [el("p", { class: "file-empty muted" }, "No files or links yet.")]);
    if (restoreSummary) restoreSummary.focus({ preventScroll: true });
  }
  function load() {
    return readPages(ui.api, LIST, argsFor(scope));
  }
  let disposed = false;
  return {
    el: root,
    async refresh(change) {
      try {
        const items = scope.task === null ? await load() : scope.items();
        if (!disposed && change.canApply()) render(items);
      } catch (error) {
        if (!ui.api.isError(error, null) || ui.api.isUnreachable(error)) throw error;
        if (!disposed && change.canApply()) root.replaceChildren(operationError("Ori did not read the files.", error));
      }
    },
    dispose() {
      disposed = true;
    },
  };
}

/** The head of a file dialog: the path row above the file name. The loading frame builds the same head, so Close stays put. */
export function fileDialogHead(name, onClose, options) {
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
  const read = () => Promise.all([
    ui.api.call(SHOW, { ...argsFor(ref), name: ref.name, versions: true }),
    ref.task === null ? null : ui.api.call("task_show", argsFor(ref)),
  ]);
  const [initial, initialOwner] = await read();
  const popup = fileDialogFrame({ "data-dialog": "artifact", "data-artifact": ref.name, class: "dlg-frame" });
  const { heading, path } = fileDialogHead(ref.name, () => ui.dialogs.close(), { focusTitle: true });
  const controls = el("div", { class: "file-actions" });
  const body = el("div", { class: "dlg-body" });
  const close = button("Close", () => ui.dialogs.close(), "btn");
  popup.append(heading, body, el("div", { class: "dlg-foot" }, close, controls));
  let current = null;
  let generation = 0;

  async function preview(file, box, version) {
    const win = box.ownerDocument.defaultView;
    const truncated = file.size > PREVIEW_BYTES;
    const markdown = MARKDOWN.test(file.name);
    const url = ui.api.downloadUrl(ref, file.name, file.revision);
    let text;
    try {
      const response = await win.fetch(url, truncated ? { headers: { Range: "bytes=0-" + (PREVIEW_BYTES - 1) } } : {});
      if (response.status !== (truncated ? 206 : 200)) throw new Error("Preview unavailable");
      const bytes = await response.arrayBuffer();
      const decoder = new win.TextDecoder("utf-8", { fatal: true });
      text = truncated ? decoder.decode(bytes, { stream: true }) : decoder.decode(bytes);
      if (text.includes("\0")) throw new Error("Binary file");
    } catch {
      if (version === generation) box.replaceChildren(el("p", { class: "muted" }, "Preview unavailable. Download the file to read it."));
      return;
    }
    if (version !== generation) return;
    box.replaceChildren(el("div", { class: "file-preview-head" }, markdown ? "Preview (Markdown)" : "Preview (Plain text)",
      truncated ? " · Truncated to the first 64 KiB" : null),
    el("div", { class: "file-preview-body" }, markdown ? renderMarkdown(text) : el("pre", {}, text)));
  }

  function paint(file, owner) {
    const open = (item) => ui.dialogs.openTask({ project: ref.project, id: item.id });
    const latest = file.versions.find((version) => version.revision === file.revision);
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
      ["Author", actor(latest.author)],
      ["Owner", owner === null ? "The project " + ui.projects.name(ref.project) :
        button(["On ", el("span", { class: "id" }, owner.id), " ", owner.title], () => open(owner), "link-btn")],
      ["Updated", relativeTime(ui.clock, latest.recorded_at)],
    ]);
    const source = file.source === "stored"
      ? el("p", { class: "file-digest" }, "SHA-256 ", el("code", { class: "file-sha256" }, file.sha256))
      : el("div", { class: "file-location" },
        file.url ? "External link. Ori does not fetch or keep the target." : "Local path. Ori reads the file but keeps no copy.",
        el("code", { title: file.location }, file.url ?? file.location));
    const revisions = disclosure(["Revisions and checksums ",
      el("span", { class: "faint" }, file.versions.length, file.more ? "+" : null)], [
      el("dl", { class: "file-facts" }, el("dt", {}, "Current revision"), el("dd", {}, "r" + file.revision),
        file.sha256 === null ? null : [el("dt", {}, "SHA-256"), el("dd", {}, el("code", {}, file.sha256))]),
      versions(ui, ref, file, true),
    ]);
    revisions.open = body.querySelector("details")?.open === true;
    revisions.addEventListener("toggle", updateZone);
    body.replaceChildren(facts, source, revisions, el("p", { class: "file-read-only muted" }, READ_ONLY));
    generation += 1;
    if (file.source === "stored" && (TEXT.test(file.name) || MARKDOWN.test(file.name))) {
      const box = el("div", { class: "file-preview" }, "Loading preview…");
      revisions.before(box);
      preview(file, box, generation);
    }
    zone.hidden = latest.recorded_at === null && !(revisions.open && revisions.querySelector("time"));
    current = JSON.stringify([file, owner?.revision]);
  }

  paint(initial, initialOwner);
  host.show(popup, { size: "artifact" });
  return {
    dispose() { generation += 1; },
    update() {
      return true;
    },
    async refresh(change) {
      if (change.initial) return;
      const [file, owner] = await read();
      if (change.canApply() && current !== JSON.stringify([file, owner?.revision])) paint(file, owner);
    },
  };
}
