import { DAEMON_UNREACHABLE_MESSAGE } from "/admin/api.js";
import { el, button, dialogHead, operationError } from "/admin/dom.js";
import { dialogKey, withRoute } from "/admin/router.js";
import { openTaskDialog, TASK_ACTIONS, TASK_TABS } from "/admin/task.js";
import { FORM_KINDS, openForm } from "/admin/forms.js";
import { fileDialogFrame, fileLoadingHead, openArtifactDialog } from "/admin/files.js";
import { openSearch } from "/admin/search.js";
import { openCommands } from "/admin/commands.js";
import { openBulkDialog } from "/admin/bulk.js";

const FORM_KEY = "form:";
const SEARCH_KEY = "search";

function openDialog(ui, host, ref, isActive) {
  switch (ref.kind) {
    case "task":
    case "decision":
      return openTaskDialog(ui, host, ref, isActive);
    case "artifact":
      return openArtifactDialog(ui, host, ref);
    default:
      throw new RangeError("Unknown dialog: " + ref.kind);
  }
}

function dialogLabel(ref) {
  return ref.kind === "artifact" ? ref.name : ref.id;
}

export function createLayers(host, ui, routes, { enqueue, commands, closeSheet, onEmpty, onMissing, writesBlocked }) {
  const stack = [];
  let pendingForm = null;
  const { api, drafts } = ui;
  const { base, pageEntry, returnToOpener } = routes;
  // A drawer underneath a secondary dialog only survives while its original layer is held.
  function chain(route, entry) {
    const items = [];
    const under = entry.under;
    if (under && route.dialog !== null && route.dialog.kind !== "task") {
      const held = under.kind === "decision" && under.under ? [under.under, under] : [under];
      for (const ref of held) {
        const key = dialogKey(ref);
        if (stack.some((layer) => layer.key === key)) items.push({ key, kind: "dialog", ref });
      }
    }
    if (route.dialog !== null) items.push({ key: dialogKey(route.dialog), kind: "dialog", ref: route.dialog });
    if (route.form !== null) items.push({ key: FORM_KEY + route.form, kind: "form", ref: null });
    else if (route.search !== null) items.push({ key: SEARCH_KEY, kind: "search", ref: null });
    else if (route.tool) items.push({ key: route.tool, kind: "tool", ref: null });
    // Bulk actions live only in this document, never in a URL or a history entry.
    const last = stack.at(-1);
    if (last?.kind === "bulk" && last.route === route) items.push(last);
    return items;
  }

  function topLayerChange(route) {
    if (route.form !== null) return { form: null };
    if (route.search !== null) return { search: null };
    if (route.tool) return { tool: null };
    return { dialog: null };
  }

  /** Open a layer by pushing its route; false when the owner kept a draft the new route would discard. */
  function openLayer(changes, extra) {
    const next = withRoute(ui.router.route(), changes);
    // A form or search opened over a secondary dialog keeps the task held below it.
    const entry = changes.dialog === undefined && routes.entry().under ? { under: routes.entry().under, ...extra } : extra;
    if (!confirmLayers(next, entry)) return false;
    closeSheet(true);
    routes.push(next, entry);
    return true;
  }

  function confirmLayers(next, entry) {
    const kept = chain(next, entry).map((item) => item.key);
    const firstReplaced = stack.findIndex((layer, index) => kept[index] !== layer.key);
    const retained = firstReplaced === -1 ? stack.length : firstReplaced;
    if (next.form === "unlink" && retained === kept.length - 1 && stack[retained - 1]?.object?.unlinkBusy?.()) return false;
    if (firstReplaced !== -1) {
      for (const layer of stack.slice(firstReplaced).reverse()) {
        const root = layer.handle.root();
        if (root !== null && drafts.dirty(root)) return drafts.confirmDiscard(root);
      }
    }
    return true;
  }

  function secondary(kind) {
    const dialog = ui.router.route().dialog;
    if (ui.router.route().form !== null || ui.router.route().search !== null || !dialog) return {};
    if (dialog.kind === "task") return { under: dialog };
    if (kind === "artifact" && dialog.kind === "decision") {
      return { under: routes.entry().under ? { ...dialog, under: routes.entry().under } : dialog };
    }
    return {};
  }

  const dialogs = {
    openBulk(context) {
      if (writesBlocked() || stack.at(-1)?.kind === "bulk" || routes.pending()) return;
      const layer = { key: "bulk", kind: "bulk", route: ui.router.route(), handle: host.open(), stale: new Set() };
      stack.push(layer);
      layer.object = openBulkDialog(ui, layer.handle, context);
    },
    openTask(ref, tab) {
      const kind = ref.type === "decision" ? "decision" : "task";
      const dialog = Object.freeze({ kind, project: ref.project, id: ref.id, tab: tab ?? TASK_TABS[0] });
      return openLayer({ dialog, form: null, search: null, tool: null }, kind === "decision" ? secondary(kind) : {});
    },
    openArtifact(ref) {
      const dialog = Object.freeze({ kind: "artifact", project: ref.project, name: ref.name, task: ref.task, revision: ref.revision });
      return openLayer({ dialog, form: null, search: null, tool: null }, secondary(dialog.kind));
    },
    openForm(kind, context) {
      if (!FORM_KINDS.includes(kind)) throw new RangeError("Unknown form: " + kind);
      if (writesBlocked()) {
        ui.toast(DAEMON_UNREACHABLE_MESSAGE);
        return Promise.resolve(null);
      }
      return new Promise((resolve) => {
        pendingForm = { kind, context, resolve };
        if (!openLayer({ form: kind, search: null }, {})) {
          pendingForm = null;
          resolve(null);
        }
      });
    },
    openSearch(search) {
      return openLayer({ search: Object.freeze({ search: "", ...search }), form: null }, {});
    },
    async missingTask(root) {
      const layer = stack.at(-1);
      if (layer?.handle.root() !== root || !await dialogs.close()) return;
      missingNotice(layer);
    },
    /** Return to the opening entry across tab changes, or replace a directly loaded dialog. */
    async close() {
      // A close already traversing back settles every caller that asks meanwhile.
      const pending = routes.pending();
      if (pending) return pending;
      const route = ui.router.route();
      if (stack.length === 0) return true;
      if (dismissBulk()) return true;
      const root = stack.at(-1).handle.root();
      if (root !== null && !drafts.confirmDiscard(root)) return false;
      if (routes.entry().pushed) return returnToOpener();
      const entry = base();
      let next = withRoute(route, topLayerChange(route));
      if (!route.tool && route.form === null && route.search === null && entry.under) {
        const under = entry.under;
        next = withRoute(route, { dialog: Object.freeze({ kind: under.kind, project: under.project, id: under.id, tab: under.tab }) });
        if (under.under) entry.under = under.under;
        else delete entry.under;
      }
      routes.replace(next, entry);
      return true;
    },
  };

  function dismissBulk() {
    if (stack.at(-1)?.kind !== "bulk") return false;
    discardTop(true);
    return true;
  }

  // Modal layers: after every render the host's stack equals the route's chain.
  function syncLayers(route) {
    const wanted = chain(route, routes.entry());
    let keep = 0;
    while (keep < wanted.length && keep < stack.length && stack[keep].key === wanted[keep].key) keep += 1;
    const topKept = stack[keep - 1];
    if (topKept?.object && keep === wanted.length && !topKept.object.update(route)) keep -= 1;
    while (stack.length > keep) discardTop(stack.length === keep + 1 && keep === wanted.length);
    for (const item of wanted.slice(keep)) openLayerFor(item, route);
  }

  function discardTop(returning) {
    const layer = stack.pop();
    const owner = layer.form?.unlinkOwner;
    if (owner?.object && layer.handle.root()?.getAttribute("aria-busy") === "true") {
      owner.object.setDismissedUnlink(true);
    }
    layer.object?.dispose?.();
    host.close(returning);
    if (stack.length === 0) onEmpty();
    layer.form?.resolve(layer.form.result);
    const below = stack.at(-1);
    if (below?.object && below.stale.size) {
      const projects = new Set(below.stale);
      enqueue({ fetch: false, projects, view: false, layers: new Set([below]) });
    }
  }

  function openLayerFor(item, route) {
    const layer = { key: item.key, kind: item.kind, ref: item.ref, object: null, stale: new Set(), handle: host.open(),
      form: null, reload: false, opened: false };
    stack.push(layer);
    if (item.kind === "form") {
      const pending = pendingForm !== null && pendingForm.kind === route.form ? pendingForm : null;
      pendingForm = null;
      const dialog = route.dialog;
      const context = pending !== null ? pending.context : Object.freeze({
        project: dialog !== null ? dialog.project : route.project,
        task: route.form !== "new-task" && dialog !== null && (dialog.kind === "task" || dialog.kind === "decision") ? dialog.id : null,
        path: null,
      });
      const below = stack.at(-2);
      const unlinkOwner = route.form === "unlink" && below?.kind === "dialog" &&
        (below.ref.kind === "task" || below.ref.kind === "decision") &&
        below.ref.project === context.project && below.ref.id === context.task ? below : null;
      layer.form = { resolve: pending === null ? () => {} : pending.resolve, result: null, unlinkOwner };
      openForm(ui, layer.handle, route.form, context).then(async (result) => {
        layer.form.result = result;
        if (!unlinkOwner?.object || !result) return;
        if (result.dismissed) {
          if (!stack.includes(unlinkOwner)) return;
          unlinkOwner.object.setDismissedUnlink(false);
          if (result.receipt) unlinkOwner.object.unlinked(result.receipt);
          ui.toast(result.notice);
          return;
        }
        // A pushed form returns through popstate. Direct URLs have already replaced the route.
        const close = routes.pending();
        if (close) await close;
        if (stack.at(-1) === unlinkOwner) unlinkOwner.object.unlinked(result);
      });
    } else if (item.kind === "tool") {
      openCommands(ui, layer.handle, route.tool, commands(), ui.projects.all(), TASK_ACTIONS);
    } else if (item.kind === "search") {
      layer.object = openSearch(ui, layer.handle, route.search);
      enqueue({ fetch: false, projects: null, view: false, layers: new Set([layer]) });
    } else {
      runOpener(layer);
    }
  }

  function missingNotice(layer) {
    onMissing(layer.ref.project, dialogLabel(layer.ref));
  }

  function runOpener(layer) {
    const file = layer.ref.kind === "artifact";
    const skeleton = (kind) => el("div", { class: "skel skel-" + kind, "aria-hidden": "true" });
    let head;
    if (file) {
      head = fileLoadingHead(ui, layer.ref, () => dialogs.close());
    } else {
      head = dialogHead("Loading...", null, () => dialogs.close(), { hideTitle: true });
      head.querySelector(".close-x").before(skeleton("title"));
      head.append(el("div", { class: "muted" }, dialogLabel(layer.ref), " · Loading…"));
    }
    head.querySelector(".close-x").autofocus = true;
    const frame = (attributes, ...children) => (file ? fileDialogFrame(attributes, ...children) : el("div", attributes, ...children));
    layer.handle.show(frame({ class: "dlg-frame dlg-loading", "data-dialog": "loading", "aria-busy": "true" },
      head, el("div", { class: "tabs" }, skeleton("line"), skeleton("line"), skeleton("line")),
      el("div", { class: "dlg-body" }, file ? el("p", { class: "muted" }, "Loading…") : null, el("div", { class: "task-work" },
        el("div", {}, skeleton("block"), skeleton("line"), skeleton("line"), skeleton("line")),
        el("div", {}, skeleton("block"), skeleton("line"))))),
    { size: layer.ref.kind === "task" ? "wide" : layer.ref.kind });
    openDialog(ui, layer.handle, layer.ref, () => stack.includes(layer)).then((object) => {
      if (!stack.includes(layer) || object === null) return;
      layer.object = object;
      if (layer === stack.at(-1) && layer.ref.kind !== "artifact") object.update(ui.router.route());
      // Changes that arrived while the opening fetch was in flight refresh the dialog once.
      const projects = layer.stale.size ? new Set(layer.stale) : new Set([layer.ref.project]);
      enqueue({ fetch: false, projects, view: false, layers: new Set([layer]) });
    }, (error) => {
      if (!api.isError(error, null)) throw error;
      if (!stack.includes(layer)) return;
      if (api.isNotFound(error)) {
        missingNotice(layer);
        const next = withRoute(ui.router.route(), { dialog: null });
        routes.replace(next, pageEntry());
        return;
      }
      layer.handle.show(openFailure(layer, error), { size: "narrow" });
    });
  }

  function openFailure(layer, error) {
    const title = "Ori did not open " + dialogLabel(layer.ref) + ".";
    const close = () => dialogs.close();
    return el("div", { "data-dialog": "error", class: "dlg-frame" },
      dialogHead(title, null, close),
      el("div", { class: "dlg-body" }, operationError(null, error)),
      el("div", { class: "dlg-foot" },
        button("Close", close, "btn"),
        button("Retry", () => runOpener(layer), "btn primary")));
  }

  return {
    dialogs, syncLayers, confirmLayers, openLayer, dismissBulk,
    roots: () => stack.map((layer) => layer.handle.root()).filter((root) => root !== null),
    acceptsKeys() {
      const layer = stack.at(-1);
      return !layer || (layer.kind === "dialog" && layer.object !== null);
    },
    shortcut(key, page) {
      if (!stack.length) return page();
      return stack.at(-1).object.shortcut?.(key);
    },
    ...createLayerRefresh(stack, drafts, enqueue),
  };
}

export function createLayerRefresh(stack, drafts, enqueue) {
  function settleDraft(root) {
    const layer = stack.find((item) => item.handle.root() === root);
    if (layer !== undefined && layer.stale.size) {
      enqueue({ fetch: false, projects: new Set(layer.stale), view: false, layers: new Set([layer]) });
    }
  }

  function held() {
    const projects = new Set();
    const layers = new Set();
    for (const layer of stack) {
      if (layer.stale.size === 0) continue;
      layers.add(layer);
      for (const project of layer.stale) projects.add(project);
    }
    return { projects, layers };
  }

  async function refresh(part, projects, overview, { canRefresh, refreshOwner, refreshPart }) {
    for (const layer of [...stack]) {
      if (!stack.includes(layer)) continue;
      if (layer.kind === "form" || layer.kind === "tool" || layer.kind === "bulk") continue;
      const scoped = layer.kind === "search" || projects.has(layer.ref.project);
      if (!scoped || !(part.fetch || part.layers.has(layer))) continue;
      const root = layer.handle.root();
      if (layer !== stack.at(-1) || layer.object === null) {
        for (const project of projects) layer.stale.add(project);
        continue;
      }
      const changes = new Set([...layer.stale, ...projects]);
      const reload = layer.reload;
      const defer = () => {
        for (const project of changes) layer.stale.add(project);
      };
      const permitted = (interactionHolds) => {
        if (!stack.includes(layer)) return false;
        if (layer !== stack.at(-1)) {
          defer();
          return false;
        }
        if (reload || canRefresh(root, interactionHolds)) return true;
        defer();
        return false;
      };
      const canStart = () => permitted(false);
      const canApply = () => permitted(true);
      const changed = part.fetch || layer.stale.size > 0;
      const change = { projects: changes, overview, canApply, reload, initial: !layer.opened && !changed };
      if (canStart()) {
        layer.stale.clear();
        layer.reload = false;
        layer.opened = true;
        if (!await refreshOwner(part, root, layer.object, change, defer) && reload) defer();
      }
      if (layer === stack.at(-1) && drafts.dirty(root) && layer.stale.size && layer.object.defer) {
        await refreshPart({ refresh: () => layer.object.defer(() => {
          layer.reload = true;
          return enqueue({ fetch: false, projects: new Set(layer.stale), view: false, layers: new Set([layer]) });
        }) }, change, part.fetch);
      }
    }
  }

  return { settleDraft, held, refresh };
}
