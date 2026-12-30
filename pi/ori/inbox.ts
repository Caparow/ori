import type { ExtensionAPI, ExtensionContext } from "@earendil-works/pi-coding-agent";

const CHANNEL = "ori-pony-inbox:skipped:v1";

export interface Skipped {
  paths: readonly string[];
  stale: boolean;
}

export interface InboxSource {
  read(): Skipped | undefined;
  subscribe(changed: () => void): () => void;
  refresh(): void;
}

export function inboxSource(events: ExtensionAPI["events"], ctx: ExtensionContext, root: string) {
  const responses: InboxSource[] = [];
  events.emit(CHANNEL, { cwd: ctx.cwd, sessionId: ctx.sessionManager.getSessionId(), root,
    accept(source: InboxSource) { responses.push(source); } });
  const [source] = responses;
  if (responses.length === 1 && source && typeof source.read === "function" && typeof source.subscribe === "function" &&
      typeof source.refresh === "function") return source;
}

function read(source: InboxSource) {
  try {
    const data = source.read();
    if (data && typeof data.stale === "boolean" && Array.isArray(data.paths) && data.paths.length &&
        data.paths.every(path => typeof path === "string" && !/[\p{Cc}\p{Cf}\u2028\u2029]/u.test(path)))
      return { paths: [...data.paths], stale: data.stale };
  } catch {
    // A revoked provider has no current diagnosis.
  }
}

interface Subscription {
  root: string;
  snapshot?: Skipped;
  unsubscribe?: () => void;
}

export function watchInbox(find: ((root: string) => InboxSource | undefined) | undefined, redraw: () => void) {
  let active: Subscription | undefined;
  return {
    read: (project: string | undefined) => active && active.root === project ? active.snapshot : undefined,
    select(root: string | undefined) {
      if (!find || active?.root === root) return;
      const previous = active;
      const current: Subscription | undefined = root ? { root } : undefined;
      active = current;
      try {
        previous?.unsubscribe?.();
        if (!current) return;
        const source = find(current.root);
        if (!source) return;
        const update = () => {
          if (current !== active) return;
          current.snapshot = read(source);
          redraw();
        };
        current.unsubscribe = source.subscribe(update);
        current.snapshot = read(source);
        source.refresh();
      } catch {
        if (current) current.snapshot = undefined;
      } finally {
        if (previous?.snapshot || active?.snapshot) redraw();
      }
    },
  };
}
