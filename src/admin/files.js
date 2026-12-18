// Read-only file lists and artifact details.
import { actor, ancestorPath, copyText, ico, renderMarkdown, dialogHead, disclosure, el, operationError, time, zoneLabel } from "/admin/dom.js";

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

function stamp(ui, value) {
  return value ? time(value, ui.clock, { format: "relative" }) : null;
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
  return el("button", { class: "btn small", type: "button", onClick: async (event) => {
    await copyText(event.currentTarget.ownerDocument.defaultView, value, ui.toast);
  } }, file.url ? "Copy link" : "Copy path");
}

function versionRows(ui, scope, file, detailed) {
  return file.versions.map((version) => {
    const hash = version.sha256 === null ? "—" :
      el("code", { title: version.sha256 }, detailed ? null : "sha256 ", version.sha256.slice(0, 12) + "…");
    const link = version.source === "stored"
      ? download(ui, scope, { ...version, name: file.name }, "Download r" + version.revision, "link-btn") : null;
    const revision = "r" + version.revision;
    const recorded = stamp(ui, version.recorded_at);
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

function versionsDisclosure(ui, scope, file) {
  const content = el("div", {});
  const details = disclosure(file.version_count + " revisions", content);
  let loading = false;
  let loaded = false;
  details.addEventListener("toggle", async () => {
    if (!details.open || loading || loaded) return;
    loading = true;
    try {
      const all = await ui.api.call(SHOW, { ...argsFor(scope), name: file.name, versions: true });
      content.replaceChildren(versions(ui, scope, all, false));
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

function renderRow(ui, project, file) {
  const scope = { project, task: file.task_id ?? null };
  const openOwner = () => ui.dialogs.openTask({ project, id: scope.task });
  const kind = file.source === "stored" ? (file.name.includes(".") ? file.name.split(".").at(-1).slice(0, 3) : "FILE") :
    file.url ? "URL" : "LNK";
  const where = file.source === "stored" ? ["stored by Ori, ", size(file.size, ui.clock.locale)] :
    file.url ? ["link to ", file.url] : ["linked path ", el("span", { class: "id", title: file.location }, file.location),
      file.size === null ? null : [", ", size(file.size, ui.clock.locale)]];
  return el("div", { class: "file-row", "data-file": file.name },
    el("span", { class: "file-icon", "aria-hidden": "true" }, kind),
    el("button", { type: "button", class: "file-name", title: "Show details of " + file.name,
      "data-focus": "artifact:" + JSON.stringify([project, scope.task, file.name]),
      onClick: () => ui.dialogs.openArtifact({ ...scope, name: file.name }) }, file.name),
    el("div", { class: "file-actions" }, actions(ui, scope, file)),
    el("div", { class: "file-info" },
      scope.task === null ? "Project file, " : ["On ", el("button", { type: "button", class: "link-btn",
        onClick: openOwner }, scope.task), ", "], where,
      file.author || file.recorded_at ? [", updated by ", actor(file.author), " ", stamp(ui, file.recorded_at)] : null),
    file.version_count > 1 ? versionsDisclosure(ui, scope, file) : null);
}

export function fileList(ui, scope) {
  const root = el("div", { "data-component": "file-list", "data-project": scope.project });
  function render(items) {
    root.replaceChildren(...(items.length ? items.map((file) => renderRow(ui, scope.project, file)) :
      [el("p", { class: "file-empty muted" }, "No files or links yet.")]),
    ...(scope.task === null ? [] : [el("p", { class: "file-read-only muted" }, READ_ONLY)]));
  }
  async function load() {
    const items = [];
    let cursor = null;
    do {
      const page = await ui.api.call(LIST, { ...argsFor(scope), ...(cursor === null ? {} : { cursor }) });
      items.push(...page.items);
      cursor = page.next_cursor;
    } while (cursor !== null);
    return items;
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

export async function openArtifactDialog(ui, host, ref) {
  const read = () => Promise.all([
    ui.api.call(SHOW, { ...argsFor(ref), name: ref.name, versions: true }),
    ref.task === null ? null : ui.api.call("task_show", argsFor(ref)),
  ]);
  const [initial, initialOwner] = await read();
  const popup = el("div", { "data-dialog": "artifact", "data-artifact": ref.name, class: "dlg-frame file-dialog" });
  const sub = el("div", { class: "file-dialog-sub" });
  const heading = dialogHead(ref.name, sub, () => ui.dialogs.close(), { focusTitle: true });
  const path = el("div", { class: "file-path" });
  const controls = el("div", { class: "file-actions" });
  const body = el("div", { class: "dlg-body" });
  heading.prepend(path);
  heading.querySelector(".close-x").before(controls);
  popup.append(heading, body);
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
      owner === null ? "Project files" : ancestorPath([...owner.ancestors, owner], owner.ancestors_omitted, open));
    sub.replaceChildren(el("span", { class: "file-kind" }, label(file)),
      el("span", {}, owner === null ? "Project file" : "On " + owner.id),
      el("span", {}, "Updated by ", actor(latest.author), " ", stamp(ui, latest.recorded_at)), zone);
    controls.replaceChildren(actions(ui, ref, file));
    const facts = el("dl", { class: "file-facts" },
      el("dt", {}, "Kind"), el("dd", {}, file.source === "stored" ? "Ori keeps a copy in the project's ledger storage." :
        file.url ? "A link; Ori does not fetch or keep the target." : "A path on this machine; Ori reads it but keeps no copy."),
      file.size === null ? null : [el("dt", {}, "Size"), el("dd", {}, size(file.size, ui.clock.locale))],
      file.source === "stored" ? null : [el("dt", {}, "Location"), el("dd", { title: file.location }, el("code", {}, file.url ?? file.location))],
      el("dt", {}, "Owner"), el("dd", {}, owner === null ? "The project " + ui.projects.name(ref.project) :
        el("button", { type: "button", class: "link-btn", onClick: () => open(owner) },
          el("span", { class: "id" }, owner.id), " ", owner.title)),
      el("dt", {}, "Updated"), el("dd", {}, actor(latest.author), " ", stamp(ui, latest.recorded_at)));
    const revisions = disclosure(["Revisions and checksums ",
      el("span", { class: "faint" }, file.versions.length, file.more ? "+" : null)], [
      el("dl", { class: "file-facts" }, el("dt", {}, "Current revision"), el("dd", {}, "r" + file.revision),
        file.sha256 === null ? null : [el("dt", {}, "SHA-256"), el("dd", {}, el("code", {}, file.sha256))]),
      versions(ui, ref, file, true),
    ]);
    revisions.open = body.querySelector("details")?.open === true;
    revisions.addEventListener("toggle", updateZone);
    body.replaceChildren(facts, revisions, el("p", { class: "file-read-only muted" }, READ_ONLY));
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
