use regex::Regex;
use std::{fs, path::Path};

#[test]
fn contracts_are_independent_of_storage_and_dispatch() {
    let forbidden=Regex::new(r"(?i)\b(ledger|rusqlite|sqlite|sql|usearch|fts5|model2vec_rs|production|connection|transaction|select|insert\s+into|delete\s+from|update)\b").unwrap();
    for dependency in [
        "use crate::ledger::Ledger;",
        "use super::sqlite::Engine;",
        "use rusqlite::Connection;",
        "SELECT * FROM sources",
    ] {
        assert!(forbidden.is_match(dependency));
    }
    for contract in [
        include_str!("../search.rs"),
        include_str!("source.rs"),
        include_str!("memory_tests.rs"),
    ] {
        for line in contract.lines() {
            if matches!(line, "mod sqlite;" | "pub(crate) use sqlite::production;") {
                continue;
            }
            assert!(
                !forbidden.is_match(line),
                "storage or dispatch dependency: {line}"
            );
        }
    }
    for contract in [include_str!("../search.rs"), include_str!("source.rs")] {
        assert!(!contract.contains("serde_json"));
    }
}

#[test]
fn clients_only_access_search_through_contracts() {
    let client = Regex::new(r"\b(sqlite|usearch|model2vec_rs|production)\b|corpus\.db").unwrap();
    let adapter = Regex::new(r"\b(ledger|Ledger|mcp|Store)\b").unwrap();
    fn check(dir: &Path, client: &Regex, adapter: &Regex) {
        for entry in fs::read_dir(dir).unwrap() {
            let path = entry.unwrap().path();
            if path.is_dir() {
                check(&path, client, adapter);
                continue;
            }
            let name = path.file_name().unwrap().to_str().unwrap();
            if !name.ends_with(".rs")
                || name.ends_with("tests.rs")
                || path == Path::new("src/search.rs")
            {
                continue;
            }
            let code = fs::read_to_string(&path).unwrap();
            let code = if path == Path::new("src/store.rs") {
                code.replace("crate::search::production", "")
            } else {
                code
            };
            let forbidden = if path.starts_with("src/search") {
                adapter
            } else {
                client
            };
            for line in code.lines().filter(|s| !s.trim_start().starts_with("//")) {
                if let Some(found) = forbidden.find(line) {
                    panic!("{} depends on {}", path.display(), found.as_str());
                }
            }
        }
    }
    check(Path::new("src"), &client, &adapter);
}
