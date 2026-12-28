import assert from "node:assert/strict";
import { readFileSync, readdirSync } from "node:fs";
import { registerHooks } from "node:module";
import test from "node:test";

const root = new URL("../src/admin/", import.meta.url);
const sources = new Map(readdirSync(root).filter(file => file.endsWith(".js")).map(file =>
  [file.slice(0, -3), readFileSync(new URL(file, root), "utf8")]));
// Let the module loader resolve multiline imports and re-exports.
async function loadGraph(root, modules) {
  const graph = new Map([...modules.keys()].map(name => [name, new Set()]));
  const hooks = registerHooks({
    resolve(specifier, context, next) {
      const resolved = specifier.startsWith("/admin/")
        ? { url: new URL(specifier.slice(7), root).href, shortCircuit: true } : next(specifier, context);
      if (context.parentURL?.startsWith(root.href) && resolved.url.startsWith(root.href)) {
        graph.get(context.parentURL.slice(root.href.length, -3)).add(resolved.url.slice(root.href.length, -3));
      }
      return resolved;
    },
    load(url, context, next) {
      if (!url.startsWith(root.href)) return next(url, context);
      return { format: "module", source: modules.get(url.slice(root.href.length, -3)), shortCircuit: true };
    },
  });
  try {
    const exports = new Map();
    for (const name of modules.keys()) exports.set(name, await import("/admin/" + name + ".js"));
    return { graph, exports };
  } finally {
    hooks.deregister();
  }
}

const { graph, exports } = await loadGraph(root, new Map(sources)
  .set("vocabulary", "")
  .set("app", sources.get("app").replace(/^boot\(window\);$/m, "")));

test("Portal imports are acyclic", () => {
  const checked = new Set();
  function check(name, path) {
    if (checked.has(name)) return;
    assert(!path.includes(name), [...path, name].join(" -> "));
    for (const dependency of graph.get(name) ?? []) check(dependency, [...path, name]);
    checked.add(name);
  }
  for (const name of graph.keys()) check(name, []);
});

function reachable(name, imports = graph) {
  const result = new Set();
  function visit(source) {
    for (const dependency of imports.get(source) ?? []) {
      if (result.has(dependency)) continue;
      result.add(dependency);
      visit(dependency);
    }
  }
  visit(name);
  return result;
}

function forbid(name, pattern) {
  const match = sources.get(name).match(pattern);
  assert(!match, name + ".js still uses " + match?.[0]);
}

test("DOM primitives are independent of the shell and read operations", () => {
  assert.deepEqual([...graph.get("dom")], []);
  forbid("dom", /#view|\.task-dialog/);
  forbid("dom", /\bui\s*\??\./);
});

for (const [owner, symbols] of [
  ["tags", ["tagPicker", "parseTagList", "routeTags"]],
  ["paging", ["listPaging", "readLeadingPages", "completeFields"]],
  ["read_errors", ["projectReadErrors", "readErrorBanners", "retryRead"]],
  ["shell", ["createModalHost", "createStorage", "createToasts", "createDrafts"]],
]) {
  test(owner + " owns its exports without upward imports", () => {
    for (const symbol of symbols) {
      forbid("dom", new RegExp("\\b" + symbol + "\\b"));
      assert.equal(typeof exports.get(owner)[symbol], "function", owner + " must export " + symbol);
    }
    for (const dependency of reachable(owner)) {
      assert(["dom", "read_errors"].includes(dependency) || owner === "shell" && dependency === "refresh", owner + " -> " + dependency);
    }
    forbid(owner, /\bui\s*\./);
  });
}

test("The refresh queue has no shell state or DOM dependency", () => {
  assert.deepEqual([...graph.get("refresh")], []);
  forbid("refresh", /\b(?:state|shell|document|panel\.el)\s*\.|querySelector/);
});

for (const dependency of ["refresh", "files", "forms", "search"]) {
  test("The application entry point does not import " + dependency, () => {
    assert(!graph.get("app").has(dependency), "app -> " + dependency);
    // The shell binds the scheduler timers. Views and layers compose file, form and search controls.
    const allowed = dependency === "refresh" ? ["shell"] : dependency === "files"
      ? ["layers", "router", "project"] : ["layers", "router"];
    for (const via of graph.get("app")) {
      if (reachable(via).has(dependency)) assert(allowed.includes(via), "app -> " + via + " -> " + dependency);
    }
  });
}

for (const [owner, pattern] of [
  ["router", /\bhistory\s*\.|function parseRoute\b|["']popstate["']/],
  ["layers", /function (?:syncLayers|openLayer|discardTop)\b|openTaskDialog/],
  ["live", /EventSource|function (?:onSnapshot|retryConnection|fetchOverview)\b/],
]) {
  test(owner + " owns its operations outside the application entry point", () => {
    forbid("app", pattern);
    assert(graph.get("app").has(owner));
    assert(!graph.get(owner).has("app"));
    assert(!reachable(owner).has("app"));
  });
}

test("Only the API adapter fetches file previews", () => {
  for (const name of sources.keys()) if (name !== "api") forbid(name, /\bfetch\s*\(/);
});

test("The shell does not inspect view markup to execute shortcuts", () => {
  for (const name of ["app", "commands"]) forbid(name, /\.(?:dcard|file-row|file-dialog|timeline-panel|task-remove|task-question|workspace-project-link)|data-(?:links|clear-filters|unlink-panel|status-panel)/);
});

for (const name of ["needs", "task"]) {
  test(name + " uses decision cards independently of the Decisions page", () => {
    assert(!graph.get(name).has("decision"), name + " -> decision");
    assert(!reachable(name).has("decision"), name + " reaches decision");
    assert(graph.get(name).has("decision_card"));
  });
}

test("The Decisions page uses the shared card implementation", () => {
  assert(graph.get("decision").has("decision_card"));
  assert(!graph.get("decision_card").has("decision"));
  assert(!reachable("decision_card").has("decision"));
});

test("Workspace imports the tree module and expandedBranches applies precedence", async () => {
  assert(graph.get("workspace").has("tree"));
  const { expandedBranches } = await import(root.href + "tree.js");
  const rows = ["A", "B"].map(id => ({ id, has_children: true, status: "planned" }));
  const query = { text: "", tags: [], roots: false };
  const saved = { A: false, B: true };
  const overrides = new Map([["A", false], ["B", true]]);
  const remembered = [{ project: "/ledger", id: "A" }, { project: "/other", id: "B" }];
  const expand = history => expandedBranches(rows, "/ledger", query, { remembered: history, overrides, saved });
  assert.deepEqual(expand(remembered), new Set(["A"]));
  assert.deepEqual(expand(null), new Set(["A"]));
  overrides.clear();
  assert.deepEqual(expand(null), new Set(["B"]));
});

test("Project tabs use timeline filter keys from the Timeline view", () => {
  forbid("project", /\bconst TIMELINE_FILTERS\b|["']tl_(?:task|project)["']/);
});

test("Router filter keys come from their owning views", () => {
  for (const name of ["app", "router"]) {
    forbid(name, /\bconst (?:FILTER_KEYS|SEARCH_KEYS|PROJECT_TABS)\s*=\s*Object\.freeze|["'](?:wfilter|ptype|fstate|pfilter|tl_task|sstatus)["']/);
  }
  for (const view of ["tree", "workspace", "project", "decision", "timeline", "search"]) {
    assert(graph.get("router").has(view), "missing route keys from " + view);
  }
});

test("Production modules contain no dynamic imports", () => {
  for (const name of sources.keys()) forbid(name, /\bimport(?:\s|\/\*[^]*?\*\/|\/\/[^\n]*\n)*\(/);
});

test("Forbidden targets include re-exports through intermediate modules", async () => {
  const { graph: imports } = await loadGraph(new URL("./reexports/", import.meta.url), new Map([
    ["task", 'import { decision } from "/admin/bridge.js";'],
    ["bridge", 'export { decision } from "/admin/decision.js";'],
    ["decision", "export const decision = 1;"],
  ]));
  assert(reachable("task", imports).has("decision"));
});

for (const name of ["router", "layers", "live", "shell"]) {
  test(name + " does not share the application's state or operate on the page root", () => {
    forbid(name, /\bstate\s*\.\s*(?:mounted|press\b|restore|notice|overview|route|pendingClose|entry)|\bviewRoot\b|\bcreateShellRefresh\b/);
    forbid("app", /\bcreate(?:Router|Live|Layers)\(\s*\w+,\s*state\b/);
    forbid(name, /function create(?:Router|Live|Layers)\([^)]*\bstate\b/);
  });
}

test("The shell cannot change a layer's refresh state", () => {
  for (const name of ["app", "shell"]) forbid(name, /\blayer\.(?:stale|reload|opened)\b/);
  forbid("app", /\bstate\.layers\b/);
});

test("History and live connection fields are private to their owners", () => {
  forbid("app", /\b(?:pendingClose|correcting|eventsOpen|fetchOk|pendingForm)\s*:/);
  forbid("live", /replaceChildren|routeHead|operationError/);
});

test("The palette has no direct or indirect view dependencies", () => {
  for (const name of reachable("commands")) assert(["dom", "read_errors"].includes(name), "commands -> " + name);
});

for (const name of ["app", "shell", "commands"]) {
  test(name + " does not assemble shortcut selectors", () => {
    forbid(name, /\b[A-Z]+_LIST\b|\.qrow\b|\[data-list=/);
  });
}

test("Decision shortcuts belong to the card and filter shortcuts to the active view", () => {
  forbid("decision", /\.dcard|\.decision-dialog|data-option/);
  forbid("timeline", /viewRoot|\[data-clear-filters\]/);
  for (const name of sources.keys()) forbid(name, /export const \w+_LIST = Object\.freeze\(\{ (?:list|row|item):/);
});

test("Page refresh and focus restoration stay in the application", () => {
  forbid("shell", /function (?:refreshOnce|refreshPanel|applyRestore|watchFocus)\b|byId\("(?:top|sidebar|main)"\)/);
  assert(!reachable("layers").has("shell"));
});

test("The application delegates view shortcuts to the mounted owner", () => {
  for (const target of ["commands", "task"]) {
    assert(!graph.get("app").has(target), "app -> " + target);
    // Layers open the palette and task dialogs. The router also reads TASK_TABS.
    for (const via of graph.get("app")) {
      if (reachable(via).has(target)) assert(via === "layers" || via === "router" && target === "task");
    }
  }
  forbid("commands", /querySelectorAll\(["']\.|\.closest\(/);
});
