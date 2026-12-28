use crate::dependency_tests::{rust_source, rust_sources};
use regex::Regex;
use std::path::Path;

fn forbid(module: &str, dependency: &str) {
    crate::dependency_tests::forbid(&format!("search/{module}"), dependency);
}

#[test]
fn sqlite_does_not_depend_on_factory() {
    forbid("sqlite", "search/factory");
}

#[test]
fn reader_does_not_depend_on_cache() {
    forbid("sqlite/reader", "search/sqlite/cache");
}

#[test]
fn semantic_does_not_depend_on_cache() {
    forbid("sqlite/semantic", "search/sqlite/cache");
}

#[test]
fn query_does_not_depend_on_cache() {
    forbid("sqlite/query", "search/sqlite/cache");
}

#[test]
fn source_read_does_not_depend_on_cache() {
    forbid("sqlite/source_read", "search/sqlite/cache");
}

#[test]
fn contracts_are_independent_of_storage_and_dispatch() {
    let forbidden=Regex::new(r"(?i)\b(ledger|rusqlite|sqlite|sql|usearch|fts5|model2vec_rs|production|connection|transaction|select|insert\s+into|delete\s+from|update)\b").unwrap();
    for dependency in [
        "use crate::ledger::Ledger;",
        "use super::sqlite::Engine;",
        "pub(crate) use sqlite::production;",
        "use rusqlite::Connection;",
        "SELECT * FROM sources",
    ] {
        assert!(forbidden.is_match(dependency));
    }
    let sql = Regex::new(r"(?i)\b(select|insert\s+into|delete\s+from|update)\b").unwrap();
    for contract in [
        include_str!("../search.rs"),
        include_str!("source.rs"),
        include_str!("memory_tests.rs"),
    ] {
        let (code, literals) = rust_source(contract);
        let code = code.replace("mod sqlite ;", "");
        assert!(!forbidden.is_match(&code), "storage or dispatch dependency");
        assert!(
            !sql.is_match(&literals),
            "storage dependency in contract literal"
        );
    }
    for contract in [include_str!("../search.rs"), include_str!("source.rs")] {
        assert!(!rust_source(contract).0.contains("serde_json"));
    }
}

#[test]
fn clients_only_access_search_through_contracts() {
    let client = Regex::new(r"\b(sqlite|usearch|model2vec_rs|production)\b|corpus\.db").unwrap();
    let adapter = Regex::new(r"\b(ledger|Ledger|mcp|Store)\b").unwrap();
    assert!(client.is_match("crate::search::production()"));
    assert!(adapter.is_match("use crate::store::Store;"));
    assert!(!adapter.is_match("use crate::search::StoredDocument;"));
    rust_sources(Path::new("src"), &|path, code, literals| {
        if path == Path::new("src/search.rs") {
            return;
        }
        let forbidden = if path.starts_with("src/search") {
            &adapter
        } else {
            assert!(
                !literals.contains("corpus.db"),
                "{} depends on corpus.db",
                path.display()
            );
            &client
        };
        if let Some(found) = forbidden.find(code) {
            panic!("{} depends on {}", path.display(), found.as_str());
        }
    });
}
