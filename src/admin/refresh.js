/**
 * The refresh queue of the shell: one refresh at a time over the shell's state. shell holds the view root, the drafts, the
 * overview and render operations and the idle and interaction gates; returns {enqueue, applyRestore} for the shell and
 * {settleDraft, watchFocus} for createDrafts and the tests.
 */
export function createRefresh(window, state, shell) {
  const queue = { pending: null, running: null };
  const byId = (id) => window.document.getElementById(id);
  const { viewRoot, drafts, focusHeading, unreachable, loadOverview, render, renderNav, offline, updateZone,
    idle, interactionIdle, interacting } = shell;

  function applyRestore() {
    const restore = state.restore;
    // Only the page needs to finish rendering. A dialog request can outlive the dialog.
    if (restore === null || state.mounted.loading) return;
    state.restore = null;
    if (restore.scroll !== null) {
      // A wrapped zone label changes the document height and the browser’s scroll anchor.
      updateZone();
      window.scrollTo(0, restore.scroll);
    }
    if (restore.heading) focusHeading(window.document);
    if (restore.focus === null) return;
    for (const region of [byId("top"), byId("sidebar"), byId("main")]) {
      const target = [...region.querySelectorAll("[data-focus]")].find((e) => e.getAttribute("data-focus") === restore.focus &&
        e.checkVisibility());
      if (target) {
        target.focus({ preventScroll: true });
        return;
      }
    }
  }

  /**
   * Wraps a refresh's canApply: views call it as a gate before each step that may change the DOM, so the control
   * focused in root at the latest permitted call is the one the refresh may remove, and settle() gives the page
   * heading the focus if it did. A call made after the focus left root keeps the earlier record.
   */
  function watchFocus(root, canApply) {
    let focused = null;
    return {
      canApply() {
        const permitted = canApply();
        if (permitted && root.contains(window.document.activeElement)) focused = window.document.activeElement;
        return permitted;
      },
      settle() {
        if (focused !== null && !focused.isConnected) focusHeading(window.document);
      },
    };
  }

  /**
   * One refresh at a time; requests arriving meanwhile join one follow-up. part: {fetch, projects (null for all),
   * view, layers, panels}. Resolves when the queue is empty.
   */
  function enqueue(part) {
    const pending = queue.pending;
    queue.pending = pending === null ? part : {
      fetch: pending.fetch || part.fetch,
      projects: pending.projects === null || part.projects === null ? null : new Set([...pending.projects, ...part.projects]),
      view: pending.view || part.view,
      reload: Boolean(pending.reload || part.reload),
      layers: new Set([...pending.layers, ...part.layers]),
      panels: new Set([...pending.panels ?? [], ...part.panels ?? []]),
    };
    if (queue.running === null) {
      queue.running = drain().finally(() => {
        queue.running = null;
      });
    }
    return queue.running;
  }

  async function drain() {
    while (queue.pending !== null) {
      await idle();
      const part = queue.pending;
      queue.pending = null;
      try {
        await refreshOnce(part);
      } finally {
        for (const panel of part.panels ?? []) {
          const canStart = () => panel.el.isConnected;
          const canApply = () => {
            if (!canStart()) return false;
            if (!interacting()) return true;
            state.press.panels.add(panel);
            state.press.skipped = true;
            return false;
          };
          if (canStart()) await refreshPart(panel, { canApply }, part.fetch);
        }
      }
    }
  }

  async function refreshOwner(part, root, owner, change) {
    const refreshed = await refreshPart(owner, change, part.fetch);
    if (refreshed && !change.initial && root !== null) {
      for (const panel of part.panels ?? []) {
        if (root.contains(panel.el)) part.panels.delete(panel);
      }
    }
    return refreshed;
  }

  async function refreshOnce(part) {
    if (state.overview === null) return;
    if (part.fetch) {
      const before = state.overview.status.projects.map((row) => row.project).join("\n");
      if (!await loadOverview()) return;
      await interactionIdle();
      if (state.overview.status.projects.map((row) => row.project).join("\n") !== before) render(state.route);
      else renderNav();
    }
    const paths = state.overview.status.projects.map((row) => row.project);
    const projects = part.projects ?? new Set(paths);
    const project = state.route.project;
    const mount = state.mounted;
    const overview = state.overview;
    if (mount !== null && (part.view || (part.fetch && (project === null || projects.has(project))))) {
      const changes = new Set([...mount.stale, ...projects]);
      const reload = Boolean(part.reload);
      // A reload the owner asked for paints over a dirty draft; automatic refreshes wait for it (3.3).
      // An interaction holds only the render: the read starts (canStart), and the views skip applying it (canApply).
      const permitted = (interactionHolds) => state.mounted === mount &&
        (reload || canRefresh(viewRoot, mount.stale, changes, interactionHolds));
      const canStart = () => permitted(false);
      if (canStart()) {
        mount.stale.clear();
        const focus = watchFocus(viewRoot, () => permitted(true));
        await refreshOwner(part, viewRoot, mount.view, { projects: changes, overview, canApply: focus.canApply, reload, initial: false });
        if (state.mounted === mount) focus.settle();
        if (state.mounted === mount && mount.loading && !queue.pending?.reload) {
          mount.loading = false;
          applyRestore();
        }
        // Dirty kept cards were skipped: their refresh stays pending until the layer settles.
        if (state.mounted === mount && drafts.dirty(viewRoot)) for (const changed of changes) mount.stale.add(changed);
      }
    }
    for (const layer of [...state.layers]) {
      if (!state.layers.includes(layer)) continue;
      if (layer.kind === "form" || layer.kind === "tool") continue;
      const scoped = layer.kind === "search" || projects.has(layer.ref.project);
      if (!scoped || !(part.fetch || part.layers.has(layer))) continue;
      const root = layer.handle.root();
      if (layer !== state.layers.at(-1) || layer.object === null) {
        for (const project of projects) layer.stale.add(project);
        continue;
      }
      const changes = new Set([...layer.stale, ...projects]);
      const reload = layer.reload;
      const permitted = (interactionHolds) => {
        if (!state.layers.includes(layer)) return false;
        if (layer !== state.layers.at(-1)) {
          for (const project of changes) layer.stale.add(project);
          return false;
        }
        return reload || canRefresh(root, layer.stale, changes, interactionHolds);
      };
      const canStart = () => permitted(false);
      const canApply = () => permitted(true);
      const changed = part.fetch || layer.stale.size > 0;
      const change = { projects: changes, overview, canApply, reload, initial: !layer.opened && !changed };
      if (canStart()) {
        layer.stale.clear();
        layer.reload = false;
        layer.opened = true;
        if (!await refreshOwner(part, root, layer.object, change) && reload) {
          for (const project of changes) layer.stale.add(project);
        }
      }
      if (layer === state.layers.at(-1) && drafts.dirty(root) && layer.stale.size && layer.object.defer) {
        await refreshPart({ refresh: () => layer.object.defer(() => {
          layer.reload = true;
          return enqueue({ fetch: false, projects: new Set(layer.stale), view: false, layers: new Set([layer]) });
        }) }, change, part.fetch);
      }
    }
  }

  function canRefresh(root, stale, projects, interactionHolds) {
    const pressed = interactionHolds && interacting();
    if (!pressed && (root === null || !drafts.dirty(root))) return true;
    for (const project of projects) stale.add(project);
    if (pressed) state.press.skipped = true;
    return false;
  }

  function settleDraft(root) {
    const mount = state.mounted;
    if (root === viewRoot && mount !== null && mount.stale.size) {
      enqueue({ fetch: false, projects: new Set(mount.stale), view: true, layers: new Set() });
      return;
    }
    const layer = state.layers.find((item) => item.handle.root() === root);
    if (layer !== undefined && layer.stale.size) {
      enqueue({ fetch: false, projects: new Set(layer.stale), view: false, layers: new Set([layer]) });
    }
  }

  /**
   * Refresh a view or layer under the error rule (3.3): DAEMON_UNREACHABLE shows the offline banner and returns false;
   * any other error propagates. A part that did not fetch the overview (fetched false) queues one overview fetch, which
   * decides whether the banner stays; a failure inside a fetch part keeps the banner until the next change or snapshot.
   */
  async function refreshPart(object, change, fetched) {
    try {
      await object.refresh(change);
    } catch (error) {
      if (!unreachable(error)) throw error;
      offline();
      if (!fetched) enqueue({ fetch: true, projects: null, view: false, layers: new Set() });
      return false;
    }
    return true;
  }

  return { enqueue, applyRestore, settleDraft, watchFocus };
}
