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
    app.overview.as_mut().unwrap().status["flow_states"] = json!({"waiting":1});
    app.overview.as_mut().unwrap().status["waiting"] =
        json!([{"task_id":"T1","project":PROJECT,"state":"waiting","wait":{"key":"stale"}}]);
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
    preview_flow(
        &mut app,
        json!({
            "project":PROJECT,"task_id":"T1","state":"waiting","wait":{"key":"pilot"},
            "budget":{"used":4,"open":0,"cap":6}
        }),
    );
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
    let mut long = (0..65)
        .map(|i| format!("line {i} work continued"))
        .collect::<Vec<_>>()
        .join("\n");
    long.push_str(&" more work".repeat(8));
    long.push_str(" FINAL fragment");
    respond(
        &mut app,
        json!({"record":{"id":"T1","title":"Long text","desc":long,"revision":2},"page":{"items":[]}}),
    );
    press(&mut app, KeyCode::End);
    let (screen, _) = render(&mut app, 48, 16);
    assert!(screen.contains("line 64 work continued"), "{screen}");
    let mut tail = screen
        .lines()
        .skip_while(|row| !row.contains("line 64 work continued"))
        .skip(1);
    assert!(tail.any(|row| row.contains("FINAL fragment")), "{screen}");
    press(&mut app, KeyCode::Home);
    assert!(render(&mut app, 48, 16).0.contains("Long text"));
}

#[test]
fn task_inspector_browses_timeline_with_valid_filters() {
    for (logs, expected_filter) in [
        (false, json!({"task":"T1"})),
        (true, json!({"task":"T2","groups":["logs"]})),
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

        app.accept(id, Ok(Reply::Data(json!({"unavailable":[],"items":[]}))));
        app.loc.owner["query"] = "event=created".into();
        app.load(false);
        let (read, args) = take_tool(&mut app, "timeline");
        assert_eq!(args, expected_args);
        app.accept(read, Ok(page_reply(json!([]))));
        press(&mut app, KeyCode::Esc);
        assert_eq!(app.top_layer(), Layer::Task);
        let restored = app.inspector.as_ref().unwrap();
        assert_eq!(restored.tab, app::TaskTab::Timeline);
        assert_eq!(restored.record["id"], "T1");
    }
}

#[test]
fn inspector_keeps_long_identity_and_title_readable_without_background_actions() {
    let mut app = ready();
    app.project(PROJECT.into());
    let id = format!("T{}IdMiddle{}-IdentityEnd", "X".repeat(56), "X".repeat(34));
    let title = format!(
        "{} TitleMiddle {} TitleEnd",
        "long title ".repeat(6),
        "long title ".repeat(6)
    );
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
        assert!(view.contains("? keys") && view.contains("Esc back"));
        assert!(!view.contains("← Parent") && !view.contains("→ Expand"));
        for caption in ["← parent", "→ expand"] {
            assert!(!footer_row(&view).contains(caption), "{view}");
        }
        all.push_str(&view);
        press(&mut app, KeyCode::PageDown);
    }
    assert!(
        all.contains("IdentityEnd") && all.contains("TitleEnd"),
        "Long identity and title must be readable"
    );
    assert!(
        all.contains("IdMiddle") && all.contains("TitleMiddle"),
        "{all}"
    );
}

#[test]
fn task_layer_keeps_long_identity_and_title_readable_at_80_columns() {
    let mut app = ready();
    app.project(PROJECT.into());
    let id = format!("T{}IdMiddle{}-IdentityEnd", "X".repeat(56), "X".repeat(34));
    let title = format!(
        "{} TitleMiddle {} TitleEnd",
        "long title ".repeat(6),
        "long title ".repeat(6)
    );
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
        assert!(view.contains("? keys") && view.contains("Tab next tab"));
        assert!(!view.contains("← Parent") && !view.contains("→ Expand"));
        for caption in ["← parent", "→ expand"] {
            assert!(!footer_row(&view).contains(caption), "{view}");
        }
        all.push_str(&view);
        press(&mut app, KeyCode::PageDown);
    }
    assert!(
        all.contains("IdentityEnd") && all.contains("TitleEnd"),
        "Long identity and title must be readable"
    );
    assert!(
        all.contains("IdMiddle") && all.contains("TitleMiddle"),
        "{all}"
    );
}

#[test]
fn action_hints_follow_the_record_behind_each_layer() {
    let mut app = ready();
    app.rows[0]["archived"] = true.into();
    app.rows[0]["parent"] = "Root".into();
    assert!(bindings::action_items(&app).is_empty());
    let preview = bindings::layer_bindings(&app, bindings::Place::WorkPreview);
    let record = app.selected();
    app.open().unwrap();
    respond(&mut app, json!({"record":record,"page":{"items":[]}}));
    assert!(bindings::action_items(&app).is_empty());
    press(&mut app, KeyCode::Char('a'));
    assert_eq!(app.top_layer(), Layer::Task);
    assert!(!preview.iter().any(|b| b.chord() == "a"));
}

#[test]
fn historical_decision_preview_has_no_reopen_target() {
    let mut app = ready();
    press(&mut app, KeyCode::Char('2'));
    let row = json!({"id":"Q1","project":PROJECT,"type":"decision","title":"Question","parent":"T1","historical":true,"resolution":"answered","answer":"Yes"});
    respond(&mut app, json!({"items":[decision_summary(&row)]}));
    assert!(bindings::layer_bindings(&app, bindings::Place::AnsweredPreview).is_empty());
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
        json!({"record":record,"work":{"notes":{"items":record["notes"]}},"page":{"items":[
            {"id":"Q1","resolution":"open","title":"Still pending?"}
        ]}}),
    );
    let (work, _) = render(&mut app, 80, 24);
    for label in ["Archived", "Blocked", "Still pending?", "Archived note"] {
        assert!(work.contains(label), "{work}");
    }
    assert!(
        !work.contains("s status") && !work.contains("c add note"),
        "{work}"
    );

    let actions = bindings::action_items(&app);
    assert_eq!(
        actions
            .iter()
            .map(|(binding, _)| binding.label())
            .collect::<Vec<_>>(),
        ["Restore branch"]
    );
    for key in ['s', 'c', 'e', 'L'] {
        press(&mut app, KeyCode::Char(key));
        assert_eq!(app.top_layer(), Layer::Task);
        assert!(app.requests.is_empty());
    }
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
    let open = json!({"id":"Q1","ancestor_historical":true,"resolution":"open","title":"Earlier open?","option_previews":[{"label":"First","truncated":false},{"label":"Second","truncated":false}],"desc_truncated":false,"options_total":2});
    let done = json!({"id":"Q2","ancestor_historical":true,"resolution":"answered","title":"Earlier answered?","answer":"Second","option_previews":[{"label":"First","truncated":false},{"label":"Second","truncated":false}],"desc_truncated":false,"options_total":2});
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
    for (index, mut row) in [open, done.clone()].into_iter().enumerate() {
        if index == 1 {
            press(&mut app, KeyCode::Down);
        }
        press(&mut app, KeyCode::Enter);
        assert!(
            matches!(app.requests.last(),Some((_,Query::Decision(args))) if args["project"]==PROJECT && args["task"]==row["id"])
        );
        row["options"] = json!(["First", "Second"]);
        row["project"] = json!(PROJECT);
        row["type"] = json!("decision");
        row["parent"] = json!("A");
        respond(&mut app, row);
        let card = render(&mut app, 120, 40).0;
        assert!(
            card.contains("1  First") && card.contains("2  Second"),
            "{card}"
        );
        assert_eq!(card.contains("Answer  Second"), index == 1, "{card}");
        assert!(
            !card.contains("Write an answer") && !card.contains("Reopen"),
            "{card}"
        );
        press(&mut app, KeyCode::Esc);
        assert_eq!(app.top_layer(), Layer::Task);
    }
    app.close_inspector();
    app.set_view(super::app::View::Decision);
    app.loc.owner = done;
    assert!(
        !bindings::hints(&app)
            .iter()
            .any(|hint| hint.id.spec().key == "w")
    );
    assert!(
        bindings::resolve(&app, KeyEvent::new(KeyCode::Char('e'), KeyModifiers::NONE)).is_none()
    );
}

#[test]
fn empty_history_names_the_view_and_recovery_action() {
    let mut app = ready();
    app.loc.owner = app.selected();
    app.set_view(app::View::History);
    app.load(false);
    respond(&mut app, json!({"events":[]}));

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
            "notes":{"items":notes},"children":{"items":[{"id":"S1","title":"One"},{"id":"S2","title":"Two"},{"id":"S3","title":"Three"}]},
            "history":{"events":[{"id":5,"type":"created","author":{"kind":"owner"}}]}
        }}),
    );
    let (screen, _) = render(&mut app, 80, 40);
    assert!(!screen.contains("Decisions (2)"));
    assert!(
        screen.contains("Open decisions") && screen.contains("Subtasks"),
        "{screen}"
    );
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
        "Enter open",
        "Notes  7",
        "History",
        "1/1",
    ] {
        assert!(screen.contains(label), "{label}\n{screen}");
    }
    assert!(footer_row(&render(&mut app, 120, 40).0).contains("s status"));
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
    assert!(status.contains("Enter change status"), "{status}");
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
            "links":{"items":[listed_link("T1", "S-12", "relate", ""),listed_link("T1", "T2", "block", "")]},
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
        "Decisions (2)",
        "Files (1)  Timeline",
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
fn inspector_task_rows_separate_long_ids_and_title_metadata() {
    let mut app = ready();
    app.open().unwrap();
    respond(
        &mut app,
        json!({"record":{"id":"T1","title":"Root"},"page":{"items":[{"id":"ALPHA-Q-12345","title":"Choose, please","resolution":"open","parent":"T2","parent_title":"Second, step","created_at":"1970-01-01T00:00:00Z"}]},"work":{"children":{"items":[{"id":"ALPHA-T-12345","title":"Child","type":"sub_task","status":"planned"}]}}}),
    );
    let screen = render(&mut app, 120, 40).0;
    assert!(
        screen.contains("ALPHA-Q-12345 Choose, please for Second, step")
            && screen.contains("just now"),
        "{screen}"
    );
    assert!(screen.contains("ALPHA-T-12345 ◌ Child"), "{screen}");
}

#[test]
fn inspector_flow_and_blocked_status_follow_the_task_row_clock() {
    for state in ["running", "waiting", "paused", "closed", "absent"] {
        let mut app = ready();
        app.open().unwrap();
        let status = if state == "waiting" {
            "blocked"
        } else {
            "planned"
        };
        let mut item =
            json!({"id":"S2","title":"Inspect source","type":"sub_task","status":status});
        if state != "absent" {
            item["flow_state"] = json!(state);
        }
        respond(
            &mut app,
            json!({"record":{"id":"T1","title":"Root"},"page":{"items":[]},"work":{"children":{"items":[{"id":"S1","title":"First","type":"sub_task","status":"planned"},item]}}}),
        );
        let theme = theme::Theme::Dark;
        let mut blocked = vec![];
        for frame in 0..4 {
            app.animation = Animation::at_frame(frame);
            let actual = row_cell(&mut app, theme, " Inspect source", -1);
            let expected = mark_at_frame(state, frame, theme);
            assert_eq!(
                (actual.0, actual.1.fg),
                (expected.0, expected.1.fg),
                "{state} {frame}"
            );
            assert_eq!(
                app.animated_on_screen,
                matches!(state, "running" | "waiting" | "paused"),
                "{state}"
            );
            if state == "waiting" {
                blocked.push(row_cell(&mut app, theme, "■ Blocked", 0).1.fg);
            }
        }
        if state == "waiting" {
            assert_ne!(blocked[0], blocked[2]);
        }
        app.animation = Animation::off();
        let screen = render(&mut app, 120, 40).0;
        assert!(
            !app.animated_on_screen && screen.contains("Inspect source"),
            "{screen}"
        );
    }
}

#[test]
fn work_labels_links_by_served_total_before_loading_the_rest() {
    for count in [1, 16, 17, 33] {
        let mut app = ready();
        app.open().unwrap();
        let links = (0..count.min(16))
            .map(|i| listed_link("T1", format!("B{i}"), "block", "Peer"))
            .collect::<Vec<_>>();
        respond(
            &mut app,
            json!({"record":{"id":"T1","title":"Root","counts":{"links":count}},"page":{"items":[]},"work":{"links":{"items":links,"next_cursor":(count>16).then_some("more")}}}),
        );
        let screen = render(&mut app, 120, 40).0;
        assert!(screen.contains(&format!("Links  {count}")), "{screen}");
    }
}

#[test]
fn work_history_names_the_local_zone_alongside_the_hint() {
    let mut app = work_with_subtasks_and_history(None);
    for zone in ["UTC", "Europe/Kyiv"] {
        app.time = super::super::time::LocalTime::new(jiff::tz::TimeZone::get(zone).unwrap());
        for width in [120, 160] {
            let screen = render(&mut app, width, 60).0;
            assert!(
                screen.lines().any(|line| line.contains("History")
                    && line.contains(zone)
                    && line.contains("i info")),
                "{screen}"
            );
        }
    }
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
            ]},"page":{"items":[]},"work":{"notes":{"items":[{"text":"An older note"},{"text":"The latest note"}]},"history":{"events":events}}}),
        );
        let notes = &app.inspector.as_ref().unwrap().work["notes"]["items"];
        assert_eq!(notes.as_array().unwrap().len(), 2);
        assert_eq!(notes[0]["text"], "An older note");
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
        let first = match width {
            80 => 14,
            120 => 11,
            160 => 9,
            _ => unreachable!(),
        };
        assert!(
            path.contains(&format!("Alpha / … / Chain level {first} /"))
                && !path.contains("Chain level 1 /"),
            "{path}"
        );
        let tabs = screen
            .lines()
            .find(|row| row.contains("Decisions") && row.contains("Files (1)"))
            .unwrap();
        assert!(
            tabs.contains("Work")
                && tabs.contains("Timeline")
                && !tabs.contains("Log")
                && !tabs.contains("Flow"),
            "{screen}"
        );
    }

    let mut app = ready();
    let mut record = app.selected();
    record["branch_counts"] = json!({"decisions":20,"open_decisions":20,"artifacts":23});
    record["counts"]["logs"] = json!(0);
    let data = json!({"record":record,"flow":{"state":"running"},"page":{"items":[]}});
    app.open().unwrap();
    respond(&mut app, data.clone());
    let tabs = app.inspector.as_ref().unwrap().tabs();
    assert_eq!(tabs.len(), 6);
    for width in [60, 28, 40, 72, 100, 140] {
        for key in [KeyCode::Tab, KeyCode::BackTab] {
            for _ in &tabs {
                press(&mut app, key);
                respond(&mut app, data.clone());
                let (screen, hits) = render(&mut app, width, 24);
                let active = app.inspector.as_ref().unwrap().tab;
                let bar = screen.lines().nth(2).unwrap();
                if width == 60 {
                    assert!(
                        bar.ends_with("Work  Decisions  Files  Log  Flow  Timeline "),
                        "{bar}"
                    );
                } else if width == 140 {
                    assert!(
                        bar.contains("Work  Decisions (20)  Files (23)  Log  Flow  Timeline"),
                        "{bar}"
                    );
                }
                for tab in tabs.iter().filter(|t| width >= 60 || **t == active) {
                    let target = hits
                        .iter()
                        .find_map(|(rect, hit)| {
                            matches!(hit, Hit::Inspector(app::InspectorAction::Tab(t)) if t == tab)
                                .then_some(rect)
                        })
                        .unwrap_or_else(|| panic!("{width} {tab:?}: {bar}"));
                    assert_eq!(target.y, 2);
                    let label = bar
                        .chars()
                        .skip(usize::from(target.x))
                        .take(usize::from(target.width))
                        .collect::<String>();
                    assert!(label.contains(tab.label()), "{width} {tab:?}: {bar}");
                }
            }
        }
    }
}

#[test]
fn task_timeline_click_and_enter_open_only_another_tasks_event() {
    for task_id in ["T1", "T2"] {
        for click in [false, true] {
            let mut app = ready();
            let task = task_detail(app.selected(), PROJECT);
            app.open().unwrap();
            respond(&mut app, json!({"record":task,"page":{"items":[]}}));
            press(&mut app, KeyCode::BackTab);
            let event = json!({"type":"task_created","task_id":task_id,"event_id":"E1",
                "task_title":"Example","recorded_at":"2026-12-17T00:00:00Z"});
            respond(&mut app, json!({"record":task,"page":{"items":[event]}}));
            let (screen, hits) = render(&mut app, 140, 40);
            let opens = task_id == "T2";
            assert_eq!(
                footer_row(&screen).contains("Enter open"),
                opens,
                "{screen}"
            );
            if click {
                let rect = hits
                    .iter()
                    .find_map(|(rect, hit)| matches!(hit, Hit::InspectorIndex(0)).then_some(*rect))
                    .expect("selected timeline event");
                mouse(
                    &mut app,
                    &hits,
                    rect,
                    MouseEventKind::Down(MouseButton::Left),
                );
            } else {
                press(&mut app, KeyCode::Enter);
            }
            if opens {
                assert!(matches!(app.requests.as_slice(),
                    [(_, Query::Task { id, tab: app::TaskTab::Timeline, .. })] if id == task_id));
            } else {
                assert!(app.requests.is_empty());
                assert_eq!(app.inspector.as_ref().unwrap().record, task);
            }
        }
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
    assert!(
        footer_row(&screen)
            .split_whitespace()
            .collect::<Vec<_>>()
            .join(" ")
            == "Enter open · ] load more · Tab next tab · a actions · Esc back · ? keys 1/1+",
        "{screen}"
    );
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
        screen.lines().any(|line| [
            "Work",
            "Decisions  Files (2)",
            "Log (1)",
            "Flow",
            "Timeline"
        ]
        .iter()
        .all(|label| line.contains(label))),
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
        screen.contains("i info")
            && screen.contains("Tab next tab")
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
    let task = json!({"id":"T1","title":"Inspect source","project":PROJECT,"revision":1});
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
    assert_eq!(args["if_revision"], 1);
    operations::lookup("task_log")
        .unwrap()
        .validate(args.as_object().unwrap())
        .unwrap();
    app.accept(request, Ok(Reply::Data(json!({"event_id":"new log"}))));
    assert_eq!(app.inspector.as_ref().unwrap().tab, app::TaskTab::Log);
    assert_eq!(app.toast.as_ref().unwrap().text, "Log entry appended.");
}

#[test]
fn stale_revisions_select_by_identity() {
    for (key, expected) in [(KeyCode::Enter, 6), (KeyCode::Char(']'), 5)] {
        let mut app = ready();
        let task = app.selected();
        let row = json!({"name":"report.txt","task_id":"T1","source":"stored","revision":5});
        load_files(&mut app, task, json!({"items":[row]}));
        press(&mut app, KeyCode::Enter);
        respond(
            &mut app,
            json!({"versions":[{"revision":5}],"next_cursor":"next"}),
        );
        press(&mut app, KeyCode::Char('i'));
        app.select_revision(usize::from(key == KeyCode::Enter));
        press(&mut app, key);
        respond(
            &mut app,
            json!({"versions":[{"revision":6},{"revision":5},{"revision":4}],"pages":2,"restarted":true}),
        );
        assert_eq!(
            app.revisions().unwrap()["versions"][app.revision_index().unwrap()]["revision"],
            expected
        );
    }
}

#[test]
fn stale_inspector_selects_first_added_subtask() {
    let mut app = ready();
    let record = app.selected();
    let child = |id| json!({"id":id,"title":"Child","type":"task"});
    app.open().unwrap();
    respond(
        &mut app,
        json!({"record":record,"page":{"items":[]},"work":{"children":{"items":[child("A")],"next_cursor":"next"}}}),
    );
    press(&mut app, KeyCode::Down);
    press(&mut app, KeyCode::Enter);
    let (id, Query::TaskPage { .. }) = app.requests.pop().unwrap() else {
        panic!("task page")
    };
    app.accept(id, Err(service_failure("cursor_stale", "changed")));
    respond(
        &mut app,
        json!({"record":record,"page":{"items":[]},"work":{"children":{"items":[child("X"),child("A"),child("B")]}}}),
    );
    let task = app.inspector.as_ref().unwrap();
    assert_eq!(task.index, 0);
    assert!(
        matches!(task.selected_action(),Some(app::InspectorAction::OpenPeer(peer)) if peer["id"]=="X")
    );
}

#[test]
fn stale_inspector_keeps_more_when_subtasks_shift() {
    let mut app = ready();
    let record = app.selected();
    let child = |id| json!({"id":id,"type":"task"});
    let children = json!({"items":[child("A"),child("B")],"next_cursor":"next"});
    app.open().unwrap();
    respond(
        &mut app,
        json!({"record":record,"page":{"items":[]},"work":{"children":children}}),
    );
    press(&mut app, KeyCode::Down);
    press(&mut app, KeyCode::Down);
    press(&mut app, KeyCode::Enter);
    let (id, Query::TaskPage { .. }) = app.requests.pop().unwrap() else {
        panic!("task page")
    };
    app.accept(id, Err(service_failure("cursor_stale", "changed")));
    respond(
        &mut app,
        json!({"record":record,"page":{"items":[{"id":"D1"}]},
            "work":{"children":{"items":[child("A")],"next_cursor":"first"}}}),
    );
    respond(
        &mut app,
        json!({"items":[child("B")],"next_cursor":"second"}),
    );
    let task = app.inspector.as_ref().unwrap();
    assert_eq!(task.actions().count(), 4);
    assert_eq!(task.index, 3);
    assert!(matches!(
        task.selected_action(),
        Some(app::InspectorAction::More(service::TaskList::Children, _))
    ));
}

#[test]
fn stale_inspector_does_not_advance_in_work_when_log_disappears() {
    let mut app = ready();
    let mut record = app.selected();
    app.open().unwrap();
    respond(&mut app, json!({"record":record,"page":{"items":[]}}));
    app.inspector_action(app::InspectorAction::Tab(app::TaskTab::Log))
        .unwrap();
    let event = |id| json!({"event_id":id,"type":"log"});
    respond(
        &mut app,
        json!({"record":record,"page":{"items":[event("E1")],"next_cursor":"next"}}),
    );
    press(&mut app, KeyCode::Down);
    press(&mut app, KeyCode::Enter);
    let (id, Query::TaskPage { .. }) = app.requests.pop().unwrap() else {
        panic!("log page")
    };
    app.accept(id, Err(service_failure("cursor_stale", "changed")));
    record["parent"] = json!("T0");
    respond(
        &mut app,
        json!({"record":record,"page":{"items":[event("E1"),event("E2")]}}),
    );
    let task = app.inspector.as_ref().unwrap();
    assert_eq!(task.tab, app::TaskTab::Work);
    assert_eq!(task.index, 1);
}

#[test]
fn closing_task_revisions_discards_an_inflight_page() {
    let mut app = ready();
    let task = app.selected();
    let row = json!({"name":"report.txt","task_id":"T1","source":"stored","revision":5});
    load_files(&mut app, task, json!({"items":[row]}));
    press(&mut app, KeyCode::Enter);
    respond(
        &mut app,
        json!({"versions":[{"revision":5}],"next_cursor":"next"}),
    );
    press(&mut app, KeyCode::Char('i'));
    press(&mut app, KeyCode::Char(']'));
    let (id, Query::Continue { .. }) = app.requests.pop().unwrap() else {
        panic!("revision page")
    };
    press(&mut app, KeyCode::Esc);
    assert!(!app.busy());
    app.accept(id, Ok(Reply::Data(json!({"versions":[{"revision":4}]}))));
    assert!(app.inspector.as_ref().unwrap().file.is_none());
}

#[test]
fn task_files_save_the_opened_revision_and_gate_the_digest() {
    for revision in [5, 3] {
        let mut app = ready();
        let task = json!({"id":"T1","title":"Inspect source","project":PROJECT});
        let row = json!({"name":"report.txt","task_id":"T1","source":"stored","revision":revision,"size":25,"version_count":2});
        load_files(&mut app, task, json!({"items":[row]}));
        for (width, height) in [(80, 24), (120, 40), (160, 40)] {
            let (buffer, hits) =
                render_buffer(&mut app, width, height, jiff::Timestamp::UNIX_EPOCH);
            let bars = buffer
                .content()
                .iter()
                .filter(|cell| cell.symbol() == theme::SELECTION_BAR)
                .count();
            assert_eq!(bars, 2, "{width}x{height}");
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
        assert_eq!(args["revision"], revision);
        assert_eq!(args["task"], "T1");
        assert_eq!(args["versions"], true);
        let newest = "0123456789abcdef".repeat(4);
        let older = "fedcba9876543210".repeat(4);
        let digest = if revision == 5 { &newest } else { &older };
        app.accept(
            id,
            Ok(Reply::Data(
                json!({"versions":[{"revision":5,"sha256":newest},{"revision":3,"sha256":older}]}),
            )),
        );
        let (screen, _) = render(&mut app, 80, 24);
        assert!(screen.contains("Revisions   2"), "{screen}");
        assert!(
            screen.contains(&format!("SHA-256     {digest}")),
            "{screen}"
        );
        assert!(
            !screen.contains("sha256:") && !screen.contains("r5 ·") && !screen.contains("r3 ·"),
            "{screen}"
        );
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
        for (rev, hash) in [(5, &newest), (3, &older)] {
            assert!(
                screen.contains(&format!("r{rev} · sha256:{}", &hash[..8])),
                "{screen}"
            );
        }
        press(&mut app, KeyCode::Char('s'));
        paste(&mut app, "/tmp/ori-copy.txt");
        app.submit().unwrap();
        let (_, Query::SaveCopy(args)) = app.requests.pop().unwrap() else {
            panic!("expected file transfer")
        };
        assert_eq!(args["task"], "T1");
        assert_eq!(args["name"], "report.txt");
        assert_eq!(args["revision"], revision);
        assert_eq!(args["project"], PROJECT);
    }
}

#[test]
fn open_owner_uses_the_file_list_selection_including_descendants() {
    for inspector in [true, false] {
        let mut app = ready();
        let files = json!({"items":[{"name":"one","source":"stored","revision":1,"task_id":"T1"},{"name":"two","source":"linked","revision":2,"task_id":"S1"}]});
        if inspector {
            let task = app.selected();
            load_files(&mut app, task, files);
        } else {
            press(&mut app, KeyCode::Char('6'));
            respond(&mut app, files);
        }
        press(&mut app, KeyCode::Down);
        press(&mut app, KeyCode::Char('o'));
        assert!(
            matches!(app.requests.as_slice(),[(_,Query::Task{project,id,tab:app::TaskTab::Work,..})] if project==PROJECT && id=="S1")
        );
    }
}

#[test]
fn task_file_details_name_the_file_owner_with_a_descendant_file_selected() {
    let mut app = ready();
    let task = json!({"id":"T1","title":"Inspect source","project":PROJECT});
    load_files(
        &mut app,
        task,
        json!({"items":[
            {"name":"drawings.pdf","task_id":"S1","source":"linked","revision":7}
        ]}),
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
fn technical_history_preserves_status_keys_and_note_utc() {
    let mut app = ready();
    app.open().unwrap();
    let mut event = json!({"id":1,"type":"status","recorded_at":"2026-12-17T12:03:00Z","previous_status":"in-progress","new_status":"blocked","status":"blocked"});
    respond(
        &mut app,
        json!({"record":burst_task(1),"page":{"items":[]},"work":{"history":{"events":[event]}}}),
    );
    press(&mut app, KeyCode::Home);
    press(&mut app, KeyCode::Char('i'));
    respond(&mut app, event.clone());
    let details = render(&mut app, 120, 40).0;
    for text in [
        "previous_status in-progress",
        "new_status blocked",
        "status blocked",
    ] {
        assert!(details.contains(text), "{details}");
    }
    press(&mut app, KeyCode::Esc);
    event["type"] = "note".into();
    event["text"] = "Recorded note".into();
    app.inspector_action(app::InspectorAction::Note(event))
        .unwrap();
    let details = render(&mut app, 120, 40).0;
    assert!(
        details.contains("Recorded note") && details.contains("2026-12-17T12:03:00Z"),
        "{details}"
    );
}

#[derive(Clone)]
struct EventParts {
    task: &'static str,
    text: String,
}

impl crate::client_transfer::OperationClient for EventParts {
    async fn operation(
        &self,
        name: &str,
        args: serde_json::Map<String, Value>,
    ) -> anyhow::Result<Value> {
        assert_eq!(name, "task_read");
        assert_eq!(args["project"], PROJECT);
        assert_eq!(args["task"], self.task);
        assert_eq!(args["cursor"], "detail");
        Ok(json!({"text":self.text,"eof":true}))
    }
}

#[tokio::test]
async fn event_details_load_the_selected_descendant_payload() {
    for inspector in [true, false] {
        let mut app = ready();
        let mut event = json!({"event_id":"E","type":"note","task_id":"T2","project":PROJECT,
            "recorded_at":"2026-12-17T12:03:00Z","text":"A".repeat(1024),"truncated":true,"cursor":"detail"});
        let page = json!({"items":[event],"next_cursor":"older"});
        if inspector {
            app.open().unwrap();
            respond(
                &mut app,
                json!({"record":burst_task(1),"page":{"items":[]}}),
            );
            app.inspector_action(app::InspectorAction::Tab(app::TaskTab::Timeline))
                .unwrap();
            respond(&mut app, json!({"record":burst_task(1),"page":page}));
        } else {
            press(&mut app, KeyCode::Char('3'));
            respond(&mut app, page);
        }
        assert!(app.requests.is_empty());
        press(&mut app, KeyCode::Char('i'));
        event.as_object_mut().unwrap().remove("truncated");
        event.as_object_mut().unwrap().remove("cursor");
        event["text"] = format!("{}complete", "A".repeat(1024)).into();
        event["payload"] = json!((1..=17).collect::<Vec<_>>());
        worker_reply(
            &mut app,
            EventParts {
                task: "T2",
                text: event.to_string(),
            },
        )
        .await;
        let (items, cursor) = if inspector {
            let task = app.inspector.as_ref().unwrap();
            (&task.questions, &task.next)
        } else {
            (&app.rows, &app.next)
        };
        assert_eq!(*cursor, "older");
        assert_eq!(items[0]["payload"][16], 17);
        let frame = render(&mut app, 160, 60).0;
        assert!(frame.contains("complete"), "{frame}");
    }
}

#[tokio::test]
async fn work_note_and_log_details_complete_long_entries() {
    for (tab, kind) in [(app::TaskTab::Work, "note"), (app::TaskTab::Log, "log")] {
        let mut app = ready();
        app.open().unwrap();
        let mut entry = json!({"event_id":"E","type":kind,"task_id":"T1","project":PROJECT,"text":"start","truncated":true,"cursor":"detail"});
        let page = json!({"items":[entry]});
        respond(
            &mut app,
            json!({"record":burst_task(1),"page":{"items":[]},"work":{"notes":page}}),
        );
        if tab == app::TaskTab::Log {
            app.inspector_action(app::InspectorAction::Tab(tab))
                .unwrap();
            respond(&mut app, json!({"record":burst_task(1),"page":page}));
            press(&mut app, KeyCode::Char('i'));
        } else {
            press(&mut app, KeyCode::Home);
            press(&mut app, KeyCode::Enter);
        }
        entry.as_object_mut().unwrap().remove("truncated");
        entry.as_object_mut().unwrap().remove("cursor");
        entry["text"] = format!("{}complete", "A".repeat(1024)).into();
        worker_reply(
            &mut app,
            EventParts {
                task: "T1",
                text: entry.to_string(),
            },
        )
        .await;
        let frame = render(&mut app, 160, 60).0;
        assert!(
            frame.contains("complete") && !frame.contains("truncated"),
            "{frame}"
        );
    }
}

#[tokio::test]
async fn decision_history_continuations_use_the_question_and_cancel_on_back() {
    for leave in [true, false] {
        let mut app = ready();
        app.set_view(View::Decision);
        app.loc.owner = json!({"id":"Q1","type":"decision"});
        press(&mut app, KeyCode::Char('h'));
        assert!(app.loc.view == View::History);
        respond(
            &mut app,
            json!({"events":[{"id":1,"type":"answer","reason":"a".repeat(4096),
            "continuations":[{"field":"/reason","cursor":"detail"}]}]}),
        );
        press(&mut app, KeyCode::Enter);
        assert!(app.loc.view == View::History);
        if leave {
            let held = app.requests.pop().unwrap();
            press(&mut app, KeyCode::Esc);
            app.requests.push(held);
        }
        worker_reply(
            &mut app,
            EventParts {
                task: "Q1",
                text: "suffix".into(),
            },
        )
        .await;
        assert_eq!(app.loc.view == View::HistoryEvent, !leave);
        if !leave {
            assert!(
                app.loc.owner["reason"]
                    .as_str()
                    .unwrap()
                    .ends_with("suffix")
            );
        }
    }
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
    load_files(
        &mut app,
        task,
        json!({"items":[],"next_cursor":"file-page"}),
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
        let actions = bindings::action_items(&app);
        assert!(!actions.is_empty());
        for action in [
            "Start flow",
            "Pause",
            "Store file",
            "Replace",
            "Remove file",
        ] {
            assert!(!footer_row(&footer).contains(action));
            assert!(actions.iter().all(|(b, _)| !b.label().contains(action)));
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
        !header.split_whitespace().any(|word| word == "row"),
        "{header}"
    );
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
            "work":{"links":{"items":[listed_link("T1", "T2", "block", "")]}}
        }),
    );
    press(&mut app, KeyCode::Home);
    assert!(matches!(
        app.inspector.as_ref().unwrap().selected_action(),
        Some(app::InspectorAction::Link(_))
    ));
    let hints: Vec<_> = bindings::hints(&app)
        .iter()
        .map(|hint| hint.id.spec().key)
        .collect();
    assert_eq!(
        hints,
        ["u", "→/Enter", "Tab", "s", "a", "c", "e", "←/Esc", "i", "?"]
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
        press(&mut app, KeyCode::Char('4'));
        let record = json!({"project":PROJECT,"id":"T1","title":"Inspect source","parent":null,
            "type":"task","status":"planned","revision":4,"archived":write == TaskWrite::Restore,"branch_counts":{"tasks":1},"archive":if write == TaskWrite::Restore {json!({"disposition":"completed","previous_status":"closed"})} else {Value::Null}});
        respond(&mut app, json!({"items":[record],"next_cursor":null}));
        app.requests.clear();
        press(&mut app, KeyCode::Char(key));
        let (id, scope) = take_task_write(&mut app, write);
        assert_eq!(scope, json!({"project":PROJECT,"task":"T1"}), "{key}");
        app.accept(
            id,
            Ok(write_reply(TaskWriteDetails {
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
    press(&mut app, KeyCode::Char('4'));
    respond(
        &mut app,
        json!({"items":[{"project":PROJECT,"id":"T1","title":"Inspect source","parent":null,"status":"planned","revision":4,"counts":{"links":1}}],"next_cursor":null}),
    );
    app.requests.clear();
    press(&mut app, KeyCode::Char('u'));
    respond_to_link_choices(
        &mut app,
        json!({"id":"T1","revision":5}),
        vec![listed_link("T1", "T2", "relate", "")],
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
    let edge = listed_link("T2", "T1", "future-relation", "");
    app.open().unwrap();
    respond(
        &mut app,
        json!({"record":owner,"page":{"items":[]},"work":{"links":{"items":[edge]}}}),
    );
    assert!(render(&mut app, 120, 40).0.contains("T2 · future-relation"));
    app.open_link_choices().unwrap();
    respond_to_link_choices(&mut app, owner, vec![edge]);
    assert!(render(&mut app, 120, 40).0.contains("future-relation T2"));
    let (screen, hits) = render(&mut app, 120, 40);
    assert!(
        hits.iter().any(|(r, h)| matches!(h, Hit::LinkChoice(0))
            && hit_text(&screen, *r).contains("future-relation T2")),
        "{screen}"
    );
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
    assert!(!render(&mut app, 80, 24).0.contains("Enter choose"));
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
    let payload = |record: &Value| json!({"record":task_detail(record.clone(),PROJECT),"page":{"items":[],"unavailable":[]}});
    respond(&mut app, payload(&task));
    app.retry();
    app.refresh_if_changed();
    empty_project_overview(&mut app);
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
    let (mut app, _) = selected_inspector(None);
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
    let (top, border) = after
        .lines()
        .enumerate()
        .find(|(_, line)| line.contains("┌ Actions"))
        .unwrap();
    let left = border.chars().position(|c| c == '┌').unwrap();
    let right = border.chars().position(|c| c == '┐').unwrap();
    let mut lines = 0;
    for (y, (old, new)) in before
        .lines()
        .zip(after.lines())
        .enumerate()
        .filter(|(_, (line, _))| line.contains("title"))
    {
        lines += 1;
        for (x, (a, b)) in old.chars().zip(new.chars()).enumerate() {
            if y < top || !(left..=right).contains(&x) {
                assert_eq!(a, b, "({x},{y}) {new}");
            }
        }
    }
    assert!(lines > 1);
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
        json!({"record":row,"work":{"links":{"items":[listed_link("T1", "T2", "block", "North light")]}}}),
    );
    let screen = render(&mut app, 120, 40).0;
    let mut link = screen
        .lines()
        .skip_while(|line| !line.contains("▌ T2 · Blocks"));
    assert!(
        link.nth(1)
            .is_some_and(|line| line.contains("▌   North light")),
        "{screen}"
    );
}
#[test]
fn recheck_file_columns() {
    let (mut app, _) = selected_inspector(None);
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
    let (mut app, task) = selected_inspector(Some(json!({"items":[]})));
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
    for width in [99, 160] {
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
    assert!(render(&mut app, 80, 24).0.contains("Files (3)"));
    press(&mut app, KeyCode::Char('a'));
    let screen = render(&mut app, 80, 24).0;
    assert!(screen.contains("Files (3)"), "{screen}");
}

#[test]
fn history_and_event_details_label_both_ends_of_a_rejected_closure() {
    let close = json!({"type":"updated","previous_status":"planned","new_status":"closed","patch":{"disposition":"rejected"}});
    let reopen = json!({"type":"status","previous_status":"closed","previous_disposition":"rejected","new_status":"planned"});
    assert!(app::event_detail(&close, None).starts_with("Planned → Rejected"));
    assert!(app::event_detail(&reopen, None).starts_with("Rejected → Planned"));
    let mut app = ready();
    let row = app.selected();
    app.open().unwrap();
    respond(
        &mut app,
        json!({"record":row,"work":{"history":{"events":[reopen,close]}}}),
    );
    for width in [80, 120] {
        let frame = render(&mut app, width, 40).0;
        assert!(frame.contains("✕ Rejected → ○ Planned"), "{frame}");
        assert!(frame.contains("○ Planned → ✕ Rejected"), "{frame}");
    }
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
    let (mut app, row) = selected_inspector(Some(json!({"items":[]})));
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
    events.as_array_mut().unwrap().push(
        json!({"type":"created","author":{"kind":"owner"},"recorded_at":"1970-01-01T00:00:00Z"}),
    );
    respond(
        &mut app,
        json!({"record":row,"work":{"history":{"events":events}}}),
    );
    let frame = render(&mut app, 160, 40).0;
    let short = frame
        .lines()
        .find(|line| line.contains("You") && line.contains("just now"))
        .unwrap();
    let column =
        |line: &str| unicode_width::UnicodeWidthStr::width(&line[..line.find("just now").unwrap()]);
    for phrase in [
        "finished pass lantern-pass",
        "started pass lantern-pass",
        "linked Light",
    ] {
        let line = frame.lines().find(|l| l.contains(phrase)).unwrap();
        assert!(line.contains("harbour-reviewer just now"), "{line}");
        assert_eq!(column(line), column(short), "{frame}");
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
    let mut app = recent_workspace(json!([
        {"type":"flow_await","author":{"kind":"owner"},"task_id":"T1","title":"Inspect lamp"}
    ]));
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
        (
            Some(1),
            Some("2026-12-20T00:00:00Z"),
            "1 round, due 20 Dec 2026",
        ),
        (Some(1), None, "1 round "),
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
        let hint = screen.find("i info").expect("missing i info");
        if count == 50 {
            assert!(hint < screen.find("↓ more: History").unwrap());
        }
        assert_history_roles(
            &mut app,
            &[
                ("i info", theme::Role::Text, true),
                ("info", theme::Role::Muted, false),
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
    assert!(screen.contains("i info"));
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
    let hint = screen.lines().find(|l| l.contains("i info")).unwrap();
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
            .any(|l| l.contains("History") && l.contains("i info")),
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
    assert!(screen.contains("T2 · Relates to"), "{screen}");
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
            text.contains("Decisions (3)")
                && text.contains("Files (2)")
                && text.contains("2 in this branch")
                && text.find("Open decisions").unwrap() < text.find("Subtasks").unwrap(),
            "{text}"
        );
        app.inspector.as_mut().unwrap().next = json!("cursor");
        let text = render(&mut app, w, h).0;
        assert!(text.contains("2 in this branch") && !text.contains("Decisions (3+)"));
        app.inspector_action(app::InspectorAction::Tab(app::TaskTab::Decisions))
            .unwrap();
        respond(
            &mut app,
            json!({"record":record,"page":{"items":[decisions[0], decisions[1], {"id":"Q3","title":"Done","resolution":"answered","parent":"T1"}]}}),
        );
        let text = render(&mut app, w, h).0;
        assert!(
            text.contains("Decisions (3)") && text.contains("Answered"),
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
            text.contains("Decisions (3)")
                && text.contains("Files (2)")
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
    assert_eq!(frame.matches('▌').count(), 5, "{frame}");
    let text = frame
        .replace('▌', " ")
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ");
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
    assert_eq!(frame.matches('▌').count(), 3, "{frame}");
    let text = frame
        .replace('▌', " ")
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ");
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
                "links":{"items":[listed_link("T1", "T3", "relate", "Signal")]}}}),
    );
    let screen = render(&mut app, 160, 40).0;
    assert!(
        screen.lines().any(|line| line
            .split_once('│')
            .is_some_and(|(_, right)| right.contains("History"))),
        "{screen}"
    );
    assert!(screen.contains("▌Q1        Choose"), "{screen}");
    for label in ["▌T2", "▌ T3 · Relates to"] {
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

fn rendered_tabs(app: &mut App) -> impl Fn(app::TaskTab) -> String + use<> {
    let (screen, hits) = render(app, 140, 40);
    move |tab| {
        let (rect, _) = hits
            .iter()
            .find(
                |(_, hit)| matches!(hit, Hit::Inspector(app::InspectorAction::Tab(t)) if *t == tab),
            )
            .expect("inspector tab");
        hit_text(&screen, *rect).trim().to_owned()
    }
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
        let label = rendered_tabs(&mut app);
        assert_eq!(label(Decisions), "Decisions (1)");
        assert_eq!(label(Files), "Files (5)");
        assert_eq!(label(Log), "Log (4)");
        if tab == Files {
            let screen = render(&mut app, 120, 40).0;
            let footer = footer_row(&screen);
            assert!(
                footer.contains("Enter open") && !footer.contains("i info"),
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
        "work":{"notes":{"items":[{"text":"Earlier"},{"text":"Latest"}]}},"page":{"items":[{"id":"Q1","title":"Choose"}]}}),
    );
    let inspector = app.inspector.as_ref().unwrap();
    let notes = &app.inspector.as_ref().unwrap().work["notes"]["items"];
    assert_eq!(notes.as_array().unwrap().len(), 2);
    assert_eq!(notes[0]["text"], "Earlier");
    assert!(
        matches!(inspector.selected_action(), Some(app::InspectorAction::Decision(row)) if row["id"]=="Q1")
    );
    assert!(render(&mut app, 80, 40).0.contains("▌Q1        Choose"));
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
    let label = rendered_tabs(&mut app);
    assert_eq!(label(app::TaskTab::Decisions), "Decisions (7)");
    assert_eq!(label(app::TaskTab::Files), "Files (8)");
}

#[test]
fn live_subtask_link() {
    let mut app = ready();
    let mut record = app.selected();
    record["counts"]["links"] = json!(1);
    app.open().unwrap();
    respond(
        &mut app,
        json!({"record":record,"work":{"children":{"items":[{"id":"T2","title":"Child"}]},"links":{"items":[listed_link("T1", "T2", "block", "")]}}}),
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
            .any(|line| line.contains("History") && line.contains("i info")),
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
    for (marker, text) in [
        ("[PASS STARTED]", "First inspection"),
        ("[WAITED]", "Proceed?"),
        ("[WAIT]", "Approve?"),
        ("[LIVE]", "Check again"),
    ] {
        assert!(
            screen.lines().any(|row| row
                .split_once(marker)
                .is_some_and(|(_, tail)| tail.trim_start().starts_with(text))),
            "{marker} {text}\n{screen}"
        );
    }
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
        let (mut app, record) = selected_inspector(None);
        for key in keys {
            press(&mut app, KeyCode::Char(*key));
        }
        assert!(
            matches!(app.requests.as_slice(),[(_,Query::TaskWriteDetails{scope,..})] if scope["task"]=="T1" && scope["project"]==PROJECT)
        );
        respond_to_task_write(
            &mut app,
            form::TaskWrite::Link,
            TaskWriteDetails {
                record,
                ..Default::default()
            },
        );
        let Mode::Form(form) = &app.mode else {
            panic!("expected Link form")
        };
        let task = form.task.as_ref().unwrap();
        assert!(task.write == form::TaskWrite::Link);
        assert_eq!(task.record["id"], "T1");
        assert_eq!(task.record["project"], PROJECT);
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
        for (frame, glyph) in crate::presentation::SPIN_FRAMES.iter().enumerate() {
            let line = state_line(&mut app, frame as u64);
            assert!(
                line.split_once("STATE: ").unwrap().1.starts_with(*glyph),
                "{line}"
            );
        }
        assert!(app.animated_on_screen);
    }

    #[test]
    fn a_waiting_flow_glows_in_the_state_line() {
        let mut app = flow_tab("waiting");
        let colour_at = |app: &mut App, frame: u64| {
            app.animation = Animation::at_frame(frame);
            let (buffer, _) = render_buffer(app, 120, 40, jiff::Timestamp::UNIX_EPOCH);
            let (x, y) = (0..40)
                .find_map(|y| {
                    let line = (0..120)
                        .map(|x| buffer[(x, y)].symbol())
                        .collect::<String>();
                    if !line.contains("STATE: ◐ Waiting") {
                        return None;
                    }
                    (0..120)
                        .find(|x| {
                            line.chars()
                                .take(usize::from(*x))
                                .collect::<String>()
                                .ends_with("STATE: ")
                                && buffer[(*x, y)].symbol() == "◐"
                                && buffer[(x + 1, y)].symbol() == " "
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
        assert!(app.animated_on_screen);
    }
}

#[test]
fn task_count_labels() {
    for (n, descendants, submit, moved) in [
        (0, "Move T1", "move 1 task", "Moved 1 task to Beta"),
        (1, "1 descendant", "move 2 tasks", "Moved 1 task to Beta"),
        (2, "2 descendants", "move 3 tasks", "Moved 2 tasks to Beta"),
    ] {
        let mut app = ready();
        let record = json!({"project":PROJECT,"id":"T1","title":"Inspect source","revision":4,"branch_counts":{"tasks":n+1},"notes":vec![json!({"text":"Note"});n]});
        app.open().unwrap();
        respond(&mut app, json!({"record":record,"page":{"items":[]}}));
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
            mapping: vec![("T1".into(), "B1".into(), "Task".into()); n.max(1)],
            scroll: 0,
        });
        app.set_layer(Layer::MoveResult, true);
        assert!(render(&mut app, 120, 36).0.contains(moved));
    }
}

#[test]
fn move_result_preserves_complete_ids_and_scrolls_up_from_last_page() {
    let mut app = ready();
    app.move_result = Some(form::MoveResult {
        project: "/work/Beta".into(),
        source: PROJECT.into(),
        id: "ABCDEF-T-10".into(),
        mapping: (10..=89)
            .map(|n| {
                (
                    format!("FROMXX-T-{n}"),
                    format!("ABCDEF-T-{n}"),
                    "Same title".to_owned(),
                )
            })
            .collect(),
        scroll: 0,
    });
    app.set_layer(Layer::MoveResult, true);
    for (width, height) in [(80, 24), (160, 40)] {
        press(&mut app, KeyCode::End);
        let screen = render(&mut app, width, height).0;
        press(&mut app, KeyCode::Up);
        let previous = render(&mut app, width, height).0;
        assert_ne!(screen, previous);
        assert!(
            screen.contains("FROMXX-T-89") && screen.contains("ABCDEF-T-89"),
            "{screen}"
        );
        assert!(
            !previous.contains("ABCDEF-T-89") && previous.contains("ABCDEF-T-88"),
            "{previous}"
        );
    }
}

#[test]
fn more_in_decisions_row_is_navigable_and_opens_decisions_tab() {
    let mut app = ready();
    let mut row = app.selected();
    row["branch_counts"]["open_decisions"] = json!(4);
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
    let (screen, hits) = render(&mut app, 140, 40);
    let rect = hits
        .iter()
        .find(|(_, h)| matches!(h,Hit::InspectorIndex(i) if *i==index))
        .unwrap()
        .0;
    assert!(
        hit_text(&screen, rect).contains("1 more in Decisions"),
        "{screen}"
    );
    mouse(
        &mut app,
        &hits,
        rect,
        MouseEventKind::Down(MouseButton::Left),
    );
    assert_eq!(app.inspector.as_ref().unwrap().tab, app::TaskTab::Decisions);
}

#[test]
fn the_work_tab_excerpt_of_open_decisions_is_not_paged() {
    let mut app = ready();
    let mut row = app.selected();
    row["branch_counts"]["open_decisions"] = json!(20);
    app.open().unwrap();
    let decisions = (1..=16)
        .map(|n| json!({"id":format!("Q{n}"),"title":format!("Decision {n}"),"type":"decision"}))
        .collect::<Vec<_>>();
    respond(
        &mut app,
        json!({"record":row,"page":{"items":decisions,"next_cursor":"c"}}),
    );
    let (screen, _) = render(&mut app, 140, 40);
    assert!(
        screen.contains("Decision 3") && !screen.contains("Decision 4"),
        "{screen}"
    );
    assert!(
        screen.contains("17 more in Decisions") && !screen.contains("Load more"),
        "{screen}"
    );
    press(&mut app, KeyCode::Char(']'));
    assert!(app.requests.is_empty());

    let mut app = ready();
    let mut row = app.selected();
    row["branch_counts"]["open_decisions"] = json!(1);
    app.open().unwrap();
    respond(
        &mut app,
        json!({"record":row,"page":{"items":[
            {"id":"Q1","title":"Done","resolution":"answered"},
            {"id":"Q2","title":"Pending","resolution":"open"}
        ],"next_cursor":"c"}}),
    );
    let screen = render(&mut app, 140, 40).0;
    assert!(
        screen.contains("Pending") && !screen.to_lowercase().contains("more in decisions"),
        "{screen}"
    );
}

#[test]
fn inspector_sections_offer_one_click_paging() {
    use app::TaskTab::*;
    use service::TaskList;
    for (tab, section, list) in [
        (Work, "children", TaskList::Children),
        (Work, "links", TaskList::Links),
        (Work, "history", TaskList::History),
        (Work, "notes", TaskList::Notes),
        (Log, "", TaskList::Log),
        (Flow, "", TaskList::FlowEvents),
        (Files, "", TaskList::Files),
        (Decisions, "", TaskList::Decisions),
        (Timeline, "", TaskList::Timeline),
    ] {
        for (stale, by_key) in [(true, false), (false, false), (false, true)] {
            let mut app = ready();
            let record = app.selected();
            app.open().unwrap();
            let item = |n| {
                if section == "links" {
                    listed_link("T1", format!("T{n}"), "block", "row")
                } else {
                    json!({"id":format!("T{n}"),"title":"row","type":"note","text":"example","event_id":format!("E{n}"),"recorded_at":"2026-01-01T00:00:00Z","name":format!("file{n}")})
                }
            };
            let page = |n, next: Option<&str>| {
                if section == "history" {
                    json!({"events":[{"id":n,"event_id":format!("E{n}"),"type":"note","text":"history"}],"next_cursor":next})
                } else {
                    json!({"items":[item(n)],"next_cursor":next})
                }
            };
            let mut data = json!({"record":record,"page":{"items":[]},"work":{},"flow":{"state":"running","open_passes":[]}});
            if tab == Work {
                data["work"][section] = page(2, Some("c"));
            } else {
                data["page"] = page(2, Some("c"));
            }
            respond(&mut app, data.clone());
            if tab != Work {
                app.inspector_action(app::InspectorAction::Tab(tab))
                    .unwrap();
                respond(&mut app, data.clone());
            }
            let (screen, hits) = render(&mut app, 140, 42);
            let index = app
                .inspector
                .as_ref()
                .unwrap()
                .actions()
                .position(|a| matches!(a, app::InspectorAction::More(..)))
                .unwrap_or_else(|| panic!("{section} {tab:?} {screen}"));
            assert!(
                screen.contains("Load more") && footer_row(&screen).contains("] load more"),
                "{section} {tab:?} {screen}"
            );
            let (_, hit) = hits
                .into_iter()
                .find(|(_, hit)| matches!(hit,Hit::InspectorIndex(i) if *i==index))
                .unwrap();
            let check_page = |app: &App| {
                assert!(
                    matches!(app.requests.as_slice(),[(_, Query::TaskPage{project,id,list:requested,cursor,..})] if project==PROJECT && id=="T1" && *requested==list && cursor=="c"),
                    "{list:?}"
                )
            };
            if by_key {
                press(&mut app, KeyCode::Char(']'));
            } else if stale {
                handle_hit(&mut app, hit).unwrap();
                check_page(&app);
                let (id, _) = app.requests.pop().unwrap();
                app.accept(id, Err(service_failure("cursor_stale", "changed")));
                assert!(app.list_page().unwrap().more(), "{section} {tab:?}");
                respond(&mut app, data);
            } else {
                let task = app.inspector.as_mut().unwrap();
                task.index = index;
                press(&mut app, KeyCode::Enter);
            }
            assert!(
                matches!(app.requests.last(),Some((_,Query::TaskPage{cursor,..})) if cursor=="c")
            );
            check_page(&app);
            respond(&mut app, page(3, None));
            let task = app.inspector.as_ref().unwrap();
            let rows = if tab == Work {
                let key = if section == "history" {
                    "events"
                } else {
                    "items"
                };
                task.work[section][key].as_array().unwrap()
            } else {
                &task.questions
            };
            assert_eq!(rows.len(), 2, "{list:?}");
            for (row, n) in rows.iter().zip([2, 3]) {
                if section == "links" {
                    assert_eq!(row["peer"]["id"], format!("T{n}"));
                } else {
                    assert_eq!(row["event_id"], format!("E{n}"), "{list:?}");
                }
            }
            if by_key {
                assert_eq!(task.index, usize::from(tab == Flow), "{tab:?} {section}");
            } else if tab == Flow {
                assert!(
                    matches!(task.selected_action(),Some(app::InspectorAction::History(row)) if row["event_id"]=="E3")
                );
            } else {
                assert_eq!(task.index, index);
            }
            assert!(task.page_entry().is_none());
        }
    }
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
    let y = screen
        .lines()
        .position(|line| line.trim() == continuation)
        .unwrap();
    let line = screen.lines().nth(y).unwrap();
    let x = unicode_width::UnicodeWidthStr::width(&line[..line.find(&continuation).unwrap()]);
    let theme = theme::Theme::Light;
    let buffer = render_buffer_with_theme(&mut app, 40, 30, jiff::Timestamp::UNIX_EPOCH, theme).0;
    for col in x..x + continuation.len() {
        let cell = &buffer[(col as u16, y as u16)];
        assert_eq!(cell.symbol(), "a");
        assert_eq!(Some(cell.fg), theme.palette().style(theme::Role::Ident).fg);
    }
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

#[test]
fn log_selection_covers_the_wrapped_body_and_pin_only_for_the_active_entry() {
    let (mut app, _) = selected_inspector(None);
    let task = app.inspector.as_mut().unwrap();
    task.tab = app::TaskTab::Log;
    task.questions = vec![
        json!({"event_id":"E1","type":"log","task_id":"T1","text":"Checked ".repeat(16),
            "recorded_at":"1970-01-01T00:00:00Z","author":{"kind":"owner"},"artifact":{"name":"report.txt"}}),
        json!({"event_id":"E2","type":"log","task_id":"T1","text":"Approved",
            "recorded_at":"1970-01-01T00:01:00Z","author":{"kind":"owner"}}),
    ];
    for selected in [0, 1] {
        let (screen, hits) = render(&mut app, 80, 24);
        let lines: Vec<_> = screen.lines().collect();
        let start = |i| {
            hits.iter()
                .find_map(|(r, hit)| {
                    matches!(hit, Hit::InspectorIndex(j) if i == *j).then_some(usize::from(r.y))
                })
                .unwrap()
        };
        let first = start(0);
        let second = start(1);
        assert!(lines[first + 2].contains("Checked"), "{screen}");
        assert!(
            lines[second - 2].contains("Pinned file  report.txt"),
            "{screen}"
        );
        assert!(lines[second + 1].contains("Approved"), "{screen}");
        let marked = if selected == 0 {
            first..second - 1
        } else {
            second..second + 2
        };
        for (y, line) in lines.iter().enumerate() {
            assert_eq!(
                line.contains(theme::SELECTION_BAR),
                marked.contains(&y),
                "row {y}\n{screen}"
            );
        }
        if selected == 0 {
            press(&mut app, KeyCode::Down);
        } else {
            for y in [first + 1, second - 2] {
                let cell = Rect::new(4, y as u16, 1, 1);
                mouse(
                    &mut app,
                    &hits,
                    cell,
                    MouseEventKind::Down(MouseButton::Left),
                );
                let task = app.inspector.as_ref().unwrap();
                assert_eq!((task.tab, task.index), (app::TaskTab::Log, 0));
                assert!(task.event_detail.is_none());
            }
        }
    }
}

#[test]
fn work_links_and_notes_select_each_visible_line() {
    let title = format!("Signal {} last", "灯".repeat(70));
    let (mut app, _) = selected_inspector(Some(json!({"items":[]})));
    app.inspector.as_mut().unwrap().work = json!({
        "links":{"items":[listed_link("T2", "T1", "block", &title)]},
        "notes":{"items":[
            {"event_id":"N1","author":{"kind":"owner"},"recorded_at":"1969-12-31T23:56:00Z",
             "text":"First line\n\nFinal line"},
            {"event_id":"N2","text":"Neighbour"}
        ],"next_cursor":"more"}
    });
    for width in [51, 52, 160] {
        press(&mut app, KeyCode::Home);
        let (links, hits) = render(&mut app, width, 40);
        let rect = |hits: &Hits, index| {
            hits.iter()
                .find_map(|(rect, hit)| {
                    matches!(hit, Hit::InspectorIndex(i) if *i == index).then_some(*rect)
                })
                .unwrap()
        };
        let link = rect(&hits, 0);
        let note = rect(&hits, 1);
        let indent = if width == 51 { "  " } else { "   " };
        assert!(links.contains("▌ T2 · Blocked by"), "{links}");
        assert!(links.contains(&format!("▌{indent}Signal")), "{links}");
        assert_eq!(links.matches('灯').count(), 70, "{links}");
        assert!(links.contains("last") && link.height > 3, "{links}");
        assert_eq!(
            links.matches('▌').count(),
            usize::from(link.height),
            "{links}"
        );
        for theme in THEMES {
            let (buffer, _) =
                render_buffer_with_theme(&mut app, width, 40, jiff::Timestamp::UNIX_EPOCH, theme);
            assert_record_selection(&buffer, theme, link);
        }
        let click = Rect::new(note.x, note.bottom() - 1, 1, 1);
        mouse(
            &mut app,
            &hits,
            click,
            MouseEventKind::Down(MouseButton::Left),
        );
        let (notes, hits) = render(&mut app, width, 40);
        assert_eq!(rect(&hits, 0), link);
        assert_eq!(rect(&hits, 1), note);
        assert_eq!(note.height, 4, "{notes}");
        assert_eq!(notes.matches('▌').count(), 4, "{notes}");
        for theme in THEMES {
            let (buffer, _) =
                render_buffer_with_theme(&mut app, width, 40, jiff::Timestamp::UNIX_EPOCH, theme);
            assert_record_selection(&buffer, theme, note);
        }
        let header = hit_text(&notes, Rect { height: 1, ..note });
        if width == 51 {
            assert_eq!(header.trim_end(), "▌ You · 4m");
        } else {
            assert!(
                header.starts_with("▌ You  ") && header.ends_with("4 min ago"),
                "{header}"
            );
        }
        for line in ["First line", "Final line"] {
            assert!(notes.contains(&format!("▌{indent}{line}")), "{notes}");
        }
        assert!(
            notes.contains("Neighbour") && notes.contains("Load more"),
            "{notes}"
        );
        let click = Rect::new(link.right() - 1, link.bottom() - 1, 1, 1);
        mouse(
            &mut app,
            &hits,
            click,
            MouseEventKind::Down(MouseButton::Left),
        );
        assert_eq!(app.inspector.as_ref().unwrap().index, 0);
        assert!(app.requests.is_empty());
    }
}

#[test]
fn wrapped_revision_selects_its_own_lines_only() {
    let mut app = one_revision();
    app.loc.owner["versions"][0]["author"] = json!({"agent":"Analyst ".repeat(10)});
    app.select_revision(0);
    let (screen, hits) = render(&mut app, 48, 32);
    let rect = hits
        .iter()
        .find(|(_, hit)| matches!(hit, Hit::Revision(0)))
        .unwrap()
        .0;
    assert!(rect.height > 1 && screen.contains("Load more"), "{screen}");
    for theme in THEMES {
        let (buffer, _) =
            render_buffer_with_theme(&mut app, 48, 32, jiff::Timestamp::UNIX_EPOCH, theme);
        assert_record_selection(&buffer, theme, rect);
    }
}

#[test]
fn only_truncated_work_notes_mark_the_end_of_the_preview() {
    let body = (0..25)
        .map(|i| format!("Line-{i:02} {}", "The quick brown fox. ".repeat(4)))
        .collect::<Vec<_>>()
        .join("\n");
    let preview = &body[..1024];
    assert!(preview.ends_with("\nL"));
    let (mut app, _) = selected_inspector(Some(json!({"items":[]})));
    let task = app.inspector.as_mut().unwrap();
    task.work = json!({"notes":{"items":[{"event_id":"N","text":preview,"truncated":true,"cursor":"more"}]}});
    press(&mut app, KeyCode::End);
    let screen = render(&mut app, 80, 24).0;
    assert!(
        screen.contains("fox.…") && !screen.contains("▌   L "),
        "{screen}"
    );
    for truncated in [false, true] {
        let token = "e\u{301}".repeat(341) + "Z";
        let note = &mut app.inspector.as_mut().unwrap().work["notes"]["items"][0];
        note["text"] = token.into();
        note["truncated"] = truncated.into();
        let screen = render(&mut app, 120, 40).0;
        assert_eq!(screen.matches("e\u{301}").count(), 341, "{screen}");
        assert!(
            screen.contains(if truncated { "Z… " } else { "Z " }),
            "{screen}"
        );
    }
    assert!(app.requests.is_empty());
}

#[test]
fn loading_a_tall_work_note_reveals_its_author() {
    for (width, shift) in [(160, 1), (80, 0)] {
        for key in [KeyCode::Enter, KeyCode::Char(']')] {
            let mut app = ready();
            let record = app.selected();
            let notes = (0..16)
                .map(|n| json!({"event_id":format!("N{n}"),"text":"Short note"}))
                .collect::<Vec<_>>();
            app.open().unwrap();
            respond(
                &mut app,
                json!({"record":record,"work":{"notes":{"items":notes,"next_cursor":"next"}}}),
            );
            press(&mut app, KeyCode::End);
            let screen = render(&mut app, width, 24).0;
            assert!(
                screen.contains("▌Load more") && app.inspector.as_ref().unwrap().scroll > 0,
                "{screen}"
            );
            let before = app.inspector.as_ref().unwrap().scroll;
            press(&mut app, key);
            respond(
                &mut app,
                json!({"items":[{"event_id":"N16","type":"note","author":{"agent":"Reviewer"},"text":"Long note\n".repeat(36)}]}),
            );
            let screen = render(&mut app, width, 24).0;
            let task = app.inspector.as_ref().unwrap();
            assert!(
                matches!(task.selected_action(), Some(app::InspectorAction::Note(note)) if note["event_id"] == "N16")
            );
            assert!(screen.contains("▌ Reviewer"), "{width} {key:?}\n{screen}");
            assert_eq!(task.scroll, before + shift, "{screen}");
            press(&mut app, KeyCode::Down);
            let screen = render(&mut app, width, 24).0;
            assert!(screen.contains("▌   Long note"), "{screen}");
            assert_eq!(app.inspector.as_ref().unwrap().scroll, before + shift + 1);
            assert!(app.requests.is_empty());
        }
    }
}

#[test]
fn resizing_a_tall_work_note_keeps_its_offset_after_a_wrapped_link() {
    let (mut app, _) = selected_inspector(Some(json!({"items":[]})));
    let title = "Inspect the shutter and verify the lantern remains visible around the west headland and across the estuary.";
    let body = (0..52)
        .map(|n| format!("Record line {n:02}"))
        .collect::<Vec<_>>()
        .join("\n");
    app.inspector.as_mut().unwrap().work = json!({
        "links":{"items":[listed_link("T1","LIGHTHOUSE08-T-2","relate",title)]},
        "notes":{"items":[{"event_id":"N","author":{"agent":"Marina"},"text":body}],"next_cursor":"more"}
    });
    let check = |app: &mut App, width, height, expected: &str| {
        let screen = render(app, width, height).0;
        let first = screen.lines().find(|line| line.contains('▌')).unwrap();
        assert!(first.contains(expected), "{expected}\n{screen}");
    };
    check(&mut app, 28, 38, "LIGHTHOUSE08-T-2");
    press(&mut app, KeyCode::Down);
    check(&mut app, 28, 38, "Marina");
    check(&mut app, 52, 30, "Marina");
    press(&mut app, KeyCode::Up);
    check(&mut app, 52, 30, "LIGHTHOUSE08-T-2");
    press(&mut app, KeyCode::Down);
    check(&mut app, 52, 30, "Marina");
    press(&mut app, KeyCode::Down);
    check(&mut app, 52, 30, "Record line 00");
    check(&mut app, 28, 38, "Record line 00");
    press(&mut app, KeyCode::Down);
    check(&mut app, 28, 38, "Record line 01");
    check(&mut app, 160, 30, "Record line 01");
    press(&mut app, KeyCode::PageDown);
    check(&mut app, 160, 30, "Record line 11");
    check(&mut app, 28, 38, "Record line 11");
    press(&mut app, KeyCode::Char(']'));
    respond(
        &mut app,
        json!({"items":[{"event_id":"N2","type":"note","author":{"agent":"Claire"},"text":"Next note\n".repeat(10)}]}),
    );
    check(&mut app, 28, 38, "Record line 11");
    let screen = render(&mut app, 52, 56).0;
    assert!(screen.contains("▌   Record line 06"), "{screen}");
    assert!(screen.contains("▌   Record line 51"), "{screen}");
    assert!(!screen.contains("▌ Marina"), "{screen}");
    assert!(!screen.contains("Claire"), "{screen}");
    press(&mut app, KeyCode::PageDown);
    check(&mut app, 52, 56, "Record line 16");
    assert!(app.requests.is_empty());
}

#[test]
fn resizing_work_keeps_a_clipped_selection_visible() {
    let (mut app, _) = selected_inspector(Some(json!({"items":[]})));
    let mut notes = vec![
        json!({"event_id":"N1","text":"Lead record"}),
        json!({"event_id":"N2","text":"Selected line ".repeat(120)}),
    ];
    notes.extend((3..=16).map(|n| json!({"event_id":format!("N{n}"),"text":"Tail record"})));
    app.inspector.as_mut().unwrap().work = json!({"notes":{"items":notes,"next_cursor":"next"}});
    render(&mut app, 51, 20);
    for _ in 0..30 {
        press(&mut app, KeyCode::Down);
        render(&mut app, 51, 20);
    }
    let before = app.inspector.as_ref().unwrap().scroll;
    press(&mut app, KeyCode::Char(']'));
    respond(
        &mut app,
        json!({"items":[{"event_id":"N17","type":"note","text":"Another note"}]}),
    );
    render(&mut app, 51, 20);
    assert_eq!(app.inspector.as_ref().unwrap().scroll, before);
    for width in [51, 136, 160, 52] {
        let (screen, _) = render(&mut app, width, 20);
        assert_eq!(app.inspector.as_ref().unwrap().index, 1);
        assert!(
            screen
                .lines()
                .any(|line| line.contains('▌') && line.contains("Selected")),
            "{screen}"
        );
        assert!(app.requests.is_empty());
    }
}

#[test]
fn tall_work_notes_scroll_before_changing_selection() {
    let body = (0..36).map(|i| format!("Panel {i:02}")).collect::<Vec<_>>();
    for width in [80, 160] {
        for next in ["note", "more", "history"] {
            let (mut app, _) = selected_inspector(Some(json!({"items":[]})));
            let task = app.inspector.as_mut().unwrap();
            task.work = json!({"notes":{"items":[
                {"event_id":"N1","text":"Lead record"},
                {"event_id":"N2","text":body.join("\n"),"author":{"agent":"Reviewer"}}
            ]}});
            if next == "more" {
                task.work["notes"]["next_cursor"] = json!("next");
            } else if next == "history" {
                task.work["history"] =
                    json!({"events":[{"type":"created","author":{"kind":"owner"}}]});
            } else {
                task.work["notes"]["items"]
                    .as_array_mut()
                    .unwrap()
                    .push(json!({"event_id":"N3","text":"Tail record"}));
            }
            render(&mut app, width, 24);
            for (key, target, start, end) in [
                (KeyCode::Down, 2, "Reviewer", "Panel 35"),
                (KeyCode::Up, 0, "Panel 35", "Reviewer"),
            ] {
                press(&mut app, key);
                let mut screen = render(&mut app, width, 24).0;
                assert!(screen.contains(start) && !screen.contains(end), "{screen}");
                let mut seen = vec![false; body.len()];
                for _ in 0..=body.len() {
                    for (i, line) in body.iter().enumerate() {
                        seen[i] |= screen.lines().any(|s| s.contains('▌') && s.contains(line));
                    }
                    if screen.contains(end) {
                        break;
                    }
                    let before = app.inspector.as_ref().unwrap().scroll;
                    press(&mut app, key);
                    screen = render(&mut app, width, 24).0;
                    let task = app.inspector.as_ref().unwrap();
                    assert_eq!(task.index, 1, "{key:?}\n{screen}");
                    assert_eq!(task.scroll.abs_diff(before), 1, "{key:?}\n{screen}");
                }
                assert!(screen.contains(end) && seen.iter().all(|v| *v), "{screen}");
                press(&mut app, key);
                let screen = render(&mut app, width, 24).0;
                assert_eq!(app.inspector.as_ref().unwrap().index, target, "{screen}");
                assert!(app.requests.is_empty());
            }
        }
    }
}

#[test]
fn tall_log_scrolls_before_moving_to_the_next_or_previous_record() {
    let body = (0..36).map(|i| format!("Panel {i:02}")).collect::<Vec<_>>();
    for more in [false, true] {
        let (mut app, _) = selected_inspector(None);
        let task = app.inspector.as_mut().unwrap();
        task.tab = app::TaskTab::Log;
        task.questions = vec![
            json!({"event_id":"E1","type":"log","text":"Lead record"}),
            json!({"event_id":"E2","type":"log","text":body.join("\n"),
                "recorded_at":"1970-01-01T00:01:00Z","author":{"kind":"owner"},"artifact":{"name":"report.txt"}}),
        ];
        if more {
            task.next = json!("next");
        } else {
            task.questions
                .push(json!({"event_id":"E3","type":"log","text":"Tail record"}));
        }
        render(&mut app, 80, 24);
        for (key, target) in [(KeyCode::Down, 2), (KeyCode::Up, 0)] {
            press(&mut app, key);
            let mut screen = render(&mut app, 80, 24).0;
            let heading = "▌00:01  You";
            let pin = "▌Pinned file  report.txt";
            let (start, end) = if key == KeyCode::Down {
                (heading, pin)
            } else {
                (pin, heading)
            };
            assert!(screen.contains(start) && !screen.contains(end), "{screen}");
            let mut seen = vec![false; body.len()];
            for _ in 0..body.len() + 2 {
                for (i, line) in body.iter().enumerate() {
                    seen[i] |= screen.contains(&format!("▌{line}"));
                }
                if screen.contains(end) {
                    break;
                }
                let before = app.inspector.as_ref().unwrap().scroll;
                press(&mut app, key);
                screen = render(&mut app, 80, 24).0;
                let task = app.inspector.as_ref().unwrap();
                assert_eq!(task.index, 1, "{key:?}\n{screen}");
                assert_eq!(task.scroll.abs_diff(before), 1, "{key:?}\n{screen}");
            }
            assert!(screen.contains(end) && seen.iter().all(|v| *v), "{screen}");
            press(&mut app, key);
            let screen = render(&mut app, 80, 24).0;
            assert_eq!(app.inspector.as_ref().unwrap().index, target, "{screen}");
            assert!(app.requests.is_empty());
        }
        for (key, index) in [
            (KeyCode::Down, 1),
            (KeyCode::PageDown, 1),
            (KeyCode::PageUp, 1),
            (KeyCode::End, 2),
            (KeyCode::Home, 0),
        ] {
            let before = app.inspector.as_ref().unwrap().scroll;
            press(&mut app, key);
            let screen = render(&mut app, 80, 24).0;
            let task = app.inspector.as_ref().unwrap();
            assert_eq!(task.index, index, "{key:?}\n{screen}");
            if matches!(key, KeyCode::PageDown | KeyCode::PageUp) {
                assert_eq!(task.scroll.abs_diff(before), 10, "{key:?}\n{screen}");
            }
            assert!(app.requests.is_empty());
        }
    }
}

#[test]
fn log_selection_follows_the_visible_body_after_scrolling_past_the_heading() {
    let (mut app, _) = selected_inspector(None);
    let task = app.inspector.as_mut().unwrap();
    task.tab = app::TaskTab::Log;
    task.questions = vec![
        json!({"event_id":"E1","type":"log","task_id":"T1","text":"Checked\n".repeat(25),
        "recorded_at":"1970-01-01T00:00:00Z","author":{"kind":"owner"}}),
    ];
    render(&mut app, 80, 24);
    press(&mut app, KeyCode::Down);
    press(&mut app, KeyCode::Down);
    let (screen, _) = render(&mut app, 80, 24);
    assert!(
        !screen.contains("00:00  You") && screen.contains("Checked"),
        "{screen}"
    );
    assert_eq!(
        screen.matches("▌Checked").count(),
        screen.matches("Checked").count(),
        "{screen}"
    );
}

#[test]
fn a_log_entry_offers_no_open_hint() {
    let mut app = ready();
    let record = app.selected();
    app.open().unwrap();
    respond(&mut app, json!({"record":record,"work":{}}));
    let task = app.inspector.as_mut().unwrap();
    task.tab = app::TaskTab::Log;
    task.index = 0;
    task.questions = vec![
        json!({"event_id":"E1","type":"log","task_id":"T1","text":"Checked",
            "recorded_at":"1970-01-01T00:00:00Z","author":{"kind":"owner"}}),
    ];
    let footer = footer_row(&render(&mut app, 120, 24).0).to_owned();
    assert!(footer.contains("Tab next tab"), "{footer}");
    assert!(!footer.contains("Enter open"), "{footer}");
}

#[test]
fn enter_on_an_inspector_load_more_row_is_named_load_more() {
    use app::TaskTab::*;
    for (tab, section) in [(Work, "children"), (Files, ""), (Decisions, "")] {
        let mut app = ready();
        let record = app.selected();
        app.open().unwrap();
        let page = json!({"items":[{"id":"T2","title":"row","name":"file","type":"task"}],"next_cursor":"c"});
        let mut data = json!({"record":record,"page":{"items":[]},"work":{}});
        if tab == Work {
            data["work"][section] = page.clone();
        } else {
            data["page"] = page.clone();
        }
        respond(&mut app, data.clone());
        if tab != Work {
            app.inspector_action(app::InspectorAction::Tab(tab))
                .unwrap();
            respond(&mut app, data);
        }
        press(&mut app, KeyCode::Down);
        let task = app.inspector.as_ref().unwrap();
        assert!(
            matches!(task.selected_action(), Some(app::InspectorAction::More(..))),
            "{tab:?}"
        );
        let footer = footer_row(&render(&mut app, 160, 40).0).to_owned();
        assert!(
            footer.contains("Enter load more")
                && footer.contains("] load more")
                && !footer.contains("open"),
            "{tab:?} {footer}"
        );
        press(&mut app, KeyCode::Enter);
        let footer = footer_row(&render(&mut app, 160, 40).0).to_owned();
        assert!(
            !footer.contains("load more") && !footer.contains("Enter open"),
            "{tab:?} {footer}"
        );
    }
}

fn assert_children_page(app: &App) {
    assert!(
        matches!(app.requests.as_slice(),[(_,Query::TaskPage{id,project,list:service::TaskList::Children,cursor,..})] if id=="T1" && project==PROJECT && cursor=="c")
    );
}

fn work_with_subtasks_and_history(history_next: Option<&str>) -> App {
    let mut app = ready();
    let record = app.selected();
    app.open().unwrap();
    let children = (1..=16)
        .map(|n| json!({"id":format!("T{n}"),"title":"row","type":"task"}))
        .collect::<Vec<_>>();
    respond(
        &mut app,
        json!({"record":record,"page":{"items":[]},"work":{
            "children":{"items":children,"next_cursor":"c"},
            "history":{"events":[{"id":1,"event_id":"E1","type":"note","text":"old"}],"next_cursor":history_next},
        }}),
    );
    app
}

#[test]
fn the_inspector_position_counts_within_the_selected_section() {
    let mut app = work_with_subtasks_and_history(None);
    let position = |app: &mut App, index: usize| {
        let task = app.inspector.as_mut().unwrap();
        task.index = index;
        let footer = footer_row(&render(app, 160, 40).0).to_owned();
        footer.split_whitespace().last().unwrap().to_owned()
    };
    assert_eq!(position(&mut app, 0), "1/16+");
    assert_eq!(position(&mut app, 15), "16/16+");
    assert_eq!(position(&mut app, 16), "16/16+");
    assert_eq!(position(&mut app, 17), "1/1");
}

#[test]
fn no_other_section_loads_while_a_page_of_the_open_task_is_read() {
    let mut app = work_with_subtasks_and_history(Some("h"));
    let task = app.inspector.as_mut().unwrap();
    task.index = 16;
    press(&mut app, KeyCode::Enter);
    assert_eq!(app.requests.len(), 1);
    let pending = app.requests[0].0;
    assert_children_page(&app);
    let task = app.inspector.as_mut().unwrap();
    task.index = 18;
    assert!(
        matches!(task.selected_action(), Some(app::InspectorAction::More(..))),
        "history Load more"
    );
    let footer = footer_row(&render(&mut app, 160, 40).0).to_owned();
    assert!(!footer.contains("load more"), "{footer}");
    press(&mut app, KeyCode::Enter);
    press(&mut app, KeyCode::Char(']'));
    assert_eq!(app.requests.len(), 1);
    assert_children_page(&app);
    assert_eq!(app.requests[0].0, pending);
}

#[test]
fn a_page_queued_behind_a_task_refresh_is_not_offered_again() {
    let mut app = work_with_subtasks_and_history(None);
    app.changed(changes::Update::Changed {
        project: PROJECT.into(),
        generation: None,
    });
    app.refresh_if_changed();
    let task = app.inspector.as_mut().unwrap();
    task.index = 16;
    press(&mut app, KeyCode::Enter);
    let footer = footer_row(&render(&mut app, 160, 40).0).to_owned();
    assert!(!footer.contains("load more"), "{footer}");
    burst_overview(&mut app, 1);
    let task = app.inspector.as_ref().unwrap();
    let row = task.record.clone();
    let work = task.work.clone();
    respond(&mut app, json!({"items":[row]}));
    app.refresh_if_changed();
    assert!(
        matches!(app.requests.as_slice(),[(_,Query::Task{id,project,tab:app::TaskTab::Work,..})] if id=="T1" && project==PROJECT)
    );
    respond(
        &mut app,
        json!({"record":row,"work":work,"page":{"items":[]}}),
    );
    app.refresh_if_changed();
    assert_children_page(&app);
    respond(
        &mut app,
        json!({"items":[{"id":"T17","title":"last child","type":"task"}]}),
    );
    assert_eq!(
        app.inspector.as_ref().unwrap().work["children"]["items"][16]["id"],
        "T17"
    );
    assert!(app.requests.is_empty());
}

fn one_revision() -> App {
    let mut app = ready();
    app.set_view(View::File);
    app.loc.owner = json!({"name":"report.txt","revision":5,"show_details":true,"versions":[{"revision":5}],"next_cursor":"old"});
    app
}

fn versions(n: usize) -> Vec<Value> {
    (1..=n).rev().map(|i| json!({"revision":i})).collect()
}

fn revision_window(versions: &[Value]) -> App {
    let mut app = ready();
    app.set_view(View::File);
    app.loc.owner = json!({"name":"report.txt","revision":20,"show_details":true,"versions":versions,"next_cursor":"old"});
    app.select_revision(18);
    render(&mut app, 80, 16);
    app
}

#[test]
fn revision_bracket_selects_first_added() {
    for stale in [false, true] {
        let mut app = one_revision();

        app.select_revision(1);
        press(&mut app, KeyCode::Char(']'));
        let versions = if stale {
            json!([{"revision":6},{"revision":5}])
        } else {
            json!([{"revision":4}])
        };
        respond(
            &mut app,
            json!({"versions":versions,"next_cursor":"more","restarted":stale,"pages":2}),
        );
        assert_eq!(app.revision_index(), Some(usize::from(!stale)));
    }
}

#[test]
fn inspector_bracket_selects_first_added() {
    for stale in [false, true] {
        let mut app = ready();
        let record = app.selected();
        let read = json!({"record":record,"page":{"items":[]},"work":{"children":{"items":[{"id":"A","type":"task"}],"next_cursor":"next"}}});
        app.open().unwrap();
        respond(&mut app, read.clone());
        press(&mut app, KeyCode::Down);
        press(&mut app, KeyCode::Char(']'));
        if stale {
            let (id, _) = app.requests.pop().unwrap();
            app.accept(id, Err(service_failure("cursor_stale", "changed")));
            respond(&mut app, read);
        }
        respond(
            &mut app,
            json!({"items":[{"id":"B","type":"task"}],"next_cursor":"more"}),
        );
        let task = app.inspector.as_ref().unwrap();
        assert!(
            matches!(task.selected_action(), Some(app::InspectorAction::OpenPeer(row)) if row["id"] == "B")
        );
    }
}

#[test]
fn revision_activation_keeps_continuation_when_replay_adds_nothing() {
    let mut app = one_revision();

    handle_hit(&mut app, Hit::Revision(1)).unwrap();
    respond(
        &mut app,
        json!({"versions":[{"revision":5}],"next_cursor":"more","pages":2,"restarted":true}),
    );
    assert_eq!(app.revision_index(), Some(1));
}

#[test]
fn revision_bracket_preserves_rendered_scroll() {
    for inspector in [false, true] {
        let mut app = ready();
        let row = json!({"name":"report.txt","task_id":"T1","revision":40,"show_details":true,"versions":[{"revision":40}],"next_cursor":"old"});
        if inspector {
            let record = app.selected();
            files_tab(&mut app, json!({"record":record,"page":{"items":[]}}));
            respond(&mut app, json!({"record":record,"page":{"items":[row]}}));
            press(&mut app, KeyCode::Enter);
            respond(&mut app, row);
        } else {
            app.set_view(View::File);
            app.loc.owner = row;
        }
        let scroll = |app: &App| {
            app.inspector
                .as_ref()
                .map_or(app.scroll, |task| task.file.as_ref().unwrap().scroll)
        };
        press(&mut app, KeyCode::End);
        render(&mut app, 80, 16);
        let first = scroll(&app);
        press(&mut app, KeyCode::Char(']'));
        let versions = (20..40)
            .rev()
            .map(|i| json!({"revision":i}))
            .collect::<Vec<_>>();
        respond(
            &mut app,
            json!({"versions":versions,"next_cursor":"more","pages":2}),
        );
        assert_eq!(app.revision_index(), Some(1));
        let screen = render(&mut app, 80, 16).0;
        assert!(
            screen
                .lines()
                .any(|line| line.contains('▌') && line.contains("r39")),
            "{screen}"
        );
        assert_eq!(scroll(&app), first);
        check_last_bracket_page(
            &mut app,
            80,
            16,
            json!({"versions":[{"revision":19},{"revision":18}],"pages":3}),
        );
        assert_eq!(app.revision_index(), Some(21));
    }
}

#[test]
fn returning_to_revision_more_cancels_activation() {
    for click in [false, true] {
        let mut app = one_revision();

        handle_hit(&mut app, Hit::Revision(1)).unwrap();
        if click {
            handle_hit(&mut app, Hit::Revision(0)).unwrap();
        } else {
            press(&mut app, KeyCode::Up);
        }
        assert_eq!(app.revision_index(), Some(0));
        press(&mut app, KeyCode::Down);
        respond(
            &mut app,
            json!({"versions":[{"revision":4}],"next_cursor":"more","pages":2}),
        );
        assert_eq!(app.revision_index(), Some(2));
    }
}

#[test]
fn returning_to_inspector_more_cancels_activation() {
    for click in [false, true] {
        let mut app = ready();
        let record = app.selected();
        app.open().unwrap();
        respond(
            &mut app,
            json!({"record":record,"page":{"items":[]},"work":{"children":{"items":[{"id":"A","type":"task"}],"next_cursor":"next"}}}),
        );
        handle_hit(&mut app, Hit::InspectorIndex(1)).unwrap();
        if click {
            handle_hit(&mut app, Hit::InspectorIndex(0)).unwrap();
        } else {
            press(&mut app, KeyCode::Home);
        }
        assert_eq!(app.inspector.as_ref().unwrap().index, 0);
        press(&mut app, KeyCode::End);
        respond(
            &mut app,
            json!({"items":[{"id":"B","type":"task"}],"next_cursor":"more"}),
        );
        assert_eq!(app.inspector.as_ref().unwrap().index, 2);
    }
}

fn inspector_items(start: u64, count: u64) -> Vec<Value> {
    (start..start + count)
        .map(|i| {
            let mut row = burst_events(i).remove(0);
            row["id"] = format!("Q{i}").into();
            row["title"] = format!("Choose {i}").into();
            row["name"] = format!("file{i}").into();
            row["assignment"] = format!("Event {i}").into();
            row
        })
        .collect()
}

fn second_inspector_page(app: &mut App, count: u64) {
    press(app, KeyCode::Char(']'));
    respond(
        app,
        json!({"items":inspector_items(16,count),"next_cursor":"more"}),
    );
}

fn paged_inspector(tab: app::TaskTab) -> App {
    let mut app = App::new(Start::Workspace, jiff::tz::TimeZone::UTC);
    burst_overview(&mut app, 0);
    let record = app.selected();
    let flow = json!({"state":"running","open_passes":[]});
    app.open().unwrap();
    let page = json!({"items":inspector_items(0, 16),"next_cursor":"next"});
    if tab == app::TaskTab::Work {
        respond(&mut app, json!({"record":record,"work":{"children":page}}));
    } else {
        respond(
            &mut app,
            json!({"record":record,"flow":flow,"page":{"items":[]}}),
        );
        app.inspector_action(app::InspectorAction::Tab(tab))
            .unwrap();
        respond(&mut app, json!({"record":record,"flow":flow,"page":page}));
    }
    app
}

#[test]
fn inspector_last_record_reveals_continuation_without_reading() {
    use app::TaskTab::{Decisions, Files, Flow, Log};
    for tab in [Decisions, Files, Log, Flow] {
        for height in [20, 24, 32] {
            let mut app = paged_inspector(tab);
            if tab == Files {
                app.inspector.as_mut().unwrap().questions[15]["source"] = json!("stored");
            }
            for _ in 0..15 {
                press(&mut app, KeyCode::Down);
            }
            let (screen, hits) = render(&mut app, 120, height);
            assert_eq!(app.inspector.as_ref().unwrap().index, 15);
            assert!(
                hits.iter()
                    .any(|(_, hit)| matches!(hit, Hit::InspectorIndex(15)))
                    && screen.contains(app::LOAD_MORE),
                "{tab:?} {height}\n{screen}"
            );
            assert!(app.requests.is_empty());
        }
    }
}

#[test]
fn last_revision_reveals_continuation_without_reading() {
    let mut app = ready();
    app.set_view(View::File);
    let versions = (1..=16)
        .rev()
        .map(|revision| json!({"revision":revision}))
        .collect::<Vec<_>>();
    app.loc.owner = json!({"name":"report.txt","revision":16,"show_details":true,"versions":versions,"next_cursor":"more"});
    app.select_revision(15);
    let screen = render(&mut app, 120, 20).0;
    assert!(
        screen.contains(app::LOAD_MORE) && app.requests.is_empty(),
        "{screen}"
    );
}

#[test]
fn inspector_bracket_draws_first_added_on_continuing_and_last_pages() {
    use app::TaskTab::{Decisions, Files, Flow, Log, Timeline, Work};
    let mut failures = Vec::new();
    for tab in [Work, Timeline, Decisions, Files, Log, Flow] {
        let mut app = paged_inspector(tab);
        press(&mut app, KeyCode::End);
        let before = render(&mut app, 120, 20).0;
        assert!(
            list_part(&before, app::LOAD_MORE).contains('▌'),
            "{tab:?}\n{before}"
        );
        second_inspector_page(&mut app, 16);
        let (screen, hits) = render(&mut app, 120, 20);
        let expected = if tab == Flow { 0 } else { 16 };
        let selected = app.inspector.as_ref().unwrap().index;
        let visible = hits.iter().any(|(rect, hit)| {
            matches!(hit, Hit::InspectorIndex(i) if *i == expected)
                && screen.lines().nth(rect.y as usize).unwrap().contains('▌')
        });
        if selected != expected || !visible {
            failures.push((tab, selected, expected, visible));
            continue;
        }
        let last = json!({"items":inspector_items(32, 16)});
        if tab == Flow {
            press(&mut app, KeyCode::End);
            render(&mut app, 120, 20);
            press(&mut app, KeyCode::Char(']'));
            respond(&mut app, last);
            assert_eq!(app.inspector.as_ref().unwrap().index, 0);
            assert_eq!(first_visible(&mut app), 0);
        } else {
            check_last_bracket_page(&mut app, 120, 20, last);
            assert_eq!(app.inspector.as_ref().unwrap().index, 32, "{tab:?}");
        }
    }
    assert!(
        failures.is_empty(),
        "(tab, selected, expected, visible) {failures:?}"
    );
}

#[test]
fn unscrolled_flow_bracket_stays_at_start() {
    let mut app = paged_inspector(app::TaskTab::Flow);
    app.move_inspector(|task| task.step(5));
    let before = render(&mut app, 80, 28).0;
    assert!(list_part(&before, "Event 10").contains('▌'), "{before}");
    assert_eq!(app.inspector.as_ref().unwrap().scroll, 0);
    second_inspector_page(&mut app, 2);
    let after = render(&mut app, 80, 28).0;
    assert!(list_part(&after, "Event 10").contains('▌'), "{after}");
    assert_eq!(app.inspector.as_ref().unwrap().scroll, 0, "{after}");
    assert!(
        after.contains("Event 17") && after.contains("Event 16"),
        "{after}"
    );
}

#[test]
fn flow_bracket_preserves_first_visible_event() {
    let mut app = paged_inspector(app::TaskTab::Flow);
    app.move_inspector(|task| task.step(14));
    render(&mut app, 80, 22);
    app.move_inspector(|task| task.step(-2));
    let first_event = |app: &mut App| {
        let (screen, hits) = render(app, 80, 22);
        assert!(list_part(&screen, "Event 3").contains('▌'), "{screen}");
        assert!(app.inspector.as_ref().unwrap().scroll > 0, "{screen}");
        let line = hits
            .iter()
            .find_map(|(rect, hit)| matches!(hit, Hit::InspectorIndex(_)).then_some(rect.y))
            .unwrap();
        (
            line,
            screen.lines().nth(usize::from(line)).unwrap().to_owned(),
        )
    };
    let before = first_event(&mut app);
    assert!(before.1.contains("Event "), "{before:?}");
    second_inspector_page(&mut app, 2);
    assert_eq!(first_event(&mut app), before);
}

#[test]
fn work_bracket_preserves_first_visible_link_above_notes() {
    let mut app = ready();
    let record = app.selected();
    let links = (0..20)
        .map(|i| listed_link("T1", format!("L{i}"), "block", ""))
        .collect::<Vec<_>>();
    let notes = (0..5)
        .map(|i| json!({"event_id":format!("N{i}"),"text":format!("Note {i}")}))
        .collect::<Vec<_>>();
    app.open().unwrap();
    respond(
        &mut app,
        json!({"record":record,"work":{
            "children":{"items":inspector_items(0, 16),"next_cursor":"next"},
            "links":{"items":links},"notes":{"items":notes}
        }}),
    );
    app.move_inspector(|task| task.step(38));
    render(&mut app, 80, 20);
    press(&mut app, KeyCode::Up);
    let first_link = |app: &mut App| {
        let (screen, hits) = render(app, 80, 20);
        let task = app.inspector.as_ref().unwrap();
        assert!(
            matches!(task.selected_action(), Some(app::InspectorAction::Note(row)) if row["event_id"] == "N0"),
            "{screen}"
        );
        let index = hits
            .iter()
            .find_map(|(_, hit)| match hit {
                Hit::InspectorIndex(i) => Some(*i),
                _ => None,
            })
            .unwrap();
        let Some(app::InspectorAction::Link(link)) = task.actions().nth(index) else {
            panic!("{screen}")
        };
        link["edge"]["target"].clone()
    };
    let first = first_link(&mut app);
    second_inspector_page(&mut app, 2);
    assert_eq!(first_link(&mut app), first);
}

#[test]
fn inspector_timeline_bracket_preserves_rendered_scroll() {
    let (mut app, first) = inspector_timeline_bracket();
    assert_eq!(first_visible(&mut app), first);
}

fn inspector_timeline_bracket() -> (App, usize) {
    let (mut app, record) = selected_inspector(Some(json!({"items":[]})));
    app.inspector_action(app::InspectorAction::Tab(app::TaskTab::Timeline))
        .unwrap();
    respond(
        &mut app,
        json!({"record":record,"page":{"items":burst_events(0),"next_cursor":"next"}}),
    );
    press(&mut app, KeyCode::End);
    let first = first_visible(&mut app);
    press(&mut app, KeyCode::Char(']'));
    let items = burst_events(16).into_iter().take(16).collect::<Vec<_>>();
    respond(&mut app, json!({"items":items,"next_cursor":"more"}));
    assert_eq!(app.inspector.as_ref().unwrap().index, 14);
    (app, first)
}

#[test]
fn bracket_work_wrap_keeps_selected_note_visible() {
    let mut app = ready();
    let record = app.selected();
    app.open().unwrap();
    respond(
        &mut app,
        json!({"record":record,"work":{
            "children":{"items":[{"id":"A","type":"task"}],"next_cursor":"next"},
            "notes":{"items":[{"event_id":"N","text":"Selected note"}]}
        }}),
    );
    press(&mut app, KeyCode::End);
    assert!(render(&mut app, 80, 20).0.contains("Selected note"));
    press(&mut app, KeyCode::Char(']'));
    let children = (1..=16)
        .map(|i| json!({"id":format!("T{i}"),"type":"task"}))
        .collect::<Vec<_>>();
    respond(&mut app, json!({"items":children,"next_cursor":"more"}));
    let (screen, hits) = render(&mut app, 80, 20);
    let task = app.inspector.as_ref().unwrap();
    assert!(matches!(
        task.selected_action(),
        Some(app::InspectorAction::Note(_))
    ));
    assert!(
        hits.iter().any(|(rect, hit)| rect.height > 0
            && matches!(hit, Hit::InspectorIndex(i) if *i == task.index)),
        "{screen}"
    );
}

#[test]
fn revision_bracket_replay_keeps_first_visible_version() {
    let mut app = revision_window(&versions(20));
    press(&mut app, KeyCode::Up);
    render(&mut app, 80, 16);
    let first = app.scroll;
    assert!(first > 0);
    press(&mut app, KeyCode::Char(']'));
    respond(
        &mut app,
        json!({"versions":versions(22),"restarted":true,"pages":2}),
    );
    render(&mut app, 80, 16);
    assert_eq!(app.revision_index(), Some(19));
    assert_eq!(app.scroll, first + 2);
}

#[test]
fn inspector_bracket_then_resize_reveals_first_added() {
    let mut app = work_with_subtasks_and_history(None);
    app.move_inspector(|task| task.select(16));
    render(&mut app, 80, 36);
    press(&mut app, KeyCode::Char(']'));
    respond(
        &mut app,
        json!({"items":[{"id":"B","title":"New child","type":"task"}]}),
    );
    render(&mut app, 80, 36);
    event(&mut app, Event::Resize(80, 16), &vec![]).unwrap();
    let screen = render(&mut app, 80, 16).0;
    assert!(list_part(&screen, "New child").contains('▌'), "{screen}");
}

#[test]
fn unscrolled_inspector_refresh_keeps_headings_and_first_row() {
    use app::TaskTab::{Decisions, Files, Flow, Log, Timeline, Work};
    check_unscrolled_inspector([Work, Decisions, Files, Log, Flow, Timeline], false);
}

#[test]
fn unscrolled_inspector_bracket_stays_at_start_on_stale_replay() {
    use app::TaskTab::{Decisions, Files, Log, Work};
    check_unscrolled_inspector([Work, Decisions, Files, Log], true);
}

fn check_unscrolled_inspector(tabs: impl IntoIterator<Item = app::TaskTab>, stale: bool) {
    use app::TaskTab::{Flow, Work};
    let mut shifted = Vec::new();
    for tab in tabs {
        let mut app = paged_inspector(tab);
        app.move_inspector(|task| task.select(1));
        let first_row = |app: &mut App| {
            let (screen, hits) = render(app, 80, 22);
            hits.iter()
                .find_map(|(rect, hit)| match hit {
                    Hit::InspectorIndex(i) => Some((*i, rect.y)),
                    _ => None,
                })
                .unwrap_or_else(|| panic!("{screen}"))
        };
        let before = first_row(&mut app);
        assert_eq!(before.0, 0, "{tab:?}");
        let task = app.inspector.as_ref().unwrap();
        assert_eq!(task.scroll, 0);
        let record = task.record.clone();
        let flow = task.flow.clone();
        let mut rows = inspector_items(0, 16);
        let added = inspector_items(16, 1).remove(0);
        rows.insert(if tab == Flow { rows.len() } else { 0 }, added);
        let page = json!({"items":rows,"next_cursor":"next"});
        if stale {
            press(&mut app, KeyCode::Char(']'));
            let (id, _) = app.requests.pop().unwrap();
            app.accept(id, Err(service_failure("cursor_stale", "changed")));
        } else {
            page_change(&mut app, 1);
            burst_overview(&mut app, 1);
        }
        let data = if tab == Work {
            json!({"record":record,"work":{"children":page},"page":{"items":[]}})
        } else {
            json!({"record":record,"flow":flow,"page":page})
        };
        respond(&mut app, data);
        if stale {
            respond(&mut app, json!({"items":inspector_items(17, 1)}));
        }
        let after = first_row(&mut app);
        let task = app.inspector.as_ref().unwrap();
        assert_eq!(task.index, 2, "{tab:?} {}", task.error);
        if task.scroll != 0 || before != after {
            shifted.push((tab, task.scroll, before, after));
        }
    }
    assert!(
        shifted.is_empty(),
        "(tab, scroll, before, after) {shifted:?}"
    );
}

#[test]
fn wrapped_revision_replay_preserves_window() {
    let mut versions = versions(20);
    let mut app = revision_window(&versions);
    for _ in 0..4 {
        press(&mut app, KeyCode::Up);
    }
    let first = |app: &mut App| {
        let (_, hits) = render(app, 80, 16);
        hits.iter()
            .find_map(|(_, hit)| match hit {
                Hit::Revision(i) => Some(app.loc.owner["versions"][*i]["revision"].clone()),
                _ => None,
            })
            .unwrap()
    };
    let before = first(&mut app);
    press(&mut app, KeyCode::Char(']'));
    versions.insert(
        0,
        json!({"revision":21,"author":{"agent":"Long name ".repeat(12)}}),
    );
    respond(
        &mut app,
        json!({"versions":versions,"restarted":true,"pages":2}),
    );
    assert_eq!(app.revision_index(), Some(15));
    assert_eq!(first(&mut app), before);
}

#[test]
fn layered_task_file_keeps_project_file_scroll() {
    let mut app = ready();
    let record = burst_task(1);
    let versions = (1..=40)
        .rev()
        .map(|n| json!({"revision":n}))
        .collect::<Vec<_>>();
    app.set_view(View::File);
    app.loc.owner =
        json!({"name":"report.txt","revision":40,"show_details":true,"versions":versions});
    app.scroll = 15;
    app.select_revision(7);
    render(&mut app, 80, 16);
    assert_eq!(app.scroll, 15);
    press(&mut app, KeyCode::Char(':'));
    respond(&mut app, json!({"items":[record]}));
    let index = app.commands.as_ref().unwrap().labels().len() - 1;
    app.run_command(index).unwrap();
    respond(&mut app, json!({"record":record,"page":{"items":[]}}));
    app.inspector_action(app::InspectorAction::Tab(app::TaskTab::Files))
        .unwrap();
    let file = json!({"name":"task.txt","task_id":"T1","task_title":"Long title ".repeat(120),"revision":40,"show_details":true,"versions":versions});
    respond(&mut app, json!({"record":record,"page":{"items":[file]}}));
    press(&mut app, KeyCode::Enter);
    respond(&mut app, file);
    app.inspector
        .as_mut()
        .unwrap()
        .file
        .as_mut()
        .unwrap()
        .scroll = 35;
    let (screen, hits) = render(&mut app, 80, 16);
    assert!(
        hits.iter().any(|(_, hit)| matches!(hit, Hit::Revision(_))),
        "{screen}"
    );
    press(&mut app, KeyCode::Esc);
    press(&mut app, KeyCode::Esc);
    assert!(app.inspector.is_none() && app.loc.view == View::File);
    render(&mut app, 80, 16);
    assert_eq!(app.scroll, 15);
    assert_eq!(app.revision_index(), Some(7));
}

#[test]
fn returning_to_project_file_keeps_revision_window() {
    let mut app = ready();
    app.set_view(View::File);
    let versions = (1..=40)
        .rev()
        .map(|n| json!({"revision":n}))
        .collect::<Vec<_>>();
    app.loc.owner =
        json!({"name":"report.txt","revision":40,"show_details":true,"versions":versions});
    app.scroll = 15;
    render(&mut app, 80, 16);
    assert_eq!(app.scroll, 15);
    app.activate(Command::Navigate(Navigation::Timeline))
        .unwrap();
    respond(&mut app, json!({"items":[]}));
    press(&mut app, KeyCode::Esc);
    assert!(app.loc.view == View::File);
    render(&mut app, 80, 16);
    assert_eq!(app.scroll, 15);
}

#[test]
fn inspector_scroll_after_reply_before_paint() {
    let mut app = paged_inspector(app::TaskTab::Flow);
    app.move_inspector(|task| task.step(14));
    render(&mut app, 80, 16);
    let before = app.inspector.as_ref().unwrap().scroll;
    assert!(before > 10);
    second_inspector_page(&mut app, 16);
    press(&mut app, KeyCode::PageDown);
    render(&mut app, 80, 16);
    assert_eq!(app.inspector.as_ref().unwrap().scroll, before + 10);
}

#[test]
fn revision_step_after_reply_before_paint() {
    let mut app = revision_window(&versions(20));
    app.select_revision(14);
    render(&mut app, 80, 16);
    let first = app.scroll;
    assert!(first > 0);
    press(&mut app, KeyCode::Char(']'));
    respond(
        &mut app,
        json!({"versions":versions(22),"restarted":true,"pages":2}),
    );
    press(&mut app, KeyCode::Up);
    render(&mut app, 80, 16);
    assert_eq!(app.revision_index(), Some(15));
    assert_eq!(app.scroll, first);
}

#[test]
fn inspector_wheel_after_reply_before_paint() {
    let mut app = paged_inspector(app::TaskTab::Flow);
    app.move_inspector(|task| task.step(14));
    let (_, hits) = render(&mut app, 80, 16);
    let before = app.inspector.as_ref().unwrap().scroll;
    assert!(before > 0);
    second_inspector_page(&mut app, 2);
    mouse(&mut app, &hits, Rect::default(), MouseEventKind::ScrollUp);
    render(&mut app, 80, 16);
    assert_eq!(app.inspector.as_ref().unwrap().scroll, before + 1);
}

#[test]
fn file_can_continue_from_an_omitted_version_list() {
    let mut app = ready();
    app.set_view(View::File);
    app.loc.owner =
        json!({"name":"report.txt","revision":5,"show_details":true,"next_cursor":"old"});
    press(&mut app, KeyCode::Char(']'));
    respond(
        &mut app,
        json!({"versions":[{"revision":4,"source":"managed"}]}),
    );
    assert_eq!(app.loc.owner["versions"][0]["revision"], 4);
}
