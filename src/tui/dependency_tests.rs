use regex::Regex;
use std::{fs, path::Path};

fn production(source: &str) -> String {
    // Keep delimiters inside literals and comments out of the test-item brace count.
    let literals =
        Regex::new(r##"(?s)//[^\n]*|/\*.*?\*/|r#".*?"#|"(?:\\.|[^"\\])*"|'(?:\\.|[^'\\])'"##)
            .unwrap();
    let code = literals.replace_all(source, " ");
    let test =
        Regex::new(r"#\s*\[\s*cfg\s*\(\s*test\s*\)\s*\]|#\s*\[\s*(?:tokio::)?test\s*\]").unwrap();
    let mut rest = code.as_ref();
    let mut kept = String::new();
    while let Some(attr) = test.find(rest) {
        kept.push_str(&rest[..attr.start()]);
        let mut depth = 0;
        let end = rest[attr.end()..]
            .find(|c| {
                match c {
                    '{' => depth += 1,
                    '}' => {
                        depth -= 1;
                        return depth == 0;
                    }
                    ';' if depth == 0 => return true,
                    _ => {}
                }
                false
            })
            .expect("end of test item");
        rest = &rest[attr.end() + end + 1..];
    }
    kept.push_str(rest);
    let spaces = Regex::new(r"\s*::\s*").unwrap();
    spaces.replace_all(&kept, "::").into_owned()
}

fn sources(path: &Path, files: &mut Vec<(String, String)>) {
    for entry in fs::read_dir(path).unwrap() {
        let path = entry.unwrap().path();
        if path.is_dir() {
            if !path.ends_with("tests") {
                sources(&path, files);
            }
        } else if path.extension().is_some_and(|ext| ext == "rs")
            && !path.to_str().unwrap().ends_with("_tests.rs")
            && !path.ends_with("tests.rs")
        {
            let name = path.strip_prefix("src/tui").unwrap().with_extension("");
            files.push((
                name.to_str().unwrap().to_owned(),
                production(&fs::read_to_string(path).unwrap()),
            ));
        }
    }
}

fn forbid(edges: &[(&str, &str)]) {
    let mut files = Vec::new();
    sources(Path::new("src/tui"), &mut files);
    let mut failures = Vec::new();
    for &(module, pattern) in edges {
        let forbidden = Regex::new(pattern).unwrap();
        for (name, code) in &files {
            if Path::new(name).starts_with(module) {
                for hit in forbidden.find_iter(code) {
                    failures.push(format!("{name}: {}", hit.as_str()));
                }
            }
        }
    }
    failures.sort();
    failures.dedup();
    assert!(
        failures.is_empty(),
        "forbidden dependencies\n{}",
        failures.join("\n")
    );
}

#[test]
fn reply_validation_has_one_service_owner() {
    assert!(!Path::new("src/tui/app/validate.rs").exists());
}

const RAW_READ: &str = r"(?:\.|::)\s*operation\s*\(\s*[^\s)]";

#[test]
fn raw_reads_include_qualified_calls() {
    let raw = Regex::new(RAW_READ).unwrap();
    let calls = [
        "client.operation(name, args)",
        "OperationClient\n :: operation(\n client, name, args)",
        "<C as OperationClient>\n ::operation(client, name, args)",
    ];
    let missed: Vec<_> = calls
        .into_iter()
        .filter(|code| !raw.is_match(&production(code)))
        .collect();
    assert!(missed.is_empty(), "{missed:?}");
    for code in [
        "self.operation()",
        "self.operation(  )",
        "fn operation(&self, name: &str) {}",
        "#[cfg(test)] fn helper() { client.operation(name, args); }",
        "// OperationClient::operation(client, name, args)",
        r#"let s = "client.operation(name, args)";"#,
    ] {
        assert!(!raw.is_match(&production(code)), "{code}");
    }
}

#[test]
fn consumers_receive_checked_replies() {
    let validator = r"\bvalidate\w*\b";
    forbid(&[
        ("app", validator),
        ("screen", validator),
        ("picker", validator),
    ]);
}

#[test]
fn only_the_validator_reads_raw_replies() {
    let raw = Regex::new(RAW_READ).unwrap();
    let mut files = Vec::new();
    sources(Path::new("src/tui"), &mut files);
    for (name, code) in files {
        if name != "service/validate"
            && let Some(hit) = raw.find(&code)
        {
            panic!("raw operation in {name}: {}", hit.as_str());
        }
    }
}

#[test]
fn renderers_have_read_only_application_state() {
    forbid(&[
        (
            "screen",
            r"&\s*(?:'\w+\s+)?mut\s+(?:\w+::)*(?:App|Inspector|Form|TaskFile)\b",
        ),
        ("screen", r"\b(?:app|task|form)\.animated_on_screen\b"),
        ("screen", r"\bapp\.\w+\s*=[^=]"),
    ]);
}
