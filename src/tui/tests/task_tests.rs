use super::*;

#[test]
fn waiting_task_summary_supplies_the_mark_and_preview_without_flows() {
    let mut app = ready();
    app.rows[0]["flow_state"] = json!("waiting");
    app.rows[0]["wait_key"] = json!("k");
    let screen = render(&mut app, 160, 40).0;
    assert!(list_part(&screen, "Inspect source").contains("T1 ◐ Inspect source"));
    assert!(
        screen.lines().any(|line| line.contains("flow")
            && line.trim_end_matches('│').trim_end().ends_with("◐ Waiting")),
        "{screen}"
    );
    assert!(
        screen.lines().any(|line| line
            .split_once('│')
            .is_some_and(|(_, preview)| preview.contains("await: k"))),
        "{screen}"
    );
}

#[test]
fn null_task_flow_ignores_a_stale_overview_flow() {
    let mut app = ready();
    app.rows[0]["flow_state"] = Value::Null;
    app.rows[0]["wait_key"] = Value::Null;
    app.overview.as_mut().unwrap().flows.push(json!({
        "project":PROJECT,"task_id":"T1","state":"waiting","wait":{"key":"stale"}
    }));
    let screen = render(&mut app, 160, 40).0;
    assert!(list_part(&screen, "Inspect source").contains("T1 ◌ Inspect source"));
    assert!(!screen.contains("await: stale"), "{screen}");
}

#[test]
fn the_preview_names_the_flow_word_and_the_whole_wait_key() {
    let key = "pilot-approval-of-the-harbour-lantern-schedule";
    let mut app = ready();
    app.rows[0]["flow_state"] = json!("waiting");
    app.rows[0]["wait_key"] = json!(key);
    let screen = render(&mut app, 160, 40).0;
    let rail: Vec<&str> = screen
        .lines()
        .filter_map(|line| line.split_once('│').map(|(_, rest)| rest))
        .collect();
    let rail = rail.join("");
    assert!(
        rail.contains("flow") && rail.contains("◐ Waiting"),
        "{screen}"
    );
    assert!(
        rail.replace([' ', '│'], "")
            .contains(&format!("await:{key}").replace(' ', "")),
        "{screen}"
    );
}

#[test]
fn the_preview_shows_the_flow_glyph_word_and_budget_on_one_row_and_no_status_glyph_before_the_title()
 {
    let mut app = ready();
    app.rows[0]["flow_state"] = json!("waiting");
    app.rows[0]["wait_key"] = json!("pilot");
    app.overview.as_mut().unwrap().flows.push(json!({
        "project":PROJECT,"task_id":"T1","state":"waiting","wait":{"key":"pilot"},
        "budget":{"used":4,"open":0,"cap":6}
    }));
    let screen = render(&mut app, 160, 40).0;
    let rail = screen
        .lines()
        .filter_map(|line| line.split_once('│').map(|(_, rest)| rest))
        .collect::<Vec<_>>();
    assert!(
        rail.iter()
            .any(|line| line.contains("flow") && line.contains("◐ Waiting 4/6r")),
        "{screen}"
    );
    assert!(!rail.iter().any(|line| line.contains("budget")), "{screen}");
    assert!(
        rail.iter().any(|line| line.contains("Inspect source")
            && !line.contains("◐ Inspect")
            && !line.contains("◆")),
        "{screen}"
    );
}
#[test]
fn log_history_is_owner_scoped() {
    let mut app = ready();
    assert_owner_scoped_log_history(&mut app);
}

#[test]
fn scrolling_to_end_leaves_the_last_wrapped_line_visible() {
    let mut app = ready();
    app.open().unwrap();
    let long = (0..65)
        .map(|i| format!("line {i} work continued"))
        .collect::<Vec<_>>()
        .join("\n");
    respond(
        &mut app,
        json!({"record":{"id":"T1","title":"Long text","desc":long,"revision":2},"page":{"items":[]}}),
    );
    press(&mut app, KeyCode::End);
    let (screen, _) = render(&mut app, 48, 16);
    assert!(screen.contains("line 64 work continued"), "{screen}");
    press(&mut app, KeyCode::Home);
    assert!(render(&mut app, 48, 16).0.contains("Long text"));
}

#[test]
fn task_inspector_browses_timeline_with_valid_filters() {
    for (logs, expected_filter) in [
        (false, json!({"task":"T1"})),
        (true, json!({"task":"T2","event":["log"]})),
    ] {
        let mut app = ready();
        app.open().unwrap();
        let record = json!({"project":PROJECT,"id":"T1","parent":"T2","root":{"id":"T2"}});
        respond(&mut app, json!({"record":record,"page":{"items":[]}}));
        app.inspector_action(app::InspectorAction::Tab(app::TaskTab::Timeline))
            .unwrap();
        respond(&mut app, json!({"record":record,"page":{"items":[]}}));

        app.inspector_action(app::InspectorAction::BrowseTimeline(logs))
            .unwrap();

        let (id, args) = take_tool(&mut app, "timeline");
        operations::lookup("timeline")
            .unwrap()
            .validate(args.as_object().unwrap())
            .expect("valid timeline arguments");
        let mut expected_args = expected_filter.clone();
        expected_args["project"] = PROJECT.into();
        expected_args["limit"] = 25.into();
        assert_eq!(args, expected_args);
        assert_eq!(
            app.loc.owner,
            if logs {
                json!({"task":"T2","groups":["logs"]})
            } else {
                expected_filter
            }
        );
        assert_eq!(app.project_tab(), None);

        app.accept(id, Ok(Reply::Data(json!({"items":[]}))));
        app.loc.owner["query"] = "event=created".into();
        app.load(false);
        let (_, args) = take_tool(&mut app, "timeline");
        assert_eq!(args, expected_args);
    }
}

#[test]
fn inspector_keeps_long_identity_and_title_readable_without_background_actions() {
    let mut app = ready();
    app.project(PROJECT.into());
    let id = format!("T{}-IdentityEnd", "X".repeat(90));
    let title = format!("{} TitleEnd", "long title ".repeat(12));
    let rec = json!({"project":PROJECT,"parent":null,"id":id,"title":title,"status":"planned","has_children":false,"revision":7});
    respond(&mut app, json!({"items":[rec.clone()],"next_cursor":null}));
    app.open().unwrap();
    respond(
        &mut app,
        json!({"record":rec,"page":{"items":[],"next_cursor":null}}),
    );
    press(&mut app, KeyCode::Char('i'));
    let mut all = String::new();
    for _ in 0..12 {
        let view = render(&mut app, 48, 18).0;
        assert!(view.contains("? keys") && view.contains("esc back"));
        assert!(!view.contains("← Parent") && !view.contains("→ Expand"));
        all.push_str(&view);
        press(&mut app, KeyCode::PageDown);
    }
    assert!(
        all.contains("IdentityEnd") && all.contains("TitleEnd"),
        "Long identity and title must be readable"
    );
}

#[test]
fn task_layer_keeps_long_identity_and_title_readable_at_80_columns() {
    let mut app = ready();
    app.project(PROJECT.into());
    let id = format!("T{}-IdentityEnd", "X".repeat(90));
    let title = format!("{} TitleEnd", "long title ".repeat(12));
    let rec = json!({"project":PROJECT,"parent":null,"id":id,"title":title,"status":"planned","has_children":false,"revision":7});
    respond(&mut app, json!({"items":[rec.clone()],"next_cursor":null}));
    app.open().unwrap();
    respond(
        &mut app,
        json!({"record":rec,"page":{"items":[],"next_cursor":null}}),
    );
    let mut all = String::new();
    for _ in 0..12 {
        let view = render(&mut app, 80, 24).0;
        assert!(view.contains("? keys") && view.contains("tab next tab"));
        assert!(!view.contains("← Parent") && !view.contains("→ Expand"));
        all.push_str(&view);
        press(&mut app, KeyCode::PageDown);
    }
    assert!(
        all.contains("IdentityEnd") && all.contains("TitleEnd"),
        "Long identity and title must be readable"
    );
}

#[test]
fn inspector_archived_records_display_state_and_decisions_without_mutations() {
    let mut app = ready();
    app.project(PROJECT.into());
    let record = json!({"parent":null,"id":"A","archived":true,"status":"blocked","title":"Archive",
        "notes":[{"text":"Archived note","author":{"kind":"owner"}}]});
    respond(&mut app, json!({"items":[record]}));
    app.open().unwrap();
    respond(
        &mut app,
        json!({"record":record,"page":{"items":[
            {"id":"Q1","resolution":"open","title":"Still pending?"}
        ]}}),
    );
    let (work, _) = render(&mut app, 80, 24);
    for label in ["Archived", "Blocked", "Still pending?", "Archived note"] {
        assert!(work.contains(label), "{work}");
    }
    assert!(
        app.inspector
            .as_ref()
            .unwrap()
            .older_notes_entry()
            .is_none()
    );
    assert!(
        !work.contains("s status") && !work.contains("c add note"),
        "{work}"
    );

    press(&mut app, KeyCode::Tab);
    respond(
        &mut app,
        json!({"record":record,"page":{"items":[
            {"id":"Q1","resolution":"open","title":"Still pending?"},
            {"id":"Q2","resolution":"answered","title":"Read only"}
        ]}}),
    );
    let (decisions, _) = render(&mut app, 80, 24);
    assert!(
        decisions.contains("Still pending?") && decisions.contains("Answered"),
        "{decisions}"
    );
    for unavailable in ["Change status", "Write an answer", "Reopen decision"] {
        assert!(!decisions.contains(unavailable), "{decisions}");
    }
    press(&mut app, KeyCode::Esc);
    assert_eq!(app.selected()["id"], record["id"]);
}

#[test]
fn task_layer_keeps_archived_decisions_readable() {
    let mut app = ready();
    app.project(PROJECT.into());
    let record = json!({"parent":null,"id":"A","archived":true,"status":"blocked","title":"Archive","has_children":false});
    respond(&mut app, json!({"items":[record]}));
    app.open().unwrap();
    respond(&mut app, json!({"record":record,"page":{"items":[]}}));
    press(&mut app, KeyCode::Tab);
    respond(
        &mut app,
        json!({"record":record,"page":{"items":[
            {"id":"Q1","resolution":"open","title":"Still pending?"},
            {"id":"Q2","resolution":"answered","title":"Earlier answered?"}
        ]}}),
    );
    let (screen, _) = render(&mut app, 80, 24);
    for expected in [
        "Archived",
        "Blocked",
        "Still pending?",
        "Earlier answered?",
        "Answered",
    ] {
        assert!(screen.contains(expected), "{screen}");
    }
    assert!(
        !screen.contains("s status") && !screen.contains("L append log"),
        "{screen}"
    );
    press(&mut app, KeyCode::Esc);
    assert_eq!(app.selected()["id"], record["id"]);
}

#[test]
fn closed_branch_retains_options_and_answers_without_decision_actions() {
    let mut app = ready();
    let record =
        json!({"parent":null,"id":"A","historical":true,"status":"closed","title":"Rejected"});
    app.project(PROJECT.into());
    respond(&mut app, json!({"items":[record]}));
    app.open().unwrap();
    respond(&mut app, json!({"record":record,"page":{"items":[]}}));
    press(&mut app, KeyCode::Tab);
    let open = json!({"id":"Q1","ancestor_historical":true,"resolution":"open","title":"Earlier open?","options":["First","Second"]});
    let done = json!({"id":"Q2","ancestor_historical":true,"resolution":"answered","title":"Earlier answered?","answer":"Second","options":["First","Second"]});
    respond(
        &mut app,
        json!({"record":record,"page":{"items":[open,done]}}),
    );
    let (screen, _) = render(&mut app, 80, 24);
    assert!(
        screen.contains("Earlier open?") && screen.contains("Earlier answered?"),
        "{screen}"
    );
    assert!(
        !screen.contains("Write an answer") && !screen.contains("Reopen"),
        "{screen}"
    );
    app.close_inspector();
    app.set_view(super::app::View::Decision);
    app.loc.owner = done;
    assert!(!bindings::hints(&app).iter().any(|hint| hint.chord == "w"));
    assert!(
        bindings::resolve(&app, KeyEvent::new(KeyCode::Char('e'), KeyModifiers::NONE)).is_none()
    );
}

#[test]
fn empty_history_names_the_view_and_recovery_action() {
    let mut app = ready();
    app.set_view(app::View::History);
    app.rows.clear();

    let (screen, _) = render(&mut app, 80, 24);
    assert!(
        screen.contains("No history") && screen.contains("Esc"),
        "{screen}"
    );
}

#[test]
fn task_header_uses_branch_counts_and_parent_without_hiding_history() {
    let mut app = ready();
    app.open().unwrap();
    let notes = (1..=7)
        .map(|n| json!({"text":format!("Note {n}")}))
        .collect::<Vec<_>>();
    let task = json!({"id":"T1","title":"Inspect source","project":PROJECT,"status":"blocked","parent":"M-1",
        "ancestors":[{"title":"Prepare release"}],"next":"Deliver a working package","assignee":"Reviewer",
        "desc":"Review the source","revision":2,"branch_counts":{"decisions":1,"open_decisions":1,"artifacts":0},"counts":{"children":3,"decisions":2,"notes":7},"notes":notes,
        "needs_input":true});
    respond(
        &mut app,
        json!({"record":task,"page":{"items":[
            {"id":"Q-9","parent":"T1","title":"Choose format?","resolution":"open"}
        ]},"work":{
            "children":{"items":[{"id":"S1","title":"One"},{"id":"S2","title":"Two"},{"id":"S3","title":"Three"}]},
            "history":{"events":[{"id":5,"type":"created","author":{"kind":"owner"}}]}
        }}),
    );
    let (screen, _) = render(&mut app, 80, 40);
    assert!(!screen.contains("Decisions 2"));
    assert!(screen.find("Open decisions") < screen.find("Subtasks"));
    let summary_end = screen.find('└').unwrap();
    assert!(
        screen[..summary_end].contains("Deliver a working package")
            && screen[..summary_end].contains("Review the source"),
        "{screen}"
    );
    for label in [
        "Alpha / Prepare release",
        "Assignee Reviewer",
        "Next step",
        "Deliver a working package",
        "Needs input",
        "Q-9",
        "Subtasks  3",
        "1 in this branch",
        "↑↓ navigate",
        "Notes  7",
        "History",
        "s status",
    ] {
        assert!(screen.contains(label), "{label}\n{screen}");
    }
    press(&mut app, KeyCode::Char('s'));
    respond_to_task_write(
        &mut app,
        form::TaskWrite::Status,
        TaskWriteDetails {
            record: task,
            ..TaskWriteDetails::default()
        },
    );
    let status = render(&mut app, 80, 40).0;
    assert!(
        status.contains("‹ ■ Blocked ›") && status.contains("was ■ Blocked"),
        "{status}"
    );
    assert!(status.contains("enter change status"), "{status}");
    press(&mut app, KeyCode::Esc);
    press(&mut app, KeyCode::Home);
    press(&mut app, KeyCode::Enter);
    assert_eq!(app.loc.owner["id"], "Q-9");
}

#[test]
fn task_work_renders_labelled_fields_and_deduplicates_tasks() {
    let mut app = ready();
    app.open().unwrap();
    let task = json!({"id":"T1","title":"Inspect source","project":PROJECT,"type":"sub_task","status":"blocked",
        "parent":"M-1","ancestors":[{"title":"Prepare release"}],"next":"Deliver a working package",
        "desc":"Review the source","assignee":"Reviewer","needs_input":true,"branch_counts":{"decisions":2,"open_decisions":2,"artifacts":1},"counts":{"decisions":2,"artifacts":1}});
    respond(
        &mut app,
        json!({"record":task,"page":{"items":[
            {"id":"Q1","title":"Choose format?","resolution":"open","parent":"T1"},
            {"id":"S-12","title":"Duplicated decision","resolution":"open"}
        ]},"work":{
            "children":{"items":[{"id":"S-12","title":"Test the package across every supported architecture","type":"sub_task","status":"in-progress"}]},
            "links":{"items":[{"source":"T1","target":"S-12","relation":"relate"},{"source":"T1","target":"T2","relation":"block"}]},
            "history":{"events":[{"id":5,"type":"created","author":{"kind":"owner"}}]}
        }}),
    );
    let (screen, _) = render(&mut app, 160, 40);
    for label in [
        "Alpha / Prepare release",
        "Subtask · • Needs input",
        "Next step",
        "Deliver a working package",
        "Description",
        "Review the source",
        "Assignee",
        "Reviewer",
        "Decisions 2",
        "Files 1  Timeline",
        "Subtasks",
        "Choose format?",
        "Links",
        "History",
    ] {
        assert!(screen.contains(label), "{label}\n{screen}");
    }
    assert_eq!(screen.matches("S-12").count(), 2, "{screen}");
    assert!(
        screen.lines().any(|row| row.contains("S-12")
            && row.contains("Test the package across")
            && row.contains("In progress")),
        "{screen}"
    );
    assert!(
        !screen.contains("Duplicated decision") && !screen.contains("desc="),
        "{screen}"
    );
    assert!(
        !screen
            .lines()
            .any(|l| l.contains("Work") && (l.contains("Log") || l.contains("Flow"))),
        "{screen}"
    );
    press(&mut app, KeyCode::Home);
    press(&mut app, KeyCode::Enter);
    assert_eq!(app.loc.owner["id"], "Q1");
}

#[test]
fn task_work_right_aligns_subtask_statuses() {
    let mut app = ready();
    app.open().unwrap();
    let long_title = "Test the package across every supported architecture ".repeat(4);
    respond(
        &mut app,
        json!({"record":{"id":"T1","title":"Inspect source"},"page":{"items":[]},"work":{
            "children":{"items":[
                {"id":"S-12","title":"Check build","type":"sub_task","status":"blocked"},
                {"id":"S-13","title":long_title,"type":"sub_task","status":"in-progress"}
            ]}
        }}),
    );
    for (width, height) in [(80, 24), (120, 40), (160, 40)] {
        let (screen, _) = render(&mut app, width, height);
        let short = screen.lines().find(|row| row.contains("S-12")).unwrap();
        let long = screen.lines().find(|row| row.contains("S-13")).unwrap();
        let short = short.split('│').next().unwrap();
        let long = long.split('│').next().unwrap();
        assert!(short.ends_with("Blocked        "), "{width}: {short}");
        assert!(long.ends_with("In progress    "), "{width}: {long}");
        assert!(long.contains('…'), "{width}: {long}");
    }
}

#[test]
fn task_work_subtask_rows_carry_the_flow_mark_after_the_id() {
    let mut app = ready();
    app.open().unwrap();
    respond(
        &mut app,
        json!({"record":{"id":"T1","title":"Inspect source"},"page":{"items":[]},"work":{
            "children":{"items":[
                {"id":"S-12","title":"Check build","type":"sub_task","status":"blocked","flow_state":"waiting"},
                {"id":"S-13","title":"Pack","type":"sub_task","status":"in-progress"}
            ]}
        }}),
    );
    let (screen, _) = render(&mut app, 120, 40);
    assert!(screen.contains("S-12      ◐ Check build"), "{screen}");
    assert!(screen.contains("S-13      ◌ Pack"), "{screen}");
}

#[test]
fn task_work_end_selects_and_reveals_the_last_history_row_with_older_notes() {
    for (width, height) in [(80, 24), (120, 40), (160, 40)] {
        let mut app = ready();
        app.open().unwrap();
        let description = if width == 160 {
            "Task description\n".repeat(80)
        } else {
            String::new()
        };
        let mut events = (2..=40)
            .rev()
            .map(|id| json!({"id":id,"type":"note"}))
            .collect::<Vec<_>>();
        events.push(json!({"id":1,"type":"import","desc":"Oldest entry"}));
        respond(
            &mut app,
            json!({"record":{"id":"T1","title":"Inspect source","desc":description,"notes":[
                {"text":"An older note"},{"text":"The latest note"}
            ]},"page":{"items":[]},"work":{"history":{"events":events}}}),
        );
        let (initial, _) = render(&mut app, width, height);
        assert!(!initial.contains("Oldest entry"));
        press(&mut app, KeyCode::End);
        let (screen, _) = render(&mut app, width, height);
        assert!(
            screen
                .lines()
                .any(|row| row.contains(theme::SELECTION_BAR) && row.contains("Oldest entry")),
            "{width}x{height}\n{screen}"
        );
        assert!(matches!(
            app.inspector.as_ref().unwrap().selected_action(),
            Some(app::InspectorAction::History(event)) if event["id"] == 1
        ));
    }
}

#[test]
fn task_tabs_and_ancestor_path_fit_the_three_design_sizes() {
    let mut app = ready();
    app.open().unwrap();
    let ancestors = (1..=16)
        .map(|level| json!({"title":format!("Chain level {level}")}))
        .collect::<Vec<_>>();
    respond(
        &mut app,
        json!({
            "record":{"id":"T1","parent":"S16","title":"Chain level 17","type":"sub_task",
                "status":"planned","ancestors":ancestors,"ancestors_omitted":1,
                "branch_counts":{"decisions":2,"open_decisions":2,"artifacts":1},"counts":{"decisions":2,"artifacts":1,"logs":10}},
            "flow":{"state":"absent"},"page":{"items":[]}
        }),
    );
    for (width, height) in [(80, 24), (120, 40), (160, 40)] {
        let (screen, _) = render(&mut app, width, height);
        let path = screen
            .lines()
            .find(|row| row.contains("Chain level 16"))
            .unwrap();
        assert!(
            path.contains("Alpha / … /") && !path.contains("Chain level 0"),
            "{screen}"
        );
        let tabs = screen
            .lines()
            .find(|row| row.contains("Decisions") && row.contains("Files 1"))
            .unwrap();
        assert!(
            tabs.contains("Work")
                && tabs.contains("Timeline")
                && !tabs.contains("Log")
                && !tabs.contains("Flow"),
            "{screen}"
        );
    }
}

#[test]
fn task_timeline_keeps_descendant_identity_and_gates_system_data() {
    let mut app = ready();
    app.open().unwrap();
    let task = json!({"id":"T1","title":"Inspect source","project":PROJECT});
    respond(&mut app, json!({"record":task,"page":{"items":[]}}));
    press(&mut app, KeyCode::BackTab);
    assert!(
        matches!(app.requests.last(), Some((_, Query::Task { id, tab: app::TaskTab::Timeline, .. })) if id == "T1")
    );
    respond(
        &mut app,
        json!({"record":task,"page":{"items":[{
            "type":"flow_await","task_id":"S-42","task_title":"Confirm the light characteristic",
            "reason":"Harbour master checks the light.\nDeputy signs if absent.","event_id":"event-from-daemon",
            "recorded_at":"2026-12-17T00:00:00Z","author":{"kind":"owner","session":"private-session"}
        }],"next_cursor":"timeline-older"}}),
    );
    for (width, height) in [(80, 24), (120, 40), (160, 40)] {
        let (screen, _) = render(&mut app, width, height);
        assert!(
            screen
                .lines()
                .any(|line| line.contains("You are waiting for a reply on")
                    && line.contains("S-42 Confirm the light characteristic")),
            "{screen}"
        );
        let quote = screen
            .lines()
            .find(|line| line.contains("Harbour master checks"))
            .unwrap();
        let continued = screen
            .lines()
            .find(|line| line.contains("Deputy signs"))
            .unwrap();
        assert_eq!(
            quote.find("Harbour master checks"),
            continued.find("Deputy signs"),
            "{screen}"
        );
        for hidden in [
            "event-from-daemon",
            "private-session",
            "2026-12-17T00:00:00Z",
        ] {
            assert!(!screen.contains(hidden), "{screen}");
        }
    }
    press(&mut app, KeyCode::Char('i'));
    let (screen, _) = render(&mut app, 80, 24);
    assert!(
        screen.contains("Event event-from-daemon · r—") && screen.contains("2026-12-17T00:00:00Z"),
        "{screen}"
    );
    assert!(footer_row(&screen).contains("i details") && footer_row(&screen).contains("esc close"));
    press(&mut app, KeyCode::Esc);
    assert!(app.inspector.is_some());
    assert!(!render(&mut app, 80, 24).0.contains("event-from-daemon"));
    press(&mut app, KeyCode::Char(']'));
    assert!(matches!(
        app.requests.last(),
        Some((_, Query::TaskPage { list: service::TaskList::Timeline, cursor, .. }))
            if cursor == "timeline-older"
    ));
}

#[test]
fn task_flow_reads_budget_wait_handoff_outcome_and_opens_the_root() {
    let mut app = ready();
    app.open().unwrap();
    let root = json!({"id":"T1","title":"Inspect source","project":PROJECT,"branch_counts":{"decisions":0,"open_decisions":0,"artifacts":2},"counts":{"decisions":9,"artifacts":2,"logs":1}});
    let budget = json!({"used":4,"open":1,"cap":8,"deadline":"2026-12-20T18:23:00Z"});
    let flow = json!({"state":"running","budget":budget,"open_passes":[],"checkpoint":"Checkpoint from agent."});
    respond(
        &mut app,
        json!({"record":root,"flow":flow,"page":{"items":[]}}),
    );
    let (screen, _) = render(&mut app, 80, 24);
    assert!(
        screen.lines().any(
            |line| ["Work", "Decisions 0  Files 2", "Log 1", "Flow", "Timeline"]
                .iter()
                .all(|label| line.contains(label))
        ),
        "{screen}"
    );
    app.inspector_action(app::InspectorAction::Tab(app::TaskTab::Flow))
        .unwrap();
    let events = json!({"items":[{"type":"flow_pass_finish","key":"round-3","assignment":"Verify optics","outcome":"Optics verified."}]});
    respond(&mut app, json!({"record":root,"flow":flow,"page":events}));
    let (screen, _) = render(&mut app, 120, 40);
    let lines = screen.lines().collect::<Vec<_>>();
    let state = lines
        .iter()
        .position(|line| line.contains("STATE:"))
        .unwrap();
    assert!(
        lines[state - 1].contains('┌') && lines[state].contains('│'),
        "{screen}"
    );
    let checkpoint = lines
        .iter()
        .position(|line| line.contains("CHECKPOINT:"))
        .unwrap();
    assert!(
        lines[checkpoint].contains('│')
            && lines[checkpoint + 1..]
                .iter()
                .any(|line| line.contains('└')),
        "{screen}"
    );
    assert!(
        screen.contains("3 of 8 rounds used, 1 in progress"),
        "{screen}"
    );
    assert!(
        screen.contains("1 pass below this") && screen.contains("Verify optics"),
        "{screen}"
    );
    assert!(
        screen.contains("i details")
            && screen.contains("tab next tab")
            && screen.contains("Checkpoint from agent."),
        "{screen}"
    );
    for (state, expected) in [
        ("waiting", "harbour-master-reply"),
        ("paused", "Checkpoint from agent."),
        ("closed", "Fog signal tested and accepted."),
    ] {
        let task = app.inspector.as_mut().unwrap();
        task.flow["state"] = state.into();
        task.flow["wait"] = json!({"key":"harbour-master-reply","reason":"Harbour master confirms the characteristic."});
        task.flow["outcome"] = "Fog signal tested and accepted.".into();
        let (screen, _) = render(&mut app, 120, 40);
        assert!(screen.contains(expected), "{screen}");
    }
    let task = app.inspector.as_mut().unwrap();
    task.record = json!({"id":"S1","title":"Calibrate the lens","parent":"M1","root":{"id":"T1"}});
    task.flow = json!({"state":"running","budget":budget,"open_passes":[{"key":"lens-check","assignment":"Check the lens focus."}]});
    let (screen, _) = render(&mut app, 80, 24);
    assert!(
        screen.contains("Budget shared with T1") && screen.contains("lens-check"),
        "{screen}"
    );
    press(&mut app, KeyCode::Char('o'));
    assert!(
        matches!(app.requests.last(), Some((_, Query::Task { id, tab: app::TaskTab::Flow, .. })) if id == "T1")
    );
}

#[test]
fn log_append_keeps_the_task_scope_and_pins_the_named_file() {
    let mut app = ready();
    app.open().unwrap();
    let task = json!({"id":"T1","title":"Inspect source","project":PROJECT});
    respond(&mut app, json!({"record":task,"page":{"items":[]}}));
    app.inspector_action(app::InspectorAction::Tab(app::TaskTab::Log))
        .unwrap();
    respond(
        &mut app,
        json!({"record":task,"page":{"items":[{"event_id":"E1","type":"log","text":"Earlier log entry"}]}}),
    );
    let (screen, _) = render(&mut app, 120, 24);
    assert!(
        screen.contains("Earlier log entry") && screen.contains("L append log"),
        "{screen}"
    );
    press(&mut app, KeyCode::Char('L'));
    paste(&mut app, "Review complete");
    press(&mut app, KeyCode::Tab);
    paste(&mut app, "report.txt");
    app.submit().unwrap();
    let (request, args) = take_tool(&mut app, "task_log");
    assert_eq!(args["project"], PROJECT);
    assert_eq!(args["task"], "T1");
    assert_eq!(args["text"], "Review complete");
    assert_eq!(args["artifact"], "report.txt");
    operations::lookup("task_log")
        .unwrap()
        .validate(args.as_object().unwrap())
        .unwrap();
    app.accept(request, Ok(Reply::Data(json!({"event_id":"new log"}))));
    assert_eq!(app.inspector.as_ref().unwrap().tab, app::TaskTab::Log);
    assert_eq!(app.toast.as_ref().unwrap().text, "Log entry appended.");
}

#[test]
fn task_files_save_the_opened_revision_and_gate_the_digest() {
    let mut app = ready();
    let task = json!({"id":"T1","title":"Inspect source","project":PROJECT});
    files_tab(&mut app, json!({"record":task,"page":{"items":[]}}));
    let row = json!({"name":"report.txt","task_id":"T1","source":"stored","revision":5,"size":25,"version_count":2});
    respond(&mut app, json!({"record":task,"page":{"items":[row]}}));
    for (width, height) in [(80, 24), (120, 40), (160, 40)] {
        let (buffer, hits) = render_buffer(&mut app, width, height, jiff::Timestamp::UNIX_EPOCH);
        let bars = buffer
            .content()
            .iter()
            .filter(|cell| cell.symbol() == theme::SELECTION_BAR)
            .count();
        assert_eq!(bars, 1, "{width}x{height}");
        for (rect, hit) in hits {
            if matches!(hit, Hit::Inspector(_) | Hit::InspectorIndex(_)) {
                assert!(
                    rect.y > 0 && rect.bottom() < height && rect.right() <= width,
                    "{rect:?} at {width}x{height}"
                );
            }
        }
    }
    press(&mut app, KeyCode::Enter);
    let (id, query) = app.requests.pop().unwrap();
    let Query::FileDetails(args) = query else {
        panic!("expected file details")
    };
    assert_eq!(args["revision"], 5);
    assert_eq!(args["task"], "T1");
    assert_eq!(args["versions"], true);
    let digest = "0123456789abcdef".repeat(4);
    app.accept(
        id,
        Ok(Reply::Data(
            json!({"versions":[{"revision":5,"sha256":digest},{"revision":3,"sha256":digest}]}),
        )),
    );
    let (screen, _) = render(&mut app, 80, 24);
    assert!(screen.contains("Revisions   2"), "{screen}");
    press(&mut app, KeyCode::Char('i'));
    let (screen, _) = render(&mut app, 80, 24);
    assert!(
        screen.contains(&format!("sha256:{}", &digest[..8]))
            && screen.contains(&format!("SHA-256     {digest}")),
        "{screen}"
    );
    let (screen, _) = render(&mut app, 120, 40);
    assert!(
        screen.contains(&format!("sha256:{}", &digest[..8]))
            && screen.contains(&format!("SHA-256     {digest}")),
        "{screen}"
    );
    assert!(
        screen.contains("r5 ·") && screen.contains("r3 ·"),
        "{screen}"
    );
    press(&mut app, KeyCode::Char('s'));
    paste(&mut app, "/tmp/ori-copy.txt");
    app.submit().unwrap();
    let (_, Query::SaveCopy(args)) = app.requests.pop().unwrap() else {
        panic!("expected file transfer")
    };
    assert_eq!(args["task"], "T1");
    assert_eq!(args["name"], "report.txt");
    assert_eq!(args["revision"], 5);
}

#[test]
fn task_file_details_name_the_file_owner_with_a_descendant_file_selected() {
    let mut app = ready();
    let task = json!({"id":"T1","title":"Inspect source","project":PROJECT});
    files_tab(&mut app, json!({"record":task,"page":{"items":[]}}));
    respond(
        &mut app,
        json!({"record":task,"page":{"items":[
            {"name":"drawings.pdf","task_id":"S1","source":"linked","revision":7}
        ]}}),
    );
    assert!(render(&mut app, 80, 24).0.contains("S1  linked"));
    press(&mut app, KeyCode::Enter);
    respond(
        &mut app,
        json!({"task_title":"Review drawings","path":"/work/Alpha/drawings.pdf","versions":[]}),
    );
    let (screen, _) = render(&mut app, 120, 40);
    assert!(
        screen.contains("Owner       S1 Review drawings"),
        "{screen}"
    );
    assert!(screen.contains("/work/Alpha/drawings.pdf"), "{screen}");
}

#[test]
fn task_history_technical_details_require_i() {
    let mut app = ready();
    app.open().unwrap();
    respond(
        &mut app,
        json!({
            "record":{"id":"T1","title":"Inspect source","project":PROJECT},
            "page":{"items":[]},
            "work":{"history":{"events":[{"id":1,"type":"created","revision":42}]}}
        }),
    );
    press(&mut app, KeyCode::Home);
    press(&mut app, KeyCode::Enter);
    assert!(app.requests.is_empty(), "Enter requested technical history");
    let (screen, _) = render(&mut app, 80, 24);
    assert!(
        !screen.contains("Revision") && !screen.contains("r42"),
        "{screen}"
    );
    press(&mut app, KeyCode::Char('i'));
    assert!(matches!(
        app.requests.last(),
        Some((_, Query::History { .. }))
    ));
}

#[test]
fn changing_task_tabs_discards_an_inflight_file_page() {
    let mut app = ready();
    let task = json!({"id":"T1","title":"Inspect source","project":PROJECT});
    files_tab(&mut app, json!({"record":task,"page":{"items":[]}}));
    respond(
        &mut app,
        json!({"record":task,"page":{"items":[],"next_cursor":"file-page"}}),
    );
    press(&mut app, KeyCode::Enter);
    let (old, query) = app.requests.pop().unwrap();
    assert!(matches!(
        query,
        Query::TaskPage {
            list: service::TaskList::Files,
            ..
        }
    ));
    press(&mut app, KeyCode::Tab);
    app.accept(
        old,
        Ok(Reply::Data(json!({"items":[{"name":"obsolete file"}]}))),
    );
    app.refresh_if_changed();
    assert!(matches!(
        app.requests.last(),
        Some((
            _,
            Query::Task {
                tab: app::TaskTab::Log,
                ..
            }
        ))
    ));
    let current = app.inspector.as_ref().unwrap();
    assert_eq!(current.tab, app::TaskTab::Log);
    assert!(current.questions.is_empty());
}

#[test]
fn task_flow_and_file_mutations_have_no_tui_entry_point() {
    let mut app = ready();
    press(&mut app, KeyCode::Enter);
    let record = json!({"id":"T1","project":PROJECT,"title":"Inspect source"});
    let flow = json!({"state":"running"});
    respond(
        &mut app,
        json!({"record":record,"flow":flow,"page":{"items":[]}}),
    );
    for tab in [app::TaskTab::Files, app::TaskTab::Flow] {
        app.inspector_action(app::InspectorAction::Tab(tab))
            .unwrap();
        respond(
            &mut app,
            json!({"record":record,"flow":flow,"page":{"items":[]}}),
        );
        for key in ['P', 'S', 'U', 'D'] {
            press(&mut app, KeyCode::Char(key));
            assert!(matches!(app.mode, Mode::Browse) && app.requests.is_empty());
        }
        let footer = render(&mut app, 160, 40).0;
        for action in [
            "Start flow",
            "Pause",
            "Store file",
            "Replace",
            "Remove file",
        ] {
            assert!(!footer_row(&footer).contains(action));
        }
    }
}

#[test]
fn the_file_detail_header_states_no_row_count() {
    let mut app = ready();
    press(&mut app, KeyCode::Char('3'));
    let opened = json!({"event_id":"E","type":"artifact_add","project":PROJECT,"revision":7,
        "artifact_change":{"name":"log.txt"}});
    respond(&mut app, json!({"items":[opened]}));
    press(&mut app, KeyCode::Enter);
    respond(
        &mut app,
        json!({"name":"log.txt","revision":7,"project":PROJECT,"source":"stored"}),
    );
    assert!(app.loc.view == View::File);
    let screen = render(&mut app, 120, 36).0;
    let header = screen.lines().take(3).collect::<Vec<_>>().join("\n");
    assert!(
        !header.contains(" rows") && !header.contains(" row "),
        "{header}"
    );
    assert!(
        screen
            .lines()
            .any(|line| line.contains("updated by") && line.contains("UTC")),
        "{screen}"
    );
}

#[test]
fn selected_link_keeps_task_write_shortcuts_and_footer_hints() {
    use bindings::Action;
    let mut app = ready();
    app.open().unwrap();
    respond(
        &mut app,
        json!({
            "record":{"project":PROJECT,"id":"T1","parent":null,"title":"Inspect source"},
            "page":{"items":[]},
            "work":{"links":{"items":[{"source":"T1","target":"T2","relation":"block"}]}}
        }),
    );
    press(&mut app, KeyCode::Home);
    assert!(matches!(
        app.inspector.as_ref().unwrap().selected_action(),
        Some(app::InspectorAction::Link(_))
    ));
    let hints: Vec<_> = bindings::hints(&app)
        .iter()
        .map(|hint| hint.chord)
        .collect();
    assert_eq!(
        hints,
        ["u", "→/enter", "tab", "s", "a", "c", "e", "←/esc", "i", "?"]
    );
    let shortcuts = [
        (KeyCode::Tab, Action::Tab(1)),
        (KeyCode::Char('s'), Action::Run(Command::Status)),
        (KeyCode::Char('a'), Action::Actions),
        (KeyCode::Char('c'), Action::Run(Command::Note)),
        (
            KeyCode::Char('e'),
            Action::Menu(crate::tui::bindings::TaskAction::Edit),
        ),
        (
            KeyCode::Char('n'),
            Action::Menu(crate::tui::bindings::TaskAction::Add),
        ),
        (KeyCode::Char('k'), Action::Move(-1)),
        (
            KeyCode::Char('m'),
            Action::Menu(crate::tui::bindings::TaskAction::Move),
        ),
        (KeyCode::Char('i'), Action::Details),
        (KeyCode::Enter, Action::Open),
        (KeyCode::Char('u'), Action::RemoveLink),
        (
            KeyCode::Char('x'),
            Action::Menu(bindings::TaskAction::Archive),
        ),
    ];
    let actual =
        shortcuts.map(|(code, _)| bindings::resolve(&app, KeyEvent::new(code, KeyModifiers::NONE)));
    assert_eq!(actual, shortcuts.map(|(_, action)| Some(action)));
    let append = KeyEvent::new(KeyCode::Char('L'), KeyModifiers::NONE);
    assert_eq!(
        bindings::resolve(&app, append),
        Some(Action::Run(Command::AppendLog))
    );
    app.inspector.as_mut().unwrap().tab = app::TaskTab::Log;
    assert_eq!(
        bindings::resolve(&app, append),
        Some(Action::Run(Command::AppendLog))
    );
    press(&mut app, KeyCode::Char('L'));
    assert!(matches!(&app.mode, Mode::Form(form) if form.kind == FormKind::AppendLog));
}

#[test]
fn task_keys_act_on_the_selected_list_row_like_in_the_inspector() {
    use form::TaskWrite;
    for (key, write) in [
        ('s', TaskWrite::Status),
        ('c', TaskWrite::Note),
        ('e', TaskWrite::Edit),
        ('l', TaskWrite::Link),
        ('m', TaskWrite::Move),
        ('x', TaskWrite::Archive),
        ('R', TaskWrite::Restore),
    ] {
        let mut app = ready();
        press(&mut app, KeyCode::Char('t'));
        let record = json!({"project":PROJECT,"id":"T1","title":"Inspect source","parent":null,
            "type":"task","status":"planned","revision":4,"archived":write == TaskWrite::Restore});
        respond(&mut app, json!({"items":[record],"next_cursor":null}));
        app.requests.clear();
        press(&mut app, KeyCode::Char(key));
        let (id, scope) = take_task_write(&mut app, write);
        assert_eq!(scope, json!({"project":PROJECT,"task":"T1"}), "{key}");
        app.accept(
            id,
            Ok(Reply::TaskWriteDetails(TaskWriteDetails {
                record,
                ..TaskWriteDetails::default()
            })),
        );
        assert!(
            matches!(&app.mode, Mode::Form(form) if form.is_write(write)),
            "{key}"
        );
        assert!(app.inspector.is_none());
    }
}

#[test]
fn the_unlink_key_acts_on_the_selected_list_row_that_has_links() {
    let mut app = ready();
    press(&mut app, KeyCode::Char('t'));
    respond(
        &mut app,
        json!({"items":[{"project":PROJECT,"id":"T1","title":"Inspect source","parent":null,"status":"planned","revision":4,"counts":{"links":1}}],"next_cursor":null}),
    );
    app.requests.clear();
    press(&mut app, KeyCode::Char('u'));
    respond_to_link_choices(
        &mut app,
        json!({"id":"T1","revision":5}),
        vec![json!({"source":"T1","target":"T2","relation":"relate"})],
    );
    press(&mut app, KeyCode::Enter);
    assert_eq!(app.top_layer(), Layer::RemoveLink);
    assert!(app.requests.is_empty());
    assert!(render(&mut app, 120, 36).0.contains("Remove this link?"));
    press(&mut app, KeyCode::Enter);
    let (id, args) = take_tool(&mut app, "task_unlink");
    assert_eq!(args["project"], PROJECT);
    assert_eq!(args["task"], "T1");
    assert_eq!(args["targets"], json!(["T2"]));
    assert_eq!(args["if_revision"], 5);
    app.accept(id, Ok(Reply::Data(json!({}))));
    assert_eq!(app.top_layer(), Layer::Browse);
    assert!(app.inspector.is_none());
}

#[test]
fn link_rows_and_choices_share_the_relation_fallback() {
    let mut app = ready();
    let owner = app.selected();
    let edge = json!({"source":"T2","target":"T1","relation":"future-relation"});
    app.open().unwrap();
    respond(
        &mut app,
        json!({"record":owner,"page":{"items":[]},"work":{"links":{"items":[edge]}}}),
    );
    assert!(render(&mut app, 120, 40).0.contains("future-relation T2"));
    app.open_link_choices().unwrap();
    respond_to_link_choices(&mut app, owner, vec![edge]);
    assert!(render(&mut app, 120, 40).0.contains("future-relation T2"));
}

#[test]
fn task_actions_show_a_disabled_archive_reason_for_a_child() {
    let mut app = ready();
    app.open().unwrap();
    respond(
        &mut app,
        json!({"record":{"id":"T1","parent":"T0","title":"Child task"},"page":{"items":[]}}),
    );
    press(&mut app, KeyCode::Char('a'));
    press(&mut app, KeyCode::Char('x'));
    assert_eq!(app.action_selection(), 0);
    press(&mut app, KeyCode::End);
    assert!(!render(&mut app, 80, 24).0.contains("enter choose"));
    assert!(app.requests.is_empty());
    assert!(
        render(&mut app, 80, 24)
            .0
            .contains("Only top-level tasks can be archived")
    );
    press(&mut app, KeyCode::Esc);
    let (screen, _) = render(&mut app, 80, 24);
    assert!(!screen.contains("Only top-level tasks can be archived"));
    assert!(!screen.contains("Reload inspector"));
}

#[test]
fn live_inspector_error_keeps_the_record_and_displays_the_daemon_fix() {
    let mut app = ready();
    app.open().unwrap();
    let record =
        json!({"id":"T1","project":PROJECT,"title":"Inspect source","status":"in-progress"});
    respond(&mut app, json!({"record":record,"page":{"items":[]}}));
    app.activate(Command::Refresh).unwrap();
    app.refresh_if_changed();
    overview_reply(
        &mut app,
        json!({"projects": [{"project": PROJECT,"attention":0}], "counts": {"attention":0,"open_decisions": 0, "blocked": 0}}),
        vec![],
    );
    respond(&mut app, json!({"items":[record]}));
    let (id, query) = app.requests.pop().unwrap();
    assert!(matches!(query, Query::Task { .. }));
    app.accept(
        id,
        Err(service_failure("project_unavailable", "Cannot read Alpha.")),
    );
    let (screen, _) = render(&mut app, 120, 24);
    assert!(screen.contains("Inspect source"), "{screen}");
    assert!(screen.contains("Cannot read Alpha."), "{screen}");
    assert!(screen.contains("Check the request."), "{screen}");
}

#[test]
fn changing_the_live_inspectors_tab_queues_a_refresh_for_the_new_tab() {
    let mut app = ready();
    app.open().unwrap();
    let task = json!({"id":"T1","project":PROJECT,"title":"Before","status":"in-progress"});
    let payload = |record: &Value| json!({"record":record,"page":{"items":[]}});
    respond(&mut app, payload(&task));
    app.retry();
    app.refresh_if_changed();
    overview_reply(
        &mut app,
        json!({"projects":[{"project":PROJECT,"attention":0}],"counts":{"attention":0,"open_decisions":0,"blocked":0}}),
        vec![],
    );
    respond(&mut app, json!({"items":[task]}));
    let (outdated, _) = app.requests.pop().unwrap();
    press(&mut app, KeyCode::Tab);
    app.accept(outdated, Ok(Reply::Data(payload(&task))));
    app.refresh_if_changed();
    let (id, query) = app.requests.pop().unwrap();
    assert!(matches!(
        query,
        Query::Task {
            tab: app::TaskTab::Decisions,
            ..
        }
    ));
    let mut newer = task;
    newer["title"] = "After".into();
    app.accept(id, Ok(Reply::Data(payload(&newer))));
    assert_eq!(app.inspector.as_ref().unwrap().record["title"], "After");
}

#[tokio::test]
async fn archive_reports_unlisted_passes() {
    let mut app = ready();
    let write = form::TaskWrite::Archive;
    let details = service::task_write_details(
        &ReviewClient,
        TaskWriteRequest::Form(write),
        operations::into_arguments(json!({"project":PROJECT,"task":"T1"})),
        vec![],
    )
    .await
    .unwrap();
    app.open().unwrap();
    respond(
        &mut app,
        json!({"record":details.record,"page":{"items":[]}}),
    );
    app.write_on_task(write).unwrap();
    respond_to_task_write(&mut app, write, details);
    let screen = render(&mut app, 120, 40).0;
    assert!(screen.contains("and 3 more"), "{screen}");
}
#[test]
fn review_actions_keep_head() {
    let mut app = ready();
    let row = app.selected();
    app.open().unwrap();
    respond(&mut app, json!({"record":row}));
    app.inspector.as_mut().unwrap().error = "Read failed".into();
    press(&mut app, KeyCode::Char('a'));
    let screen = render(&mut app, 80, 24).0;
    assert!(
        screen
            .lines()
            .position(|l| l.contains("Edit fields"))
            .unwrap()
            >= 5,
        "{screen}"
    );
    assert!(screen.lines().nth(2).unwrap().contains("Work"));
}
#[test]
fn work_opens_with_row_zero_selected_without_scrolling() {
    let mut app = ready();
    let row = app.selected();
    app.open().unwrap();
    respond(
        &mut app,
        json!({"record":row,"work":{"children":{"items":[{"id":"T2","title":"Child","status":"planned"}]}}}),
    );
    let text = render(&mut app, 120, 40).0;
    assert!(
        text.contains("Inspect source") && text.contains("▌T2"),
        "{text}"
    );
    let inspector = app.inspector.as_ref().unwrap();
    assert_eq!((inspector.index, inspector.scroll), (0, 0));
}
#[test]
fn review_task_overflow_names_partial_history() {
    let mut app = ready();
    let row = app.selected();
    app.open().unwrap();
    let history = vec![json!({"type":"created","author":{"kind":"owner"}}); 50];
    respond(
        &mut app,
        json!({"record":row,"work":{"history":{"events":history}}}),
    );
    for w in [80, 120, 160] {
        let screen = render(&mut app, w, 24).0;
        assert!(screen.contains("↓ more: History"), "{screen}");
    }
}
#[test]
fn review_task_head_survives_wrapping_with_menu() {
    let mut app = ready();
    let mut row = app.selected();
    row["title"] = json!("A long title ".repeat(16));
    app.open().unwrap();
    respond(&mut app, json!({"record":row}));
    let before = render(&mut app, 80, 24).0;
    press(&mut app, KeyCode::Char('a'));
    let after = render(&mut app, 80, 24).0;
    let end = before.lines().position(|l| l.contains("T1")).unwrap();
    assert_eq!(
        before.lines().take(end + 1).collect::<Vec<_>>(),
        after.lines().take(end + 1).collect::<Vec<_>>()
    );
}

#[test]
fn recheck_history_objects() {
    let mut app = ready();
    let row = app.selected();
    app.open().unwrap();
    respond(
        &mut app,
        json!({"record":row,"work":{"history":{"events":[
        {"type":"task_link","link":{"source":"T1","target":"T2","relation":"block"}},
        {"type":"flow_budget_adopt"},{"type":"note","note":{"author":{"kind":"owner"}}}
        ]}}}),
    );
    let screen = render(&mut app, 120, 40).0;
    assert!(
        screen.contains("linked T1 blocks T2")
            && screen.contains("set a budget")
            && screen
                .lines()
                .any(|l| l.contains("You") && l.trim_end().ends_with("added a note")),
        "{screen}"
    );
}

#[test]
fn recheck_link_title() {
    let mut app = ready();
    let row = app.selected();
    app.open().unwrap();
    respond(
        &mut app,
        json!({"record":row,"work":{"links":{"items":[{"source":"T1","target":"T2","relation":"block","title":"North light"}]}}}),
    );
    let screen = render(&mut app, 120, 40).0;
    assert!(screen.contains("T2 North light"), "{screen}");
}
#[test]
fn recheck_file_columns() {
    let mut app = ready();
    let row = app.selected();
    app.open().unwrap();
    respond(&mut app, json!({"record":row}));
    let task = app.inspector.as_mut().unwrap();
    task.tab = app::TaskTab::Files;
    task.questions = vec![
        json!({"name":"one","source":"stored","size":2048}),
        json!({"name":"two","url":"https://example.org/verylongpath","author":{"agent":"harbour-reviewer"}}),
    ];
    let (screen, hits) = render(&mut app, 80, 24);
    let x = |word: &str| {
        screen
            .lines()
            .find_map(|l| l.find(word).map(|i| l[..i].chars().count()))
            .unwrap()
    };
    assert_eq!(x("1 revision"), 6, "{screen}");
    assert_eq!(x("stored"), x("linked"), "{screen}");
    assert!(
        screen.contains("2 KB")
            && hits
                .iter()
                .any(|(r, h)| matches!(h, Hit::InspectorIndex(0)) && r.height == 3),
        "{screen}"
    );
}
#[test]
fn recheck_long_quote() {
    let mut app = ready();
    let task = app.selected();
    app.open().unwrap();
    respond(&mut app, json!({"record":task,"page":{"items":[]}}));
    press(&mut app, KeyCode::BackTab);
    respond(
        &mut app,
        json!({"record":task,"page":{"items":[{"event_id":"E","type":"created","task_id":"Q1","description":"The berth lights must stay visible in fog. ".repeat(20)}]}}),
    );
    let screen = render(&mut app, 80, 24).0;
    assert!(
        screen
            .lines()
            .any(|line| line.contains("berth") && line.trim_end().ends_with('…')),
        "{screen}"
    );
}

#[test]
fn recheck_flow_columns() {
    let mut app = ready();
    app.loc.project = None;
    app.set_view(View::AllFlows(app::FlowSegment::Active));
    app.project_keys.insert(PROJECT.into(), "BCN".into());
    app.rows=["running","waiting","paused"].into_iter().map(|state|json!({"project":PROJECT,"task_id":"T1","title":"Beacon","state":state,"since":"1970-01-01T00:00:00Z"})).collect();
    for width in [109, 160] {
        let (screen, hits) = render(&mut app, width, 40);
        let columns = hits
            .iter()
            .filter_map(|(cell, hit)| matches!(hit, Hit::Open(_)).then_some(cell.y))
            .map(|y| {
                let line = screen.lines().nth(y as usize).unwrap();
                let x = line.rfind("Alpha").unwrap();
                line[..x].chars().count()
            })
            .collect::<Vec<_>>();
        assert_eq!(columns.len(), 3);
        assert!(
            columns.windows(2).all(|pair| pair[0] == pair[1]),
            "{screen}"
        );
    }
}
#[test]
fn task_history_displays_status_and_pass_keys() {
    let mut app = ready();
    let row = app.selected();
    app.open().unwrap();
    respond(
        &mut app,
        json!({"record":row,"work":{"history":{"events":[
        {"type":"updated","previous_status":"planned","new_status":"blocked","author":{"kind":"owner"}},
        {"type":"updated","author":{"kind":"owner"}},
        {"type":"flow_pass_reserve","key":"lantern-pass","author":{"agent":"harbour-reviewer"},"recorded_at":"1970-01-01T00:00:00Z"},
        {"type":"flow_pass_finish","key":"lantern-pass","author":{"agent":"harbour-reviewer"},"recorded_at":"1970-01-01T00:00:00Z"}
        ]}}}),
    );
    let frame = render(&mut app, 160, 40).0;
    assert!(
        frame.contains("○ Planned → ■ Blocked")
            && frame.contains("edited")
            && frame.contains("started pass lantern-pass")
            && frame
                .lines()
                .any(|line| line.contains("harbour-reviewer just now  finished pass lantern-pass")),
        "{frame}"
    );
}

#[test]
fn actions_preserve_files_count() {
    let mut app = ready();
    let mut row = app.selected();
    row["branch_counts"] = json!({"artifacts":3,"decisions":0,"open_decisions":0});
    row["counts"] = json!({"children":0,"decisions":0,"artifacts":3,"logs":1});
    app.open().unwrap();
    respond(&mut app, json!({"record":row}));
    assert!(render(&mut app, 80, 24).0.contains("Files 3"));
    press(&mut app, KeyCode::Char('a'));
    let screen = render(&mut app, 80, 24).0;
    assert!(screen.contains("Files 3"), "{screen}");
}

#[test]
fn history_keeps_long_pass_keys_and_transitions() {
    let mut app = ready();
    let row = app.selected();
    app.open().unwrap();
    let key = "verify-the-last-lantern-before-sunset";
    respond(
        &mut app,
        json!({"record":row,"work":{"history":{"events":[
        {"type":"updated","previous_status":"planned","new_status":"blocked","author":{"agent":"harbour-reviewer"},"recorded_at":"1970-01-01T00:00:00Z"},
        {"type":"flow_pass_finish","key":key,"author":{"agent":"harbour-reviewer"},"recorded_at":"1970-01-01T00:00:00Z"}
        ]}}}),
    );
    let frame = render(&mut app, 160, 40).0;
    assert!(
        frame.contains("○ Planned → ■ Blocked")
            && frame
                .lines()
                .any(|line| line
                    .contains(&format!("harbour-reviewer just now  finished pass {key}"))),
        "{frame}"
    );
}
#[test]
fn task_timeline_missing_type_shows_error() {
    let mut app = ready();
    let row = app.selected();
    app.open().unwrap();
    respond(&mut app, json!({"record":row,"page":{"items":[]}}));
    press(&mut app, KeyCode::BackTab);
    respond(
        &mut app,
        json!({"record":row,"page":{"items":[{"event_id":"E"}]}}),
    );
    let frame = render(&mut app, 120, 40).0;
    assert!(frame.contains("Missing timeline event type"), "{frame}");
}

#[test]
fn history_truncates_only_the_tail_of_a_pass() {
    let mut app = ready();
    let row = app.selected();
    app.open().unwrap();
    respond(
        &mut app,
        json!({"record":row,"work":{"history":{"events":[
        {"type":"flow_pass_reserve","key":"lens-check","text":"detail ".repeat(24),"author":{"agent":"harbour-reviewer"},"recorded_at":"1970-01-01T00:00:00Z"}
        ]}}}),
    );
    let frame = render(&mut app, 160, 40).0;
    assert!(
        frame
            .lines()
            .any(|l| l.contains("started pass lens-check") && l.trim_end().ends_with('…')),
        "{frame}"
    );
}

#[test]
fn history_actor_width_is_shared_and_preserves_pass_keys() {
    let mut app = ready();
    let row = app.selected();
    app.open().unwrap();
    let mut events = json!([
        {"type":"flow_pass_finish","key":"lantern-pass"},
        {"type":"flow_pass_reserve","key":"lantern-pass"},
        {"type":"artifact_link","artifact_change":{"name":"Light characteristic reference manual"}},
    ]);
    for event in events.as_array_mut().unwrap() {
        event["author"] = json!({"agent":"harbour-reviewer"});
        event["recorded_at"] = json!("1970-01-01T00:00:00Z");
    }
    respond(
        &mut app,
        json!({"record":row,"work":{"history":{"events":events}}}),
    );
    let frame = render(&mut app, 160, 40).0;
    for phrase in [
        "finished pass lantern-pass",
        "started pass lantern-pass",
        "linked Light",
    ] {
        let line = frame.lines().find(|l| l.contains(phrase)).unwrap();
        assert!(line.contains("harbour-reviewer just now"), "{line}");
    }
}

#[test]
fn history_task_roles() {
    use theme::Role::*;
    let mut app = ready();
    let row = app.selected();
    app.open().unwrap();
    respond(
        &mut app,
        json!({"record":row,"work":{"history":{"events":[
            {"type":"created"},
            {"type":"updated","previous_status":"planned","new_status":"in-progress","author":{"agent":"reviewer"},"recorded_at":"1970-01-01T00:00:00Z"},
            {"type":"status","previous_status":"blocked","new_status":"closed"},
            {"type":"updated","author":{"agent":"reviewer"}}
        ]}}}),
    );
    assert_history_roles(
        &mut app,
        &[
            ("reviewer", Accent, true),
            ("just now", Muted, false),
            ("edited", Muted, false),
            ("Planned", Muted, false),
            ("In progress", Progress, false),
            ("Blocked", Failure, false),
            ("Closed", Success, false),
        ],
    );
}

#[test]
fn history_wait_agrees_with_actor() {
    let mut app = ready();
    app.overview.as_mut().unwrap().status["recent"] = json!([
        {"type":"flow_await","author":{"kind":"owner"},"task_id":"T1","title":"Inspect lamp"}
    ]);
    press(&mut app, KeyCode::Char('p'));
    press(&mut app, KeyCode::Char('1'));
    let frame = render(&mut app, 160, 40).0;
    assert!(
        frame
            .lines()
            .any(|line| line.trim_end().ends_with("You are waiting for a reply")),
        "{frame}"
    );

    for (author, verb) in [
        (json!({"kind":"owner"}), "are"),
        (json!({"agent":"pilot"}), "is"),
    ] {
        let event = json!({"type":"flow_await","author":author});
        assert_eq!(
            app::history_row(&event, &Value::Null, jiff::Timestamp::UNIX_EPOCH).action,
            format!("{verb} waiting for a reply")
        );
        assert_eq!(
            app::timeline_action(&event),
            format!("{verb} waiting for a reply on")
        );
    }
}
#[test]
fn task_technical_details_read_the_revision_as_r_number() {
    let mut app = ready();
    press(&mut app, KeyCode::Enter);
    let record = json!({"project":PROJECT,"id":"T1","title":"Inspect source","revision":4,"status":"planned","parent":null,"created_at":"2026-12-17T00:00:00Z","updated_at":"2026-12-17T00:00:00Z"});
    respond(
        &mut app,
        json!({"record":record,"work":{"children":{"items":[]}}}),
    );
    press(&mut app, KeyCode::Char('i'));
    let frame = render(&mut app, 120, 40).0;
    assert!(frame.contains("Revision: r4"), "{frame}");
}
#[test]
fn regression_reopen_reason() {
    let mut app = ready();
    app.set_view(View::History);
    app.loc.owner = json!({"type":"decision","id":"Q1"});
    app.rows = vec![json!({"type":"task_reopen","reason":"New evidence"})];
    let frame = render(&mut app, 120, 40).0;
    assert!(
        frame
            .lines()
            .any(|l| l.contains("New evidence") && !l.contains("reopened")),
        "{frame}"
    );
}
#[test]
fn regression_budget() {
    for (cap, deadline, body) in [
        (
            Some(8),
            Some("2026-12-20T00:00:00Z"),
            "8 rounds, due 20 Dec 2026",
        ),
        (None, Some("2026-12-20T00:00:00Z"), "Due 20 Dec 2026"),
        (Some(8), None, "8 rounds"),
    ] {
        let mut app = timeline_reply(
            json!({"type":"flow_budget_adopt","event_id":"E","cap":cap,"deadline":deadline}),
        );
        for _ in 0..2 {
            let frame = render(&mut app, 80, 24).0;
            assert!(frame.contains(body), "{frame}");
            press(&mut app, KeyCode::Char('i'));
        }
    }
}
#[test]
fn regression_invalid_history_link() {
    let mut app = ready();
    app.set_view(View::History);
    app.loc.owner = json!({"type":"decision","id":"Q1"});
    app.rows = vec![json!({"type":"task_link","link":{"source":"Q1"}})];
    assert!(render(&mut app, 120, 40).0.contains("Invalid task link"));
}
#[test]
fn regression_budget_detail() {
    let mut app = ready();
    app.set_view(View::History);
    app.rows = vec![json!({"type":"flow_budget_adopt","cap":8,"deadline":"2026-12-20T00:00:00Z"})];
    press(&mut app, KeyCode::Enter);
    let frame = render(&mut app, 120, 40).0;
    assert!(frame.contains("8 rounds, due 20 Dec 2026"), "{frame}");
}

#[test]
fn work_keeps_styled_details_hint_above_history_overflow() {
    for count in [1, 50] {
        let mut app = ready();
        let row = app.selected();
        app.open().unwrap();
        let history = vec![json!({"type":"created","author":{"kind":"owner"}}); count];
        respond(
            &mut app,
            json!({"record":row,"work":{"history":{"events":history}}}),
        );
        let screen = render(&mut app, 160, 40).0;
        let hint = screen.find("i details").expect("missing i details");
        if count == 50 {
            assert!(hint < screen.find("↓ more: History").unwrap());
        }
        assert_history_roles(
            &mut app,
            &[
                ("i details", theme::Role::Text, true),
                ("details", theme::Role::Muted, false),
            ],
        );
    }
}

#[test]
fn work_right_last_row() {
    let mut app = ready();
    app.open().unwrap();
    let mut events = vec![json!({"type":"note"}); 40];
    events.push(json!({"type":"import","desc":"Oldest entry"}));
    respond(
        &mut app,
        json!({"record":{"id":"T1","title":"Inspect source"},"work":{"history":{"events":events}}}),
    );
    let screen = render(&mut app, 160, 40).0;
    assert!(screen.contains("↓ more: History"), "{screen}");
    press(&mut app, KeyCode::End);
    let screen = render(&mut app, 160, 40).0;
    assert!(screen.contains("Oldest entry"), "{screen}");
    assert!(screen.contains("i details"));
    assert!(!screen.contains("↓ more"));
}

#[test]
fn work_left_last_row() {
    let mut app = ready();
    let mut row = app.selected();
    row["desc"] = json!("Lamp\n".repeat(40));
    app.open().unwrap();
    let history = vec![json!({"type":"created","author":{"kind":"owner"}}); 50];
    respond(
        &mut app,
        json!({"record":row,"work":{"history":{"events":history}}}),
    );
    let screen = render(&mut app, 160, 40).0;
    let hint = screen.lines().find(|l| l.contains("i details")).unwrap();
    assert!(hint.contains("History"), "{hint}");
}

#[test]
fn history_link_peer() {
    let mut app = ready();
    let row = app.selected();
    app.open().unwrap();
    respond(
        &mut app,
        json!({"record":row,"work":{"history":{"events":[duplicate_link()]}}}),
    );
    let screen = render_at(&mut app, 160, 40, "2026-12-17T12:01:00Z".parse().unwrap()).0;
    let row = screen.lines().find(|l| l.contains("BCN-T-33")).unwrap();
    assert!(row.contains("BCN-T-33 duplicated by BCN-T-8"), "{row}");
}

#[test]
fn regression_shorter_work_column() {
    let mut app = ready();
    let mut row = app.selected();
    row["desc"] = json!("Lamp\n".repeat(70));
    app.open().unwrap();
    let mut events = vec![json!({"type":"import","desc":"Earlier"}); 40];
    events.push(json!({"type":"import","desc":"Oldest entry"}));
    respond(
        &mut app,
        json!({"record":row,"work":{"history":{"events":events}}}),
    );
    render(&mut app, 160, 40);
    for _ in 0..41 {
        press(&mut app, KeyCode::Down);
        render(&mut app, 160, 40);
    }
    let screen = render(&mut app, 160, 40).0;
    assert!(screen.contains("Oldest entry"));
    assert!(
        screen
            .lines()
            .any(|l| l.contains("History") && l.contains("i details")),
        "{screen}"
    );
}

#[test]
fn regression_history_ages() {
    let screen = history_screen(
        json!([{"type":"flow_pass_finish","key":"one","recorded_at":"1970-01-01T00:00:00Z"},{"type":"flow_pass_finish","key":"two","recorded_at":"1969-12-31T22:00:00Z"}]),
    );
    let columns = screen
        .lines()
        .filter_map(|l| l.find("finished pass").map(|i| l[..i].chars().count()))
        .collect::<Vec<_>>();
    assert_eq!(columns.len(), 2, "{screen}");
    assert_eq!(columns[0], columns[1]);
}

#[test]
fn regression_link_case() {
    let screen = history_screen(json!([]));
    assert!(screen.contains("Relates to T2"), "{screen}");
}

#[test]
fn branch_counts_and_work_order() {
    for (w, h) in [(80, 24), (120, 40), (160, 40)] {
        let mut app = ready();
        app.open().unwrap();
        let record = json!({"id":"T1","project":PROJECT,"title":"Lamp","branch_counts":{"decisions":3,"open_decisions":2,"artifacts":2},"counts":{"decisions":1,"artifacts":1,"children":2}});
        let decisions = json!([{"id":"Q1","title":"Choose","resolution":"open","parent":"T1"},{"id":"Q2","title":"Review","resolution":"open","parent":"T2"}]);
        respond(
            &mut app,
            json!({"record":record,"page":{"items":decisions},"work":{"children":{"items":[{"id":"T2","title":"Child"}]}}}),
        );
        let text = render(&mut app, w, h).0;
        assert!(
            text.contains("Decisions 3")
                && text.contains("Files 2")
                && text.contains("2 in this branch")
                && text.find("Open decisions").unwrap() < text.find("Subtasks").unwrap(),
            "{text}"
        );
        app.inspector.as_mut().unwrap().next = json!("cursor");
        let text = render(&mut app, w, h).0;
        assert!(text.contains("2 in this branch") && !text.contains("Decisions 3+"));
        app.inspector_action(app::InspectorAction::Tab(app::TaskTab::Decisions))
            .unwrap();
        respond(
            &mut app,
            json!({"record":record,"page":{"items":[decisions[0], decisions[1], {"id":"Q3","title":"Done","resolution":"answered","parent":"T1"}]}}),
        );
        let text = render(&mut app, w, h).0;
        assert!(
            text.contains("Decisions 3") && text.contains("Answered"),
            "{text}"
        );
        app.inspector_action(app::InspectorAction::Tab(app::TaskTab::Files))
            .unwrap();
        respond(
            &mut app,
            json!({"record":record,"page":{"items":[{"name":"child","task_id":"T2","source":"stored"},{"name":"own","task_id":"T1","source":"stored"}]}}),
        );
        let text = render(&mut app, w, h).0;
        assert!(
            text.contains("Decisions 3")
                && text.contains("Files 2")
                && text.contains("2 in this branch · 1 on this task"),
            "{text}"
        );
    }
}

#[test]
fn history_wraps_the_recorded_instant_and_session_at_80_columns() {
    let mut app = ready();
    app.set_view(View::History);
    app.loc.owner = json!({"id":"Q1","type":"decision","title":"Which light?"});
    let recorded = "2026-12-17T22:23:40.930000000Z";
    app.rows = vec![
        json!({"type":"created","recorded_at":recorded,"event_id":"E1",
               "author":{"kind":"agent","session":"review-session"}}),
        json!({"type":"task_reopen","reason":"Needs review"}),
    ];
    press(&mut app, KeyCode::Char('i'));
    let frame = render(&mut app, 80, 24).0;
    let text = frame.split_whitespace().collect::<Vec<_>>().join(" ");
    assert!(
        text.contains(&format!(
            "Recorded 2026-12-17 22:23:40 · {recorded} · session review-session"
        )),
        "{frame}"
    );
}

#[test]
fn history_wraps_the_reopen_reason_at_80_columns() {
    let mut app = ready();
    app.set_view(View::History);
    app.loc.owner = json!({"id":"Q1","type":"decision","title":"Which light?"});
    let reason = "New evidence from the field trial requires another review before we can confirm the decision.";
    app.rows = vec![
        json!({"type":"task_reopen","reason":reason}),
        json!({"type":"created"}),
    ];
    let frame = render(&mut app, 80, 24).0;
    let text = frame.split_whitespace().collect::<Vec<_>>().join(" ");
    assert!(text.contains(reason), "{frame}");
    let mut lines = frame
        .lines()
        .skip_while(|line| !line.contains("New evidence"));
    assert!(lines.nth(1).unwrap().contains("decision."), "{frame}");
    assert!(lines.next().unwrap().contains("asked"), "{frame}");
}

#[test]
fn history_wait_key_and_age_alignment() {
    let mut app = ready();
    app.open().unwrap();
    respond(
        &mut app,
        json!({"record":{"id":"T1","project":PROJECT,"title":"Check"},"work":{"history":{"events":[
 {"type":"flow_await","wait_key":"pilot","reason":"Confirm visibility.","recorded_at":"1970-01-01T00:00:00Z","author":{"kind":"owner"}},
 {"type":"flow_await","wait_key":"pilot","recorded_at":"1969-12-31T23:54:00Z","author":{"agent":"reviewer"}}]}}}),
    );
    let frame = render(&mut app, 120, 40).0;
    assert!(frame.contains("pilot: Confirm visibility."));
    let rows = frame
        .lines()
        .filter(|line| line.contains("waiting for a reply"))
        .collect::<Vec<_>>();
    assert_eq!(rows.len(), 2);
    let col = |row: &str, verb| row[..row.find(verb).unwrap()].chars().count();
    assert_eq!(col(rows[0], "are waiting"), col(rows[1], "is waiting"));
}

#[test]
fn work_down_follows_columns_and_highlights_each_action() {
    let mut app = ready();
    app.open().unwrap();
    let events = (1..=32)
        .map(|n| json!({"type":"flow_pass_finish","key":format!("round-{n}"),"author":{"kind":"owner"}}))
        .collect::<Vec<_>>();
    respond(
        &mut app,
        json!({"record":{"id":"T1","project":PROJECT,"title":"Lamp","desc":"Check light"},
            "page":{"items":[{"id":"Q1","title":"Choose","parent":"T1"}]},
            "work":{"history":{"events":events},
                "children":{"items":[{"id":"T2","title":"Child"}]},
                "links":{"items":[{"source":"T1","target":"T3","relation":"relate","title":"Signal"}]}}}),
    );
    let screen = render(&mut app, 160, 40).0;
    assert!(
        screen.lines().any(|line| line
            .split_once('│')
            .is_some_and(|(_, right)| right.contains("History"))),
        "{screen}"
    );
    assert!(screen.contains("▌Q1        Choose"), "{screen}");
    for label in ["▌T2", "▌Relates to T3"] {
        press(&mut app, KeyCode::Down);
        let screen = render(&mut app, 160, 40).0;
        assert!(
            screen.lines().any(|line| line
                .split_once('│')
                .is_some_and(|(left, _)| left.contains(label))),
            "{screen}"
        );
    }
    for n in 1..=32 {
        press(&mut app, KeyCode::Down);
        let screen = render(&mut app, 160, 40).0;
        let selected = screen.lines().find(|line| line.contains('▌')).unwrap();
        assert!(
            selected.contains("│▌You")
                && selected
                    .split('│')
                    .nth(1)
                    .unwrap()
                    .trim_end()
                    .ends_with(&format!("round-{n}")),
            "{screen}"
        );
    }
    press(&mut app, KeyCode::Home);
    assert!(render(&mut app, 160, 40).0.contains("▌Q1        Choose"));
    press(&mut app, KeyCode::End);
    assert!(render(&mut app, 160, 40).0.contains("│▌You"));
    press(&mut app, KeyCode::Home);
    press(&mut app, KeyCode::Down);
    press(&mut app, KeyCode::Down);
    press(&mut app, KeyCode::Char('u'));
    assert!(render(&mut app, 160, 40).0.contains("Remove this link?"));
}

#[test]
fn task_counts_survive_tab_changes() {
    use app::TaskTab::*;
    let mut app = ready();
    app.open().unwrap();
    let record = json!({"id":"T1","project":PROJECT,"title":"Lamp","branch_counts":{"decisions":1,"open_decisions":1,"artifacts":5},"counts":{"artifacts":1,"logs":4}});
    for (tab, page) in [
        (Work, json!({"items":[{"id":"Q1","title":"Choose"}]})),
        (
            Files,
            json!({"items":[{"name":"file","source":"stored"}],"next_cursor":"more"}),
        ),
        (Log, json!({"items":[]})),
        (Flow, json!({"items":[]})),
        (Timeline, json!({"items":[]})),
        (Decisions, json!({"items":[{"id":"Q1","title":"Choose"}]})),
    ] {
        if tab != Work {
            app.inspector_action(app::InspectorAction::Tab(tab))
                .unwrap();
        }
        respond(
            &mut app,
            json!({"record":record,"page":page,"flow":{"state":"running"}}),
        );
        let task = app.inspector.as_ref().unwrap();
        assert_eq!(task.tab, tab);
        assert_eq!(task.tab_label(Decisions), "Decisions 1");
        assert_eq!(task.tab_label(Files), "Files 5");
        assert_eq!(task.tab_label(Log), "Log 4");
        if tab == Files {
            let screen = render(&mut app, 120, 40).0;
            let footer = footer_row(&screen);
            assert!(
                footer.contains("enter details") && !footer.contains("i details"),
                "{footer}"
            );
        }
    }
}

#[test]
fn work_starts_with_decisions_when_older_notes_exist() {
    let mut app = ready();
    app.open().unwrap();
    respond(
        &mut app,
        json!({"record":{"id":"T1","title":"Lamp","notes":[{"text":"Earlier"},{"text":"Latest"}]},
        "page":{"items":[{"id":"Q1","title":"Choose"}]}}),
    );
    for width in [80, 120, 160] {
        press(&mut app, KeyCode::Home);
        let screen = render(&mut app, width, 40).0;
        assert!(screen.contains("▌Q1        Choose"), "{screen}");
    }
}

#[test]
fn live_tab_totals() {
    let mut app = ready();
    app.open().unwrap();
    respond(
        &mut app,
        json!({"record":{"id":"T1","branch_counts":{"decisions":7,"open_decisions":7,"artifacts":8}},"page":{"items":[],"next_cursor":"more"}}),
    );
    let task = app.inspector.as_ref().unwrap();
    assert_eq!(task.tab_label(app::TaskTab::Decisions), "Decisions 7");
    assert_eq!(task.tab_label(app::TaskTab::Files), "Files 8");
}

#[test]
fn live_subtask_link() {
    let mut app = ready();
    let record = app.selected();
    app.open().unwrap();
    respond(
        &mut app,
        json!({"record":record,"work":{"children":{"items":[{"id":"T2","title":"Child"}]},"links":{"items":[{"source":"T1","target":"T2","relation":"block"}]}}}),
    );
    let s = render(&mut app, 160, 40).0;
    assert!(s.contains("Subtasks  1") && s.contains("Links  1"), "{s}");
}

#[test]
fn live_history_hint() {
    let mut app = ready();
    let record = app.selected();
    app.open().unwrap();
    respond(
        &mut app,
        json!({"record":record,"work":{"history":{"events":[{"type":"created","author":{"kind":"owner"}}]}}}),
    );
    let s = render(&mut app, 160, 40).0;
    assert!(
        s.lines()
            .any(|line| line.contains("History") && line.contains("i details")),
        "{s}"
    );
}

#[test]
fn live_minimum_flow() {
    let mut app = ready();
    app.loc.project = None;
    app.set_view(View::AllFlows(app::FlowSegment::Active));
    app.rows = vec![
        json!({"project":PROJECT,"task_id":"BCN-T-123","title":"Beacon","state":"running","since":"1970-01-01T00:00:00Z"}),
    ];
    let s = render(&mut app, 28, 9).0;
    assert!(s.contains("BCN-T-123") && s.contains("Beacon"), "{s}");
}

#[test]
fn flow_timeline_shows_replies_and_only_current_wait_and_live_pass() {
    let mut app = ready();
    let record = app.selected();
    app.open().unwrap();
    respond(
        &mut app,
        json!({"record":record,"flow":{"state":"waiting","wait":{"key":"pilot","reason":"Approve?"},"open_passes":[{"key":"review","round":2}]}}),
    );
    let task = app.inspector.as_mut().unwrap();
    task.tab = app::TaskTab::Flow;
    task.questions = vec![
        json!({"type":"flow_await","wait_key":"pilot","reason":"Approve?"}),
        json!({"type":"flow_pass_reserve","round":2,"key":"review","assignment":"Check again"}),
        json!({"type":"flow_resume","result":"Cleared at noon"}),
        json!({"type":"flow_await","wait_key":"pilot","reason":"Proceed?"}),
        json!({"type":"flow_pass_reserve","round":1,"key":"review","assignment":"First inspection"}),
    ];
    let screen = render(&mut app, 120, 36).0;
    assert!(screen.contains("Cleared at noon"), "{screen}");
    assert!(screen.find("First inspection").unwrap() < screen.find("Check again").unwrap());
    assert_eq!(screen.matches("[WAIT]").count(), 1);
    assert_eq!(screen.matches("[LIVE]").count(), 1);
    assert_eq!(screen.matches("[PASS STARTED]").count(), 1, "{screen}");
}

#[test]
fn flow_preview_requests_selected_owner_and_rejects_stale_replies() {
    let mut app = ready();
    app.loc.view = View::AllFlows(app::FlowSegment::All);
    app.loc.project = None;
    app.rows = vec![
        json!({"project":PROJECT,"task_id":"T1","revision":7,"state":"running"}),
        json!({"project":"/work/Beta","task_id":"T1","revision":7,"state":"waiting"}),
    ];
    app.loc.index = 0;
    app.requests.clear();
    app.request_page_details();
    let (first, query) = app.requests.pop().expect("selected flow preview request");
    assert!(
        matches!(query, Query::RowPreview { args, .. } if args["project"]==PROJECT && args["task"]=="T1")
    );
    app.loc.index = 1;
    app.request_page_details();
    let (second, query) = app
        .requests
        .pop()
        .expect("different project flow preview request");
    assert!(
        matches!(query, Query::RowPreview { args, .. } if args["project"]=="/work/Beta" && args["task"]=="T1")
    );
    app.loc.index = 0;
    app.request_page_details();
    let (third, _) = app.requests.pop().expect("new first flow preview request");
    app.accept(second, Err(anyhow::anyhow!("late error")));
    app.accept(
        first,
        Ok(Reply::Data(json!({"flow":{"open_passes":[{"key":"old"}]}}))),
    );
    assert!(app.selected_preview().is_null());
    app.accept(third, Ok(Reply::Data(json!({"flow":{"open_passes":[]}}))));
    assert_eq!(app.selected_preview()["flow"]["open_passes"], json!([]));
    app.rows.clear();
    app.request_page_details();
    assert!(app.selected_preview().is_null());
}

#[test]
fn flow_inspector_status_and_row_actions_share_eligible_target() {
    let mut app = ready();
    let record = json!({"id":"T1","project":PROJECT,"title":"Review lamp","type":"task","status":"in-progress","revision":4});
    app.rows = vec![record.clone()];
    assert!(
        bindings::action_items(&app)
            .iter()
            .any(|(binding, disabled)| binding.action
                == bindings::Action::Menu(bindings::TaskAction::Link)
                && disabled.is_none()),
        "row link action"
    );
    app.open().unwrap();
    respond(
        &mut app,
        json!({"record":record,"page":{"items":[]},"flow":{"state":"running"}}),
    );
    app.inspector.as_mut().unwrap().tab = app::TaskTab::Flow;
    press(&mut app, KeyCode::Char('s'));
    let (_, args) = take_task_write(&mut app, form::TaskWrite::Status);
    assert_eq!(args, json!({"project":PROJECT,"task":"T1"}));
}

#[test]
fn l_opens_the_link_form_directly_on_a_task() {
    for keys in [&['l'][..], &['a', 'l'][..]] {
        let mut app = ready();
        let record = app.selected();
        app.open().unwrap();
        respond(&mut app, json!({"record":record}));
        for key in keys {
            press(&mut app, KeyCode::Char(*key));
        }
        take_task_write(&mut app, form::TaskWrite::Link);
    }
}

#[test]
fn history_names_each_file_once() {
    for (kind, action) in [
        ("artifact_add", "stored"),
        ("artifact_replace", "replaced"),
        ("artifact_link", "linked"),
        ("artifact_remove", "removed"),
    ] {
        let event = json!({"type":kind,"artifact_change":{"name":"report.md"}});
        let row = app::history_row(&event, &json!({}), jiff::Timestamp::UNIX_EPOCH);
        assert_eq!(
            format!("{}{}", row.action, row.suffix),
            format!("{action} report.md")
        );
    }
}

mod inspector_flow_state_motion {
    use super::*;

    fn flow_tab(state: &str) -> App {
        let mut app = ready();
        app.open().unwrap();
        let root = json!({"id":"T1","title":"Inspect source","project":PROJECT,"branch_counts":{"decisions":0,"open_decisions":0,"artifacts":0},"counts":{"decisions":0,"artifacts":0,"logs":0}});
        let flow = json!({"state":state,"budget":{"used":1,"open":0,"cap":8},"open_passes":[]});
        respond(
            &mut app,
            json!({"record":root,"flow":flow,"page":{"items":[]}}),
        );
        app.inspector_action(app::InspectorAction::Tab(app::TaskTab::Flow))
            .unwrap();
        respond(
            &mut app,
            json!({"record":root,"flow":flow,"page":{"items":[]}}),
        );
        app
    }

    fn state_line(app: &mut App, frame: u64) -> String {
        app.animation = Animation::at_frame(frame);
        let screen = render(app, 120, 40).0;
        screen
            .lines()
            .find(|line| line.contains("STATE:"))
            .unwrap_or_else(|| panic!("{screen}"))
            .to_owned()
    }

    #[test]
    fn a_running_flow_spins_in_the_state_line() {
        let mut app = flow_tab("running");
        for (frame, glyph) in crate::vocabulary::SPIN_FRAMES.iter().enumerate() {
            let line = state_line(&mut app, frame as u64);
            assert!(
                line.split_once("STATE: ").unwrap().1.starts_with(*glyph),
                "{line}"
            );
        }
        assert!(app.animated_on_screen.get());
    }

    #[test]
    fn a_waiting_flow_glows_in_the_state_line() {
        let mut app = flow_tab("waiting");
        let colour_at = |app: &mut App, frame: u64| {
            app.animation = Animation::at_frame(frame);
            let (buffer, _) = render_buffer(app, 120, 40, jiff::Timestamp::UNIX_EPOCH);
            let (x, y) = (0..40)
                .find_map(|y| {
                    (0..120)
                        .find(|x| {
                            buffer[(*x, y)].symbol() == "◐" && buffer[(x + 1, y)].symbol() == " "
                        })
                        .map(|x| (x, y))
                })
                .expect("waiting glyph");
            (buffer[(x, y)].style(), buffer[(x + 2, y)].style())
        };
        let (dim, word_dim) = colour_at(&mut app, 0);
        let (bright, word_bright) = colour_at(&mut app, 2);
        assert_ne!(dim, bright);
        assert_eq!(word_dim, word_bright);
        assert_eq!(
            word_dim.fg,
            theme::Theme::Terminal
                .palette()
                .style(theme::Role::Needs)
                .fg
        );
        assert!(app.animated_on_screen.get());
    }
}

#[test]
fn task_count_labels() {
    for (n, notes, descendants, submit, moved) in [
        (
            1,
            "1 older note",
            "1 descendant",
            "move 1 task",
            "Moved 1 task to Beta",
        ),
        (
            2,
            "2 older notes",
            "2 descendants",
            "move 2 tasks",
            "Moved 2 tasks to Beta",
        ),
    ] {
        let mut app = ready();
        let record = json!({"project":PROJECT,"id":"T1","title":"Inspect source","revision":4,"notes":vec![json!({"text":"Note"});app::RECENT_NOTES+n]});
        app.open().unwrap();
        respond(&mut app, json!({"record":record,"page":{"items":[]}}));
        assert_eq!(
            app.inspector
                .as_ref()
                .unwrap()
                .older_notes_entry()
                .unwrap()
                .text,
            format!("c add note · {notes}")
        );
        press(&mut app, KeyCode::Char('m'));
        let branch = (0..n)
            .map(|i| json!({"id":format!("T{}",i+2),"title":"Child"}))
            .collect();
        respond_to_task_write(
            &mut app,
            form::TaskWrite::Move,
            TaskWriteDetails {
                record,
                branch,
                ..TaskWriteDetails::default()
            },
        );
        let Mode::Form(form) = &app.mode else {
            panic!("move form")
        };
        assert!(form.title.ends_with(descendants));
        let screen = render(&mut app, 160, 40).0;
        assert!(
            footer_row(&screen).contains(submit) && !footer_row(&screen).contains("move 1 tasks"),
            "{}",
            footer_row(&screen)
        );
        let mut app = ready();
        app.move_result = Some(form::MoveResult {
            project: "/work/Beta".into(),
            source: PROJECT.into(),
            id: "B1".into(),
            mapping: vec![("T1".into(), "B1".into(), "Task".into()); n],
            scroll: 0,
        });
        app.set_layer(Layer::MoveResult, true);
        assert!(render(&mut app, 120, 36).0.contains(moved));
    }
}

#[test]
fn more_in_decisions_row_is_navigable_and_opens_decisions_tab() {
    let mut app = ready();
    let row = app.selected();
    app.open().unwrap();
    let decisions = (1..=4)
        .map(|n| json!({"id":format!("Q{n}"),"title":format!("Decision {n}"),"type":"decision"}))
        .collect::<Vec<_>>();
    let reply = json!({"record":row,"page":{"items":decisions}});
    respond(&mut app, reply.clone());
    let index = app
        .inspector
        .as_ref()
        .unwrap()
        .actions()
        .position(|a| matches!(a, app::InspectorAction::Tab(app::TaskTab::Decisions)))
        .expect("navigable Decisions row");
    let (text, hits) = render(&mut app, 140, 40);
    assert!(text.contains("1 more in Decisions"), "{text}");
    let rect = hits
        .iter()
        .find(|(_, h)| matches!(h, Hit::InspectorIndex(i) if *i == index))
        .unwrap()
        .0;
    mouse(
        &mut app,
        &hits,
        rect,
        MouseEventKind::Down(MouseButton::Left),
    );
    assert_eq!(app.inspector.as_ref().unwrap().tab, app::TaskTab::Work);
    page_change(&mut app, 1);
    burst_overview(&mut app, 1);
    respond(&mut app, reply);
    assert_eq!(app.inspector.as_ref().unwrap().index, index);
    mouse(
        &mut app,
        &hits,
        rect,
        MouseEventKind::Down(MouseButton::Left),
    );
    assert_eq!(app.inspector.as_ref().unwrap().tab, app::TaskTab::Decisions);
}

#[test]
fn tags_create_inspector_details_before_acceptance() {
    for kind in ["task", "decision"] {
        let mut app = ready();
        app.rows[0]["type"] = json!(kind);
        app.open().unwrap();
        let record = json!({"id":"T1","title":"Details test","project":PROJECT,
            "status":"planned","type":kind,"tags":["api","auth"],"acceptance":"Check the labels"});
        if kind == "decision" {
            respond(&mut app, record);
        } else {
            respond(&mut app, json!({"record":record,"page":{"items":[]}}));
        }
        let screen = render(&mut app, 80, 23).0;
        assert!(screen.contains("#api #auth"), "{screen}");
        if kind == "task" {
            assert!(screen.find("Tags").unwrap() < screen.find("Acceptance").unwrap());
        }
    }
}

#[test]
fn inspector_tags_wrap_between_tags_under_the_value_column() {
    let mut app = ready();
    app.open().unwrap();
    let tags = (1..=16)
        .map(|n| format!("berth-{n:02}"))
        .collect::<Vec<_>>();
    let record = json!({"id":"T1","title":"Details test","project":PROJECT,
        "status":"planned","type":"task","tags":tags});
    respond(&mut app, json!({"record":record,"page":{"items":[]}}));
    let screen = render(&mut app, 80, 24).0;
    let lines = screen.lines().collect::<Vec<_>>();
    let first = lines
        .iter()
        .position(|line| line.trim_start().starts_with("Tags "))
        .expect("Tags row");
    let column = lines[first].find('#').expect("first tag");
    let mut shown = Vec::new();
    for (index, line) in lines[first..]
        .iter()
        .take_while(|line| line.contains('#'))
        .enumerate()
    {
        if index > 0 {
            assert_eq!(line.find('#'), Some(column), "{screen}");
            assert!(line[..column].trim().is_empty(), "{screen}");
        }
        shown.extend(line[column..].split_whitespace().map(str::to_owned));
    }
    let expected = tags.iter().map(|tag| format!("#{tag}")).collect::<Vec<_>>();
    assert_eq!(shown, expected, "{screen}");
}

/// The colours of the cells that spell `needle`, on the first drawn row containing it.
pub(super) fn cell_colors(
    buffer: &ratatui::buffer::Buffer,
    needle: &str,
) -> Vec<ratatui::style::Color> {
    let symbols = |y| {
        (0..buffer.area.width)
            .map(|x| buffer[(x, y)].symbol())
            .collect::<String>()
    };
    let (x, y) = (0..buffer.area.height)
        .find_map(|y| {
            let line = symbols(y);
            line.find(needle)
                .map(|at| (line[..at].chars().count() as u16, y))
        })
        .unwrap_or_else(|| {
            let screen = (0..buffer.area.height).map(symbols).collect::<Vec<_>>();
            panic!("{needle} not in\n{}", screen.join("\n"))
        });
    (x..x + needle.chars().count() as u16)
        .map(|x| buffer[(x, y)].fg)
        .collect()
}

/// Each needle is one `#name` tag as drawn: a muted prefix and an identifier name.
pub(super) fn assert_tag_roles(app: &mut App, width: u16, height: u16, needles: &[&str]) {
    let theme = theme::Theme::Light;
    let buffer = render_buffer_with_theme(app, width, height, jiff::Timestamp::UNIX_EPOCH, theme).0;
    let palette = theme.palette();
    let fg = |role| palette.style(role).fg.unwrap();
    for needle in needles {
        let mut expected = vec![fg(theme::Role::Ident); needle.chars().count()];
        if needle.starts_with('#') {
            expected[0] = fg(theme::Role::Muted);
        }
        assert_eq!(
            cell_colors(&buffer, needle),
            expected,
            "{needle} at {width}x{height}"
        );
    }
}

#[test]
fn preview_tags_have_a_muted_prefix_beside_and_below_the_list() {
    let mut app = ready();
    app.rows[0]["tags"] = json!(["api", "auth"]);
    assert_tag_roles(&mut app, 160, 40, &["#api", "#auth"]);
    assert_tag_roles(&mut app, 80, 24, &["#api", "#auth"]);
}

#[test]
fn inspector_tags_have_a_muted_prefix_on_every_wrapped_line() {
    let mut app = ready();
    app.open().unwrap();
    let long = "a".repeat(48);
    let tags = [
        "api", "auth", "berth-01", "berth-02", "berth-03", "berth-04", &long,
    ];
    let record = json!({"id":"T1","title":"Details test","project":PROJECT,
        "status":"planned","type":"task","tags":tags});
    respond(&mut app, json!({"record":record,"page":{"items":[]}}));
    assert_tag_roles(&mut app, 80, 24, &["#api", "#auth", "#berth-04", "#aaaa"]);
    // At 40 columns the 48-character tag continues without a prefix.
    assert_tag_roles(&mut app, 40, 30, &["#api", "#aaaa"]);
    let screen = render(&mut app, 40, 30).0;
    let continuation = screen
        .lines()
        .map(str::trim)
        .find(|line| !line.is_empty() && line.chars().all(|c| c == 'a'))
        .unwrap_or_else(|| panic!("{screen}"))
        .to_owned();
    assert_tag_roles(&mut app, 40, 30, &[&continuation]);
}

#[test]
fn tag_filter_label_and_search_facet_keep_one_colour() {
    let theme = theme::Theme::Light;
    let uniform = |app: &mut App, needle: &str| {
        let buffer = render_buffer_with_theme(app, 160, 36, jiff::Timestamp::UNIX_EPOCH, theme).0;
        let colors = cell_colors(&buffer, needle);
        assert!(
            colors.iter().all(|c| *c == colors[0]),
            "{needle}: {colors:?}"
        );
    };
    let mut app = ready();
    press(&mut app, KeyCode::Char('f'));
    press(&mut app, KeyCode::Tab);
    paste(&mut app, "api");
    control(&mut app, 's');
    uniform(&mut app, "tag:api");

    let mut app = ready();
    app.open_search();
    settings(&mut app, true, None);
    press(&mut app, KeyCode::BackTab);
    respond(&mut app, json!({"items":[{"tag":"api","count":2}]}));
    press(&mut app, KeyCode::Char(' '));
    press(&mut app, KeyCode::Char(' '));
    uniform(&mut app, "Tag: #api");
}
