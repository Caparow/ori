const STALE_RETRY_MS = 1000;

export function createRefresh({ cancel, schedule }, { idle, stale, refreshOnce, refreshPanel }) {
  const queue = { pending: null, running: null, retry: 0, next: null };

  function merged(pending, part) {
    return pending === null ? part : {
      fetch: pending.fetch || part.fetch,
      projects: pending.projects === null || part.projects === null ? null : new Set([...pending.projects, ...part.projects]),
      view: pending.view || part.view,
      reload: Boolean(pending.reload || part.reload),
      layers: new Set([...pending.layers, ...part.layers]),
      panels: new Set([...pending.panels ?? [], ...part.panels ?? []]),
    };
  }

  /**
   * One refresh at a time; requests arriving meanwhile join one follow-up. part: {fetch, projects (null for all),
   * view, layers, panels}. A failure rejects enqueue and the failed part joins the next request. A stale read can
   * leave a delayed retry pending when enqueue resolves. Use enqueueAndWait to follow that retry to completion.
   */
  function enqueue(part) {
    queue.pending = merged(queue.pending, part);
    if (queue.running === null) {
      queue.running = drain().finally(() => {
        queue.running = null;
      });
      if (queue.next !== null) {
        queue.next.resolve(queue.running);
        queue.next = null;
      }
    }
    return queue.running;
  }

  async function enqueueAndWait(part) {
    await enqueue(part);
    while (queue.running !== null || queue.pending !== null) {
      if (queue.running !== null) await queue.running;
      else {
        queue.next ??= Promise.withResolvers();
        await queue.next.promise;
      }
    }
  }

  async function drain() {
    const failures = [];
    let unapplied = null;
    let repeat = false;
    cancel(queue.retry);
    while (queue.pending !== unapplied) {
      await idle();
      const part = queue.pending;
      queue.pending = null;
      unapplied = null;
      try {
        await refreshOnce(part);
      } catch (error) {
        if (!stale(error)) failures.push(error);
        repeat = stale(error);
        // The panels are refreshed below; a reload the owner asked for must not later paint over a new draft.
        const arrived = queue.pending;
        queue.pending = merged(arrived, { ...part, reload: false, panels: new Set() });
        if (arrived === null) unapplied = queue.pending;
      } finally {
        for (const panel of part.panels ?? []) await refreshPanel(panel, part.fetch);
      }
    }
    if (repeat && queue.pending !== null) queue.retry = schedule(retry, STALE_RETRY_MS);
    if (failures.length) throw failures[0];
  }

  function retry() {
    return enqueue({ fetch: false, projects: new Set(), view: false, layers: new Set() });
  }

  return { enqueue, enqueueAndWait, pendingReload: () => queue.pending?.reload };
}
