use super::{tests::Fixture, *};
use serde_json::Value;
use std::collections::{BTreeMap, HashSet};

const T: &[(&str, &str)] = &[
    ("A", ""),
    ("Q", "A"),
    ("B", "Q"),
    ("D", "B"),
    ("R", "Q"),
    ("E", "R"),
    ("C", "A"),
];
const U: &[(&str, &str)] = &[
    ("Q", ""),
    ("R", "Q"),
    ("B", "R"),
    ("D", "B"),
    ("E", "R"),
    ("C", "Q"),
];
const SIMPLE: &[(&str, &str)] = &[("A", ""), ("Q", "A"), ("B", "Q"), ("C", "A")];

struct Tree {
    project: String,
    ids: BTreeMap<String, String>,
}

impl Tree {
    fn create(store: &Ledger, project: &str, nodes: &[(&str, &str)]) -> Result<Self> {
        let mut ids = BTreeMap::new();
        for &(name, parent) in nodes {
            let kind = match name {
                "F" => "defect",
                _ if name.starts_with(['Q', 'R']) => "decision",
                _ => "task",
            };
            let title = match name {
                "Q" => "quartz",
                "B" => "birch",
                _ => name,
            };
            let mut args = json!({"author":{"kind":"owner"},"type":kind,"title":title});
            if !parent.is_empty() {
                args["parent"] = json!(ids[parent]);
            }
            if nodes == T && matches!(name, "B" | "E") {
                args["status"] = json!("blocked");
            }
            let row = store.native_call(project, "task_add", &args)?;
            ids.insert(name.to_owned(), row["id"].as_str().unwrap().to_owned());
        }
        Ok(Self {
            project: project.into(),
            ids,
        })
    }
    fn scope(&self, mut args: Value, all: bool) -> Value {
        if all {
            args["all"] = true.into();
        } else {
            args["project"] = json!(self.project);
        }
        for key in ["parent", "task"] {
            if let Some(name) = args[key].as_str() {
                args[key] = json!(self.ids[name]);
            }
        }
        args
    }
    fn check(
        &self,
        store: &Ledger,
        args: Value,
        all: bool,
        expected: &[&[(&str, &str, bool, bool)]],
    ) -> Result<Vec<Value>> {
        let mut args = self.scope(args, all);
        if args.get("exclude_decisions").is_none() {
            args["exclude_decisions"] = true.into();
        }
        let pages = pages(store, args.clone())?;
        assert_eq!(pages.len(), expected.len(), "{args}: {pages:?}");
        for (items, want) in pages.iter().zip(expected) {
            assert_eq!(items.len(), want.len(), "{args}: {items:?}");
            for (item, &(name, parent, children, context)) in items.iter().zip(*want) {
                assert_eq!(item["project"], self.project);
                assert_eq!(item["id"], self.ids[name], "{args}: {item}");
                assert_eq!(
                    item.get("parent"),
                    Some(&if parent.is_empty() {
                        Value::Null
                    } else {
                        json!(self.ids[parent])
                    }),
                    "{args}"
                );
                assert_eq!(item["has_children"], children, "{args}: {item}");
                assert_eq!(item["context"], context, "{args}");
            }
        }
        Ok(pages.into_iter().flatten().collect())
    }
}

fn list(store: &Ledger, args: &Value) -> Result<Value> {
    let page = tests::exec(store, "task_list", args.clone())?;
    if args["all"] == true {
        assert_eq!(page["unavailable"], json!([]), "{page}");
    }
    Ok(page)
}

fn pages(store: &Ledger, mut args: Value) -> Result<Vec<Vec<Value>>> {
    let mut result = Vec::new();
    let mut seen = HashSet::new();
    loop {
        let page = list(store, &args)?;
        result.push(page["items"].as_array().unwrap().clone());
        let cursor = page.get("next_cursor").unwrap();
        if cursor.is_null() {
            return Ok(result);
        }
        assert!(seen.insert(cursor.as_str().unwrap().to_owned()));
        assert!(seen.len() < tests::MAX_WALK_PAGES, "{cursor}");
        args["cursor"] = cursor.clone();
    }
}

#[test]
fn child_progress_ignores_projection_and_page_boundaries() -> Result<()> {
    let (f, store) = tests::fixture_with_dirs(&[])?;
    let tree = Tree::create(&store, &f.project, SIMPLE)?;
    let root = &tree.ids["A"];
    let add = |status: &str| {
        store.native_call(
            &f.project,
            "task_add",
            &json!({"author":{"kind":"owner"},"type":"task","title":"child",
                    "parent":root,"status":status}),
        )
    };
    add("closed")?;
    let check = |total: i64, done: i64| -> Result<()> {
        let detail = store.native_call(&f.project, "task_show", &json!({"task":root}))?;
        assert_eq!(detail["counts"]["child_total"], total);
        assert_eq!(detail["counts"]["child_done"], done);
        for all in [true, false] {
            for args in [
                json!({"limit":1,"root":true}),
                json!({"limit":1,"exclude_decisions":true,"text":"A"}),
            ] {
                let page = list(&store, &tree.scope(args, all))?;
                let row = &page["items"][0];
                assert_eq!(row["id"], *root);
                assert_eq!(row["child_total"], total);
                assert_eq!(row["child_done"], done);
            }
        }
        Ok(())
    };
    check(2, 1)?;
    store.native_call(
        &f.project,
        "task_update",
        &json!({"author":{"kind":"owner"},"task":tree.ids["C"],"status":"closed","disposition":"rejected"}),
    )?;
    check(2, 2)?;
    for _ in 0..50 {
        add("planned")?;
    }
    check(52, 2)?;
    store.read_native(&f.project, |db| {
        let sql = format!(
            "EXPLAIN QUERY PLAN SELECT {} FROM work_nodes n",
            work::child_progress("n.id")
        );
        let plan = db
            .prepare(&sql)?
            .query_map([], |row| row.get::<_, String>(3))?
            .collect::<rusqlite::Result<Vec<_>>>()?;
        assert!(
            plan.iter()
                .any(|step| step.contains("work_order (parent=?)")),
            "{plan:?}"
        );
        Ok(())
    })?;
    store.native_call(
        &f.project,
        "task_answer",
        &json!({"author":{"kind":"owner"},"task":tree.ids["Q"],"answer":"approved"}),
    )?;
    store.native_call(
        &f.project,
        "task_archive",
        &json!({"author":{"kind":"owner"},"task":root,"archive_disposition":"cancelled"}),
    )?;
    let archived = store.native_call(&f.project, "task_show", &json!({"task":root}))?;
    assert_eq!(archived["counts"]["child_total"], 0);
    assert_eq!(archived["counts"]["child_done"], 0);
    Ok(())
}

#[test]
fn projected_scopes_filters_and_ancestry() -> Result<()> {
    let (f, store) = tests::fixture_with_dirs(&[])?;
    let tree = Tree::create(&store, &f.project, T)?;
    let a = ("A", "", true, false);
    let b = ("B", "A", true, false);
    let d = ("D", "B", false, false);
    let e = ("E", "A", false, false);
    let c = ("C", "A", false, false);
    let root_b = ("B", "", true, false);
    let root_e = ("E", "", false, false);
    let context_a = ("A", "", true, true);
    let context_b = ("B", "A", true, true);
    let full = tree.check(&store, json!({}), false, &[&[a, b, d, e, c]])?;
    let mut depths = BTreeMap::new();
    let levels: Vec<usize> = full
        .iter()
        .map(|row| {
            let depth = row["parent"]
                .as_str()
                .map_or(0, |parent| depths[parent] + 1);
            depths.insert(row["id"].as_str().unwrap(), depth);
            depth
        })
        .collect();
    assert_eq!(levels, [0, 1, 2, 1, 1]);
    for (args, want) in [
        (json!({"task":"A"}), vec![a, b, d, e, c]),
        (json!({"children":true}), vec![a]),
        (json!({"task":"B"}), vec![root_b, d]),
        (json!({"task":"A","children":true}), vec![b, e, c]),
        (json!({"parent":"A"}), vec![b, e, c]),
        (json!({"task":"Q"}), vec![root_b, d, root_e]),
        (json!({"parent":"Q"}), vec![root_b, root_e]),
        (json!({"task":"Q","children":true}), vec![root_b, root_e]),
        (json!({"parent":"R"}), vec![root_e]),
        (json!({"text":"quartz"}), vec![]),
        (
            json!({"text":"quartz","status":"planned","tree_context":true}),
            vec![],
        ),
        (json!({"text":"birch"}), vec![context_a, b]),
        (json!({"status":"blocked"}), vec![b, e]),
        (
            json!({"text":"birch","status":"blocked","tree_context":true}),
            vec![context_a, b],
        ),
        (
            json!({"text":"birch","type":"task","tree_context":true}),
            vec![context_a, b],
        ),
        (
            json!({"task":"Q","status":"blocked","tree_context":true}),
            vec![root_b, root_e],
        ),
        (json!({"type":"decision"}), vec![]),
        (json!({"type":"decision","tree_context":true}), vec![]),
    ] {
        tree.check(&store, args, false, &[&want])?;
    }
    for all in [false, true] {
        for (args, want) in [
            (json!({"root":true}), vec![a]),
            (json!({"root":true,"text":"quartz"}), vec![]),
            (json!({"root":true,"text":"birch"}), vec![context_a]),
            (json!({"root":true,"type":"decision"}), vec![]),
        ] {
            tree.check(&store, args, all, &[&want])?;
        }
    }
    tree.check(&store, json!({"limit":3}), true, &[&[a, b, d], &[e, c]])?;
    tree.check(
        &store,
        json!({"status":"blocked","tree_context":true,"limit":2}),
        false,
        &[&[context_a, b], &[e]],
    )?;
    let attention = tree.check(&store, json!({"attention":"needs_input"}), false, &[&[a]])?;
    assert_eq!(attention[0]["needs_input"], true);
    store.native_call(
        &f.project,
        "flow_start",
        &json!({"author":{"kind":"owner"},"task":tree.ids["D"]}),
    )?;
    tree.check(
        &store,
        json!({"flow_state":"running","tree_context":true}),
        false,
        &[&[context_a, context_b, d]],
    )?;
    Ok(())
}

#[test]
fn projected_direct_and_recursive_pages() -> Result<()> {
    let a = ("A", "", true, false);
    let b = ("B", "A", false, false);
    let c = ("C", "A", false, false);
    enum Case {
        DecisionsOnly,
        DecisionsBetweenSiblings,
        DecisionsUnderChild,
        PromotedRoots,
        PromotedChild,
        NestedDecisions,
        DecisionChildrenOnly,
    }
    for (case, nodes) in [
        (Case::DecisionsOnly, &[("Q", ""), ("R", "Q")][..]),
        (
            Case::DecisionsBetweenSiblings,
            &[
                ("A", ""),
                ("Q1", "A"),
                ("Q2", "A"),
                ("B", "A"),
                ("Q3", "A"),
                ("Q4", "A"),
                ("C", "A"),
                ("Q5", "A"),
                ("Q6", "A"),
            ],
        ),
        (
            Case::DecisionsUnderChild,
            &[("A", ""), ("B", "A"), ("Q", "B"), ("R", "B"), ("C", "A")],
        ),
        (Case::PromotedChild, SIMPLE),
        (
            Case::NestedDecisions,
            &[("A", ""), ("Q", "A"), ("R", "Q"), ("B", "R")],
        ),
        (
            Case::DecisionChildrenOnly,
            &[("A", ""), ("Q", "A"), ("R", "A")],
        ),
        (Case::PromotedRoots, U),
    ] {
        let (f, store) = tests::fixture_with_dirs(&[])?;
        let tree = Tree::create(&store, &f.project, nodes)?;
        let check =
            |args, all, want: &[&[(&str, &str, bool, bool)]]| tree.check(&store, args, all, want);
        match case {
            Case::PromotedRoots => {
                let first = ("B", "", true, false);
                let e = ("E", "", false, false);
                let last = ("C", "", false, false);
                check(
                    json!({}),
                    false,
                    &[&[first, ("D", "B", false, false), e, last]],
                )?;
                for all in [false, true] {
                    check(
                        json!({"root":true,"limit":1}),
                        all,
                        &[&[first], &[e], &[last]],
                    )?;
                    let physical = tree.scope(json!({"root":true}), all);
                    let mut explicit = physical.clone();
                    explicit["exclude_decisions"] = false.into();
                    assert_eq!(list(&store, &physical)?, list(&store, &explicit)?);
                    check(
                        json!({"root":true,"exclude_decisions":false}),
                        all,
                        &[&[("Q", "", true, false)]],
                    )?;
                }
            }
            Case::PromotedChild => {
                check(json!({"task":"A","limit":1}), false, &[&[a], &[b], &[c]])?;
                for all in [false, true] {
                    let physical = tree.scope(json!({"limit":2}), all);
                    let mut explicit = physical.clone();
                    explicit["exclude_decisions"] = false.into();
                    assert_eq!(pages(&store, physical)?, pages(&store, explicit)?);
                    check(
                        json!({"limit":2,"exclude_decisions":false}),
                        all,
                        &[
                            &[a, ("Q", "A", true, false)],
                            &[("B", "Q", false, false), c],
                        ],
                    )?;
                }
            }
            Case::DecisionsBetweenSiblings | Case::DecisionsUnderChild => {
                check(json!({"parent":"A","limit":1}), false, &[&[b], &[c]])?;
                check(
                    json!({"task":"A","children":true,"limit":2}),
                    false,
                    &[&[b, c]],
                )?;
            }
            Case::DecisionsOnly => {
                check(json!({"limit":1}), false, &[&[]])?;
            }
            Case::NestedDecisions => {
                for all in [false, true] {
                    check(json!({"root":true}), all, &[&[a]])?;
                }
                check(json!({"task":"A","limit":1}), false, &[&[a], &[b]])?;
                check(json!({"parent":"A"}), false, &[&[b]])?;
            }
            Case::DecisionChildrenOnly => {
                for all in [false, true] {
                    let rows = check(json!({"root":true}), all, &[&[("A", "", false, false)]])?;
                    assert_eq!(rows[0]["needs_input"], true);
                }
            }
        }
    }
    Ok(())
}

#[test]
fn projected_roots_use_physical_activity() -> Result<()> {
    let (f, store) = tests::fixture_with_dirs(&[])?;
    let tree = Tree::create(&store, &f.project, &[("Q", ""), ("B", "Q"), ("F", "Q")])?;
    let defect = ("F", "", false, false);
    for all in [false, true] {
        tree.check(
            &store,
            json!({"root":true,"view":"findings"}),
            all,
            &[&[defect]],
        )?;
    }
    store.native_call(
        &f.project,
        "task_answer",
        &json!({"author":{"kind":"owner"},"task":tree.ids["Q"],"answer":"yes"}),
    )?;
    for all in [false, true] {
        for view in ["current", "findings"] {
            tree.check(&store, json!({"root":true,"view":view}), all, &[&[]])?;
        }
        tree.check(
            &store,
            json!({"root":true,"view":"all"}),
            all,
            &[&[("B", "", false, false), defect]],
        )?;
    }
    Ok(())
}

#[test]
fn projected_workspace_scans_and_equal_paths() -> Result<()> {
    let f = Fixture::new()?;
    let store = f.start()?;
    for i in 1..=12 {
        let p = tests::second_project(&f, &store, &format!("p{i:02}"))?;
        Tree::create(&store, &p, &[("Q", "")])?;
    }
    let p = tests::second_project(&f, &store, "p13")?;
    let tree = Tree::create(&store, &p, &[("Q", ""), ("B", "Q")])?;
    let b = ("B", "", false, false);
    tree.check(&store, json!({"limit":1}), true, &[&[b]])?;
    tree.check(&store, json!({"root":true,"limit":1}), true, &[&[b]])?;
    let roots = json!({"all":true,"root":true,"limit":1,"exclude_decisions":true});
    assert_eq!(list(&store, &roots)?["examined"], 13);

    let f = Fixture::new()?;
    let store = f.start()?;
    let x = Tree::create(&store, &tests::second_project(&f, &store, "x")?, U)?;
    let y = Tree::create(&store, &tests::second_project(&f, &store, "y")?, U)?;
    let merged = pages(&store, roots)?;
    assert_eq!(merged.len(), 6);
    for (pair, name) in merged.as_chunks::<2>().0.iter().zip(["B", "E", "C"]) {
        for (page, tree) in pair.iter().zip([&x, &y]) {
            assert_eq!(page.len(), 1);
            let row = &page[0];
            assert_eq!(row["project"], tree.project);
            assert_eq!(row["id"], tree.ids[name]);
            assert_eq!(row.get("parent"), Some(&Value::Null));
            assert_eq!(row["has_children"], name == "B");
            assert_eq!(row["context"], false);
        }
    }
    Ok(())
}

#[test]
fn projected_cursor_identity_and_snapshot() -> Result<()> {
    let (f, store) = tests::fixture_with_dirs(&[])?;
    Tree::create(&store, &f.project, SIMPLE)?;
    Tree::create(&store, &f.project, &[("Q2", ""), ("E", "Q2")])?;
    for base in [
        json!({"project":f.project,"limit":1}),
        json!({"all":true,"limit":1}),
        json!({"all":true,"root":true,"limit":1}),
    ] {
        let mut projected = base.clone();
        projected["exclude_decisions"] = true.into();
        let first = list(&store, &projected)?;
        assert!(first["next_cursor"].is_string());
        let mut omitted = base.clone();
        let mut explicit = base.clone();
        explicit["exclude_decisions"] = false.into();
        let mut seen = HashSet::new();
        loop {
            let left = list(&store, &omitted)?;
            let right = list(&store, &explicit)?;
            if seen.is_empty() {
                assert!(left["next_cursor"].is_string(), "{omitted}");
                assert!(right["next_cursor"].is_string(), "{explicit}");
            }
            assert_eq!(serde_json::to_vec(&left)?, serde_json::to_vec(&right)?);
            let cursor = left.get("next_cursor").unwrap();
            if cursor.is_null() {
                break;
            }
            assert!(seen.insert(cursor.as_str().unwrap().to_owned()));
            assert!(seen.len() < tests::MAX_WALK_PAGES, "{cursor}");
            omitted["cursor"] = right["next_cursor"].clone();
            explicit["cursor"] = left["next_cursor"].clone();
            for args in [&omitted, &explicit] {
                let mut changed = args.clone();
                changed["cursor"] = first["next_cursor"].clone();
                assert!(
                    list(&store, &changed)
                        .unwrap_err()
                        .to_string()
                        .starts_with("cursor_stale:")
                );
                changed["cursor"] = args["cursor"].clone();
                changed["exclude_decisions"] = true.into();
                assert!(
                    list(&store, &changed)
                        .unwrap_err()
                        .to_string()
                        .starts_with("cursor_stale:")
                );
            }
        }
        for args in [base, projected.clone()] {
            let mut unpaged = args.clone();
            unpaged.as_object_mut().unwrap().remove("limit");
            assert_eq!(
                pages(&store, args)?.concat(),
                pages(&store, unpaged)?.concat()
            );
        }
        if projected["root"] == true {
            projected["cursor"] = first["next_cursor"].clone();
            Tree::create(&store, &f.project, &[("Z", "")])?;
            assert!(
                list(&store, &projected)
                    .unwrap_err()
                    .to_string()
                    .starts_with("cursor_stale: project changed")
            );
        }
    }
    Ok(())
}

#[test]
fn projected_byte_limit_keeps_maximal_prefixes() -> Result<()> {
    assert_eq!(native::PAGE_BYTES, 65_536);
    let (f, store) = tests::fixture_with_dirs(&[])?;
    let tree = Tree::create(&store, &f.project, &[("Q", "")])?;
    let mut ids = Vec::new();
    for i in 1..=100 {
        let row=store.native_call(&f.project,"task_add",&json!({"author":{"kind":"owner"},"type":"task","parent":tree.ids["Q"],"title":format!("B{i:03}{}","x".repeat(496)),"desc":"y".repeat(500)}))?;
        ids.push(row["id"].clone());
    }
    for mut args in [
        json!({"project":f.project,"root":true}),
        json!({"all":true,"children":true}),
        json!({"all":true,"root":true}),
    ] {
        args["exclude_decisions"] = true.into();
        args["limit"] = 1.into();
        let singles = pages(&store, args.clone())?;
        assert_eq!(singles.len(), ids.len());
        let mut expected = vec![Vec::new()];
        let mut bytes = 0;
        for (page, id) in singles.into_iter().zip(&ids) {
            assert_eq!(page.len(), 1);
            let item = &page[0];
            assert_eq!(&item["id"], id);
            assert_eq!(item.get("parent"), Some(&Value::Null));
            assert_eq!(item["has_children"], false);
            assert_eq!(item["context"], false);
            let size = serde_json::to_vec(item)?.len();
            if bytes + size > native::PAGE_BYTES {
                expected.push(Vec::new());
                bytes = 0;
            }
            bytes += size;
            expected.last_mut().unwrap().extend(page);
        }
        assert!(expected.len() > 1);
        args["limit"] = 256.into();
        assert_eq!(pages(&store, args)?, expected);
    }
    Ok(())
}

fn populate(
    store: &Ledger,
    project: &str,
    nodes: impl Iterator<Item = (usize, bool)>,
) -> Result<String> {
    store.write_native(project,|db|{
        let mut insert=db.prepare("INSERT INTO work_nodes(parent,kind,label,ordinal,origin,revision,data)
            VALUES(?1,?2,'@'||?3,?3,'fixture',1,json_object('status','planned','title','Entry '||?3,'desc',''))")?;
        for (index,(parent,decision)) in nodes.enumerate(){
            let kind=if decision{"decision"}else{"task"};
            insert.execute(rusqlite::params![parent,kind,index+1])?;
        }
        db.execute("INSERT INTO task_questions(owner,options) SELECT id,'[]' FROM work_nodes WHERE kind='decision'",[])?;
        Ok(db.query_row("SELECT public_id FROM task_ids WHERE owner=1",[],|r|r.get(0))?)
    })
}

#[test]
fn ordinary_deep_task_cursors_are_readable_or_refused_before_emission() -> Result<()> {
    for depth in [2300, 2350] {
        let (f, store) = tests::fixture_with_dirs(&[])?;
        populate(
            &store,
            &f.project,
            (0..depth).map(|i| (i, true)).chain([(depth, false); 2]),
        )?;
        for mut args in [json!({"project":f.project}), json!({"all":true})] {
            args["limit"] = 1.into();
            args["type"] = "task".into();
            if depth == 2300 {
                let result = pages(&store, args)?;
                assert_eq!(result.len(), 2);
                assert_ne!(result[0][0]["id"], result[1][0]["id"]);
            } else {
                match list(&store, &args) {
                    Ok(page) => panic!(
                        "emitted {} byte token",
                        page["next_cursor"].as_str().unwrap().len()
                    ),
                    Err(error) => assert_eq!(
                        error.to_string(),
                        "cursor_invalid: generated continuation exceeded the length limit"
                    ),
                }
            }
        }
    }
    Ok(())
}

#[test]
fn projected_oversized_continuations_fail_before_emission() -> Result<()> {
    for (depth, merged, oversized) in [
        (280, true, false),
        (300, true, true),
        (2300, false, false),
        (2350, false, true),
    ] {
        let (f, store) = tests::fixture_with_dirs(&[])?;
        populate(
            &store,
            &f.project,
            (0..depth).map(|i| (i, true)).chain([(depth, false); 2]),
        )?;
        let scopes = if merged {
            vec![json!({"all":true,"root":true})]
        } else {
            vec![json!({"project":f.project}), json!({"all":true})]
        };
        for mut args in scopes {
            args["exclude_decisions"] = true.into();
            args["limit"] = 1.into();
            if oversized {
                let raw = list(&store, &args).unwrap_err();
                assert!(raw.is::<crate::error::Refusal>());
                assert_eq!(
                    raw.to_string(),
                    "cursor_invalid: generated continuation exceeded the length limit"
                );
                let error = crate::error::OriError::classify(raw);
                assert_eq!(error.status().as_u16(), 400);
                assert_eq!((error.detail.as_ref(), error.cause.as_ref()), (None, None));
                assert_eq!(error.code, crate::error::ErrorCode::CursorInvalid);
                assert_eq!(
                    error.message,
                    "generated continuation exceeded the length limit"
                );
                assert_eq!(error.fix, "Narrow the query scope.");
            } else {
                let result = pages(&store, args)?;
                assert_eq!(result.len(), 2);
                assert_ne!(result[0][0]["id"], result[1][0]["id"]);
            }
        }
    }
    Ok(())
}

#[test]
#[ignore = "timing comparison for task_list"]
fn projected_query_timings() -> Result<()> {
    const WIDTH: usize = 5000;
    const DEPTH: usize = 500;
    for shape in ["wide", "deep"] {
        let (f, store) = tests::fixture_with_dirs(&[])?;
        let parent = if shape == "wide" {
            populate(
                &store,
                &f.project,
                std::iter::once((0, false)).chain((1..=WIDTH).map(|i| (1, i % 10 == 0))),
            )?
        } else {
            populate(
                &store,
                &f.project,
                (0..DEPTH).map(|i| (i, (i + 1) % 5 == 0)),
            )?
        };
        store.read_native(&f.project,|db|{
            let sql=format!("EXPLAIN QUERY PLAN WITH RECURSIVE {}{} SELECT id,pp,has_children FROM projected WHERE first_level AND NOT boundary ORDER BY sort LIMIT 51",task_order::ROOTS,task_order::projection(false, true));
            let mut stmt=db.prepare(&sql)?;
            for line in stmt.query_map([],|r|r.get::<_,String>(3))?{println!("{shape} {}",line?);}
            Ok(())
        })?;
        let mut times = [[0.0; 4]; 2];
        for (index, durations) in times.iter_mut().enumerate() {
            let mut cursor = Value::Null;
            for (slot, mut args) in [
                json!({"project":f.project}),
                json!({"project":f.project}),
                json!({"project":f.project,"parent":parent}),
                json!({"all":true,"root":true}),
            ]
            .into_iter()
            .enumerate()
            {
                if slot == 1 {
                    assert!(cursor.is_string());
                    args["cursor"] = cursor.take();
                }
                if index == 1 {
                    args["exclude_decisions"] = true.into();
                }
                args["limit"] = 50.into();
                let start = std::time::Instant::now();
                let page = list(&store, &args)?;
                durations[slot] = start.elapsed().as_secs_f64() * 1000.0;
                assert!(!page["items"].as_array().unwrap().is_empty());
                cursor = page["next_cursor"].clone();
            }
        }
        for (slot, name) in ["first", "following", "direct", "merged"]
            .iter()
            .enumerate()
        {
            let (default, projected) = (times[0][slot], times[1][slot]);
            println!(
                "{shape} {name}: {default:.3} ms / {projected:.3} ms ({:.2}x)",
                projected / default
            );
        }
    }
    Ok(())
}

#[test]
fn workspace_root_list_admits_rows_exactly_at_the_page_byte_limit() -> Result<()> {
    let (f, store) = tests::fixture_with_dirs(&[])?;
    let tree = Tree::create(&store, &f.project, &[("Q", "")])?;
    for _ in 0..80 {
        store.native_call(
            &f.project,
            "task_add",
            &json!({"author":{"kind":"owner"},"type":"task","parent":tree.ids["Q"],"title":"Title","desc":"Text"}),
        )?;
    }
    let mut args = json!({"all":true,"root":true,"exclude_decisions":true,"limit":100});
    let total = |rows: &[Value]| -> usize { rows.iter().map(|row| row.to_string().len()).sum() };
    let mut rows = list(&store, &args)?["items"].as_array().unwrap().clone();
    let count = rows.len();
    assert_eq!(count, 80);
    let padding = native::PAGE_BYTES - total(&rows);
    let set_desc = |row: &mut Value, text: String| -> Result<()> {
        store.write_native(&f.project, |db| {
            let updated = db.execute(
                "UPDATE work_nodes SET data=json_set(data,'$.desc',?)
                WHERE id=(SELECT owner FROM task_ids WHERE public_id=?)",
                rusqlite::params![text, row["id"].as_str().unwrap()],
            )?;
            assert_eq!(updated, 1);
            Ok(())
        })?;
        row["desc"] = text.into();
        Ok(())
    };
    for (index, row) in rows.iter_mut().enumerate() {
        let extra = padding / count + usize::from(index < padding % count);
        let text = format!("{}{}", row["desc"].as_str().unwrap(), "x".repeat(extra));
        set_desc(row, text)?;
    }
    assert_eq!(total(&rows), native::PAGE_BYTES);
    let exact = list(&store, &args)?;
    assert!(
        exact["next_cursor"].is_null(),
        "exact fit returned a cursor"
    );
    assert_eq!(exact["items"].as_array().unwrap(), &rows);

    let last = rows.last_mut().unwrap();
    let text = format!("{}x", last["desc"].as_str().unwrap());
    set_desc(last, text)?;
    assert_eq!(total(&rows), native::PAGE_BYTES + 1);
    let first = list(&store, &args)?;
    assert!(!first["next_cursor"].is_null());
    assert_eq!(first["items"].as_array().unwrap(), &rows[..count - 1]);
    args["cursor"] = first["next_cursor"].clone();
    let second = list(&store, &args)?;
    assert_eq!(second["items"].as_array().unwrap(), &rows[count - 1..]);
    assert!(second["next_cursor"].is_null());
    Ok(())
}
