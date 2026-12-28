// Only the two ledger dispatchers are followed across inherent impls.
use proc_macro2::{Delimiter, TokenStream, TokenTree};
use std::{
    collections::{BTreeMap, BTreeSet, VecDeque},
    fs,
    path::Path,
    sync::LazyLock,
};

type Modules = BTreeMap<String, Module>;
type Graph = BTreeMap<String, BTreeSet<String>>;

fn punct(token: &TokenTree, ch: char) -> bool {
    matches!(token, TokenTree::Punct(p) if p.as_char() == ch)
}

fn production_tokens(stream: TokenStream) -> impl Iterator<Item = TokenTree> {
    let mut tokens = stream.into_iter().peekable();
    std::iter::from_fn(move || {
        loop {
            let token = tokens.next()?;
            if punct(&token, '#')
                && let Some(TokenTree::Group(attr)) = tokens.peek()
            {
                let attr = attr.stream().to_string().replace(' ', "");
                if matches!(attr.as_str(), "cfg(test)" | "test" | "tokio::test")
                    || attr.starts_with("tokio::test(")
                {
                    tokens.next();
                    for t in tokens.by_ref() {
                        if punct(&t, ';')
                            || punct(&t, ',')
                            || matches!(t, TokenTree::Group(g) if g.delimiter() == Delimiter::Brace)
                        {
                            break;
                        }
                    }
                    continue;
                }
            }
            return Some(token);
        }
    })
}

pub(crate) fn rust_sources(dir: &Path, check: &impl Fn(&Path, &str, &str)) {
    for entry in fs::read_dir(dir).unwrap() {
        let path = entry.unwrap().path();
        if path.is_dir() {
            rust_sources(&path, check);
        } else if production_file(&path) {
            let (code, literals) = rust_source(&fs::read_to_string(&path).unwrap());
            check(&path, &code, &literals);
        }
    }
}

fn production_file(path: &Path) -> bool {
    let name = path.file_name().unwrap().to_str().unwrap();
    name.ends_with(".rs") && name != "tests.rs" && !name.ends_with("_tests.rs")
}

pub(crate) fn rust_source(source: &str) -> (String, String) {
    fn scan(stream: TokenStream, literals: &mut String) -> TokenStream {
        production_tokens(stream)
            .filter_map(|token| match token {
                TokenTree::Literal(value) => {
                    literals.push_str(&value.to_string());
                    literals.push('\n');
                    None
                }
                TokenTree::Group(group) => Some(TokenTree::Group(proc_macro2::Group::new(
                    group.delimiter(),
                    scan(group.stream(), literals),
                ))),
                other => Some(other),
            })
            .collect()
    }
    let mut literals = String::new();
    let code = scan(source.parse().unwrap(), &mut literals);
    (code.to_string(), literals)
}

#[test]
fn production_identifiers_and_rendered_labels() {
    let retired =
        regex::Regex::new(r"\b(legacy_file|list_records|read_record|update_records)\b").unwrap();
    let link = regex::Regex::new(r"\b(symlink|symlinkat|symlink_file|symlink_dir)\s*\(").unwrap();
    rust_sources(Path::new("src"), &|path, code, literals| {
        for pattern in [&retired, &link] {
            if let Some(found) = pattern.find(code) {
                panic!("{} contains {}", path.display(), found.as_str());
            }
        }
        if path.starts_with("src/tui") || path.starts_with("src/admin") {
            for previous in [
                "Find entries",
                "Manage entry",
                "Local terminal user",
                "Local portal user",
            ] {
                assert!(
                    !literals.contains(previous),
                    "{} contains {previous}",
                    path.display()
                );
            }
        }
    });
    assert!(production_file(Path::new("contests.rs")));
    let (code, literals) = rust_source(
        r#"
        // update_records()
        #[cfg(test)] mod tests { fn helper(){ read_record(); } }
        fn live(){ print!("list_records"); symlink(a,b); }
    "#,
    );
    assert!(!retired.is_match(&code));
    assert!(link.is_match(&code));
    assert!(literals.contains("list_records"));
}

fn dispatch_call(name: &str, next: Option<&TokenTree>) -> bool {
    matches!(name, "native_call" | "scoped_operation")
        && matches!(next, Some(TokenTree::Group(g)) if g.delimiter() == Delimiter::Parenthesis)
}

#[derive(Clone, Default)]
struct Module {
    calls_dispatcher: bool,
    paths: BTreeSet<String>,
    definitions: BTreeSet<String>,
    names: BTreeSet<String>,
    globs: BTreeSet<String>,
    imports: BTreeMap<String, String>,
    children: Vec<(String, TokenStream, std::path::PathBuf)>,
}

impl Module {
    // Rust token trees keep comments and literal contents out of paths, including
    // inside macro arguments. A grouped import passes its prefix to each branch.
    fn scan(&mut self, stream: TokenStream, prefix: &str, file: &Path) {
        self.scan_tokens(stream, prefix, file, true);
    }

    fn scan_tokens(&mut self, stream: TokenStream, prefix: &str, file: &Path, top: bool) {
        let mut tokens = production_tokens(stream).peekable();
        let mut importing = !prefix.is_empty();
        let mut location = None;
        let mut member = false;
        let mut suppress = false;
        while let Some(token) = tokens.next() {
            let access = member;
            let suppressed = suppress;
            member = punct(&token, '.')
                || (punct(&token, '>')
                    && tokens.next_if(|t| punct(t, ':')).is_some()
                    && tokens.next_if(|t| punct(t, ':')).is_some());
            suppress = punct(&token, '\'');
            if punct(&token, '#')
                && let Some(TokenTree::Group(attr)) = tokens.peek()
            {
                let attr = attr.stream().to_string();
                tokens.next();
                if let Some((_, path)) = attr.strip_prefix("path").and_then(|a| a.split_once('=')) {
                    location = Some(file.parent().unwrap().join(path.trim().trim_matches('"')));
                }
                continue;
            }
            if punct(&token, ';') {
                importing = false;
            }
            if importing && punct(&token, '*') && !prefix.is_empty() {
                let scope = prefix.trim_end_matches("::");
                self.globs.insert(scope.into());
                self.paths.insert(scope.into());
            }
            if let TokenTree::Group(group) = &token {
                self.scan_tokens(group.stream(), "", file, false);
            }
            let TokenTree::Ident(ident) = token else {
                continue;
            };
            if access {
                self.calls_dispatcher |=
                    !importing && dispatch_call(&ident.to_string(), tokens.peek());
                continue;
            }
            if suppressed {
                continue;
            }
            suppress = ident == "fn";
            self.names.insert(ident.to_string());
            if ident == "pub"
                && matches!(tokens.peek(), Some(TokenTree::Group(g)) if g.delimiter() == Delimiter::Parenthesis)
            {
                tokens.next();
                continue;
            }
            if top
                && matches!(
                    ident.to_string().as_str(),
                    "fn" | "struct" | "enum" | "type" | "static" | "const" | "trait" | "union"
                )
                && let Some(TokenTree::Ident(item)) = tokens.peek()
            {
                self.definitions.insert(item.to_string());
            }
            if ident == "mod" {
                let child = tokens.next().unwrap().to_string();
                let body = tokens.next().unwrap();
                if child == "admin" && file == Path::new("src/main.rs") {
                    continue;
                }
                let dir = if matches!(
                    file.file_name().unwrap().to_str().unwrap(),
                    "main.rs" | "mod.rs"
                ) {
                    file.parent().unwrap().to_owned()
                } else {
                    file.with_extension("")
                };
                let mut path = location
                    .take()
                    .unwrap_or_else(|| dir.join(&child).with_extension("rs"));
                let stream = match body {
                    TokenTree::Group(body) => body.stream(),
                    _ => {
                        if !path.exists() {
                            path = dir.join(&child).join("mod.rs");
                        }
                        fs::read_to_string(&path)
                            .unwrap_or_else(|e| panic!("{}: {e}", path.display()))
                            .parse()
                            .unwrap()
                    }
                };
                self.children.push((child, stream, path));
                continue;
            }
            if ident == "use" {
                importing = true;
                continue;
            }
            let mut path = format!("{prefix}{ident}");
            let mut qualified = importing;
            while tokens.peek().is_some_and(|t| punct(t, ':')) {
                tokens.next();
                if !tokens.peek().is_some_and(|t| punct(t, ':')) {
                    break;
                }
                tokens.next();
                qualified = true;
                match tokens.peek() {
                    Some(TokenTree::Group(group)) if importing => {
                        self.scan(group.stream(), &format!("{path}::"), file);
                        tokens.next();
                        qualified = false;
                        break;
                    }
                    Some(TokenTree::Ident(_)) => {
                        path.push_str("::");
                        path.push_str(&tokens.next().unwrap().to_string());
                    }
                    _ => break,
                }
            }
            if qualified {
                if !importing && dispatch_call(path.rsplit("::").next().unwrap(), tokens.peek()) {
                    self.calls_dispatcher = true;
                }
                if importing && tokens.peek().is_some_and(|t| punct(t, '*')) {
                    tokens.next();
                    self.globs.insert(path.clone());
                } else if importing {
                    let item = path.strip_suffix("::self").unwrap_or(&path);
                    let alias = if matches!(tokens.peek(), Some(TokenTree::Ident(id)) if id == "as")
                    {
                        tokens.next();
                        tokens.next().unwrap().to_string()
                    } else {
                        item.rsplit("::").next().unwrap().to_owned()
                    };
                    self.imports.insert(alias, item.to_owned());
                }
                self.paths.insert(path);
            }
        }
    }
}

fn collect(modules: &mut Modules, name: &str, stream: TokenStream, file: &Path) {
    let mut module = Module::default();
    module.scan(stream, "", file);
    for (child, stream, path) in module.children.drain(..) {
        collect(modules, &format!("{name}::{child}"), stream, &path);
    }
    modules.insert(name.to_owned(), module);
}

fn parent(path: &str) -> &str {
    path.rsplit_once("::").unwrap().0
}

fn within(name: &str, module: &str) -> bool {
    name == module
        || name
            .strip_prefix(module)
            .is_some_and(|s| s.starts_with("::"))
}

fn absolute(modules: &Modules, name: &str, path: &str) -> String {
    let mut scope = name;
    let mut tail = path;
    while let Some(rest) = tail.strip_prefix("super::") {
        scope = parent(scope);
        tail = rest;
    }
    if tail == "super" && parent(scope) == TUI {
        return TUI.into();
    }
    let first = tail.split("::").next().unwrap();
    let declared = |scope: &str| {
        modules.contains_key(&format!("{scope}::{first}"))
            || modules[scope]
                .imports
                .get(first)
                .is_some_and(|p| p != first)
    };
    if scope != name || first == "self" {
        format!("{scope}::{}", tail.trim_start_matches("self::"))
    } else if first == "crate" {
        path.into()
    } else if declared(name) {
        format!("{name}::{path}")
    } else if modules[name].paths.contains("super") && declared(parent(name)) {
        format!("{}::{path}", parent(name))
    } else {
        path.into()
    }
}

fn namespace(node: &str) -> &str {
    node.strip_suffix("::[items]").unwrap_or(node)
}

fn items(name: &str) -> String {
    format!("{name}::[items]")
}

fn glob_exports(modules: &Modules, name: &str) -> BTreeMap<String, String> {
    let mut exports = BTreeMap::new();
    let mut pending = vec![name.to_owned()];
    let mut visited = BTreeSet::new();
    while let Some(scope) = pending.pop() {
        if !visited.insert(scope.clone()) {
            continue;
        }
        for glob in &modules[&scope].globs {
            if glob == "super" {
                continue;
            }
            let source = absolute(modules, &scope, glob);
            if let Some(module) = modules.get(&source) {
                for item in module.definitions.iter().chain(module.imports.keys()) {
                    exports.insert(item.clone(), source.clone());
                }
                pending.push(source);
            }
        }
    }
    exports
}

// Only direct children implementing the parent's type may refer back to its own items.
const IMPL_UNITS: &[&str] = &["crate::tui::app", "crate::tui::form", "crate::ledger"];

fn graph(modules: &Modules) -> Graph {
    let mut graph = Graph::new();
    let globs: BTreeMap<_, _> = modules
        .keys()
        .map(|name| (name.as_str(), glob_exports(modules, name)))
        .collect();
    let parents: BTreeSet<_> = modules
        .keys()
        .filter(|name| *name != "crate")
        .map(|name| parent(name))
        .collect();
    for (name, module) in modules {
        if name != "crate" {
            graph
                .entry(parent(name).into())
                .or_default()
                .insert(name.clone());
        }
        // A namespace includes every child. The file itself reaches only children it uses.
        let own = if parents.contains(name.as_str()) {
            let own = items(name);
            graph.entry(name.clone()).or_default().insert(own.clone());
            own
        } else {
            name.clone()
        };
        let edges = graph.entry(own).or_default();
        if module.calls_dispatcher
            && within(name, "crate::ledger")
            && name != "crate::ledger::native"
        {
            edges.insert("crate::ledger::native".into());
        }
        let mut inherited = Vec::new();
        if module.globs.contains("super") {
            let enclosing = parent(name);
            let owner = &modules[enclosing];
            for item in &module.names {
                if !module.definitions.contains(item)
                    && !module.imports.contains_key(item)
                    && (owner.definitions.contains(item)
                        || owner.imports.contains_key(item)
                        || globs[enclosing].contains_key(item))
                {
                    inherited.push(format!("super::{item}"));
                }
            }
        }
        for path in module.paths.iter().chain(&inherited) {
            for item in path
                .split("::")
                .filter(|s| matches!(*s, "state_dir" | "Failure"))
            {
                edges.insert(item.into());
            }
            let mut resolved = absolute(modules, name, path);
            let mut seen = BTreeSet::new();
            loop {
                if resolved == TUI && name != TUI && within(name, TUI) {
                    edges.insert(resolved);
                    break;
                }
                if !resolved.starts_with("crate::") {
                    edges.insert(resolved.split("::").next().unwrap().into());
                    break;
                }
                // Enter a sibling together with its descendants. For an item in
                // an enclosing scope, follow imports back to the defining module.
                let mut target = resolved.as_str();
                while !within(name, parent(target)) {
                    target = parent(target);
                }
                // The event loop owns its items, including the names it imports.
                if within(name, TUI)
                    && name != TUI
                    && parent(target) == TUI
                    && !modules.contains_key(target)
                {
                    edges.insert(TUI.into());
                    break;
                }
                if modules.contains_key(target) || target == "crate::directory" {
                    if !within(name, target) {
                        edges.insert(target.into());
                    }
                    break;
                }
                if !seen.insert(target.to_owned()) {
                    break;
                }
                let (scope, item) = target.rsplit_once("::").unwrap();
                let owner = &modules[scope];
                if owner.definitions.contains(item) {
                    if name != scope && !(parent(name) == scope && IMPL_UNITS.contains(&scope)) {
                        edges.insert(items(scope));
                    }
                    break;
                }
                let Some(import) = owner.imports.get(item) else {
                    if let Some(source) = globs[scope].get(item)
                        && source != name
                    {
                        edges.insert(source.clone());
                    }
                    break;
                };
                resolved = format!(
                    "{}{}",
                    absolute(modules, scope, import),
                    &resolved[target.len()..]
                );
            }
        }
    }
    graph
}

static DEPENDENCIES: LazyLock<Graph> = LazyLock::new(|| {
    let file = Path::new("src/main.rs");
    let mut modules = Modules::new();
    collect(
        &mut modules,
        "crate",
        fs::read_to_string(file).unwrap().parse().unwrap(),
        file,
    );
    graph(&modules)
});

fn route(graph: &Graph, start: &str, end: &str, policy: bool) -> Option<String> {
    let mut queue = VecDeque::from([(start, start.to_owned())]);
    let mut visited = BTreeSet::from([start]);
    while let Some((node, path)) = queue.pop_front() {
        for next in graph.get(node).into_iter().flatten() {
            if policy
                && matches!(
                    (start, namespace(node), next.as_str()),
                    (
                        "crate::browser",
                        "crate::store",
                        "crate::ledger" | "crate::search"
                    ) | (
                        "crate::native_client",
                        "crate::client_transfer",
                        "crate::filesystem" | "sha2" | "rustix"
                    ) | ("crate::native_client", "crate::records", "sha2")
                        | ("crate::status", "crate::rpc_client", "Failure")
                )
            {
                continue;
            }
            if next == end || (policy && namespace(next) == end) {
                return Some(format!("{path} -> {next}"));
            }
            if visited.insert(next) {
                queue.push_back((next, format!("{path} -> {next}")));
            }
        }
    }
    None
}

#[test]
fn cycles_through_parent_reexports_and_glob_imports() {
    let code = r#"
        mod layer {
            pub(crate) use self::first::{
                run as start,
            };
            mod first {
                use super::*;
                pub fn run() { second::run(); }
            }
            mod second {
                use super::start;
                pub fn run() { start(); }
            }
        }

        #[cfg(test)]
        mod tests { use crate::layer; }
    "#;
    let mut modules = Modules::new();
    collect(
        &mut modules,
        "crate",
        code.parse().unwrap(),
        Path::new("src/main.rs"),
    );
    assert!(!modules.contains_key("crate::tests"));
    let graph = graph(&modules);
    let first = "crate::layer::first";
    assert!(route(&graph, first, first, false).is_some());
    assert!(route(&graph, "crate::layer::second", first, true).is_some());
}

fn fixture(code: &str) -> Graph {
    let mut modules = Modules::new();
    collect(
        &mut modules,
        "crate",
        code.parse().unwrap(),
        Path::new("src/main.rs"),
    );
    graph(&modules)
}

#[test]
fn sqlite_reader_cannot_depend_on_parent_notifications() {
    let reader = "crate::search::sqlite::reader";
    let schedule = "crate::search::sqlite::schedule";
    let code = r#"
        mod search { mod sqlite {
            struct Notices;
            struct Updates { notices: Notices }
            mod reader { use super::{Updates, connection}; }
            mod connection {}
            mod schedule {}
            fn start() { reader::run(); schedule::run(); }
        }}
    "#;
    let injected = fixture(code);
    assert!(route(&injected, reader, reader, false).is_some());
    assert!(route(&injected, reader, schedule, true).is_some());
    let glob = fixture(&code.replace(
        "use super::{Updates, connection};",
        "use super::*; fn read(_: Updates) {}",
    ));
    assert!(route(&glob, reader, reader, false).is_some());
    let declarations_only = fixture(&code.replace("reader::run(); schedule::run();", ""));
    assert!(route(&declarations_only, reader, "crate::search::sqlite", true).is_some());
    assert!(route(&declarations_only, reader, reader, false).is_none());
    assert!(route(&declarations_only, reader, schedule, true).is_none());
}

#[test]
fn split_impls_allow_parent_items_but_reject_sibling_cycles() {
    let code = r#"
        mod tui {
            mod app {
                struct App;
                use tree::Tree;
                mod tree { use super::App; pub struct Tree; }
                mod paging { use super::tree::Tree; }
            }
        }
    "#;
    let tree = "crate::tui::app::tree";
    assert!(route(&fixture(code), tree, tree, false).is_none());
    let injected = fixture(&code.replace("use super::App;", "use super::{App, paging};"));
    assert!(route(&injected, tree, tree, false).is_some());
}

#[test]
fn grandchildren_retain_edges_to_split_impl_parents() {
    let graph = fixture(
        r#"
        mod ledger {
            fn project_data() {}
            mod work { mod mutation { use crate::ledger::project_data; } }
        }
    "#,
    );
    assert!(graph["crate::ledger::work::mutation"].contains(&items("crate::ledger")));
}

#[test]
fn service_children_cannot_import_app() {
    let graph = fixture(
        r#"
        mod tui {
            mod app { use super::service; pub struct App; }
            mod service { mod http { use crate::tui::app::App; } }
        }
    "#,
    );
    assert!(
        tui_violations(&graph).contains(&"crate::tui::service::http -> crate::tui::app".into())
    );
    assert!(route(&graph, "crate::tui::service", "crate::tui::app", true).is_some());
}

#[test]
fn glob_reexports_point_to_the_defining_module() {
    let graph = fixture(
        r#"
        mod search {
            pub use source::*;
            mod source { pub struct Record; }
            mod sqlite { use super::Record; }
        }
    "#,
    );
    assert!(
        route(
            &graph,
            "crate::search::sqlite",
            "crate::search::source",
            true
        )
        .is_some()
    );
    assert!(
        route(
            &graph,
            "crate::search::sqlite",
            "crate::search::sqlite",
            false
        )
        .is_none()
    );
}

#[test]
fn glob_import_follows_reexported_names() {
    let graph = fixture(
        r#"
        mod search {
            pub use source::*;
            mod source { pub use self::types::Record; mod types { pub struct Record; } }
            mod sqlite { use super::*; fn read(_: Record) {} }
        }
    "#,
    );
    assert!(
        route(
            &graph,
            "crate::search::sqlite",
            "crate::search::source",
            true
        )
        .is_some()
    );
}

#[test]
fn browser_cannot_reach_search_through_rpc() {
    let graph = fixture(
        r#"
        mod browser { use crate::rpc; }
        mod rpc { use crate::search::SearchOptions; }
        mod search { use rusqlite::Connection; }
    "#,
    );
    for target in ["crate::search", "rusqlite"] {
        assert!(route(&graph, "crate::browser", target, true).is_some());
    }
}

#[test]
fn modules_are_acyclic() {
    let cycles: Vec<_> = DEPENDENCIES
        .keys()
        .filter_map(|m| route(&DEPENDENCIES, m, m, false))
        .collect();
    assert!(cycles.is_empty(), "{}", cycles.join("\n"));
}

pub(crate) fn forbid(module: &str, dependency: &str) {
    let start = format!("crate::{}", module.replace("/", "::"));
    assert!(DEPENDENCIES.contains_key(&start), "{start}");
    let end = match dependency {
        "rusqlite" | "axum" | "sha2" | "rustix" | "Failure" | "state_dir" | "crate::directory" => {
            dependency.into()
        }
        _ => format!("crate::{}", dependency.replace("/", "::")),
    };
    if let Some(path) = route(&DEPENDENCIES, &start, &end, true) {
        panic!("{path}");
    }
}

fn depends_on(code: &str, module: &str) -> bool {
    let mut parsed = Module::default();
    parsed.scan(code.parse().unwrap(), "", Path::new("src/main.rs"));
    parsed
        .paths
        .iter()
        .any(|p| within(p, module) || p.split("::").any(|s| s == module))
}

#[test]
fn browser_vocabulary_dependencies() {
    let module = "crate::browser::vocabulary";
    for (dependency, forbidden) in [
        ("operations::lookup", true),
        ("vocabulary::CREATED_GROUPS", false),
    ] {
        let graph = fixture(&format!(
            "mod operations {{}} mod vocabulary {{}} mod browser {{ mod vocabulary {{ use crate::{dependency}; }} }}"
        ));
        assert_eq!(
            route(&graph, module, "crate::operations", true).is_some(),
            forbidden,
            "{dependency}"
        );
    }
}

#[test]
fn ledger_dispatch_calls_reach_native() {
    for call in [
        "ledger.native_call(project, tool, args)",
        "self.scoped_operation(project, op, args)",
        "Ledger::native_call(ledger, project, tool, args)",
        "<Ledger>::native_call(ledger, project, tool, args)",
        "<T as Trait>::scoped_operation(ledger, project, op, args)",
        "crate::ledger::Ledger::scoped_operation(ledger, project, op, args)",
        "other.send(ledger.native_call(project, tool, args))",
    ] {
        let graph = fixture(&format!(
            "mod ledger {{ mod native {{}} mod artifacts {{ mod upload {{}} fn add() {{ {call}; }} }} }}"
        ));
        assert!(
            graph[&items("crate::ledger::artifacts")].contains("crate::ledger::native"),
            "{call}"
        );
    }
}

#[test]
fn ledger_dispatch_ignores_non_calls_and_other_modules() {
    let graph = fixture(
        r#"
        mod ledger {
            mod native { fn native_call() { self.scoped_operation(); } }
            mod artifacts {
                use Ledger::native_call;
                fn scoped_operation() {}
                fn stage<'native_call>() {
                    let _ = ledger.native_call;
                    let _ = Ledger::scoped_operation;
                    let _ = <Ledger>::native_call;
                    let _ = <T as Trait>::scoped_operation;
                    <Ledger>::other();
                    let _ = "ledger.native_call()";
                    // ledger.scoped_operation();
                    ledger.other();
                }
                #[cfg(test)] fn helper() { ledger.native_call(); }
                #[test] fn example() { Ledger::scoped_operation(); }
            }
        }
        mod rpc { fn run() { ledger.native_call(); } }
        "#,
    );
    for module in [
        "crate::ledger::native",
        "crate::ledger::artifacts",
        "crate::rpc",
    ] {
        assert!(!graph[module].contains("crate::ledger::native"), "{module}");
    }
}

#[test]
fn dependency_check_scopes_test_blocks_and_multiline_paths() {
    assert!(depends_on("use crate::directory;", "crate::directory"));
    assert!(depends_on(
        "pub use crate::{\n directory as dir,\n};",
        "crate::directory"
    ));
    assert!(depends_on(
        "crate::directory(path, true)?;",
        "crate::directory"
    ));
    let tests = r#"
        #[cfg(test)]
        mod tests {
            use super::cache;
            fn example() { cache::configure("}"); }
        }
        #[cfg(test)]
        fn helper(a: usize, b: usize) { cache::example(a, b); }
        // use super::cache;
        fn production() { let cache = "cache::configure"; }
        #[test]
        fn example() { cache::configure(); }
        #[tokio::test]
        async fn async_example() { cache::configure(); }
    "#;
    assert!(!depends_on(tests, "cache"));
    for edge in [
        "pub(crate) use super::{\n other,\n cache as old,\n};",
        "use crate::search::sqlite::{\n cache::{self, configure}\n};",
        "fn open() { super::cache\n ::configure(); }",
        "fn open() { let value = crate::storage::cache; }",
        "fn open() { super::cache /* connection */ ::configure(); }",
    ] {
        assert!(depends_on(&format!("{tests}{edge}"), "cache"), "{edge}");
    }
}

macro_rules! independent {
    ($name:ident, $module:literal, $dependency:literal) => {
        #[test]
        fn $name() {
            forbid($module, $dependency);
        }
    };
}

independent!(rpc_without_search, "rpc", "search");
independent!(rpc_without_rusqlite, "rpc", "rusqlite");
independent!(
    reader_without_schedule,
    "search/sqlite/reader",
    "search/sqlite/schedule"
);
independent!(
    files_without_semantic,
    "search/sqlite/files",
    "search/sqlite/semantic"
);
independent!(
    semantic_without_files,
    "search/sqlite/semantic",
    "search/sqlite/files"
);
independent!(ledger_without_directory, "ledger", "crate::directory");
independent!(ledger_without_presentation, "ledger", "presentation");
independent!(
    operations_without_presentation,
    "operations",
    "presentation"
);
independent!(ledger_work_without_search, "ledger/work", "search");
independent!(search_without_directory, "search", "crate::directory");
independent!(search_without_operations, "search", "operations");
independent!(native_client_without_ledger, "native_client", "ledger");
independent!(ledger_work_without_operations, "ledger/work", "operations");
independent!(
    ledger_artifacts_without_operations,
    "ledger/artifacts",
    "operations"
);
independent!(
    ledger_dashboard_without_operations,
    "ledger/dashboard",
    "operations"
);
independent!(vocabulary_without_operations, "vocabulary", "operations");
independent!(
    browser_vocabulary_without_operations,
    "browser/vocabulary",
    "operations"
);
independent!(
    ledger_dashboard_without_native,
    "ledger/dashboard",
    "ledger/native"
);
independent!(ledger_moves_without_native, "ledger/moves", "ledger/native");
independent!(ledger_work_without_native, "ledger/work", "ledger/native");
independent!(
    ledger_artifacts_without_native,
    "ledger/artifacts",
    "ledger/native"
);
independent!(
    ledger_timeline_without_work,
    "ledger/timeline",
    "ledger/work"
);
independent!(
    ledger_timeline_without_moves,
    "ledger/timeline",
    "ledger/moves"
);
independent!(
    ledger_artifacts_without_work,
    "ledger/artifacts",
    "ledger/work"
);
independent!(
    ledger_database_without_moves,
    "ledger/database",
    "ledger/moves"
);
independent!(
    ledger_database_without_work,
    "ledger/database",
    "ledger/work"
);
independent!(
    ledger_database_without_corpus,
    "ledger/database",
    "ledger/corpus"
);
independent!(ledger_work_without_import, "ledger/work", "ledger/import");
independent!(
    ledger_connections_without_dashboard,
    "ledger/connections",
    "ledger/dashboard"
);
independent!(
    ledger_work_without_dashboard,
    "ledger/work",
    "ledger/dashboard"
);
independent!(error_without_rusqlite, "error", "rusqlite");
independent!(error_without_axum, "error", "axum");
independent!(error_without_daemon, "error", "daemon");
independent!(browser_without_rusqlite, "browser", "rusqlite");
independent!(browser_without_search, "browser", "search");
independent!(browser_without_state_dir, "browser", "state_dir");
independent!(
    native_client_without_filesystem,
    "native_client",
    "filesystem"
);
independent!(native_client_without_sha2, "native_client", "sha2");
independent!(native_client_without_rustix, "native_client", "rustix");
independent!(status_without_failure, "status", "Failure");
independent!(browser_without_ledger, "browser", "ledger");
independent!(
    client_transfer_without_native_client,
    "client_transfer",
    "native_client"
);
independent!(client_transfer_without_ledger, "client_transfer", "ledger");
independent!(
    presentation_without_operations,
    "presentation",
    "operations"
);
independent!(receipts_without_work, "ledger/receipts", "ledger/work");
independent!(
    continuations_without_work,
    "ledger/continuations",
    "ledger/work"
);
independent!(owners_without_work, "ledger/owners", "ledger/work");
independent!(events_without_work, "ledger/events", "ledger/work");
independent!(
    ledger_work_without_operation,
    "ledger/work",
    "ledger/operation"
);

independent!(
    vocabulary_without_presentation,
    "vocabulary",
    "presentation"
);
independent!(tui_without_native_client, "tui", "native_client");
independent!(tui_without_ledger, "tui", "ledger");
independent!(tui_without_human, "tui", "human");
independent!(
    chrome_without_workspace,
    "tui/screen/chrome",
    "tui/screen/workspace"
);

#[test]
fn grouped_reexports_and_production_after_inline_tests_are_checked() {
    let source = r#"
        pub use crate::{tui::{
            app::{View as Screen, Inspector}, bindings,
        }};
        #[cfg(test)] mod tests { fn hidden() { print!("}"); super::TestOnly; } }
        #[cfg(test)] mod fixture;
        fn live() { super::Visible; }
    "#;
    let mut parsed = Module::default();
    parsed.scan(source.parse().unwrap(), "", Path::new("src/main.rs"));
    let code = parsed.paths.into_iter().collect::<Vec<_>>().join(" ");
    for path in [
        "crate::tui::app::View",
        "crate::tui::app::Inspector",
        "crate::tui::bindings",
        "super::Visible",
    ] {
        assert!(code.contains(path), "{code}");
    }
    assert!(!code.contains("TestOnly"));
}

const TUI: &str = "crate::tui";
const SCREEN: &str = "crate::tui::screen";

// The event loop composes these layers. Dependencies may skip layers, never point up.
const LAYERS: &[&str] = &[
    "screen", "bindings", "app", "form", "picker", "service", "model", "command",
];

fn tui_dependency(from: &str, to: &str) -> bool {
    let rank = |name: &str| LAYERS.iter().position(|&layer| layer == name);
    if let (Some(src), Some(dst)) = (rank(from), rank(to)) {
        return src < dst;
    }
    matches!(
        (from, to),
        ("app", "changes")
            | ("app" | "screen" | "form", "time")
            | ("detect" | "app" | "screen", "theme")
            | ("theme" | "app" | "screen", "animation")
    )
}

fn screen_dependency(from: &str, to: &str) -> bool {
    if to == "layout" {
        return from != "layout";
    }
    match from {
        "preview" => matches!(
            to,
            "task"
                | "timeline"
                | "tree"
                | "overview"
                | "workspace"
                | "footer"
                | "chrome"
                | "widgets"
        ),
        "task" => matches!(
            to,
            "overview" | "task_write" | "timeline" | "workspace" | "chrome" | "widgets"
        ),
        "decision" => matches!(to, "form" | "overview" | "controls" | "widgets"),
        "form" => matches!(to, "task_write" | "controls" | "widgets"),
        "shell" => matches!(to, "footer" | "controls" | "chrome" | "widgets"),
        "overview" => matches!(to, "workspace" | "chrome" | "widgets"),
        "search" | "tree" => matches!(to, "workspace" | "widgets"),
        "task_write" => matches!(to, "controls" | "chrome" | "widgets"),
        "timeline" => matches!(to, "footer" | "chrome" | "widgets"),
        "footer" => matches!(to, "chrome" | "widgets"),
        "chrome" | "workspace" | "controls" => to == "widgets",
        _ => false,
    }
}

fn tui_violations(graph: &Graph) -> Vec<String> {
    let mut violations = Vec::new();
    if graph.contains_key("crate::tui::app::validate") {
        violations.push("reply validation belongs in tui::service::validate".into());
    }
    for (name, edges) in graph {
        let name = namespace(name);
        if name == TUI || !within(name, TUI) {
            continue;
        }
        for target in edges {
            let target = namespace(target);
            if !within(target, TUI) || within(target, name) {
                continue;
            }
            let allowed = if within(name, target) {
                false
            } else if within(name, SCREEN) && within(target, SCREEN) {
                screen_dependency(sibling(name, SCREEN), sibling(target, SCREEN))
            } else {
                let from = sibling(name, TUI);
                let to = sibling(target, TUI);
                from == to || tui_dependency(from, to)
            };
            if !allowed {
                violations.push(format!("{name} -> {target}"));
            }
        }
    }
    violations
}

fn sibling<'a>(name: &'a str, root: &str) -> &'a str {
    name[root.len() + 2..].split("::").next().unwrap()
}

#[test]
fn tui_dependencies_point_down() {
    let violations = tui_violations(&DEPENDENCIES);
    assert!(violations.is_empty(), "{}", violations.join("\n"));
    for (index, layer) in LAYERS.iter().enumerate() {
        let module = format!("tui/{layer}");
        forbid(&module, "tui");
        for higher in &LAYERS[..index] {
            forbid(&module, &format!("tui/{higher}"));
        }
    }
}

#[test]
fn tui_graph_rejects_back_edges() {
    let mut modules = Modules::from([("crate".into(), Module::default())]);
    let file = Path::new("src/tui/mod.rs");
    collect(
        &mut modules,
        TUI,
        fs::read_to_string(file).unwrap().parse().unwrap(),
        file,
    );
    let probe = |from: &str, code: &str, to: &str| {
        let mut copy = modules.clone();
        let source = format!("{TUI}::{from}");
        let target = if to.is_empty() {
            TUI.to_owned()
        } else {
            format!("{TUI}::{to}")
        };
        copy.get_mut(&source)
            .unwrap()
            .scan(code.parse().unwrap(), "", file);
        // The original reverse edge disappeared when flow_label moved to chrome.
        if from == "screen::workspace" && to == "screen::chrome" {
            copy.get_mut(&target).unwrap().scan(
                "use super::workspace::flow_label;".parse().unwrap(),
                "",
                file,
            );
        }
        let injected = graph(&copy);
        let edge = format!("{source} -> {target}");
        assert!(tui_violations(&injected).contains(&edge), "{code}: {edge}");
        route(&injected, &source, &source, false).is_some()
    };
    assert!(probe("screen::layout", "use super::draw;", "screen"));
    assert!(probe("service::http", "use super::Query;", "service"));
    for from in ["service", "form", "picker", "model"] {
        for to in ["bindings", "screen"] {
            assert!(
                probe(
                    from,
                    &format!("pub use super::{{\n {to} as higher,\n}};"),
                    to
                ),
                "{from} -> {to}"
            );
        }
    }
    for from in [
        "app", "bindings", "screen", "service", "form", "picker", "model",
    ] {
        assert!(
            probe(from, "super::handle_hit();", ""),
            "{from} -> event loop"
        );
    }
    for from in ["app", "bindings", "screen"] {
        for item in ["Command", "Navigation", "Theme", "scroll_delta"] {
            probe(from, &format!("use super::{item};"), "");
        }
    }
    probe("app::inspector", "use crate::tui::scroll_delta;", "");
    probe(
        "app::commands",
        "crate::tui::bindings::sections();",
        "bindings",
    );
    probe("app", "use super::screen;", "screen");
    probe("command", "use super::app;", "app");
    probe("command", "use super::bindings;", "bindings");
    for (from, to) in [
        ("service", "app"),
        ("service", "form"),
        ("service::http", "app"),
        ("service", "picker"),
        ("form::task", "app"),
        ("picker", "app"),
        ("picker", "form"),
        ("model", "app"),
        ("model", "form"),
        ("model", "service"),
    ] {
        probe(from, &format!("use crate::tui::{to};"), to);
    }
    for (from, to) in [
        ("footer", "timeline"),
        ("chrome", "preview"),
        ("workspace", "chrome"),
        ("controls", "decision"),
        ("widgets", "chrome"),
    ] {
        assert!(
            probe(
                &format!("screen::{from}"),
                &format!("{to}::render();"),
                &format!("screen::{to}")
            ),
            "{from} -> {to}"
        );
    }
    for (from, targets) in [
        ("footer", "shell"),
        ("chrome", "shell workspace footer overview task timeline"),
        ("preview", "shell"),
        ("controls", "task_write form"),
        ("widgets", "tree task workspace shell"),
        ("workspace", "shell tree"),
        ("shell", "overview task timeline form tree workspace"),
        ("task_write", "form shell workspace"),
        ("task", "shell tree"),
        ("overview", "shell tree"),
        ("timeline", "shell tree workspace"),
        ("decision", "task tree workspace"),
        ("search", "task tree"),
        ("form", "tree workspace"),
    ] {
        for to in targets.split_whitespace() {
            probe(
                &format!("screen::{from}"),
                &format!("use super::{to}::render;"),
                &format!("screen::{to}"),
            );
        }
    }
    modules.insert("crate::tui::app::validate".into(), Module::default());
    assert_eq!(
        tui_violations(&graph(&modules)),
        ["reply validation belongs in tui::service::validate"]
    );
}
