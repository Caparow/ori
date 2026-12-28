use super::*;
use app::{DecisionFilter, TaskFilter, TaskTab};
use form::{Form, TaskWrite};

fn queues_arrived(app: &mut App) {
    let project = app.loc.project.clone();
    app.overview.as_mut().expect("overview").needs = Some(service::NeedsRequest {
        project,
        pages: [1; 4],
    });
}

pub(super) fn state(name: &str) -> App {
    state_in(ready(), name)
}

fn state_in(mut app: App, name: &str) -> App {
    let record = app.selected();
    let file = json!({"task_id":"BCN-T-4","name":"report","source":"stored","revision":1});
    let base = || {
        json!({"task":"T1","project":PROJECT})
            .as_object()
            .unwrap()
            .clone()
    };
    let offline = |app: &mut App| app.changed(changes::Update::Offline("offline".into()));
    match name {
        "tasks" | "tasks-no-cue" => {}
        "tasks-child-leaf" => app.rows[0]["parent"] = json!("T0"),
        "tree-branch-more" => {
            app.rows[0]["has_children"] = json!(true);
            app.rows.push(json!({"page_owner":"T1"}));
        }
        "tree-filtered" => {
            app.set_view(View::AllTasks(TaskFilter::Current));
            app.loc.owner = json!({"text":"Inspect"});
            app.rows[0]["expanded"] = json!(true);
        }
        "tasks-archived" => {
            app.set_view(View::Tree(TaskFilter::Archived));
            app.rows[0]["archived"] = json!(true);
        }
        "load-more-row" => {
            app.rows = vec![json!({"page_owner":"root"})];
        }
        "decisions-open" | "decisions-answered" => {
            let answered = name == "decisions-answered";
            app.set_view(View::Inbox(if answered {
                DecisionFilter::Answered
            } else {
                DecisionFilter::Open
            }));
            app.rows = vec![
                json!({"project":PROJECT,"option_previews":[],"desc_truncated":false,"answer_truncated":false,"options_total":0,"type":"decision","id":"Q1","resolution":if answered{"answered"}else{"open"}}),
            ];
        }
        "needs-task" | "needs-empty" => {
            app.set_view(View::Workspace);
            queues_arrived(&mut app);
            if name == "needs-empty" {
                app.rows.clear();
            } else {
                app.rows.push(json!({"needs_more":0}));
            }
        }
        "timeline" | "timeline-filtered" => {
            app.set_view(View::Timeline);
            app.next = json!("more");
            if name == "timeline-filtered" {
                app.loc.owner = json!({"task":"T1"});
            }
        }
        "decisions-empty" | "flows-empty" | "files-empty" => {
            app.set_view(match name {
                "decisions-empty" => View::Inbox(DecisionFilter::Open),
                "flows-empty" => View::AllFlows(app::FlowSegment::Active),
                _ => View::ProjectFiles,
            });
            app.rows.clear();
        }
        "flows" | "flows-shared" => {
            app.set_view(View::AllFlows(app::FlowSegment::Active));
            if name == "flows-shared" {
                app.rows[0]["budget_root"] = json!("BCN-M-1");
            }
        }
        "files" => {
            app.set_view(View::ProjectFiles);
            app.rows = vec![file];
        }
        "projects" => {
            app.set_view(View::Projects(ProjectSegment::Registered));
            app.overview.as_mut().unwrap().status["counts"]["attention"] = json!(9);
            app.loc.project = None;
        }
        "unavailable-count" | "unavailable-list" => {
            app.set_view(View::AllTasks(TaskFilter::Current));
            app.loc.project = None;
            app.rows[0]["project"] = json!(PROJECT);
            app.overview.as_mut().unwrap().status["projects"][1]["error"] =
                json!({"code":"not_found","message":"offline","fix":"Check the folder."});
            assert!(bindings::can_retry(&app));
            if name == "unavailable-list" {
                app.set_layer(Layer::Unavailable, true);
            }
        }
        "offline" => offline(&mut app),
        "unregistered" => {
            app.register_prompt = true;
            app.rows.clear();
        }
        "no-projects" => {
            app.set_view(View::Workspace);
            queues_arrived(&mut app);
            app.projects.clear();
            app.rows.clear();
        }
        "empty-project" => {
            app.rows.clear();
            app.pages.project_status = Some(
                json!({"project":PROJECT,"counts":{"all_tasks":0,"archived_tasks":0,"artifacts":0}}),
            );
        }
        "picker" => app.toggle_projects(),
        "inspector-work"
        | "inspector-link"
        | "inspector-log"
        | "inspector-empty-log"
        | "inspector-flow-child"
        | "inspector-files"
        | "file-detail"
        | "event-detail"
        | "remove-link"
        | "remove-link-refused" => {
            app.open().unwrap();
            let link = listed_link("T1", "T2", "block", "");
            let links = if name == "inspector-link" {
                vec![link.clone()]
            } else {
                vec![]
            };
            let children = if name == "inspector-work" {
                vec![json!({"id":"T3","title":"Child","status":"planned"})]
            } else {
                vec![]
            };
            respond(
                &mut app,
                json!({"record":record,"work":{"links":{"items":links},"children":{"items":children}}}),
            );
            let task = app.inspector.as_mut().unwrap();
            match name {
                "inspector-link" => {
                    task.index = task
                        .actions()
                        .position(|a| matches!(a, app::InspectorAction::Link(_)))
                        .unwrap();
                }
                "inspector-log" => {
                    task.tab = TaskTab::Log;
                    task.next = json!("next");
                }
                "inspector-empty-log" => task.tab = TaskTab::Log,
                "inspector-flow-child" => {
                    task.tab = TaskTab::Flow;
                    task.record["parent"] = json!("BCN-M-1");
                    task.record["root"] = json!({"id":"BCN-M-1"});
                    task.flow = json!({"budget":{}});
                }
                "inspector-files" => {
                    task.tab = TaskTab::Files;
                    task.questions = vec![file];
                }
                "file-detail" => {
                    task.file = Some(app::TaskFile {
                        position: Default::default(),
                        row: file,
                        details: false,
                        scroll: 0,
                    })
                }
                "event-detail" => {
                    task.event_detail = Some(app::InspectorDetail::Text("detail".into()))
                }
                "remove-link" | "remove-link-refused" => {
                    app.confirm_remove_link(link);
                    if name == "remove-link-refused" {
                        press(&mut app, KeyCode::Enter);
                        let (id, _) = take_tool(&mut app, "task_unlink");
                        app.accept(id, Err(service_failure("conflict", "Changed")));
                    }
                }
                _ => {}
            }
        }
        "decision-card" | "decision-answered" | "decision-reader" | "review" | "review-offline"
        | "review-stale" => {
            review_first_option(&mut app);
            if name.starts_with("decision") {
                press(&mut app, KeyCode::Esc);
                app.rows.push(json!({"option":2,"title":"Third"}));
                app.loc.owner["parent"] = json!("BCN-M-1");
                app.decision_context_hint = name != "decision-answered";
                if name == "decision-answered" {
                    app.loc.owner["resolution"] = json!("answered");
                }
                app.decision_expanded = name == "decision-reader";
            } else if name == "review-offline" {
                offline(&mut app);
            } else if name == "review-stale" {
                app.deferred = Some("Changed".into());
            }
        }
        "discard" => app.set_layer(Layer::Discard, true),
        "move-result" => {
            app.move_result = Some(form::MoveResult {
                source: PROJECT.into(),
                project: "Beta".into(),
                id: "ATL-M-3".into(),
                mapping: vec![],
                scroll: 0,
            });
            app.set_layer(Layer::MoveResult, true);
        }
        "history" => {
            app.loc.owner = record;
            app.set_view(View::History);
            app.load(false);
            respond(
                &mut app,
                json!({"events":burst_events(0),"next_cursor":"next"}),
            );
        }
        "history-event" => app.set_view(View::HistoryEvent),
        "form-reopen" => {
            app.set_mode(Mode::Form(Box::new(Form::reopen(base()))));
        }
        "written-answer" | "written-reason" => {
            app.set_mode(Mode::Form(Box::new(Form::decision_answer(base(), true))));
            if name == "written-reason" {
                press(&mut app, KeyCode::Tab);
            }
        }
        "task-filters-choice" | "timeline-filter-grid" => {
            if name == "timeline-filter-grid" {
                app.set_view(View::Timeline);
            }
            press(&mut app, KeyCode::Char('f'));
            if name == "task-filters-choice" {
                press(&mut app, KeyCode::Tab);
                press(&mut app, KeyCode::Tab);
            }
        }
        "form-line" | "form-multiline" | "form-choice" | "form-move-parent" | "form-note"
        | "form-blocked" | "edit-conflict" | "form-refusal" | "status-choice" | "status-reason"
        | "status-retry" => {
            let write = match name {
                "form-note" => TaskWrite::Note,
                "form-move-parent" => TaskWrite::Move,
                "form-blocked" | "form-choice" => TaskWrite::Archive,
                "status-choice" | "status-reason" | "status-retry" => TaskWrite::Status,
                _ => TaskWrite::Edit,
            };
            let mut f = Form::for_task(write, base(), record).unwrap();
            match name {
                "form-multiline" => f.focus = form::Focus::Field(2),
                "form-choice" => f.submit_label = "save",
                "form-move-parent" => {
                    f.focus = form::Focus::Field(1);
                    f.fields[1].input.insert("T2");
                    f.fields[0].input.insert(PROJECT);
                    let task = f.task.as_mut().unwrap();
                    task.record["branch_counts"]["tasks"] = json!(3);
                    task.candidates = vec![json!({"id":"T2","project":PROJECT})];
                }
                "form-blocked" => f.task.as_mut().unwrap().blockers.push("Blocked".into()),
                "form-refusal" => {
                    f.refuse(&service_failure("conflict", "Changed"));
                    f.focus = form::Focus::Refusal;
                }
                "edit-conflict" => {
                    f.fields[0].input.insert("mine");
                    assert!(f.open_conflict(
                        json!({"title":"saved"}),
                        "writer".into(),
                        &[json!("title")]
                    ));
                }
                "status-reason" => f.focus = form::Focus::Field(2),
                "status-retry" => {
                    f.focus = form::Focus::Field(2);
                    f.error = "Refused".into();
                }
                _ => {}
            }
            app.set_mode(Mode::Form(Box::new(f)));
        }
        "search-query" | "search-setting-cell" | "search-filter-cell" | "search-inside-filter" => {
            find(&mut app, "lamp");
            let items=(0..4).map(|i|json!({"project":PROJECT,"task_id":format!("T{i}"),"field":"title","text":"lamp"})).collect::<Vec<_>>();
            respond(&mut app, json!({"items":items}));
            for _ in 0..match name {
                "search-query" => 0,
                "search-setting-cell" => 1,
                _ => 4,
            } {
                press(&mut app, KeyCode::Tab);
            }
            if name == "search-inside-filter" {
                press(&mut app, KeyCode::Char(' '));
            }
        }
        "palette" => press(&mut app, KeyCode::Char(':')),
        "actions-menu" => app.set_actions(Some(0)),
        "link-choices" => {
            app.open_link_choices().unwrap();
            respond_to_link_choices(
                &mut app,
                record,
                vec![listed_link("ALP-T-1", "T2", "block", "")],
            );
        }
        "actions-disabled" => {
            app.rows[0]["parent"] = json!("T0");
            let index = bindings::action_items(&app)
                .iter()
                .position(|(_, disabled)| disabled.is_some())
                .unwrap();
            app.set_actions(Some(index));
        }
        "keys-help" => press(&mut app, KeyCode::Char('?')),
        _ => panic!("{name}"),
    }
    app.toast = None;
    app.status.clear();
    app
}

fn marker(name: &str) -> &'static str {
    match name {
        "tree-branch-more" => "3/50+",
        "load-more-row" => "50/50+",
        "needs-task" => "3/24+",
        "timeline" | "timeline-filtered" => "3/25+",
        "flows" | "flows-shared" | "files" | "projects" => "3/9",
        "history" => "3/16+",
        "tasks" | "tasks-no-cue" | "tasks-child-leaf" | "tree-filtered" | "tasks-archived"
        | "decisions-open" | "decisions-answered" | "offline" | "unavailable-count" => "3/24",
        _ => "",
    }
}

const FIXTURE: &str = include_str!("../../../tests/fixtures/footers.json");

fn fixture_rows() -> Vec<Value> {
    let fixture: Value = serde_json::from_str(FIXTURE).unwrap();
    fixture["footers"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|row| row["ui"] == "tui")
        .cloned()
        .collect()
}

fn hint_id(name: &str) -> bindings::HintId {
    bindings::HINTS
        .iter()
        .map(|hint| hint.id)
        .find(|&id| fixture_id(id) == name)
        .unwrap_or_else(|| panic!("unknown hint {name}"))
}

fn fixture_hints(row: &Value) -> Vec<(bindings::HintId, &str, Option<&str>)> {
    row["hints"]
        .as_array()
        .unwrap()
        .iter()
        .map(|name| {
            let name = name.as_str().unwrap();
            let id = hint_id(name);
            let label = row["overrides"][name]["label"]
                .as_str()
                .unwrap_or(id.spec().label);
            (id, label, row["overrides"][name]["short"].as_str())
        })
        .collect()
}

fn check(name: &str) {
    let app = state(name);
    let rows = fixture_rows();
    let rows = rows
        .iter()
        .filter(|row| row["state"] == name)
        .collect::<Vec<_>>();
    assert!(!rows.is_empty(), "{name} has no fixture row");
    let mut errors = Vec::new();
    for row in rows {
        let width = u16::try_from(row["columns"].as_u64().unwrap()).unwrap();
        let lines = row["lines"].as_array().unwrap();
        assert_eq!(lines.len(), 1, "{name} {width}");
        let expected = lines[0].as_str().unwrap();
        let status = row["status"].as_str().unwrap_or_default();
        let available = usize::try_from(row["width"].as_u64().unwrap()).unwrap();
        let mut terminal = Terminal::new(TestBackend::new(width, 40)).unwrap();
        terminal
            .draw(|f| screen::test_footer(f, &app, marker(name)))
            .unwrap();
        let buffer = terminal.backend().buffer();
        let drawn = (0..width)
            .map(|x| buffer[(x, 39)].symbol())
            .collect::<String>();
        let fitted = screen::test_fit(fixture_hints(row), available);
        assert_eq!(fitted, expected, "fit {name} {width}");
        let mut want = format!(" {expected}");
        if !status.is_empty() {
            use unicode_width::UnicodeWidthStr;
            let gap = usize::from(width) - want.width() - status.width() - 1;
            want.push_str(&" ".repeat(gap));
            want.push_str(status);
        }
        if drawn.trim_end() != want {
            errors.push(format!(
                "{name} {width} got [{}] want [{want}]",
                drawn.trim_end()
            ));
        }
    }
    assert!(errors.is_empty(), "{}", errors.join("\n"));
}

macro_rules! footer_states {
    ($($test:ident => $name:literal,)*) => {
        $(
            #[test]
            fn $test() {
                check($name);
            }
        )*
        #[test]
        fn every_footer_hint_resolves_to_its_action() {
            let mut summary = workspace_with_unreadable_projects(2);
            press(&mut summary, KeyCode::Char('2'));
            respond(&mut summary, json!({"items":[]}));
            assert!(summary.unavailable_line_selected());
            for (name, app) in [$($name),*]
                .into_iter()
                .map(|name| (name, state(name)))
                .chain([("unavailable-summary", summary)])
            {
                for hint in bindings::hints_for(&app, true, true) {
                    let binding = hint.binding;
                    let key = KeyEvent::new(binding.key, binding.modifiers);
                    assert_eq!(
                        bindings::resolve(&app, key),
                        Some(binding.action),
                        "{name} {:?} {key:?}", hint.id,
                    );
                }
            }
        }

        #[test]
        fn every_fixture_state_is_drawn() {
            let fixture = fixture_rows()
                .iter()
                .map(|row| row["state"].as_str().unwrap().to_owned())
                .collect::<std::collections::BTreeSet<_>>();
            assert_eq!(fixture, [$($name.to_owned()),*].into_iter().collect());
        }
    };
}

footer_states! {
    tasks => "tasks",
    tasks_no_cue => "tasks-no-cue",
    tasks_child_leaf => "tasks-child-leaf",
    tree_branch_more => "tree-branch-more",
    tree_filtered => "tree-filtered",
    tasks_archived => "tasks-archived",
    load_more_row => "load-more-row",
    decisions_open => "decisions-open",
    decisions_answered => "decisions-answered",
    needs_task => "needs-task",
    needs_empty => "needs-empty",
    timeline => "timeline",
    timeline_filtered => "timeline-filtered",
    decisions_empty => "decisions-empty",
    flows_empty => "flows-empty",
    files_empty => "files-empty",
    flows => "flows",
    flows_shared => "flows-shared",
    files => "files",
    projects => "projects",
    unavailable_count => "unavailable-count",
    offline => "offline",
    unregistered => "unregistered",
    no_projects => "no-projects",
    empty_project => "empty-project",
    picker => "picker",
    unavailable_list => "unavailable-list",
    inspector_work => "inspector-work",
    inspector_link => "inspector-link",
    inspector_log => "inspector-log",
    inspector_empty_log => "inspector-empty-log",
    inspector_flow_child => "inspector-flow-child",
    inspector_files => "inspector-files",
    file_detail => "file-detail",
    event_detail => "event-detail",
    decision_card => "decision-card",
    decision_answered => "decision-answered",
    decision_reader => "decision-reader",
    review => "review",
    review_stale => "review-stale",
    review_offline => "review-offline",
    discard => "discard",
    remove_link => "remove-link",
    remove_link_refused => "remove-link-refused",
    move_result => "move-result",
    history => "history",
    form_line => "form-line",
    form_multiline => "form-multiline",
    form_note => "form-note",
    form_choice => "form-choice",
    form_move_parent => "form-move-parent",
    form_reopen => "form-reopen",
    form_blocked => "form-blocked",
    edit_conflict => "edit-conflict",
    status_choice => "status-choice",
    status_reason => "status-reason",
    status_retry => "status-retry",
    written_answer => "written-answer",
    written_reason => "written-reason",
    task_filters_choice => "task-filters-choice",
    timeline_filter_grid => "timeline-filter-grid",
    search_query => "search-query",
    search_setting_cell => "search-setting-cell",
    search_filter_cell => "search-filter-cell",
    search_inside_filter => "search-inside-filter",
    palette => "palette",
    actions_menu => "actions-menu",
    actions_disabled => "actions-disabled",
    keys_help => "keys-help",
    history_event => "history-event",
    form_refusal => "form-refusal",
}

#[test]
fn loaded_position_survives_unavailable_projects_and_offline_status() {
    for (name, expected) in [
        ("offline", "1/1"),
        ("unavailable-count", "1/1 · Unavailable projects: 1"),
    ] {
        let mut app = state(name);
        let (screen, _) = render(&mut app, 100, 40);
        let footer = footer_row(&screen);
        assert!(footer.trim_end().ends_with(expected), "{name}: {footer}");
    }
}

#[test]
fn footer_hit_padding() {
    let mut app = state("review");
    let (screen, hits) = render(&mut app, 100, 40);
    let row = footer_row(&screen);
    let dot = row.chars().position(|c| c == '·').unwrap() as u16;
    for (x, active) in [(0, true), (dot - 1, true), (dot, false), (dot + 1, true)] {
        assert_eq!(
            hits.iter()
                .any(|(r, h)| matches!(h, Hit::Binding(_)) && r.contains((x, 39).into())),
            active,
            "column {x}"
        );
    }
}
#[test]
fn leave_stays_visible() {
    for name in [
        "review",
        "discard",
        "remove-link",
        "status-choice",
        "form-move-parent",
        "form-line",
        "palette",
        "actions-menu",
        "keys-help",
    ] {
        let app = state(name);
        for width in 28..=140 {
            let mut terminal = Terminal::new(TestBackend::new(width, 40)).unwrap();
            terminal.draw(|f| screen::test_footer(f, &app, "")).unwrap();
            let buffer = terminal.backend().buffer();
            let row = (0..width)
                .map(|x| buffer[(x, 39)].symbol())
                .collect::<String>();
            assert!(row.contains("Esc "), "{name} {width}: {row}");
        }
    }
}

#[test]
fn preview_padding_and_segment_cue_clicks() {
    let mut app = ready();
    let (screen, hits) = render(&mut app, 160, 40);
    let preview = preview_rect(&hits);
    let (y, row) = screen
        .lines()
        .enumerate()
        .find(|(y, row)| *y > 2 && row.contains("Enter open · a actions"))
        .unwrap();
    let x = row
        .chars()
        .collect::<Vec<_>>()
        .windows(10)
        .position(|w| w.iter().collect::<String>() == "Enter open")
        .unwrap() as u16;
    assert_eq!(y, usize::from(preview.bottom()));
    assert!(x >= preview.left() && x + 12 < preview.right());
    assert!(preview_caption(&screen, &hits).contains("Enter open · a actions"));
    for (column, key) in [(x, "Enter"), (x + 13, "a")] {
        assert!(
            hits.iter()
                .any(|(r, h)| r.contains((column, y as u16).into())
                    && matches!(h,Hit::Binding(b) if b.chord()==key))
        );
    }
    for (column, active) in [
        (x - 1, true),
        (x + 10, true),
        (x + 11, false),
        (x + 12, true),
    ] {
        assert_eq!(hits.iter().any(|(r,h)|matches!(h,Hit::Binding(_))&&r.contains((column,y as u16).into())),active,"column {column}");
    }
    let cue = hits
        .iter()
        .find(|(r, h)| r.y == 1 && matches!(h, Hit::CycleSegment))
        .unwrap()
        .0;
    assert!(screen.lines().nth(1).unwrap().contains("v/V"));
    assert!(!footer_row(&screen).contains("v segment"));
    mouse(
        &mut app,
        &hits,
        cue,
        MouseEventKind::Down(MouseButton::Left),
    );
    assert!(app.loc.view == View::Tree(TaskFilter::All));
}

#[test]
fn unavailable_count_fits_before_status_and_retry_hint() {
    let mut app = state("unavailable-count");
    app.status = "Page loaded".into();
    let screen = render(&mut app, 60, 24).0;
    let footer = footer_row(&screen);
    assert!(
        footer.trim_end().ends_with("1/1 · Unavailable projects: 1"),
        "{footer}"
    );
    assert!(footer.contains("Enter open · ? keys"), "{footer}");
}

#[test]
fn unavailable_count_matches_fixture_with_loaded_rows() {
    let mut app = state("unavailable-count");
    app.rows = (1..=24).map(|id| json!({"project":PROJECT,"id":format!("T{id}"),"title":"Example","status":"planned"})).collect();
    app.select_row(2);
    for row in fixture_rows()
        .into_iter()
        .filter(|r| r["state"] == "unavailable-count")
    {
        let width = row["columns"].as_u64().unwrap() as u16;
        let screen = render(&mut app, width, 40).0;
        let footer = footer_row(&screen).trim();
        let hints = row["lines"][0].as_str().unwrap();
        assert_eq!(
            footer.strip_prefix(hints).map(str::trim),
            Some(row["status"].as_str().unwrap_or_default()),
            "{width} {footer}"
        );
    }
}

#[test]
fn compact_unreadable_preserves_each_layer_footer() {
    let mut failures = Vec::new();
    for (name, layer) in [
        ("actions-menu", Layer::Actions),
        ("picker", Layer::Projects),
        ("palette", Layer::Commands),
        ("form-line", Layer::Form),
        ("keys-help", Layer::Keys),
        ("timeline-filter-grid", Layer::Form),
        ("link-choices", Layer::Actions),
        ("review", Layer::Review),
        ("search-query", Layer::Search),
        ("inspector-work", Layer::Task),
        ("move-result", Layer::MoveResult),
        ("remove-link", Layer::RemoveLink),
        ("discard", Layer::Discard),
        ("unavailable-list", Layer::Unavailable),
    ] {
        for width in [28, 80] {
            let mut workspace = workspace_with_unreadable_projects(1);
            workspace.rows[0]["revision"] = json!(1);
            let mut app = state_in(workspace, name);
            assert_eq!(app.top_layer(), layer, "{name}");
            assert_eq!(app.unavailable_projects(), 1, "{name}");
            if app.content_layer() == Layer::Browse {
                app.error("Read failed");
            }
            let (taller, _) = render(&mut app, width, 14);
            let expected = footer_row(&taller).trim();
            assert!(
                !expected.is_empty() && expected != "Unreadable · r retry",
                "{name} {taller}"
            );
            let (short, _) = render(&mut app, width, 9);
            let actual = footer_row(&short).trim();
            if actual != expected {
                failures.push(format!(
                    "{name} {width}x9: {actual:?} instead of {expected:?}"
                ));
            }
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

#[test]
fn layer_bindings_are_registered() {
    let mut missing = Vec::new();
    for name in [
        "form-move-parent",
        "timeline-filter-grid",
        "search-inside-filter",
        "palette",
        "tasks-child-leaf",
    ] {
        let app = state(name);
        for b in bindings::layer_bindings(&app, bindings::Place::Keyboard)
            .into_iter()
            .chain(bindings::list_tabs(&app))
        {
            if !bindings::BINDING_TABLES
                .iter()
                .flat_map(|entries| entries.iter())
                .any(|known| {
                    (
                        known.key,
                        known.modifiers,
                        known.action,
                        known.hint(),
                        known.chord(),
                    ) == (b.key, b.modifiers, b.action, b.hint(), b.chord())
                        && (b.hint().is_some() || known.label() == b.label())
                })
            {
                missing.push((name, b.chord(), b.label()));
            }
        }
    }
    assert!(missing.is_empty(), "{missing:?}");
}

#[test]
fn inline_conflict_and_reload_captions_follow_hint_bindings() {
    use bindings::HintId::{Reload, SaveMine, UseSaved};
    use proc_macro2::{TokenStream, TokenTree};

    fn literal_contains(tokens: TokenStream, text: &str) -> bool {
        tokens.into_iter().any(|token| match token {
            TokenTree::Literal(value) => value.to_string().contains(text),
            TokenTree::Group(group) => literal_contains(group.stream(), text),
            _ => false,
        })
    }
    let mut copied = Vec::new();
    for (source, id) in [
        (include_str!("../screen/form.rs"), SaveMine),
        (include_str!("../screen/form.rs"), UseSaved),
        (include_str!("../screen/decision.rs"), Reload),
        (include_str!("../screen.rs"), Reload),
    ] {
        let binding = bindings::BINDING_TABLES
            .iter()
            .flat_map(|entries| entries.iter())
            .find(|b| b.hint() == Some(id))
            .unwrap();
        for text in [binding.chord(), binding.label()] {
            if literal_contains(source.parse().unwrap(), text) {
                copied.push(text);
            }
        }
    }
    assert!(copied.is_empty(), "literal captions: {copied:?}");
}

#[test]
fn rendered_conflict_and_reload_captions_match_hint_table() {
    use bindings::HintId::{self, Reload, SaveMine, UseSaved};
    let caption = |id: HintId| format!("{} {}", id.spec().help_key, id.spec().label);
    let conflict = render(&mut state("edit-conflict"), 110, 30).0;
    let actions = format!("{}   {}", caption(SaveMine), caption(UseSaved));
    assert!(
        conflict
            .lines()
            .rev()
            .skip(1)
            .any(|line| line.contains(&actions)),
        "{conflict}"
    );

    for name in ["review-stale", "form-line"] {
        let mut app = state(name);
        app.deferred = Some("New revision".into());
        let screen = render(&mut app, 76, 28).0;
        let notice = format!("New revision  {}", caption(Reload));
        assert!(screen.contains(&notice), "{name}: {screen}");
    }
}

#[test]
fn rendered_inline_captions_follow_bindings() {
    use bindings::HintId::*;
    let tags = (0..16)
        .map(|i| format!("{i:02}{}", "a".repeat(46)))
        .collect::<Vec<_>>();
    let mut timeline = timeline_reply(
        json!({"type":"updated","task_id":"T1","event_id":"e","project":PROJECT,"tags_added":tags,"patch":{}}),
    );
    timeline.toggle_timeline_details();
    let mut inspector = ready();
    inspector.open().unwrap();
    burst_inspector(&mut inspector, 0);
    inspector
        .inspector_action(app::InspectorAction::Tab(app::TaskTab::Timeline))
        .unwrap();
    respond(
        &mut inspector,
        json!({"record":burst_task(0),"page":{"items":timeline.rows}}),
    );
    press(&mut inspector, KeyCode::Char('i'));
    let mut search = ready();
    find(&mut search, "zzz");
    respond(&mut search, json!({"items":[]}));
    let mut decision = state("decision-card");
    decision.loc.owner["desc"] = json!("Line\n".repeat(12));
    let mut history = state("history");
    history.rows.clear();
    history.next = Value::Null;
    let mut more = state("history");
    more.rows.clear();
    let mut failed = state("history");
    failed.rows.clear();
    failed.error("Read failed");
    let fixtures = fixture_rows();
    let states = fixtures.iter().map(|row| {
        let name = row["state"].as_str().unwrap();
        (name, state(name))
    });
    let mut bodies = Vec::new();
    for (name, mut app) in states.chain([
        ("timeline-details", timeline),
        ("inspector-details", inspector),
        ("no-matches", search),
        ("long-decision", decision),
        ("empty-history", history),
        ("more-history", more),
        ("failed-history", failed),
    ]) {
        // The Keys layer describes shortcuts in prose and has its own coverage.
        if app.top_layer() == Layer::Keys {
            continue;
        }
        if matches!(app.loc.view, View::Projects(_)) {
            app.rows = vec![project_row(PROJECT)];
        }
        let screen = render(&mut app, 80, 24).0;
        if matches!(name, "actions-menu" | "actions-disabled") {
            let menu = panel_text(&screen, "Actions");
            let actions = bindings::action_items(&app);
            assert!(!actions.is_empty());
            for (binding, disabled) in actions {
                let label = disabled.unwrap_or_else(|| binding.label());
                assert!(
                    menu.lines().any(|row| row
                        .trim()
                        .trim_start_matches('▌')
                        .split_once(' ')
                        .is_some_and(|(key, text)| key == binding.chord() && text.trim() == label)),
                    "{name} {label}\n{menu}"
                );
            }
        }
        let expected: &[(bindings::HintId, &str)] = match name {
            "timeline-filtered" => &[(Logs, "logs"), (Filter, "change"), (Clear, "clear")],
            "unregistered" => &[(RegisterHere, "to register it.")],
            "no-projects" => &[(Register, "registers this directory")],
            "empty-project" => &[(New, "creates the first task")],
            "inspector-files" => &[(SaveCopy, "save a copy")],
            "file-detail" => &[(Info, "info")],
            "decision-card" => &[(Answer, "Write a different answer")],
            "review-stale" => &[(Reload, "reload")],
            "form-choice" | "form-move-parent" => &[(Change, "change")],
            "edit-conflict" => &[(SaveMine, "save mine"), (UseSaved, "use saved")],
            "timeline-details" => &[(Move, "scroll details"), (BackEsc, "back")],
            "inspector-details" => &[(Move, "scroll details"), (LeaveEsc, "close")],
            "no-matches" => &[(Filters, "to the filters"), (Reset, "resets them.")],
            "long-decision" => &[
                (Context, "whole context"),
                (Answer, "Write a different answer"),
            ],
            "empty-history" => &[(BackEsc, "to return.")],
            "more-history" => &[(More, "to continue.")],
            "failed-history" => &[(Retry, "to retry.")],
            _ => &[],
        };
        for &(id, label) in expected {
            let caption = format!("{} {label}", id.spec().help_key);
            assert!(
                screen.lines().take(23).any(|line| {
                    let line = line.split_whitespace().collect::<Vec<_>>().join(" ");
                    line.match_indices(&caption).any(|(start, _)| {
                        line[..start]
                            .chars()
                            .next_back()
                            .is_none_or(|ch| matches!(ch, ' ' | '│' | '▌'))
                    })
                }),
                "{name}: {caption}\n{screen}"
            );
        }
        bodies.extend(
            screen
                .lines()
                .take(23)
                .map(|line| line.split_whitespace().collect::<Vec<_>>().join(" ")),
        );
    }
    let mut captions = std::collections::BTreeMap::<_, std::collections::BTreeSet<_>>::new();
    for binding in bindings::BINDING_TABLES
        .iter()
        .flat_map(|table| *table)
        .copied()
        .chain(bindings::layer_bindings(
            &ready(),
            bindings::Place::TimelineFilter,
        ))
    {
        captions
            .entry(binding.label())
            .or_default()
            .insert(binding.chord());
    }
    // Recovery sentences include a chord followed by prose instead of the footer label.
    let prose = [
        (Filters, "to the filters"),
        (Reset, "resets them."),
        (RegisterHere, "to register it."),
        (Register, "registers this directory"),
        (New, "creates the first task"),
        (BackEsc, "to return."),
        (More, "to continue."),
        (Retry, "to retry."),
    ];
    for (id, phrase) in prose {
        captions
            .entry(phrase)
            .or_default()
            .insert(id.spec().help_key);
    }
    let keys = captions
        .values()
        .flatten()
        .copied()
        .collect::<std::collections::BTreeSet<_>>();
    let mut seen = std::collections::BTreeSet::new();
    for line in &bodies {
        let mut rest = line.as_str();
        while let Some((word, tail)) = rest.split_once(' ') {
            rest = tail;
            if let Some((&label, expected)) = captions
                .iter()
                .filter(|(label, _)| {
                    tail.strip_prefix(**label)
                        .is_some_and(|s| s.is_empty() || s.starts_with([' ', ',', '.']))
                })
                .max_by_key(|(label, _)| label.len())
            {
                // Labels such as "open" also follow counts or prose. Recovery
                // sentences identify a key even after its binding changes.
                if !keys.contains(word) && !prose.iter().any(|(_, phrase)| *phrase == label) {
                    continue;
                }
                assert!(
                    expected.contains(word),
                    "{line}: {label} expects {expected:?}"
                );
                seen.insert((word, label));
            }
        }
    }
    for (id, label) in prose.into_iter().chain([
        (Move, bindings::SCROLL_DETAILS.label()),
        (LeaveEsc, bindings::CLOSE.label()),
        (SaveCopy, bindings::SAVE_COPY.label()),
        (Info, bindings::DETAILS.label()),
        (Answer, bindings::DIFFERENT_ANSWER.label()),
        (Context, bindings::WHOLE_CONTEXT.label()),
        (Change, Change.spec().label),
    ]) {
        assert!(
            seen.contains(&(id.spec().help_key, label)),
            "missing {id:?}: {seen:?}"
        );
    }
}

#[test]
fn binding_chords_match_dispatched_keys() {
    for binding in bindings::BINDING_TABLES.iter().flat_map(|table| *table) {
        let key = match binding.key {
            KeyCode::Char(' ') => "Space".to_string(),
            KeyCode::Char(c) if binding.modifiers == KeyModifiers::CONTROL => {
                format!("Ctrl+{}", c.to_ascii_uppercase())
            }
            KeyCode::Char(c) => c.to_string(),
            KeyCode::Up | KeyCode::Down | KeyCode::Left | KeyCode::Right => {
                let arrow = match binding.key {
                    KeyCode::Up => '↑',
                    KeyCode::Down => '↓',
                    KeyCode::Left => '←',
                    _ => '→',
                };
                assert!(binding.chord().contains(arrow));
                continue;
            }
            KeyCode::BackTab => "Shift+Tab".into(),
            KeyCode::Backspace => "Bksp".into(),
            KeyCode::PageUp => "PgUp".into(),
            KeyCode::PageDown => "PgDn".into(),
            KeyCode::Enter if binding.modifiers == KeyModifiers::ALT => "Alt+Enter".into(),
            KeyCode::Enter if binding.modifiers == KeyModifiers::SHIFT => "Shift+Enter".into(),
            other => format!("{other:?}"),
        };
        assert_eq!(binding.chord(), key, "{}", binding.label());
    }
}

#[test]
fn rendered_recovery_captions_follow_bindings() {
    use bindings::HintId::*;
    let mut empty = state("no-projects");
    empty.set_view(View::AllTasks(TaskFilter::Current));
    empty.load(false);
    respond(&mut empty, json!({"items":[]}));
    let mut task = state("inspector-work");
    task.inspector.as_mut().unwrap().error = "Task failed".into();
    let mut link = ready();
    let form = Form::for_task(
        TaskWrite::Link,
        json!({"task":"T1","project":PROJECT})
            .as_object()
            .unwrap()
            .clone(),
        link.selected(),
    )
    .unwrap();
    link.set_mode(Mode::Form(Box::new(form)));
    let mut first = ready();
    first.back();
    let mut discard = state("form-line");
    paste(&mut discard, "draft");
    press(&mut discard, KeyCode::Esc);
    let discard_screen = render(&mut discard, 100, 24).0;
    assert!(
        !discard_screen.contains(&discard.status),
        "{discard_screen}"
    );
    let checks = [
        // Discard shows the two actions in the footer and suppresses the status line.
        (
            discard.status,
            format!(
                "Discard changes? {} discards. {} keeps editing.",
                Enter.chord(),
                LeaveEsc.chord()
            ),
        ),
        (
            render(&mut ready(), 26, 8).0,
            format!("{} exits", bindings::INTERRUPT.chord()),
        ),
        (
            render(&mut empty, 100, 24).0,
            format!("{} registers this directory", Register.chord()),
        ),
        (
            render(&mut task, 100, 24).0,
            format!("Task failed Press {} to retry.", Retry.chord()),
        ),
        (
            render(&mut link, 100, 24).0,
            format!("{} blocks, duplicates, relates to", Change.chord()),
        ),
        (
            render(&mut first, 180, 24).0,
            format!("At the first screen. Press {} for keys.", Keys.chord()),
        ),
        (discard_screen.clone(), format!("{} discard", Enter.chord())),
        (discard_screen, format!("{} keep editing", LeaveEsc.chord())),
    ];
    let missing = checks
        .into_iter()
        .filter_map(|(screen, expected)| (!screen.contains(&expected)).then_some(expected))
        .collect::<Vec<_>>();
    assert!(missing.is_empty(), "missing captions: {missing:?}");
}
