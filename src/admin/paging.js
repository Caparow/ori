import { el, operationError } from "/admin/dom.js";

/** The error code of a list cursor that a change made between two pages has invalidated. */
export const CURSOR_STALE = "cursor_stale";
/** How many times a load restarts from the first page after a stale cursor before the error is rethrown. */
export const STALE_RESTARTS = 3;

/** Keep one extra page pending until its read is applied or the list changes. */
export function pageRequest(reload, remember) {
  let pending = false;
  return {
    get pending() { return pending; },
    loadMore() {
      pending = true;
      return reload();
    },
    reset() { pending = false; },
    accept(pages) {
      pending = false;
      remember(pages);
    },
  };
}

/** Load more requests one extra page for the next explicit reload. Only an applied read changes history. */
export function listPaging({ api, reloadView, remember }, errorTitle, { catchInitial }) {
  const request = pageRequest(reloadView, pages => remember({ pages }));
  const failure = el("div", { hidden: true });
  function clearFailure() {
    failure.replaceChildren();
    failure.hidden = true;
  }
  return {
    failure,
    reset() {
      request.reset();
      clearFailure();
    },
    async loadMore(event) {
      const button = event.currentTarget;
      if (button.getAttribute("aria-disabled") === "true") return;
      button.setAttribute("aria-disabled", "true");
      try {
        await request.loadMore();
      } finally {
        button.removeAttribute("aria-disabled");
      }
    },
    async read(change, pages, read) {
      const more = request.pending && change.reload;
      try {
        return { ...await read(more ? pages + 1 : pages), more };
      } catch (error) {
        if (!more && !catchInitial) throw error;
        if (!api.isError(error, null) || api.isUnreachable(error) || api.isError(error, CURSOR_STALE)) throw error;
        return { error };
      }
    },
    accept(result) {
      if (result.error) {
        failure.replaceChildren(operationError(errorTitle, result.error));
        failure.hidden = false;
        return false;
      }
      clearFailure();
      if (result.more) request.accept(result.pages);
      return true;
    },
  };
}

/** Collect project failures only on operations that report them. */
export function readListPages(api, operation, args, count, more) {
  const request = async cursor => {
    const page = await api.call(operation, cursor === null ? args : { ...args, cursor });
    if (operation === "artifact_list" || operation === "task_links") return { ...page, unavailable: [] };
    return page;
  };
  return readLeadingPages(api, request, count, more);
}

/** Every page of a list operation, concatenated; restarts like readLeadingPages. */
export async function readPages(api, operation, args) {
  return (await readListPages(api, operation, args, Infinity, () => true)).items;
}

/** The text of a task_read continuation from a served cursor on; the cursor of a served continuation is always a string. */
export async function readContinuation(api, scope, cursor) {
  if (typeof cursor !== "string") throw new TypeError("A continuation starts from a string cursor");
  let text = "";
  do {
    const page = await api.call("task_read", { ...scope, cursor });
    if (typeof page.text !== "string" || page.next_cursor === cursor) throw new Error("Invalid task_read continuation");
    text += page.text;
    cursor = page.next_cursor;
  } while (cursor !== null);
  return text;
}

export async function completeFields(api, scope, record, fields) {
  for (const part of record.continuations ?? []) {
    if (!fields.includes(part.field)) continue;
    const path = part.field.slice(1).split("/");
    const key = path.pop();
    const owner = path.reduce((value, name) => value[name], record);
    const text = await readContinuation(api, scope, part.cursor);
    owner[key] = part.encoding === "json" ? JSON.parse(text) : owner[key] + text;
  }
}

/** The first count pages, while more() holds after each; a cursor made stale by a change between pages restarts the load from the first page. */
export async function readLeadingPages(api, request, count, more) {
  for (let restart = 0; ; restart += 1) {
    try {
      const items = [];
      const unavailable = [];
      let cursor = null;
      let pages = 0;
      for (;;) {
        const page = await request(cursor);
        items.push(...page.items);
        unavailable.push(...page.unavailable);
        cursor = page.next_cursor;
        pages += 1;
        if (cursor === null || pages >= count || !more(pages, page.items)) break;
      }
      return { items, cursor, pages, unavailable };
    } catch (error) {
      if (!api.isError(error, CURSOR_STALE) || restart === STALE_RESTARTS) throw error;
    }
  }
}
