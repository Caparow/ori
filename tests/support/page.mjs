// Probes of the portal document by CSS selector, shared by the suites that address it with document.querySelector.
export const OWNER = Object.freeze({ kind: "owner" });

const js = JSON.stringify;

/**
 * node reads a property or call expression of the first match (null when there is none); ready and gone wait for the
 * selector to match or to stop matching; visible and shown are the same for the first match's checkVisibility().
 */
export function pageProbes(evaluate, wait) {
  const node = (selector, expression) => evaluate("document.querySelector(" + js(selector) + ")?." + expression + " ?? null");
  const exists = (selector) => evaluate("Boolean(document.querySelector(" + js(selector) + "))");
  const text = (selector) => node(selector, "innerText");
  const attr = (selector, name) => node(selector, "getAttribute(" + js(name) + ")");
  const contains = (selector, part) => wait(async () => (await text(selector))?.includes(part), selector + " contains " + part);
  const ready = (selector) => wait(() => exists(selector), selector);
  const gone = (selector) => wait(async () => !await exists(selector), selector + " disappears");
  const visible = (selector) => evaluate("Boolean(document.querySelector(" + js(selector) + ")?.checkVisibility())");
  const shown = (selector) => wait(() => visible(selector), selector);
  return { node, exists, text, attr, contains, ready, gone, visible, shown };
}
