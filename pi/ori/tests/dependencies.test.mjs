import assert from "node:assert/strict";
import { globSync, readFileSync } from "node:fs";
import { posix } from "node:path";
import test from "node:test";

import { SyntaxKind } from "typescript/ast";
import { API } from "typescript/sync";

const parser = new API();
test.after(() => parser.close());

function imports(source) {
  const edges = [];
  const file = parser.createSourceFile("module.ts", source);
  function visit(node) {
    if (node.kind === SyntaxKind.ImportDeclaration || node.kind === SyntaxKind.ExportDeclaration && node.moduleSpecifier) {
      const clause = node.importClause;
      const names = clause?.namedBindings?.elements ?? node.exportClause?.elements;
      const typeOnly = node.isTypeOnly || clause?.isTypeOnly;
      const path = node.moduleSpecifier.text;
      if (!names?.length || clause?.name) edges.push({ path, kind: typeOnly ? "type" : "runtime" });
      for (const name of names ?? []) edges.push({ path, kind: typeOnly || name.isTypeOnly ? "type" : "runtime" });
    } else if (node.kind === SyntaxKind.CallExpression &&
      (node.expression.kind === SyntaxKind.ImportKeyword || node.expression.kind === SyntaxKind.Identifier && node.expression.text === "require")) {
      const path = node.arguments[0];
      if (path?.kind === SyntaxKind.StringLiteral || path?.kind === SyntaxKind.NoSubstitutionTemplateLiteral) {
        edges.push({ path: path.text, kind: "dynamic" });
      }
    }
    node.forEachChild(visit);
  }
  try {
    visit(file.sourceFile);
    return edges;
  } finally {
    file.dispose();
  }
}

test("compact syntax and aliases still forbid toolkit dependencies on the extension", () => {
  for (const source of ['import{A as B}from"ori"', 'export{type B}from"ori"', 'import("ori")', 'require("ori")']) {
    const modules = fixture([["ori/index", ""], ["ori-api/src/client", source]]);
    assert.throws(() => checkPackages(modules), /ori-api\/src\/client -> ori\/index/, source);
  }
  assert.deepEqual(imports('// import { A } from "ori";\nconst label = \'export * from "ori";\';'), []);
});

test("dependency checks include multiline type imports and re-exports", () => {
  assert.deepEqual(imports('import {\n type A,\n B,\n} from "./a.js";\nexport type {\n C\n} from "./c.js";\nexport * from "./d.js";'), [
    { path: "./a.js", kind: "type" }, { path: "./a.js", kind: "runtime" },
    { path: "./c.js", kind: "type" }, { path: "./d.js", kind: "runtime" },
  ]);
});

test("a default import followed by a namespace import is a dependency", () => {
  assert.deepEqual(imports('import D, * as N from "./peer.js";'), [{ path: "./peer.js", kind: "runtime" }]);
});

function dependencies(source, code) {
  return imports(code).map(({ path, kind }) => {
    if (path === "ori-api") return { path: "ori-api/src/index", local: true, kind };
    if (path === "ori") return { path: "ori/index", local: true, kind };
    if (!path.startsWith(".")) return { path, local: false, kind };
    const target = posix.join(posix.dirname(source), path).replace(/\.[jt]s$/, "");
    return { path: target, local: !target.startsWith("ori-api/contract/"), kind };
  });
}

const root = new URL("../../", import.meta.url);
const files = globSync(["ori/*.ts", "ori/ui/**/*.ts", "ori-api/src/**/*.ts"], { cwd: root });
const graph = new Map(files.map(file => {
  const name = file.slice(0, -3);
  return [name, dependencies(name, readFileSync(new URL(file, root), "utf8"))];
}));

function walk(modules, roots, inspect) {
  const completed = new Set();
  function visit(file, chain) {
    if (completed.has(file)) return;
    assert(modules.has(file), chain.join(" -> "));
    for (const edge of modules.get(file)) {
      if (edge.local) {
        assert(!chain.includes(edge.path), [...chain, edge.path].join(" -> "));
        visit(edge.path, [...chain, edge.path]);
      }
      inspect(file, edge, chain);
    }
    completed.add(file);
  }
  for (const file of roots) visit(file, [file]);
  return completed;
}

function checkPackages(modules) {
  return walk(modules, modules.keys(), (file, edge) => {
    if (file.startsWith("ori-api/")) assert(!edge.path.startsWith("ori/"), file + " -> " + edge.path);
  });
}

function fixture(entries) {
  return new Map(entries.map(([name, code]) => [name, dependencies(name, code)]));
}

for (const [first, second] of [["type A", "B"], ["B", "type A"]]) {
  test("dependencies retain both kinds for " + first + ", " + second, () => {
    const edges = dependencies("ori/index", 'import { ' + first + ', ' + second + ' } from "./peer.js";');
    assert.deepEqual(edges.map(edge => edge.kind).sort(), ["runtime", "type"]);
  });
}

test("a disconnected re-export and type import form a cycle", () => {
  const modules = fixture([
    ["ori/index", ""],
    ["ori/a", 'export * from "./b.js";'],
    ["ori/b", 'import type { A } from "./a.js";'],
  ]);
  assert.throws(() => checkPackages(modules), /ori\/a -> ori\/b -> ori\/a/);
});

test("cross-package cycles include the bare toolkit import", () => {
  const modules = fixture([
    ["ori/index", 'import "ori-api";'],
    ["ori-api/src/index", 'export * from "../../ori/index.js";'],
  ]);
  assert.throws(() => checkPackages(modules), /ori\/index -> ori-api\/src\/index -> ori\/index/);
});

test("the toolkit cannot import the extension", () => {
  const modules = fixture([
    ["ori/index", ""],
    ["ori-api/src/client", 'import type { Extension } from "ori";'],
  ]);
  assert.throws(() => checkPackages(modules), /ori-api\/src\/client -> ori\/index/);
});

test("two importers can share a leaf", () => {
  const modules = fixture([
    ["ori/a", 'import "./leaf.js";'],
    ["ori/b", 'import "./leaf.js";'],
    ["ori/leaf", ""],
  ]);
  assert.equal(checkPackages(modules).size, 3);
});

test("both packages are acyclic and only the extension depends on the toolkit", () => {
  const visited = checkPackages(graph);
  assert.equal(visited.size, files.length);
  assert(visited.has("ori-api/src/index"));
  assert(graph.get("ori/index").some(edge => edge.path === "ori/ui/attention"));
  assert(graph.get("ori/ui/attention").some(edge => edge.path === "ori-api/src/index" && edge.local));
});

function forbid(source, target, allowedFrom) {
  const module = target.startsWith("node:") ? target : "ori/ui/" + target;
  test(source + " does not depend on " + module, t => {
    const edges = [];
    walk(graph, ["ori/" + source], (file, edge, chain) => {
      if (edge.path !== module || allowedFrom && file === "ori/" + allowedFrom) return;
      t.diagnostic([...chain, edge.path].join(" -> "));
      edges.push(edge);
    });
    assert.deepEqual([...new Set(edges.map(edge => edge.kind))], []);
  });
}

for (const name of ["filters", "palette", "form"]) forbid("ui/" + name, "edit");
forbid("ui/edit", "browse");
forbid("ui/session", "edit");
forbid("ui/render", "edit");

for (const name of ["filters", "page", "session", "preview", "render", "rows"]) forbid("ui/" + name, "browse");
forbid("ui/inspect", "keys");
forbid("ui/browse", "inspect");
forbid("ui/page", "ledger");
forbid("ui/attention", "ledger");
forbid("ui/browse", "keys");
forbid("ui/browse", "ledger");
// projectName uses basename for local project paths.
forbid("ui/browse", "node:path", "ui/page");

// The workbench controller composes list reads and rendering for the host.
forbid("index", "browse", "ui/index");
forbid("index", "render", "ui/index");

forbid("ui/form", "rows");
forbid("ui/preview", "rows");
forbid("ui/render", "filters");
